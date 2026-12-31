//! Fetches history from ListenBrainz and writes it to the database.
//! Import the user's export ZIP, then fetch bounded incremental pages with `min_ts`.

use std::{
    collections::{HashMap, HashSet},
    io::{BufRead, BufReader, Read, Seek},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}},
    time::Duration,
};

use anyhow::{Context, Result};
use futures_util::{StreamExt, stream};
use tokio::{io::AsyncSeekExt, sync::{Semaphore, mpsc}};

use crate::{
    db::{Db, User},
    history::Entry,
    lb::{ExportKind, Lb, Listen, PAGE, Prio, RequestFailure},
};

const REFRESH_TTL: Duration = Duration::from_secs(30);
const COMMAND_FETCH_LIMIT: Duration = Duration::from_secs(5);
const SCHEDULED_FETCH_LIMIT: Duration = Duration::from_secs(15);
const MAX_INCREMENTAL_PAGES: usize = 10;
/// ListenBrainz recommends direct `/listens` paging up to ~10 pages (10,000 listens) instead of queuing an export.
pub(crate) const DIRECT_IMPORT_LIMIT: i64 = 10_000;
/// Two extra pages cover boundary-second overlap when paging up to `DIRECT_IMPORT_LIMIT`.
const DIRECT_IMPORT_MAX_PAGES: usize = MAX_INCREMENTAL_PAGES + 2;
const EXPORT_POLL_BUDGET: Duration = Duration::from_secs(2 * 3600);
const EXPORT_DOWNLOAD_BUDGET: Duration = Duration::from_secs(30 * 60);
const EXPORT_VERIFICATION_BUDGET: Duration = Duration::from_secs(60);

/// Where a running full import is, for the user to see (`Ingest::import_status`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Requesting,
    Preparing,
    Queued,
    Downloading,
    Reading,
    Verifying,
    /// The last attempt failed; the next starts at this time.
    Retrying(i64, &'static str),
}

impl Phase {
    fn describe(self) -> String {
        match self {
            Phase::Requesting => "asking ListenBrainz for your history".into(),
            Phase::Preparing => "ListenBrainz is packing up your history (this part takes the longest)".into(),
            Phase::Queued => "waiting in line behind other downloads".into(),
            Phase::Downloading => "downloading your history".into(),
            Phase::Reading => "organizing your listens".into(),
            Phase::Verifying => "double-checking your play counts".into(),
            Phase::Retrying(at, why) => format!("trying again <t:{at}:R> after a hiccup ({})", why.trim_end_matches('.')),
        }
    }
}

/// ListenBrainz reported `status: "failed"` for this export; per ListenBrainz's API docs,
/// clients must stop polling and report the failure rather than automatically creating new exports in a loop.
#[derive(Debug, thiserror::Error)]
#[error("ListenBrainz export failed")]
struct ExportFailed;

fn export_failed(error: &anyhow::Error) -> bool {
    error.is::<ExportFailed>()
}

/// ListenBrainz refused the user's token: retrying can't help.
fn token_refused(error: &anyhow::Error) -> bool {
    let status = error.chain().find_map(|c| c.downcast_ref::<reqwest::Error>()).and_then(reqwest::Error::status);
    matches!(status, Some(reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN))
}

/// The account was deleted (`/remove`) while its import waited: nobody is left to retry for or to tell.
fn account_gone(error: &anyhow::Error) -> bool {
    error.chain().any(|c| matches!(c.downcast_ref::<sqlx::Error>(), Some(sqlx::Error::RowNotFound)))
}

/// Why an import failed, in friendly plain English for the user; `None` when the cause isn't one they can act on.
pub fn failure_reason(error: &anyhow::Error) -> Option<&'static str> {
    let status = error.chain().find_map(|c| c.downcast_ref::<reqwest::Error>()).and_then(reqwest::Error::status);
    let text = format!("{error:#}");
    if token_refused(error) {
        Some("ListenBrainz didn't accept your token (it may have been reset).")
    } else if export_failed(error) {
        Some("ListenBrainz had trouble preparing your history file.")
    } else if status == Some(reqwest::StatusCode::SERVICE_UNAVAILABLE) {
        Some("ListenBrainz is down for maintenance right now.")
    } else if text.contains("still pending after") {
        Some("ListenBrainz took over 2 hours and didn't finish preparing your history.")
    } else if text.contains("missing listens") {
        Some("The downloaded file was missing some listens compared to your ListenBrainz profile.")
    } else if crate::lb::unavailable(error) {
        Some("ListenBrainz couldn't be reached right now.")
    } else {
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SyncStatus {
    /// ListenBrainz reports as many rows as are stored.
    Current,
    /// ListenBrainz reports this many more rows than are stored: a backdated import, or listens behind the cursor.
    MissingRows(i64),
    Reconciled,
    /// ListenBrainz's counter reports this many fewer rows. On every account checked it ran a little behind the
    /// listens LB returns (0.05–0.25%); deletions there, which the stored history keeps, also lower it.
    DeletedRows(i64),
    NeedsExport,
    Unverified,
}

/// Returns `Some(diff)` when ListenBrainz's total differs drastically from stored rows, indicating a bulk import,
/// mass deletion, or major history rewrite where incremental sync is insufficient.
/// When ListenBrainz reports *fewer* rows than stored, require at least 1% (and 100+ rows) so normal
/// 0.05–0.25% ListenBrainz counter lag on large accounts (100k+ listens) does not trigger false warnings.
pub(crate) fn drastic_drift(stored: i64, upstream: i64) -> Option<i64> {
    let diff = (upstream - stored).abs();
    let is_drastic = if upstream < stored {
        stored > 0 && diff >= 100 && diff * 100 >= stored
    } else {
        diff >= 100 || (stored > 0 && diff >= 25 && diff * 20 >= stored)
    };
    is_drastic.then_some(diff)
}

#[derive(Debug, thiserror::Error)]
enum PagingLimit {
    #[error("ListenBrainz filled a page at second {0}; run /login to reconcile from an export")]
    SaturatedSecond(i64),
    #[error("incremental page limit reached; run ,update again to continue")]
    TooManyPages,
}

#[derive(Debug, thiserror::Error)]
#[error("invalid ListenBrainz export archive")]
struct InvalidExport;

#[derive(Debug)]
enum Refresh {
    Skipped,
    /// Another refresh or import holds the user's claim.
    Busy,
    Complete(usize),
    TimedOut { added: usize, last_failure: Option<RequestFailure> },
    Failed { added: usize, error: anyhow::Error },
}

pub struct Ingest {
    pub db: Db,
    pub lb: Lb,
    busy: Mutex<HashSet<i64>>,
    /// Users refreshed within `REFRESH_TTL`.
    recent: moka::sync::Cache<i32, ()>,
    recent_hits: AtomicU64,
    recent_misses: AtomicU64,
    /// Full indexes processed at the same time: download and parse (or page through) a whole history and write it.
    /// The rest wait their turn in order, so many logins at once don't spike memory and disk.
    heavy: Semaphore,
    heavy_waits: crate::telemetry::WaitCounter,
    idle: tokio::sync::Notify,
    /// Running full imports by user id: the phase and when the import started.
    progress: Mutex<HashMap<i32, (Phase, i64)>>,
    /// Imports a restart cut off that need their owner's live Discord id (v3 tokens) to go on.
    interrupted: Mutex<HashSet<i32>>,
    /// A failed full import is tried this many more times, this far apart, before the user hears it failed.
    /// Off in tests, whose fake servers answer one attempt.
    retry: (u32, Duration),
    /// Per-refresh fetch deadlines: `(command, scheduled)`. Overridden in slow-fetch tests so they don't sleep 15s.
    fetch_limits: (Duration, Duration),
}

/// How a full history index run handles already-indexed accounts and existing ListenBrainz exports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IndexMode {
    /// Initial `/login` import (skips if already indexed); reuses any unexpired completed export.
    Initial,
    /// Full rebuild (`,update full`, auto-backfill from `,update`, or re-export buttons); reuses any unexpired
    /// completed export + `/listens` catch-up, falling back immediately to a fresh export if stale or drifted.
    FullReuse,
    /// Forced fresh rebuild (`,update fresh`); skips completed exports and requests a brand-new export.
    FullFresh,
}
/// Removes the user from the busy set when the work ends.
pub(crate) struct BusyGuard(Arc<Ingest>, i64);
impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.busy.lock().unwrap().remove(&self.1);
        self.0.idle.notify_waiters();
    }
}

impl Ingest {
    pub fn new(db: Db, lb: Lb) -> Arc<Self> {
        Arc::new(Self { db, lb, busy: Mutex::default(), recent: moka::sync::Cache::builder().max_capacity(4096).time_to_live(REFRESH_TTL).build(), recent_hits: AtomicU64::new(0), recent_misses: AtomicU64::new(0), heavy: Semaphore::new(2), heavy_waits: Default::default(), idle: tokio::sync::Notify::new(), progress: Mutex::default(), interrupted: Mutex::default(), retry: (if cfg!(test) { 0 } else { 2 }, Duration::from_secs(10 * 60)), fetch_limits: (COMMAND_FETCH_LIMIT, SCHEDULED_FETCH_LIMIT) })
    }

    pub(crate) fn heavy_stats(&self) -> serde_json::Value {
        self.heavy_waits.stats(self.heavy.available_permits())
    }

    pub(crate) fn recent_cache_stats(&self) -> serde_json::Value {
        self.recent.run_pending_tasks();
        let hits = self.recent_hits.load(Ordering::Relaxed);
        let misses = self.recent_misses.load(Ordering::Relaxed);
        serde_json::json!({
            "entries": self.recent.entry_count(),
            "max_capacity": 4096,
            "hits": hits,
            "misses": misses,
            "hit_rate": crate::telemetry::hit_rate(hits, misses),
        })
    }

    fn is_recent(&self, user_id: i32) -> bool {
        let hit = self.recent.contains_key(&user_id);
        let counter = if hit { &self.recent_hits } else { &self.recent_misses };
        counter.fetch_add(1, Ordering::Relaxed);
        hit
    }

    pub(crate) fn claim(self: &Arc<Self>, discord_hash: i64) -> Option<BusyGuard> {
        self.busy.lock().unwrap().insert(discord_hash).then(|| BusyGuard(self.clone(), discord_hash))
    }

    pub fn is_busy(&self, discord_hash: i64) -> bool {
        self.busy.lock().unwrap().contains(&discord_hash)
    }

    pub(crate) async fn wait_for_index(&self, user_id: i32) -> Result<Option<i32>> {
        let user = self.db.user(user_id).await?;
        self.wait_until_idle(user.discord_hash).await;
        let user = self.db.user(user_id).await?;
        anyhow::ensure!(user.indexed, "history import did not complete");
        Ok(Some(user.listens))
    }

    /// Waits until no refresh or import holds the user's claim.
    async fn wait_until_idle(&self, discord_hash: i64) {
        loop {
            // Create the waiter before checking the claim so completion cannot be missed.
            let idle = self.idle.notified();
            tokio::pin!(idle);
            idle.as_mut().enable();
            if !self.is_busy(discord_hash) {
                return;
            }
            idle.await;
        }
    }

    /// Resumes a pending import after a bot restart. Only legacy v2 tokens can be decrypted without a live Discord
    /// interaction; an import with a v3 token goes on at its owner's next command (`Bot::resume_import`).
    pub fn spawn_index(self: &Arc<Self>, user_id: i32) {
        let this = self.clone();
        tokio::spawn(async move {
            let Ok(user) = this.db.user(user_id).await else { return };
            if !user.lb_token.as_deref().is_some_and(crate::crypto::Crypto::is_legacy_v2) {
                // A failed export was reported and cleared; asking for a new one is up to its owner (`/update`).
                if user.export_id.is_some() || user.export_requested_at.is_some() {
                    this.interrupted.lock().unwrap().insert(user_id);
                }
            } else if let Some(guard) = this.claim(user.discord_hash) {
                let _ = this.index_now(user_id, None, guard).await;
            }
        });
    }

    /// Whether a restart cut off this account's import; true only once, so a failing import isn't started over by
    /// every command.
    pub(crate) fn take_interrupted(&self, user_id: i32) -> bool {
        self.interrupted.lock().unwrap().remove(&user_id)
    }

    /// Hold the same claim from account changes through the import. Failures that a later attempt can fix
    /// (ListenBrainz down, an expired export) are retried before they are reported.
    pub(crate) async fn index_now(self: &Arc<Self>, user_id: i32, discord_id: Option<i64>, guard: BusyGuard) -> Result<Option<i32>> {
        self.run_index(user_id, discord_id, guard, IndexMode::Initial).await
    }

    /// Re-import an already-indexed account through ListenBrainz's official Export API (requires a stored token).
    /// When `fresh` is false, reuses any unexpired completed full export + `/listens` catch-up before creating a new one.
    pub(crate) async fn index_full(self: &Arc<Self>, user_id: i32, discord_id: Option<i64>, guard: BusyGuard, fresh: bool) -> Result<Option<i32>> {
        self.run_index(user_id, discord_id, guard, if fresh { IndexMode::FullFresh } else { IndexMode::FullReuse }).await
    }

    async fn run_index(self: &Arc<Self>, user_id: i32, discord_id: Option<i64>, mut guard: BusyGuard, mode: IndexMode) -> Result<Option<i32>> {
        let force = !matches!(mode, IndexMode::Initial);
        let discord_hash = guard.1;
        // Read before `progress` marks the import as running: a token kept now and not at the end was deleted by its
        // owner meanwhile (`Bot::delete_stored_token`), which holds whether the import works or not.
        let (was_kept, initial_encrypted) = match self.db.user(user_id).await {
            Ok(u) => (u.keep_token, u.lb_token),
            Err(_) => (false, None),
        };
        self.progress.lock().unwrap().insert(user_id, (Phase::Requesting, crate::hist::now()));
        let mut retries = 0;
        let result = loop {
            let result = self.index(user_id, discord_id, EXPORT_POLL_BUDGET, EXPORT_VERIFICATION_BUDGET, mode, retries == 0).await;
            match result {
                Err(e) if retries < self.retry.0 && !token_refused(&e) && !account_gone(&e) && !export_failed(&e) => {
                    retries += 1;
                    tracing::warn!(user_id, retries, error = %crate::bot::redacted(e.as_ref()), "index failed, retrying");
                    let at = crate::hist::now() + self.retry.1.as_secs() as i64;
                    self.set_phase(user_id, Phase::Retrying(at, failure_reason(&e).unwrap_or("An unexpected error stopped it.")));
                    // The claim is free while waiting, so `/remove` isn't blocked by a retry. A deleted account ends
                    // the wait within seconds, freeing its notification for a new `/login`.
                    drop(guard);
                    let wake = tokio::time::Instant::now() + self.retry.1;
                    let poll = if cfg!(test) { Duration::from_millis(20) } else { Duration::from_secs(10) };
                    while tokio::time::Instant::now() < wake {
                        tokio::time::sleep_until(wake.min(tokio::time::Instant::now() + poll)).await;
                        if matches!(self.db.user(user_id).await, Err(ref e) if account_gone(e)) {
                            self.progress.lock().unwrap().remove(&user_id);
                            return Ok(None);
                        }
                    }
                    // Whoever holds the claim now (a refused `/login`, `/remove`, another import) is waited out: an
                    // import that finished leaves the account indexed and a deleted one is `account_gone` below.
                    guard = loop {
                        self.wait_until_idle(discord_hash).await;
                        if let Some(claimed) = self.claim(discord_hash) {
                            break claimed;
                        }
                    };
                }
                Err(e) if account_gone(&e) => break Ok(None),
                result => break result,
            }
        };
        self.progress.lock().unwrap().remove(&user_id);
        if (was_kept || matches!(result, Ok(Some(_))))
            && let Err(e) = self.db.drop_unkept_token(user_id).await
        {
            tracing::warn!(user_id, error = %crate::bot::redacted(e.as_ref()), "couldn't drop unkept token after import");
        }
        if force
            && matches!(&result, Err(e) if token_refused(e))
            && let Some(expected_encrypted) = initial_encrypted.as_deref()
            && let Err(e) = self.db.clear_stored_token_if_matches(user_id, expected_encrypted, false).await
        {
            tracing::warn!(user_id, error = %crate::bot::redacted(e.as_ref()), "couldn't clear revoked token after full rebuild");
        }
        drop(guard);
        if let Err(e) = &result {
            tracing::error!(user_id, error = %crate::bot::redacted(e.as_ref()), "index failed");
        }
        result
    }

    fn set_phase(&self, user_id: i32, phase: Phase) {
        if let Some(entry) = self.progress.lock().unwrap().get_mut(&user_id) {
            entry.0 = phase;
        }
    }

    /// Whether a full export import (`index_now` / `index_full`) is currently running for `user_id`.
    pub fn is_importing(&self, user_id: i32) -> bool {
        self.progress.lock().unwrap().contains_key(&user_id)
    }

    #[cfg(all(test, feature = "db-tests"))]
    pub(crate) fn mark_importing_for_test(&self, user_id: i32, active: bool) {
        let mut p = self.progress.lock().unwrap();
        if active {
            p.insert(user_id, (Phase::Downloading, crate::hist::now()));
        } else {
            p.remove(&user_id);
        }
    }

    /// A running full import's phase and start, as a sentence; `None` when none is running.
    pub fn import_status(&self, user_id: i32) -> Option<String> {
        let (phase, started) = *self.progress.lock().unwrap().get(&user_id)?;
        Some(format!("Step: {}. Started <t:{started}:R>.", phase.describe()))
    }

    async fn index(
        &self, user_id: i32, discord_id: Option<i64>, export_budget: Duration, verification_budget: Duration,
        mode: IndexMode, first_attempt: bool,
    ) -> Result<Option<i32>> {
        let force = !matches!(mode, IndexMode::Initial);
        self.recent.invalidate(&user_id);
        let mut user = self.db.user(user_id).await?;
        if (!force && user.indexed) || user.lb_token.is_none() {
            return Ok(None);
        }
        let token = self.db.token_for_user(&user, discord_id)?.context("no token stored; run /login again")?;
        // `,update fresh` explicitly asks for a brand-new export, so discard any stale export pointer left by a prior failed run.
        if matches!(mode, IndexMode::FullFresh) && first_attempt && (user.export_id.is_some() || user.export_requested_at.is_some()) {
            self.db.set_export_id(user_id, None).await?;
            user.export_id = None;
            user.export_requested_at = None;
        }
        let span = tracing::info_span!("ingest", label = "full_import", mode = ?mode);
        let run = async {
            if !matches!(mode, IndexMode::FullFresh)
                && first_attempt
                && user.export_id.is_none()
                && user.export_requested_at.is_none()
            {
                // Record pending import state before direct import so a restart marks it interrupted.
                self.db.begin_export_request(user_id).await?;
                match self.try_direct_import(&user, verification_budget).await {
                    Ok(Some(total)) => return Ok(Some(total)),
                    Ok(None) => {}
                    Err(e) => {
                        let _ = self.db.set_export_id(user_id, None).await;
                        return Err(e);
                    }
                }
            }
            let export_deadline = tokio::time::Instant::now() + export_budget;
            let mut pending_id = user.export_id;
            // Reuse any completed unexpired full export (LB keeps them ~30 days) and catch up via `/listens` (up to
            // `MAX_INCREMENTAL_PAGES` = 10,000 listens) unless `FullFresh` explicitly requests a brand-new export.
            let mut reuse_existing = !matches!(mode, IndexMode::FullFresh)
                && first_attempt
                && user.export_id.is_none()
                && user.export_requested_at.is_none();
            let (entries, feedback, verified_boundary, _permit) = loop {
                let (export_id, kind) = match pending_id.take() {
                    Some(id) => (id, ExportKind::Existing),
                    None => {
                        self.set_phase(user_id, Phase::Requesting);
                        self.db.begin_export_request(user_id).await?;
                        let reuse_since = if reuse_existing { Some(0) } else { user.export_requested_at };
                        let (id, kind) = tokio::time::timeout_at(export_deadline, self.lb.export(&token, reuse_since))
                            .await.context("export lookup or creation exceeded its deadline")??;
                        self.db.set_export_id(user_id, Some(id)).await?;
                        (id, kind)
                    }
                };
                let reused_completed = reuse_existing && kind == ExportKind::Reused;
                reuse_existing = false;
                let fetch_kind = match (reused_completed, kind) {
                    (true, _) => ExportKind::Reused,
                    (false, ExportKind::Created) => ExportKind::Created,
                    (false, ExportKind::Existing | ExportKind::Reused) => ExportKind::Existing,
                };
                match self.fetch_and_verify_export(
                    &user, &token, export_id, fetch_kind, export_deadline, verification_budget,
                ).await {
                    Ok(data) => break data,
                    Err(error) if reused_completed && !export_failed(&error)
                        && self.db.user(user_id).await.ok().is_some_and(|u| u.export_id.is_none()) =>
                    {
                        tracing::info!(user_id, export_id, error = %crate::bot::redacted(error.as_ref()),
                            "reused export unusable, requesting a fresh export");
                    }
                    Err(error) => return Err(error),
                }
            };
            // Hold the heavy semaphore permit until the final DB write commits.
            let total = self.commit_import(user_id, entries, feedback.as_deref(), verified_boundary).await?;
            drop(_permit);
            Ok(Some(total))
        };
        tracing::Instrument::instrument(run, span).await
    }

    async fn commit_import(
        &self, user_id: i32, entries: Vec<Entry>, feedback: Option<&[ExportFeedback]>, verified_boundary: bool,
    ) -> Result<i32> {
        let write_span = tracing::info_span!("phase", label = "import_db_write", entries = entries.len());
        tracing::Instrument::instrument(async {
            let mut tx = self.db.begin_import(user_id).await?;
            let total = i32::try_from(Db::write_listens(&mut tx, user_id, entries, false).await?)?;
            if let Some(feedback) = feedback {
                Db::write_feedback(&mut tx, user_id, feedback).await?;
            }
            Db::complete_import(&mut tx, user_id, verified_boundary, crate::db::HISTORY_VERSION).await?;
            tx.commit().await?;
            Ok::<i32, anyhow::Error>(total)
        }, write_span).await
    }

    async fn fetch_and_verify_export(
        &self, user: &User, token: &str, export_id: i64, kind: ExportKind,
        export_deadline: tokio::time::Instant, verification_budget: Duration,
    ) -> Result<(Vec<Entry>, Option<Vec<ExportFeedback>>, bool, tokio::sync::SemaphorePermit<'_>)> {
        self.set_phase(user.id, Phase::Preparing);
        tracing::Instrument::instrument(
            self.wait_export(token, export_id, user.id, kind == ExportKind::Created, export_deadline),
            tracing::info_span!("phase", label = "import_wait_export"),
        ).await?;
        self.set_phase(user.id, Phase::Queued);
        let permit = self.heavy_waits.acquire(&self.heavy).await?;
        self.set_phase(user.id, Phase::Downloading);
        let archive = tracing::Instrument::instrument(
            tokio::time::timeout(EXPORT_DOWNLOAD_BUDGET, self.download_archive(token, export_id, user.id)),
            tracing::info_span!("phase", label = "import_download"),
        ).await.context("export download exceeded its time budget")??;
        self.set_phase(user.id, Phase::Reading);
        let (mut entries, feedback) = match tracing::Instrument::instrument(
            self.import_archive(archive),
            tracing::info_span!("phase", label = "import_parse"),
        ).await {
            Ok(data) => data,
            Err(error) if error.is::<InvalidExport>() => {
                self.db.set_export_id(user.id, None).await?;
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        self.set_phase(user.id, Phase::Verifying);
        let verification = tracing::Instrument::instrument(
            tokio::time::timeout(
                verification_budget, self.verify_import(user, &mut entries, kind == ExportKind::Reused),
            ),
            tracing::info_span!("phase", label = "import_verify"),
        ).await.context("export verification exceeded its time budget")?;
        let verified_boundary = match verification {
            Ok(Some(verified_boundary)) => verified_boundary,
            Ok(None) => {
                self.db.set_export_id(user.id, None).await?;
                anyhow::bail!("export and catch-up are missing listens from the ListenBrainz count");
            }
            Err(error) if error.is::<PagingLimit>() => {
                self.db.set_export_id(user.id, None).await?;
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        let feedback = if kind == ExportKind::Reused {
            match tokio::time::timeout(verification_budget, self.lb.all_feedback(&user.lb_name, Prio::Background)).await {
                Ok(Ok(fresh)) => Some(fresh),
                Ok(Err(error)) => {
                    // Clear export_id on any feedback-fetch failure so a retry cannot treat this stale reused export as Existing.
                    self.db.set_export_id(user.id, None).await?;
                    return Err(error);
                }
                Err(_) => {
                    self.db.set_export_id(user.id, None).await?;
                    anyhow::bail!("feedback refresh exceeded its time budget");
                }
            }
        } else {
            feedback
        };
        Ok((entries, feedback, verified_boundary, permit))
    }

    /// Imports small accounts (≤ `DIRECT_IMPORT_LIMIT` listens) directly via `/listens` + `/get-feedback` instead of
    /// queuing an export archive. Returns `Ok(None)` to fall back to the Export API whenever the account is larger
    /// or paging hits a boundary/page limit.
    async fn try_direct_import(&self, user: &User, budget: Duration) -> Result<Option<i32>> {
        let count = self.lb.listen_count(&user.lb_name, Prio::Background).await?;
        if count > DIRECT_IMPORT_LIMIT {
            return Ok(None);
        }
        self.set_phase(user.id, Phase::Queued);
        let _permit = self.heavy_waits.acquire(&self.heavy).await?;
        let direct_span = tracing::info_span!("ingest", label = "direct_import");
        let run = async {
            let deadline = tokio::time::Instant::now() + budget;
            self.set_phase(user.id, Phase::Downloading);
            let mut entries = if count == 0 {
                Vec::new()
            } else {
                let (entries, complete) = self.read_pages(
                    &user.lb_name, 0, false, Prio::Background, Some(deadline), &mut None, DIRECT_IMPORT_MAX_PAGES,
                ).await;
                match complete {
                    Ok(true) => entries,
                    Ok(false) => return Ok(None),
                    Err(e) if e.is::<PagingLimit>() => return Ok(None),
                    Err(e) => return Err(e),
                }
            };
            entries.sort_by_key(|e| e.ts);
            let feedback = match tokio::time::timeout_at(deadline, self.lb.all_feedback(&user.lb_name, Prio::Background)).await {
                Ok(Ok(fb)) => fb,
                Ok(Err(e)) if e.is::<crate::lb::FeedbackIncomplete>() => return Ok(None),
                Ok(Err(e)) => return Err(e),
                Err(_) => return Ok(None),
            };
            self.set_phase(user.id, Phase::Verifying);
            let after = self.lb.listen_count(&user.lb_name, Prio::Background).await?;
            let verified_boundary = if after == count && entries.len() >= usize::try_from(after)? {
                false
            } else {
                match tokio::time::timeout_at(deadline, self.verify_import(user, &mut entries, false)).await {
                    Ok(Ok(Some(verified))) => verified,
                    Ok(Ok(None)) => return Ok(None),
                    Ok(Err(e)) if e.is::<PagingLimit>() => return Ok(None),
                    Ok(Err(e)) => return Err(e),
                    Err(_) => return Ok(None),
                }
            };
            let total = self.commit_import(user.id, entries, Some(&feedback), verified_boundary).await?;
            Ok(Some(total))
        };
        tracing::Instrument::instrument(run, direct_span).await
    }

    async fn verify_import(&self, user: &User, entries: &mut Vec<Entry>, reused: bool) -> Result<Option<bool>> {
        for _ in 0..2 {
            let last_ts = entries.last().map_or(0, |e| e.ts);
            let before = self.lb.listen_count(&user.lb_name, Prio::Background).await?;
            if entries.len().saturating_add(MAX_INCREMENTAL_PAGES * PAGE) < usize::try_from(before)? {
                tracing::warn!(user_id = user.id, total = entries.len(), upstream_count = before, "export too far behind to catch up");
                return Ok(None);
            }
            let rest = self.pages(&user.lb_name, last_ts, Prio::Background).await;
            let verified_boundary = match rest {
                Ok(rest) => {
                    let start = entries.partition_point(|e| e.ts < last_ts);
                    let mut extra = crate::db::reconcile_overlap(&entries[start..], last_ts, rest);
                    extra.sort_by_key(|e| e.ts);
                    entries.extend(extra);
                    false
                }
                // An export can already contain more than one API page at its last second.
                Err(ref e) if matches!(e.downcast_ref(), Some(PagingLimit::SaturatedSecond(ts)) if *ts == last_ts)
                    && usize::try_from(before).ok() == Some(entries.len()) => true,
                Err(e) => return Err(e),
            };
            let after = self.lb.listen_count(&user.lb_name, Prio::Background).await?;
            if before == after {
                let total = entries.len();
                let upstream_count = usize::try_from(after)?;
                if total < upstream_count {
                    tracing::warn!(user_id = user.id, total, upstream_count = after, "export is missing listens");
                    return Ok(None);
                }
                if total > upstream_count {
                    if reused && drastic_drift(total as i64, after).is_some() {
                        tracing::warn!(user_id = user.id, total, upstream_count = after, "reused export has drastic excess over ListenBrainz count");
                        return Ok(None);
                    }
                    // A lower LB count can reflect pending deletions; it does not prove the export is incomplete.
                    tracing::warn!(user_id = user.id, total, upstream_count = after, "export count mismatch");
                }
                return Ok(Some(verified_boundary));
            }
        }
        anyhow::bail!("ListenBrainz listen count changed during import verification")
    }

    /// Refresh public listens and check the total as a signal for changes behind the cursor.
    pub async fn sync(self: &Arc<Self>, user: &User) -> Result<(usize, SyncStatus)> {
        self.sync_with_priority(user, Prio::Command).await
    }

    async fn sync_with_priority(self: &Arc<Self>, user: &User, prio: Prio) -> Result<(usize, SyncStatus)> {
        let Some(_guard) = self.claim(user.discord_hash) else { return Ok((0, SyncStatus::Unverified)) };
        self.recent.invalidate(&user.id);
        let mut added = 0;
        for _ in 0..2 {
            let Some(fresh) = self.db.indexed_account(user).await? else { return Ok((added, SyncStatus::Unverified)) };
            let before = self.lb.listen_count(&fresh.lb_name, prio).await?;
            let (entries, complete) = self.read_pages(
                &fresh.lb_name, incremental_cursor(&fresh), fresh.export_boundary_verified, prio,
                Some(tokio::time::Instant::now() + SCHEDULED_FETCH_LIMIT), &mut None, MAX_INCREMENTAL_PAGES,
            ).await;
            added += self.store_new(fresh.id, entries).await?;
            match complete {
                Ok(true) => {}
                Ok(false) => return Ok((added, SyncStatus::Unverified)),
                Err(e) => match e.downcast_ref::<PagingLimit>() {
                    Some(PagingLimit::SaturatedSecond(_)) => {
                        let _ = self.db.set_reexport_needed(fresh.id, true).await;
                        return Ok((added, SyncStatus::NeedsExport));
                    }
                    Some(PagingLimit::TooManyPages) => return Ok((added, SyncStatus::Unverified)),
                    None => return Err(e),
                },
            }
            let local = self.db.user(user.id).await?;
            let page = if local.stored_rows() != 0 || before != 0 {
                self.lb.newest_listen_page(&fresh.lb_name, prio, &mut None).await?
            } else {
                Vec::new()
            };
            let after = self.lb.listen_count(&fresh.lb_name, prio).await?;
            if before == after {
                if let Some(status) = self.check_recent(&local, after, page).await? {
                    match status {
                        SyncStatus::Reconciled => { let _ = self.db.set_reexport_needed(local.id, false).await; }
                        SyncStatus::NeedsExport => { let _ = self.db.set_reexport_needed(local.id, true).await; }
                        _ => {}
                    }
                    return Ok((added, status));
                }
                let stored = local.stored_rows();
                let status = match after.cmp(&stored) {
                    std::cmp::Ordering::Equal => SyncStatus::Current,
                    std::cmp::Ordering::Greater => SyncStatus::MissingRows(after - stored),
                    std::cmp::Ordering::Less => SyncStatus::DeletedRows(stored - after),
                };
                if status == SyncStatus::Current {
                    self.mark_recent(fresh.id);
                    let _ = self.db.set_reexport_needed(local.id, false).await;
                } else if drastic_drift(stored, after).is_some() {
                    let _ = self.db.set_reexport_needed(local.id, true).await;
                }
                return Ok((added, status));
            }
        }
        Ok((added, SyncStatus::Unverified))
    }

    // A full newest page can cut through a second. Only compare complete seconds.
    async fn check_recent(&self, user: &User, count: i64, page: Vec<Listen>) -> Result<Option<SyncStatus>> {
        let from = if page.len() == PAGE {
            page.iter().map(|l| l.listened_at as i64).min().unwrap().saturating_add(1)
        } else { 0 };
        if from > 0 && user.counting_version < crate::db::COUNTING_VERSION {
            return Ok(Some(SyncStatus::NeedsExport));
        }
        let mut recent = self.db.intern(&page).await?;
        recent.retain(|e| e.ts >= from);
        if from > 0 && recent.is_empty() {
            return Ok(Some(SyncStatus::NeedsExport));
        }
        // A short page with a different size already proves a mismatch. Do not
        // decompress the entire old profile if the API returns a truncated page.
        let mut prefix_len = 0;
        if from > 0 || user.stored_rows() == recent.len() as i64 {
            let mut stored = self.db.raw_since(user.id, from).await?;
            let key = |e: &Entry| (e.ts, e.track, e.album, e.artist, e.recording, e.started_before,
                e.half_length, e.heard, e.service, e.uncounted == Some(crate::history::Uncounted::Skip));
            stored.sort_by_key(key);
            recent.sort_by_key(key);
            if stored.iter().map(key).eq(recent.iter().map(key))
                && !(from == 0 && !recent.is_empty() && user.needs_history_backfill())
            {
                return Ok(None);
            }
            prefix_len = user.stored_rows() - stored.len() as i64;
        }
        // Do not replace data on a partial page, stale counter, or ambiguous boundary.
        if prefix_len + recent.len() as i64 != count {
            return Ok(Some(SyncStatus::Unverified));
        }
        let _permit = self.heavy_waits.acquire(&self.heavy).await?;
        let mut entries = if from == 0 { Vec::new() } else {
            let mut prefix = self.db.raw_since(user.id, 0).await?;
            prefix.retain(|e| e.ts < from);
            prefix
        };
        entries.extend(recent);
        if entries.len() as i64 != count {
            return Ok(Some(SyncStatus::Unverified));
        }
        self.replace_checked(user, entries, from == 0).await?;
        Ok(Some(SyncStatus::Reconciled))
    }

    async fn replace_checked(&self, user: &User, entries: Vec<Entry>, full_history: bool) -> Result<usize> {
        let mut tx = self.db.begin_import(user.id).await?;
        let counted = Db::write_listens(&mut tx, user.id, entries, false).await?;
        let version = if full_history { crate::db::HISTORY_VERSION } else { user.history_version };
        Db::complete_import(&mut tx, user.id, false, version).await?;
        tx.commit().await?;
        self.mark_recent(user.id);
        Ok(counted)
    }

    async fn update(self: &Arc<Self>, user: &User, prio: Prio) -> Result<Refresh> {
        if !user.indexed {
            return Ok(Refresh::Skipped);
        }
        let Some(_guard) = self.claim(user.discord_hash) else { return Ok(Refresh::Busy) };
        if self.is_recent(user.id) {
            return Ok(Refresh::Skipped);
        }
        let Some(fresh) = self.db.indexed_account(user).await? else { return Ok(Refresh::Skipped) };
        let limit = match prio {
            Prio::Command => self.fetch_limits.0,
            Prio::Background => self.fetch_limits.1,
        };
        self.refresh_until(&fresh, prio, tokio::time::Instant::now() + limit).await
    }

    async fn refresh_until(&self, user: &User, prio: Prio, deadline: tokio::time::Instant) -> Result<Refresh> {
        let mut last_failure = None;
        let (entries, complete) = self.read_pages(
            &user.lb_name, incremental_cursor(user), user.export_boundary_verified, prio, Some(deadline), &mut last_failure,
            MAX_INCREMENTAL_PAGES,
        ).await;
        let n = self.store_new(user.id, entries).await?;
        match complete {
            Ok(true) => {
                self.mark_recent(user.id);
                Ok(Refresh::Complete(n))
            }
            Ok(false) => Ok(Refresh::TimedOut { added: n, last_failure }),
            Err(error) => Ok(Refresh::Failed { added: n, error }),
        }
    }

    pub(crate) fn mark_recent(&self, user_id: i32) {
        self.recent.insert(user_id, ());
    }

    async fn store_new(&self, user_id: i32, entries: Vec<Entry>) -> Result<usize> {
        if entries.is_empty() {
            return Ok(0);
        }
        self.db.append_listens(user_id, entries).await
    }

    /// Wait briefly for fresh counts and let an already-started refresh finish in the background.
    pub async fn refresh_for_command(self: &Arc<Self>, user: &User) -> Result<Option<usize>> {
        if self.recent.contains_key(&user.id) {
            self.recent_hits.fetch_add(1, Ordering::Relaxed);
            return Ok(Some(0));
        }
        // A full import holds the claim for as long as ListenBrainz prepares the export, up to hours: don't wait for it.
        if self.is_importing(user.id) && self.is_busy(user.discord_hash) {
            return Ok(None);
        }
        use tracing::Instrument as _;
        let span = tracing::info_span!("phase", label = "refresh");
        async {
            let ingest = self.clone();
            let user = user.clone();
            let mut task = tokio::spawn(async move {
                let result = match ingest.update(&user, Prio::Command).await {
                    Ok(Refresh::Failed { error, .. }) | Err(error) => Err(error),
                    Ok(Refresh::Complete(added)) => Ok(Some(added)),
                    Ok(Refresh::Skipped) => Ok(ingest.recent.contains_key(&user.id).then_some(0)),
                    // Another refresh (warm's, say) is storing these listens and won't say how many: wait for it.
                    Ok(Refresh::Busy) => {
                        ingest.wait_until_idle(user.discord_hash).await;
                        Ok(None)
                    }
                    Ok(Refresh::TimedOut { .. }) => Ok(None),
                };
                if let Err(error) = &result {
                    tracing::warn!(user_id = user.id, error = %crate::bot::redacted(error.as_ref()), "command refresh failed");
                }
                result
            }.instrument(tracing::info_span!("phase", label = "refresh_bg")));
            match tokio::time::timeout(Duration::from_secs(2), &mut task).await {
                Ok(result) => result?,
                Err(_) => Ok(None),
            }
        }.instrument(span).await
    }

    /// A background refresh (`warm`), so the next command finds the counts already stored.
    pub async fn refresh_background(self: &Arc<Self>, user: &User) {
        if let Err(e) = self.update(user, Prio::Background).await {
            tracing::debug!(user_id = user.id, error = %crate::bot::redacted(e.as_ref()), "warm refresh failed");
        }
    }

    async fn pages(&self, lb_name: &str, after: i64, prio: Prio) -> Result<Vec<Entry>> {
        let (entries, complete) = self.read_pages(lb_name, after.saturating_sub(1), false, prio, None, &mut None, MAX_INCREMENTAL_PAGES).await;
        complete?;
        Ok(entries)
    }

    #[allow(clippy::too_many_arguments)]
    async fn read_pages(
        &self, lb_name: &str, cursor: i64, verified: bool, prio: Prio, deadline: Option<tokio::time::Instant>,
        last_failure: &mut Option<RequestFailure>, max_pages: usize,
    ) -> (Vec<Entry>, Result<bool>) {
        let mut entries = Vec::new();
        let mut safe_through = cursor;
        let fetch = async {
            let mut pager = Pager::new(cursor);
            for _ in 0..max_pages {
                let page = self.lb.listens_after(lb_name, pager.cursor, prio, last_failure).await?;
                let (fresh, done) = match pager.take(page) {
                    // The API accepts whole-second bounds. Fractional rows from the verified
                    // second can still fill the forward page. Use one bounded recent query
                    // and accept it only if it reaches the already verified boundary.
                    Err(e) if verified && pager.cursor == cursor
                        && matches!(e.downcast_ref(), Some(PagingLimit::SaturatedSecond(_))) =>
                    {
                        let mut recent = self.lb.newest_listen_page(lb_name, prio, last_failure).await?;
                        if recent.len() >= PAGE && recent.iter().all(|l| l.listened_at as i64 > cursor) {
                            return Err(e);
                        }
                        recent.retain(|l| l.listened_at as i64 > cursor);
                        (recent, true)
                    }
                    result => result?,
                };
                if !fresh.is_empty() {
                    entries.extend(self.db.intern(&fresh).await?);
                }
                if done {
                    return anyhow::Ok(());
                }
                // The cursor normally sits one second before the last timestamp. Do not commit
                // that last second until the following page finishes it.
                safe_through = pager.cursor;
            }
            Err(PagingLimit::TooManyPages.into())
        };
        let complete = if let Some(deadline) = deadline {
            match tokio::time::timeout_at(deadline, fetch).await {
                Ok(result) => result.map(|()| true),
                Err(_) => Ok(false),
            }
        } else {
            fetch.await.map(|()| true)
        };
        if !matches!(complete, Ok(true)) {
            entries.retain(|entry| entry.ts <= safe_through);
        }
        (entries, complete)
    }

    async fn wait_export(
        &self, token: &str, id: i64, user_id: i32, new_job: bool, deadline: tokio::time::Instant,
    ) -> Result<()> {
        let mut delay = if new_job { 30 } else { 0 };
        loop {
            let jitter = rand_jitter(id, delay);
            tokio::time::sleep_until((tokio::time::Instant::now() + Duration::from_secs(delay + jitter)).min(deadline)).await;
            anyhow::ensure!(tokio::time::Instant::now() < deadline, "export {id} still pending after 2h");
            let status = tokio::time::timeout_at(deadline, self.lb.export_status(token, id))
                .await.with_context(|| format!("export {id} status exceeded its deadline"))?;
            let export = match status {
                Ok(export) => export,
                Err(error) => {
                    if error.downcast_ref::<reqwest::Error>().and_then(reqwest::Error::status) == Some(reqwest::StatusCode::NOT_FOUND) {
                        self.db.set_export_id(user_id, None).await?;
                    }
                    return Err(error);
                }
            };
            match export.status.as_str() {
                "completed" => {
                    let expired = export.available_until.as_deref().and_then(|s| s.parse::<jiff::Timestamp>().ok())
                        .is_some_and(|t| t <= jiff::Timestamp::now());
                    if expired {
                        self.db.set_export_id(user_id, None).await?;
                        anyhow::bail!("export {id} has expired");
                    }
                    return Ok(());
                }
                "failed" => {
                    self.db.set_export_id(user_id, None).await?;
                    return Err(anyhow::anyhow!("export {id} failed").context(ExportFailed));
                }
                "waiting" | "in_progress" => {}
                status => anyhow::bail!("export {id}: unknown status {status}"),
            }
            delay = (delay * 2).clamp(30, 120);
        }
    }

    async fn download_archive(&self, token: &str, id: i64, user_id: i32) -> Result<std::fs::File> {
        let mut missing_once = false;
        for attempt in 0..3 {
            let mut file = tokio::fs::File::from_std(tokio::task::spawn_blocking(new_export_file).await??);
            let error = match self.lb.download_export(token, id, &mut file).await {
                Ok(()) => {
                    file.rewind().await?;
                    return Ok(file.into_std().await);
                }
                Err(error) => error,
            };
            if error.is::<crate::lb::RetryableDownload>() {
                if attempt == 2 {
                    return Err(error);
                }
                tokio::time::sleep(Duration::from_secs(2 << attempt)).await;
                continue;
            }
            let Some(http) = error.downcast_ref::<reqwest::Error>() else { return Err(error) };
            let status = http.status();
            if status == Some(reqwest::StatusCode::NOT_FOUND) {
                match self.lb.export_status(token, id).await {
                    Ok(export) if export.status == "completed" && !missing_once && attempt < 2 => missing_once = true,
                    Ok(export) if matches!(export.status.as_str(), "waiting" | "in_progress") => return Err(error),
                    Ok(_) => {
                        self.db.set_export_id(user_id, None).await?;
                        return Err(error).context("export archive unavailable; retry to request a new export");
                    }
                    Err(status_error) if status_error.downcast_ref::<reqwest::Error>().and_then(reqwest::Error::status)
                        == Some(reqwest::StatusCode::NOT_FOUND) => {
                        self.db.set_export_id(user_id, None).await?;
                        return Err(status_error).context("export no longer exists; retry to request a new export");
                    }
                    Err(status_error) => return Err(status_error),
                }
            } else if attempt == 2 || !(http.is_body() || http.is_timeout() || http.is_connect() || http.is_request()
                || status.is_some_and(|s| s.is_server_error() || s == reqwest::StatusCode::TOO_MANY_REQUESTS))
            {
                return Err(error);
            }
            tokio::time::sleep(Duration::from_secs(2 << attempt)).await;
        }
        unreachable!("last attempt returns")
    }

    async fn import_archive(
        &self, archive: std::fs::File,
    ) -> Result<(Vec<Entry>, Option<Vec<ExportFeedback>>)> {
        let (sender, mut receiver) = mpsc::channel::<Vec<Listen>>(2);
        let reader = tokio::task::spawn_blocking(move || read_export(archive, sender));
        let mut entries = Vec::new();
        while let Some(batch) = receiver.recv().await {
            entries.extend(self.db.intern(&batch).await?);
        }
        let feedback = match reader.await? {
            Ok(extras) => Some(extras),
            Err(error) if error.is::<crate::lb::FeedbackIncomplete>() => {
                tracing::warn!(
                    error = %crate::bot::redacted(error.as_ref()),
                    "export feedback.jsonl incomplete or malformed; preserving existing stored feedback"
                );
                None
            }
            Err(error) => {
                use std::io::{Error as IoError, ErrorKind};
                use zip::result::ZipError;

                let zip = error.downcast_ref::<ZipError>();
                let io = match zip {
                    Some(ZipError::Io(error)) => Some(error),
                    _ => error.downcast_ref::<IoError>(),
                };
                if matches!(zip, Some(ZipError::InvalidArchive(_)))
                    || io.is_some_and(|e| matches!(e.kind(), ErrorKind::InvalidData | ErrorKind::UnexpectedEof))
                    || error.is::<serde_json::Error>() || error.is::<std::num::ParseIntError>()
                {
                    return Err(error.context(InvalidExport));
                }
                return Err(error);
            }
        };
        entries.sort_by_key(|e| e.ts);
        Ok((entries, feedback))
    }
}

fn incremental_cursor(user: &User) -> i64 {
    if user.export_boundary_verified { user.last_ts } else { user.last_ts.saturating_sub(1) }
}

fn rand_jitter(id: i64, delay: u64) -> u64 {
    let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (u64::from(clock.subsec_nanos()) ^ id as u64) % (delay / 10 + 1)
}

/// Cursor for paging. Imports often have many listens in the same second, so the next page starts again
/// at that second (one less, since `min_ts` is exclusive) and overlapping listens are dropped by identity and occurrence count.
struct Pager {
    cursor: i64,
    edge_ts: i64,
    edge: HashMap<ListenKey, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ListenKey {
    Recording(String),
    Names(String, String, Option<String>),
}

impl From<&Listen> for ListenKey {
    fn from(listen: &Listen) -> Self {
        match listen.recording_msid.as_deref().filter(|id| !id.is_empty()) {
            Some(id) => Self::Recording(id.to_owned()),
            None => {
                let m = &listen.track_metadata;
                Self::Names(m.artist_name.clone(), m.track_name.clone(), m.release_name.clone())
            }
        }
    }
}

impl Pager {
    fn new(after: i64) -> Self {
        Self { cursor: after, edge_ts: i64::MIN, edge: HashMap::new() }
    }

    /// Returns the page's new listens and whether there are no more pages.
    fn take(&mut self, page: Vec<Listen>) -> Result<(Vec<Listen>, bool)> {
        let full = page.len() >= PAGE;
        let Some(newest) = page.iter().map(|l| l.listened_at as i64).max() else {
            return Ok((page, true));
        };
        let mut overlaps = std::mem::take(&mut self.edge);
        let mut fresh = Vec::with_capacity(page.len());
        for listen in page {
            let ts = listen.listened_at as i64;
            if ts <= self.cursor {
                continue;
            }
            let key = (ts == newest || ts == self.edge_ts).then(|| ListenKey::from(&listen));
            if ts == newest {
                *self.edge.entry(key.as_ref().unwrap().clone()).or_default() += 1;
            }
            if ts == self.edge_ts
                && let Some(count) = key.as_ref().and_then(|key| overlaps.get_mut(key))
                && *count > 0
            {
                *count -= 1;
                continue;
            }
            fresh.push(listen);
        }
        self.edge_ts = newest;
        if full && newest.saturating_sub(1) <= self.cursor {
            return Err(PagingLimit::SaturatedSecond(newest).into());
        }
        self.cursor = newest - 1;
        Ok((fresh, !full))
    }
}

/// Like fmbot, twice a day: fetches new listens for users who don't run commands, so WhoKnows lists show
pub async fn refresh_loop(ingest: Arc<Ingest>) {
    loop {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
        let wait = secs_until_refresh(now);
        tokio::time::sleep(Duration::from_secs(wait)).await;
        let morning = (now + wait) % 86_400 == 6 * 3600;
        let users = match ingest.db.scheduled_users(morning).await {
            Ok(users) => users,
            Err(e) => {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "refresh: listing users failed");
                continue;
            }
        };
        let total = users.len();
        let label = if morning { "refresh_morning" } else { "refresh_evening" };
        let span = tracing::info_span!(
            "ingest",
            label,
            users = total,
            completed = tracing::field::Empty,
            added = tracing::field::Empty,
            reconciled = tracing::field::Empty,
            drifted = tracing::field::Empty,
        );
        tracing::Instrument::instrument(async {
            let (completed, added, reconciled, drifted) = ingest.refresh_users_with_stats(users, morning).await;
            tracing::Span::current().record("completed", completed);
            tracing::Span::current().record("added", added);
            tracing::Span::current().record("reconciled", reconciled);
            tracing::Span::current().record("drifted", drifted);
            tracing::info!(users = total, completed, added, reconciled, drifted, "refreshed listens");
        }, span).await;
    }
}

impl Ingest {
    #[cfg(all(test, feature = "db-tests"))]
    async fn refresh_users(self: &Arc<Self>, users: Vec<User>, check_edits: bool) -> (usize, usize) {
        let (completed, added, _, _) = self.refresh_users_with_stats(users, check_edits).await;
        (completed, added)
    }

    async fn refresh_users_with_stats(self: &Arc<Self>, users: Vec<User>, check_edits: bool) -> (usize, usize, u64, u64) {
        let verified = Mutex::new(HashMap::new());
        let reconciled = AtomicU64::new(0);
        let drifted = AtomicU64::new(0);
        let updates = stream::iter(users).map(|user: User| {
            let verified = &verified;
            let reconciled = &reconciled;
            let drifted = &drifted;
            let ingest = self;
            async move {
                let result = if check_edits {
                    match ingest.sync_with_priority(&user, Prio::Background).await {
                        Ok((added, SyncStatus::Current)) => {
                            verified.lock().unwrap().insert(user.id, user.lb_name);
                            Ok(Refresh::Complete(added))
                        }
                        Ok((added, SyncStatus::Reconciled)) => {
                            reconciled.fetch_add(1, Ordering::Relaxed);
                            verified.lock().unwrap().insert(user.id, user.lb_name);
                            Ok(Refresh::Complete(added))
                        }
                        Ok((added, status)) => {
                            drifted.fetch_add(1, Ordering::Relaxed);
                            tracing::debug!(user_id = user.id, ?status, "daily history check incomplete");
                            Ok(Refresh::TimedOut { added, last_failure: None })
                        }
                        Err(error) => Ok(Refresh::Failed { added: 0, error }),
                    }
                } else {
                    ingest.update(&user, Prio::Background).await
                };
                (user.id, result)
            }
        }).buffer_unordered(3);
        let (completed, added) = finish_refreshes(updates).await;
        if check_edits && let Err(error) = self.db.refresh_crowns(&verified.into_inner().unwrap()).await {
            tracing::warn!(error = %crate::bot::redacted(error.as_ref()), "daily crown check failed");
        }
        (completed, added, reconciled.load(Ordering::Relaxed), drifted.load(Ordering::Relaxed))
    }
}

async fn finish_refreshes(updates: impl futures_util::Stream<Item = (i32, Result<Refresh>)>) -> (usize, usize) {
    let (mut added, mut failures, mut completed) = (0, 0, 0);
    tokio::pin!(updates);
    while let Some((user_id, result)) = updates.next().await {
        completed += 1;
        let failed = match result {
            Ok(Refresh::Complete(n)) => {
                added += n;
                failures = 0;
                false
            }
            Ok(Refresh::TimedOut { added: n, last_failure: None }) => {
                added += n;
                if n > 0 {
                    failures = 0;
                }
                tracing::debug!(user_id, added = n, "refresh reached its fetch budget");
                false
            }
            Ok(Refresh::TimedOut { added: n, last_failure: Some(failure) }) => {
                added += n;
                tracing::warn!(user_id, ?failure, added = n, "refresh reached its fetch budget while ListenBrainz was failing");
                true
            }
            Ok(Refresh::Skipped | Refresh::Busy) => false,
            Ok(Refresh::Failed { added: n, error }) if error.is::<PagingLimit>() => {
                added += n;
                // The service answered normally. Only this account hit a paging boundary.
                failures = 0;
                tracing::debug!(user_id, added = n, %error, "account refresh is incomplete");
                false
            }
            Ok(Refresh::Failed { added: n, error }) if error.downcast_ref::<reqwest::Error>()
                .and_then(reqwest::Error::status) == Some(reqwest::StatusCode::NOT_FOUND) =>
            {
                added += n;
                failures = 0;
                tracing::warn!(user_id, added = n, %error, "ListenBrainz account was not found");
                false
            }
            Ok(Refresh::Failed { added: n, error }) => {
                added += n;
                tracing::warn!(user_id, added = n, error = %crate::bot::redacted(error.as_ref()), "refresh failed");
                true
            }
            Err(e) => {
                tracing::warn!(user_id, error = %crate::bot::redacted(e.as_ref()), "refresh failed");
                true
            }
        };
        if failed {
            failures += 1;
            if failures == 5 {
                tracing::warn!("refresh stopped after 5 failures in a row; trying again at the next slot");
                break;
            }
        }
    }
    (completed, added)
}

/// Seconds until the next 06:00 or 14:00 UTC (fmbot's update times).
fn secs_until_refresh(now: u64) -> u64 {
    const DAY: u64 = 86_400;
    let today = now - now % DAY;
    [6, 14, 30].iter().map(|h| today + h * 3600).find(|&t| t > now).expect("06:00 tomorrow is later") - now
}

type ExportFeedback = (String, i16, i64);

fn read_export(file: impl Read + Seek, tx: mpsc::Sender<Vec<Listen>>) -> Result<Vec<ExportFeedback>> {
    const MAX_EXPORT_ENTRIES: usize = 10_000;
    const MAX_EXTRA_BYTES: u64 = 64 << 20;
    let mut zip = zip::ZipArchive::new(file)?;
    if zip.len() > MAX_EXPORT_ENTRIES {
        return Err(anyhow::anyhow!("export archive has too many entries").context(InvalidExport));
    }
    let mut batch = Vec::with_capacity(5000);
    let mut months = Vec::new();
    let mut seen_months = foldhash::HashSet::default();
    let mut feedback_idx = None;
    for i in 0..zip.len() {
        let file = zip.by_index(i)?;
        let name = file.name()?;
        if let Some((year, month)) = name.strip_prefix("listens/").and_then(|name| name.strip_suffix(".jsonl"))
            .and_then(|name| name.split_once('/'))
        {
            let key = (year.parse::<u32>()?, month.parse::<u32>()?);
            if !seen_months.insert(key) {
                return Err(anyhow::anyhow!("duplicate month in export archive").context(InvalidExport));
            }
            months.push((key, i));
        } else if name == "feedback.jsonl" {
            feedback_idx = Some(i);
        }
    }
    months.sort_unstable();
    let mut total_bytes = 0;
    for (_, i) in months {
        let file = zip.by_index(i)?;
        let name = file.name()?.into_owned();
        let mut reader = BufReader::with_capacity(64 * 1024, file);
        let mut line = Vec::new();
        let mut month = Vec::new();
        loop {
            line.clear();
            let bytes = (&mut reader).take(65_537).read_until(b'\n', &mut line)?;
            if bytes == 0 {
                break;
            }
            total_bytes += bytes as u64;
            anyhow::ensure!(bytes <= 65_536 && total_bytes <= 8_u64 << 30, "export JSONL exceeds import limits");
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            let listen: Listen = serde_json::from_slice(&line).with_context(|| format!("bad listen in {name}"))?;
            anyhow::ensure!(listen.listened_at >= 1.0,
                anyhow::anyhow!("missing or invalid listen timestamp in {name}").context(InvalidExport));
            month.push(listen);
        }
        month.sort_by(|a, b| a.listened_at.total_cmp(&b.listened_at));
        for listen in month {
            batch.push(listen);
            if batch.len() == 5000 {
                tx.blocking_send(std::mem::take(&mut batch)).context("receiver gone")?;
            }
        }
    }
    if !batch.is_empty() {
        tx.blocking_send(batch).context("receiver gone")?;
    }
    let mut feedback = Vec::new();
    if let Some(i) = feedback_idx {
        let file = zip.by_index(i)?;
        let mut reader = BufReader::with_capacity(64 * 1024, file);
        let mut line = Vec::new();
        let mut extra_bytes = 0u64;
        loop {
            line.clear();
            let bytes = (&mut reader).take(65_537).read_until(b'\n', &mut line)?;
            if bytes == 0 { break; }
            extra_bytes += bytes as u64;
            if bytes > 65_536 || extra_bytes > MAX_EXTRA_BYTES {
                return Err(anyhow::anyhow!("feedback.jsonl exceeds import limits").context(crate::lb::FeedbackIncomplete));
            }
            if line.iter().all(u8::is_ascii_whitespace) { continue; }
            let v: serde_json::Value = serde_json::from_slice(&line)
                .with_context(|| "malformed JSON in feedback.jsonl")
                .map_err(|e| e.context(crate::lb::FeedbackIncomplete))?;
            let score = v["score"].as_i64().unwrap_or(0);
            if (score == 1 || score == -1)
                && let Some(rec) = crate::names::uuid(&v["recording_mbid"])
            {
                feedback.push((rec, score as i16, v["created"].as_i64().unwrap_or(0)));
            }
        }
    }
    Ok(feedback)
}

fn new_export_file() -> Result<std::fs::File> {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
    let seq = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("lbbot-export-{}-{stamp}-{seq}.zip", std::process::id()));
    open_unlinked_export(&path)
}

fn open_unlinked_export(path: &Path) -> Result<std::fs::File> {
    let file = std::fs::OpenOptions::new().read(true).write(true).create_new(true).mode(0o600).open(path)?;
    // Remove the directory entry before writing any account data. The descriptor
    // remains readable until it closes, including on abrupt process termination.
    std::fs::remove_file(path)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use crate::lb::{Listen, PAGE, TrackMetadata};

    fn listen(ts: i64, msid: usize) -> Listen {
        Listen {
            listened_at: ts as f64,
            recording_msid: Some(format!("m{msid}")),
            track_metadata: TrackMetadata { artist_name: "A".into(), track_name: format!("T{msid}"), ..Default::default() },
        }
    }

    /// Behaves like LB: the first PAGE listens after `min_ts`.
    fn drain(all: &[Listen], after: i64) -> Vec<Listen> {
        let mut pager = super::Pager::new(after);
        let mut out = Vec::new();
        for _ in 0..100 {
            let page: Vec<Listen> = all.iter().filter(|l| l.listened_at as i64 > pager.cursor).take(PAGE).cloned().collect();
            let (fresh, done) = pager.take(page).unwrap();
            out.extend(fresh);
            if done {
                return out;
            }
        }
        panic!("pager did not finish");
    }

    #[test]
    fn pager_keeps_listens_that_share_a_second_across_pages() {
        // The page edge (the 999th and 1000th listen) falls in the middle of a group of 5 listens in the same second.
        let mut all: Vec<Listen> = (0..997).map(|i| listen(100 + i, i as usize)).collect();
        all.extend((0..5).map(|j| listen(2000, 5000 + j)));
        all.extend((0..1500).map(|i| listen(3000 + i, 10_000 + i as usize)));
        let got = drain(&all, 0);
        let mut ids: Vec<_> = got.iter().map(|l| l.recording_msid.clone().unwrap()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!((got.len(), ids.len()), (all.len(), all.len()));
    }

    /// Real API: `LB_USER=<name> cargo test -- --ignored live_pager --nocapture`
    #[tokio::test]
    #[ignore]
    async fn live_pager() {
        let user = std::env::var("LB_USER").unwrap_or_else(|_| "rob".into());
        let lb = crate::lb::Lb::new(String::new());
        let mut pager = super::Pager::new(0);
        let mut ids = std::collections::HashSet::new();
        let mut total = 0;
        loop {
            let page = lb.listens_after(&user, pager.cursor, crate::lb::Prio::Background, &mut None).await.unwrap();
            let (fresh, done) = pager.take(page).unwrap();
            total += fresh.len();
            ids.extend(fresh.into_iter().map(|l| (l.listened_at as i64, l.recording_msid)));
            if done {
                break;
            }
        }
        println!("{user}: {total} listens, {} unique", ids.len());
        assert_eq!(total, ids.len(), "pager returned duplicates");
    }

    #[test]
    fn refresh_runs_at_six_and_fourteen_utc() {
        let day = 20_000 * 86_400;
        assert_eq!(super::secs_until_refresh(day), 6 * 3600);
        assert_eq!(super::secs_until_refresh(day + 6 * 3600), 8 * 3600);
        assert_eq!(super::secs_until_refresh(day + 14 * 3600 - 1), 1);
        assert_eq!(super::secs_until_refresh(day + 20 * 3600), 10 * 3600);
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn scheduled_refresh_can_finish_other_accounts_while_one_response_waits() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let one = db.upsert_user(354, "scheduled-one", "token").await?;
        let two = db.upsert_user(355, "scheduled-two", "token").await?;
        db.finish_index(one).await?;
        db.finish_index(two).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            const EMPTY: &str = r#"{"payload":{"listens":[]}}"#;
            let response = |body: &str| format!(
                "HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 25\r\nx-ratelimit-reset-in: 10\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len(),
            );
            let (mut warm, _) = listener.accept().await?;
            let mut buffer = [0; 1024];
            assert!(warm.read(&mut buffer).await? > 0);
            warm.write_all(response(r#"{"payload":{"count":0}}"#).as_bytes()).await?;
            let (mut first, _) = listener.accept().await?;
            assert!(first.read(&mut buffer).await? > 0);
            let (mut second, _) = listener.accept().await?;
            assert!(second.read(&mut buffer).await? > 0);
            let empty = response(EMPTY);
            second.write_all(empty.as_bytes()).await?;
            first.write_all(empty.as_bytes()).await?;
            anyhow::Ok(())
        });
        lb.listen_count("warm", crate::lb::Prio::Command).await?;
        let ingest = super::Ingest::new(db.clone(), lb);
        let users = vec![db.user(one).await?, db.user(two).await?];
        let result = tokio::time::timeout(std::time::Duration::from_secs(2), ingest.refresh_users(users, false)).await?;
        assert_eq!(result, (2, 0));
        server.await??;
        db.delete_user(one).await?;
        db.delete_user(two).await?;
        Ok(())
    }

    #[tokio::test]
    async fn slow_accounts_do_not_trip_the_whole_refresh_cutoff() {
        use super::{Refresh, finish_refreshes};
        let slow = (1..=5).map(|id| {
            (id, Ok(Refresh::TimedOut { added: if id == 1 { 2 } else { 0 }, last_failure: None }))
        });
        let updates = futures_util::stream::iter(slow.chain([(6, Ok(Refresh::Complete(3)))]));
        assert_eq!(finish_refreshes(updates).await, (6, 5));

        let failed = (1..=5).map(|id| (id, Err(anyhow::anyhow!("fetch failed"))));
        let updates = futures_util::stream::iter(failed.chain([(6, Ok(Refresh::Complete(3)))]));
        assert_eq!(finish_refreshes(updates).await, (5, 0));
    }

    #[tokio::test]
    async fn account_paging_limits_do_not_stop_the_scheduled_run() {
        let backlog = (1..=6).map(|id| {
            let limit = if id % 2 == 0 { super::PagingLimit::TooManyPages } else { super::PagingLimit::SaturatedSecond(100) };
            (id, Ok(super::Refresh::Failed { added: 1_000, error: limit.into() }))
        });
        let updates = futures_util::stream::iter(backlog.chain([(7, Ok(super::Refresh::Complete(3)))]));
        assert_eq!(super::finish_refreshes(updates).await, (7, 6_003));
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn scheduled_refresh_stops_on_persistent_http_503() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let (addr, server) = crate::lb::tests::fake_lb(&[(503, 25, r#"{"error":"unavailable"}"#); 30]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let result = outage_refresh(&url, lb, 370).await;
        server.abort();
        assert_eq!(result?, (5, 0));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn scheduled_refresh_stops_on_persistent_bot_check_html() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 25, "<html>bot check</html>"); 30]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let result = outage_refresh(&url, lb, 901).await;
        server.abort();
        assert_eq!(result?, (5, 0));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn scheduled_refresh_stops_on_cold_connection_refusals() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        drop(listener);
        assert_eq!(outage_refresh(&url, lb, 377).await?, (5, 0));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn scheduled_refresh_stops_on_cold_connections_closing_without_headers() -> anyhow::Result<()> {
        use tokio::io::AsyncReadExt;

        let url = crate::db::test_database_url();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let _ = socket.read(&mut [0; 1024]).await;
            }
        });
        let result = outage_refresh(&url, lb, 389).await;
        server.abort();
        assert_eq!(result?, (5, 0));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn scheduled_refresh_stops_when_connections_close_without_a_response() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let mut request = [0; 1024];
            let (mut socket, _) = listener.accept().await?;
            assert!(socket.read(&mut request).await? > 0);
            let body = r#"{"payload":{"count":0}}"#;
            // Background leaves `COMMAND_RESERVE` (8) slots for commands; 40 leaves 32 slots so all 5 users' 25 retries run without stalling on the gate.
            let headers = format!("HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 40\r\nX-RateLimit-Reset-In: 60\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            socket.write_all(headers.as_bytes()).await?;
            socket.write_all(body.as_bytes()).await?;
            drop(socket);
            for _ in 0..25 {
                let (mut socket, _) = listener.accept().await?;
                assert!(socket.read(&mut request).await? > 0);
            }
            anyhow::Ok(())
        });
        assert_eq!(lb.listen_count("quota", super::Prio::Command).await?, 0);
        let result = outage_refresh(&url, lb, 383).await;
        server.abort();
        assert_eq!(result?, (5, 0));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    async fn outage_refresh(url: &str, lb: super::Lb, first_discord: i64) -> anyhow::Result<(usize, usize)> {
        let db = crate::db::connect(url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let mut users = Vec::new();
        for discord in first_discord..first_discord + 6 {
            let id = db.upsert_user(discord, &format!("outage-refresh-{discord}"), "token").await?;
            db.finish_index(id).await?;
            users.push(db.user(id).await?);
        }
        let ingest = super::Ingest::new(db.clone(), lb);
        let result = ingest.refresh_users(users.clone(), false).await;
        for user in users {
            db.delete_user(user.id).await?;
        }
        Ok(result)
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_later_page_error_keeps_complete_seconds_and_reports_the_error() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(395, "failed-page-checkpoint", "token").await?;
        db.finish_index(id).await?;
        let listens: Vec<_> = (100..1100).map(|ts| serde_json::json!({
            "listened_at": ts, "track_metadata": {"artist_name": "Checkpoint", "track_name": format!("Song {ts}")}
        })).collect();
        let page = serde_json::json!({"payload":{"listens":listens}}).to_string().leak();
        let responses = Box::leak(Box::new([
            (200, 20, &*page),
            (404, 20, r#"{"error":"unavailable"}"#),
            (200, 20, r#"{"payload":{"listens":[{"listened_at":1099,"track_metadata":{"artist_name":"Checkpoint","track_name":"Song 1099"}}]}}"#),
        ]));
        let (addr, server) = crate::lb::tests::fake_lb(responses).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let ingest = super::Ingest::new(db.clone(), lb);
        let result = ingest.update(&db.user(id).await?, super::Prio::Background).await;
        assert!(matches!(&result, Ok(super::Refresh::Failed { added: 999, error }) if error.to_string().contains("404")));
        let failures = (1..=4).map(|id| (id, Err(anyhow::anyhow!("fetch failed"))));
        let updates = futures_util::stream::iter(
            failures.chain([(id, result), (6, Ok(super::Refresh::Complete(10)))]),
        );
        assert_eq!(super::finish_refreshes(updates).await, (6, 1009));
        let user = db.user(id).await?;
        assert_eq!((user.last_ts, user.listens), (1098, 999));
        assert!(matches!(ingest.update(&user, super::Prio::Background).await?, super::Refresh::Complete(1)));
        let requests = server.await?;
        assert!(requests[2].1.contains("min_ts=1097"));
        assert_eq!(db.user(id).await?.listens, 1000);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn timed_out_refresh_saves_complete_seconds_and_resumes() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(367, "refresh-checkpoint", "token").await?;
        db.finish_index(id).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let response = |times: Vec<i64>| {
                let listens: Vec<_> = times.into_iter().enumerate().map(|(i, ts)| serde_json::json!({
                    "listened_at": ts, "track_metadata": {"artist_name": "Checkpoint", "track_name": format!("Song {ts} {i}")}
                })).collect();
                let body = serde_json::json!({"payload":{"listens":listens}}).to_string();
                format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n{body}", body.len())
            };
            let mut request = [0; 1024];
            let (mut unavailable, _) = listener.accept().await?;
            assert!(unavailable.read(&mut request).await? > 0);
            unavailable.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n").await?;
            drop(unavailable);
            let (mut first, _) = listener.accept().await?;
            assert!(first.read(&mut request).await? > 0);
            first.write_all(response((100..1100).collect()).as_bytes()).await?;
            drop(first);
            let (mut second, _) = listener.accept().await?;
            let n = second.read(&mut request).await?;
            assert!(std::str::from_utf8(&request[..n])?.contains("min_ts=1098"));
            assert_eq!(second.read(&mut request).await?, 0);
            let (mut third, _) = listener.accept().await?;
            let n = third.read(&mut request).await?;
            assert!(std::str::from_utf8(&request[..n])?.contains("min_ts=1097"));
            third.write_all(response(vec![1099, 1099, 1100]).as_bytes()).await?;
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let user = db.user(id).await?;
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(4);
        assert!(matches!(
            ingest.refresh_until(&user, super::Prio::Background, deadline).await?,
            super::Refresh::TimedOut { added: 999, last_failure: None },
        ));
        let user = db.user(id).await?;
        assert_eq!((user.last_ts, user.listens), (1098, 999));
        assert!(matches!(ingest.update(&user, super::Prio::Background).await?, super::Refresh::Complete(3)));
        let user = db.user(id).await?;
        assert_eq!((user.last_ts, user.listens), (1100, 1002));
        server.await??;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn automatic_refreshes_release_the_account_after_a_slow_fetch() -> anyhow::Result<()> {
        let (command, scheduled) = tokio::join!(
            slow_refresh_releases_account(365, super::Prio::Command),
            slow_refresh_releases_account(366, super::Prio::Background),
        );
        command?;
        scheduled
    }

    #[cfg(feature = "db-tests")]
    async fn slow_refresh_releases_account(discord: i64, prio: super::Prio) -> anyhow::Result<()> {
        use tokio::io::AsyncReadExt;
        let url = crate::db::test_database_url();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let (lb_timeout, cmd_limit, bg_limit) = match prio {
            // Outside a quick pass, `refresh_for_command` waits 2s, so the command fetch must stay open past 2s.
            super::Prio::Command => (std::time::Duration::from_secs(4), std::time::Duration::from_millis(2500), std::time::Duration::from_millis(450)),
            super::Prio::Background => (std::time::Duration::from_millis(350), std::time::Duration::from_millis(2500), std::time::Duration::from_millis(450)),
        };
        let lb = crate::lb::Lb::with_timeout(&format!("http://{}", listener.local_addr()?), String::new(), lb_timeout);
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut request = [0; 1024];
            assert!(socket.read(&mut request).await? > 0);
            // Keep the response open until the client drops its fetch.
            assert_eq!(socket.read(&mut request).await?, 0);
            anyhow::Ok(())
        });
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(discord, &format!("slow-refresh-{discord}"), "token").await?;
        db.finish_index(id).await?;
        let user = db.user(id).await?;
        let mut ingest = super::Ingest::new(db.clone(), lb);
        std::sync::Arc::get_mut(&mut ingest).unwrap().fetch_limits = (cmd_limit, bg_limit);
        if prio == super::Prio::Command {
            ingest.refresh_for_command(&user).await?;
            assert!(ingest.is_busy(user.discord_hash), "command returns before the fetch deadline");
        } else {
            let result = tokio::time::timeout(
                bg_limit + std::time::Duration::from_secs(2), ingest.update(&user, prio),
            ).await?;
            assert!(matches!(result?, super::Refresh::TimedOut { added: 0, last_failure: Some(crate::lb::RequestFailure::Transport) }));
        }
        tokio::time::timeout(cmd_limit + std::time::Duration::from_secs(2), server).await???;
        tokio::time::timeout(std::time::Duration::from_secs(1), async {
            while ingest.is_busy(user.discord_hash) {
                tokio::task::yield_now().await;
            }
        }).await?;
        let _guard = ingest.claim(user.discord_hash).expect("account deletion can acquire the lock");
        db.delete_user(id).await?;
        assert!(db.user_by_discord(discord).await?.is_none());
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn morning_refresh_replaces_a_deleted_listen_even_with_unchanged_total() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91372, "morning-edit", "tok").await?;
        db.store(id, db.intern(&[listen(100, 1), listen(200, 2)]).await?, true).await?;
        let loved = "5da64f24-f9a1-4800-aaee-000000000999";
        let mut tx = db.0.begin().await?;
        crate::db::Db::write_feedback(&mut tx, id, &[(loved.into(), 1, 5)]).await?;
        tx.commit().await?;
        db.finish_index(id).await?;
        db.set_obscurity(id, "morning-edit", 63).await?;
        const COUNT: &str = r#"{"payload":{"count":2}}"#;
        const EDGE: &str = r#"{"payload":{"listens":[{"listened_at":200,"track_metadata":{"artist_name":"A","track_name":"T2"}}]}}"#;
        const RECENT: &str = r#"{"payload":{"listens":[{"listened_at":200,"track_metadata":{"artist_name":"A","track_name":"T2"}},{"listened_at":120,"track_metadata":{"artist_name":"A","track_name":"T3"}}]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[
            (200, 20, COUNT), (200, 19, EDGE), (200, 18, RECENT), (200, 17, COUNT),
        ]).await;
        let ingest = super::Ingest::new(db.clone(), super::Lb::with_base(&format!("http://{addr}"), String::new()));
        ingest.mark_recent(id);
        ingest.refresh_users(vec![db.user(id).await?], true).await;
        assert_eq!(db.raw_since(id, 0).await?.iter().map(|e| e.ts).collect::<Vec<_>>(), [120, 200]);
        assert_eq!(server.await?.len(), 4);
        // The listens page holds neither, so the rebuild must leave them alone; another account starts without them.
        assert_eq!((db.stored_feedback(id, loved).await?, db.user_obscurity(id).await?), (Some(1), Some(63)));
        db.upsert_user(91372, "morning-edit-other", "tok").await?;
        assert_eq!((db.stored_feedback(id, loved).await?, db.user_obscurity(id).await?), (None, None));
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn kept_token_survives_import_and_powers_full_export_rebuild() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user_opt(91371, "full-export-user", "secret-tok", true).await?;
        db.store(id, db.intern(&[listen(50, 1)]).await?, true).await?;
        db.finish_index(id).await?;
        let user = db.user(id).await?;
        assert!(user.keep_token && user.lb_token.is_some(), "opt-in keeps the encrypted token");
        assert_eq!(db.token_for_discord(&user, 91371)?.as_deref().map(String::as_str), Some("secret-tok"));
        assert!(db.token_for_user(&user, None).is_err(), "v3 token must not decrypt without raw discord_id");

        // Rebuilding an already-indexed account uses the Export API rather than scraping /listens.
        db.set_export_id(id, Some(77)).await?;
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        archive.start_file("listens/2026/01.jsonl", zip::write::SimpleFileOptions::default())?;
        writeln!(archive, r#"{{"listened_at":100,"track_metadata":{{"artist_name":"A","track_name":"Changed"}}}}"#)?;
        let bytes = archive.finish()?.into_inner();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let replies = [
                ("GET /1/export/77 ", "application/json", br#"{"export_id":77,"status":"completed"}"#.to_vec()),
                ("GET /1/export/77/download ", "application/zip", bytes),
                ("GET /1/user/full-export-user/listen-count ", "application/json", br#"{"payload":{"count":1}}"#.to_vec()),
                ("GET /1/user/full-export-user/listens?count=1000&min_ts=99 ", "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                ("GET /1/user/full-export-user/listen-count ", "application/json", br#"{"payload":{"count":1}}"#.to_vec()),
            ];
            for (prefix, mime, body) in replies {
                let (mut socket, _) = listener.accept().await?;
                let mut req = [0; 2048];
                let n = socket.read(&mut req).await?;
                assert!(req[..n].starts_with(prefix.as_bytes()), "expected {prefix}, got {}", String::from_utf8_lossy(&req[..n.min(80)]));
                socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes()).await?;
                socket.write_all(&body).await?;
            }
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let guard = ingest.claim(user.discord_hash).expect("claim");
        assert_eq!(ingest.index_full(id, Some(91371), guard, false).await?, Some(1));
        let rebuilt = db.user(id).await?;
        assert_eq!(rebuilt.last_ts, 100);
        assert!(rebuilt.lb_token.is_some(), "kept token survives full export rebuild");
        server.await??;
        // Re-logging with keep_token=false deletes the token after completion.
        db.upsert_user_opt(91371, "full-export-user", "secret-tok", false).await?;
        db.finish_index(id).await?;
        assert!(db.user(id).await?.lb_token.is_none());
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_token_deleted_during_an_import_goes_even_when_the_import_fails() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user_opt(91374, "deleted-token", "tok", true).await?;
        for (indexed, keep, deleted) in [(true, true, true), (false, true, true), (true, true, false), (false, false, false)] {
            db.upsert_user_opt(91374, "deleted-token", "tok", keep).await?;
            if indexed { db.finish_index(id).await?; }
            db.set_export_id(id, Some(42)).await?;
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
            let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
            let ingest = super::Ingest::new(db.clone(), lb);
            let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
            let task = tokio::spawn({
                let ingest = ingest.clone();
                async move {
                    let mode = if indexed { super::IndexMode::FullReuse } else { super::IndexMode::Initial };
                    ingest.run_index(id, Some(91374), guard, mode).await
                }
            });
            // The export's status arrives only after the owner's request.
            let owner = async {
                if deleted {
                    assert!(ingest.is_importing(id));
                    db.clear_stored_token(id, true).await?;
                    assert_eq!(db.leftover_tokens().await?.contains(&id), indexed, "a restart now would clean it up");
                }
                Ok(())
            };
            crate::bot::tests::reply_after(listener, owner, r#"{"export_id":42,"status":"failed"}"#).await?;
            assert!(task.await?.is_err());
            assert_eq!(db.user(id).await?.lb_token.is_none(), deleted, "indexed {indexed}, keep {keep}, deleted {deleted}");
        }
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn recent_edit_keeps_every_row_in_the_cut_second() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91373, "cut-second", "tok").await?;
        let mut all = vec![listen(100, 1), listen(100, 2)];
        all.extend((1..PAGE).map(|i| listen(100 + i as i64 * 60, 3)));
        db.store(id, db.intern(&all).await?, true).await?;
        db.finish_index(id).await?;
        // Partial suffix reconciliation (`from > 0`) must preserve an older `history_version` because older chunks stay untouched.
        sqlx::query("UPDATE users SET history_version = 0 WHERE id = $1").bind(id).execute(&db.0).await?;
        let user = db.user(id).await?;
        let ingest = super::Ingest::new(db.clone(), super::Lb::new(String::new()));
        let mut page = all[1..].to_vec();
        page[1] = listen(161, 4);
        page.reverse();
        assert_eq!(ingest.check_recent(&user, all.len() as i64, page).await?, Some(super::SyncStatus::Reconciled));
        assert_eq!(db.user(id).await?.history_version, 0, "suffix reconciliation must not claim full backfill");
        let saved = db.raw_since(id, 0).await?;
        assert_eq!(saved.len(), all.len());
        assert_eq!([saved[0].ts, saved[1].ts, saved[2].ts], [100, 100, 161]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn edited_recent_history_and_dormant_accounts() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91370, "edited-recent", "tok").await?;
        db.store(id, db.intern(&[listen(100, 1), listen(200, 2)]).await?, true).await?;
        db.finish_index(id).await?;
        sqlx::query("UPDATE users SET history_version = 0 WHERE id = $1").bind(id).execute(&db.0).await?;
        let user = db.user(id).await?;
        assert!(db.scheduled_users(true).await?.iter().any(|u| u.id == id));
        assert!(!db.scheduled_users(false).await?.iter().any(|u| u.id == id));
        let minute = crate::hist::now() / 60;
        assert!(!db.warm_users(minute, &[]).await?.iter().any(|u| u.id == id));
        assert!(db.warm_users(minute, &[id]).await?.iter().any(|u| u.id == id));
        let ingest = super::Ingest::new(db.clone(), super::Lb::new(String::new()));
        let edit = vec![listen(200, 2), listen(120, 3)];
        assert_eq!(ingest.check_recent(&user, 2, edit).await?, Some(super::SyncStatus::Reconciled));
        assert_eq!(db.user(id).await?.history_version, crate::db::HISTORY_VERSION, "full-history reconciliation updates history_version");
        let rows = db.raw_since(id, 0).await?;
        assert_eq!(rows[0].ts, 120);
        assert_eq!(ingest.check_recent(&user, 2, vec![listen(120, 3)]).await?, Some(super::SyncStatus::Unverified));
        assert_eq!(db.raw_since(id, 0).await?, rows);
        assert_eq!(ingest.check_recent(&user, 1, vec![listen(120, 3)]).await?, Some(super::SyncStatus::Reconciled));
        assert_eq!(db.user(id).await?.listens, 1);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn commands_do_not_wait_for_a_running_full_import() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91375, "rebuild-wait", "tok").await?;
        db.finish_index(id).await?;
        let user = db.user(id).await?;
        let ingest = super::Ingest::new(db.clone(), super::Lb::new(String::new()));
        let guard = ingest.claim(user.discord_hash).unwrap();
        ingest.mark_importing_for_test(id, true);
        let refresh = tokio::time::timeout(std::time::Duration::from_secs(1), ingest.refresh_for_command(&user)).await;
        assert_eq!(refresh.expect("the command waited for the import")?, None);
        drop(guard);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn repeated_refresh_reuses_recent_data_but_explicit_sync_checks_counts() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        const ZERO: &str = r#"{"payload":{"count":0}}"#;
        const EMPTY: &str = r#"{"payload":{"listens":[]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 20, EMPTY), (200, 19, ZERO), (200, 18, EMPTY), (200, 17, ZERO)]).await;
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(353, "recent-refresh", "token").await?;
        db.finish_index(id).await?;
        let user = db.user(id).await?;
        let ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        assert!(matches!(ingest.update(&user, crate::lb::Prio::Command).await?, super::Refresh::Complete(0)));
        assert!(matches!(ingest.update(&user, crate::lb::Prio::Command).await?, super::Refresh::Skipped));
        assert_eq!(ingest.sync(&user).await?, (0, super::SyncStatus::Current));
        assert_eq!(server.await?.len(), 4);
        db.delete_user(id).await?;
        Ok(())
    }

    /// Imports a real export and prints what counts: `EXPORT_ZIP=… cargo test -- --ignored real_export --nocapture`
    #[tokio::test]
    #[ignore]
    async fn real_export_counts() -> anyhow::Result<()> {
        let (Ok(url), Ok(zip)) = (std::env::var("TEST_DATABASE_URL"), std::env::var("EXPORT_ZIP")) else { return Ok(()) };
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(409, "real-export", "token").await?;
        let ingest = super::Ingest::new(db.clone(), super::Lb::new(String::new()));
        let (entries, feedback) = ingest.import_archive(std::fs::File::open(zip)?).await?;
        let mut tx = db.begin_import(id).await?;
        crate::db::Db::write_listens(&mut tx, id, entries, false).await?;
        if let Some(feedback) = feedback {
            crate::db::Db::write_feedback(&mut tx, id, &feedback).await?;
        }
        tx.commit().await?;
        let user = db.user(id).await?;
        println!("rows {} counted {} skipped {} duplicates {}", user.stored_rows(), user.listens, user.skipped, user.duplicates);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    type Server = tokio::task::JoinHandle<Vec<(tokio::time::Instant, String)>>;
    #[cfg(feature = "db-tests")]
    type Task = tokio::task::JoinHandle<anyhow::Result<Option<i32>>>;

    /// An account waiting on export 42, its import running with retries `delay` apart, against a fake ListenBrainz.
    #[cfg(feature = "db-tests")]
    async fn retrying_import(
        url: &str, responses: &'static [(u16, u32, &'static str)], discord_id: i64, delay: std::time::Duration,
    ) -> anyhow::Result<(crate::db::Db, std::sync::Arc<super::Ingest>, i32, i64, Server, Task)> {
        let (addr, server) = crate::lb::tests::fake_lb(responses).await;
        let db = crate::db::connect(url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(discord_id, &format!("export-retry-{discord_id}"), "token").await?;
        db.set_export_id(id, Some(42)).await?;
        let mut ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        std::sync::Arc::get_mut(&mut ingest).unwrap().retry = (2, delay);
        let hash = db.user(id).await?.discord_hash;
        let guard = ingest.claim(hash).unwrap();
        let task = tokio::spawn({
            let ingest = ingest.clone();
            async move { ingest.index_now(id, Some(discord_id), guard).await }
        });
        Ok((db, ingest, id, hash, server, task))
    }

    /// The claim the first failed attempt frees for its wait, as `/login` or `/remove` would take it.
    #[cfg(feature = "db-tests")]
    async fn take_freed_claim(ingest: &std::sync::Arc<super::Ingest>, hash: i64) -> super::BusyGuard {
        let take = async {
            loop {
                if let Some(guard) = ingest.claim(hash) { return guard }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(std::time::Duration::from_secs(5), take).await.expect("the failed attempt never freed the claim for its wait")
    }

    /// The export expired (worth another try); the retry finds the token revoked (not worth one).
    #[cfg(feature = "db-tests")]
    const EXPIRED_THEN_REVOKED: &[(u16, u32, &str)] =
        &[(200, 20, r#"{"export_id":42,"status":"completed","available_until":"2000-01-01T00:00:00Z"}"#), (401, 20, r#"{"error":"invalid token"}"#)];

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn failed_export_stops_without_creating_another_export() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let failed = &[(200, 20, r#"{"export_id":42,"status":"failed"}"#)];
        let (db, ingest, id, _, server, task) = retrying_import(&url, failed, 91381, std::time::Duration::ZERO).await?;
        let error = task.await?.unwrap_err();
        assert!(super::failure_reason(&error).unwrap().contains("preparing your history"));
        assert!(ingest.import_status(id).is_none());
        let paths: Vec<String> = server.await?.into_iter().map(|(_, path)| path).collect();
        assert_eq!(paths, ["/1/export/42"], "must not create another export in a retry loop");
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn failed_import_is_retried_until_listenbrainz_refuses_the_token() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let (db, ingest, id, _, server, task) = retrying_import(&url, EXPIRED_THEN_REVOKED, 91382, std::time::Duration::ZERO).await?;
        let error = task.await?.unwrap_err();
        assert!(super::failure_reason(&error).unwrap().contains("accept your token"));
        assert!(ingest.import_status(id).is_none());
        let paths: Vec<String> = server.await?.into_iter().map(|(_, path)| path).collect();
        assert_eq!(paths, ["/1/export/42", "/1/export/list"]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn retry_waits_for_whoever_holds_the_claim() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        // A wait long enough that the test surely takes the claim first, even on a loaded machine.
        let (db, ingest, id, hash, server, task) = retrying_import(&url, EXPIRED_THEN_REVOKED, 91383, std::time::Duration::from_millis(200)).await?;
        let held = take_freed_claim(&ingest, hash).await;
        tokio::time::sleep(std::time::Duration::from_millis(350)).await;
        assert!(!task.is_finished(), "the retry gave up instead of waiting for the claim");
        assert!(ingest.import_status(id).unwrap().contains("trying again"));
        drop(held);
        let error = tokio::time::timeout(std::time::Duration::from_secs(5), task).await??.unwrap_err();
        assert!(super::failure_reason(&error).unwrap().contains("accept your token"));
        let paths: Vec<String> = server.await?.into_iter().map(|(_, path)| path).collect();
        assert_eq!(paths, ["/1/export/42", "/1/export/list"]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn deleting_the_account_ends_the_retry_wait() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let expired = &[(200, 20, r#"{"export_id":42,"status":"completed","available_until":"2000-01-01T00:00:00Z"}"#)];
        let (db, ingest, id, hash, server, task) = retrying_import(&url, expired, 91384, std::time::Duration::from_secs(600)).await?;
        // `/remove` during the 10-minute wait: the claim is free, and the import stops without telling anyone.
        let removing = take_freed_claim(&ingest, hash).await;
        db.delete_user(id).await?;
        drop(removing);
        assert_eq!(tokio::time::timeout(std::time::Duration::from_secs(15), task).await??.ok(), Some(None));
        assert!(ingest.import_status(id).is_none());
        assert_eq!(server.await?.len(), 1);
        Ok(())
    }

    #[test]
    fn failure_reasons_name_what_the_user_can_do() {
        assert!(super::failure_reason(&anyhow::anyhow!("export 42 still pending after 2h")).unwrap().contains("2 hours"));
        let html = anyhow::anyhow!("expected value").context("listenbrainz 200 OK returned non-json");
        assert!(crate::lb::unavailable(&html) && super::failure_reason(&html).unwrap().contains("couldn't be reached"));
        assert!(super::failure_reason(&anyhow::anyhow!("bug")).is_none());
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn index_does_not_page_when_export_fails() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let (addr, server) = crate::lb::tests::fake_lb(&[
            (200, 20, r#"{"payload":{"count":20000}}"#),
            (404, 20, "{}"),
        ]).await;
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(102, "export-failure", "token").await?;
        let ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        assert!(ingest.index_now(id, Some(102), guard).await.is_err());
        let user = db.user(id).await?;
        assert!(!user.indexed && user.lb_token.is_some());
        assert_eq!(server.await?.len(), 2);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn small_account_imports_directly_without_queuing_export() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let rec = "5da64f24-f9a1-4800-aaee-000000000911";
        let listens: &'static str = Box::leak(serde_json::json!({
            "payload": {"listens": [
                {"listened_at": 200, "recording_msid": "m2", "track_metadata": {"artist_name": "Direct", "track_name": "Two"}},
                {"listened_at": 100, "recording_msid": "m1", "track_metadata": {"artist_name": "Direct", "track_name": "One"}},
            ]}
        }).to_string().into_boxed_str());
        let feedback: &'static str = Box::leak(serde_json::json!({
            "count": 1, "offset": 0, "total_count": 1,
            "feedback": [{"recording_mbid": rec, "score": 1, "created": 300}]
        }).to_string().into_boxed_str());
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([
            (200, 20, r#"{"payload":{"count":2}}"#),
            (200, 19, listens),
            (200, 18, feedback),
            (200, 17, r#"{"payload":{"count":2}}"#),
        ]))).await;
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(109, "direct-small", "token").await?;
        let ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        assert_eq!(ingest.index_now(id, Some(109), guard).await?, Some(2));
        let user = db.user(id).await?;
        assert!(user.indexed && user.listens == 2 && user.export_id.is_none() && user.lb_token.is_none());
        assert_eq!(db.stored_feedback(id, rec).await?, Some(1));
        let paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert!(!paths.iter().any(|p| p.contains("/export")), "small account must not touch export API: {paths:?}");
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn broken_reused_export_requests_a_fresh_export_on_retry() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let created = jiff::Timestamp::now().to_string();
        let until = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        let list: &'static str = Box::leak(serde_json::json!([{
            "export_id": 99, "status": "completed", "created": created, "available_until": until
        }]).to_string().into_boxed_str());
        let status: &'static str = Box::leak(serde_json::json!({
            "export_id": 99, "status": "completed", "available_until": until
        }).to_string().into_boxed_str());
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([
            (200, 20, r#"{"payload":{"count":20000}}"#),
            (200, 19, list),
            (200, 18, status),
            (404, 17, "{}"),
            (404, 16, "{}"),
            (200, 15, list),
            (401, 14, r#"{"error":"invalid token"}"#),
            (401, 13, r#"{"error":"invalid token"}"#),
        ]))).await;
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(110, "reuse-retry", "token").await?;
        let mut ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        std::sync::Arc::get_mut(&mut ingest).unwrap().retry = (2, std::time::Duration::ZERO);
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        let err = ingest.index_now(id, Some(110), guard).await.unwrap_err();
        assert!(super::failure_reason(&err).unwrap().contains("accept your token"));
        let paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert_eq!(paths, [
            "/1/user/reuse-retry/listen-count",
            "/1/export/list",
            "/1/export/99",
            "/1/export/99/download",
            "/1/export/99",
            "/1/export/list",
            "/1/export/",
            "/1/export/list",
        ]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn stale_reused_export_skips_paging_and_requests_fresh_export_immediately() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(112, "stale-reuse", "token").await?;
        let created = (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * 10)).to_string();
        let until = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 20)).to_string();
        let list = serde_json::json!([{
            "export_id": 88, "status": "completed", "created": created, "available_until": until
        }]).to_string().into_bytes();
        let status = serde_json::json!({
            "export_id": 88, "status": "completed", "available_until": until
        }).to_string().into_bytes();
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("listens/2026/1.jsonl", zip::write::SimpleFileOptions::default())?;
        writeln!(zip, r#"{{"listened_at":100,"recording_msid":"m1","track_metadata":{{"artist_name":"A","track_name":"Old"}}}}"#)?;
        let archive = zip.finish()?.into_inner();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let replies = [
                ("GET /1/user/stale-reuse/listen-count ", 200u16, "application/json", br#"{"payload":{"count":20000}}"#.to_vec()),
                ("GET /1/export/list ", 200, "application/json", list.clone()),
                ("GET /1/export/88 ", 200, "application/json", status),
                ("GET /1/export/88/download ", 200, "application/zip", archive),
                ("GET /1/user/stale-reuse/listen-count ", 200, "application/json", br#"{"payload":{"count":20000}}"#.to_vec()),
                ("GET /1/export/list ", 200, "application/json", list),
                ("POST /1/export/ ", 401, "application/json", br#"{"error":"invalid token"}"#.to_vec()),
                ("GET /1/export/list ", 401, "application/json", br#"{"error":"invalid token"}"#.to_vec()),
            ];
            for (expected, code, mime, body) in replies {
                let (mut socket, _) = listener.accept().await?;
                let mut req = [0; 2048];
                let n = socket.read(&mut req).await?;
                let head = String::from_utf8_lossy(&req[..n]);
                assert!(head.starts_with(expected), "expected {expected:?}, got {head:?}");
                let header = format!(
                    "HTTP/1.1 {code} OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                socket.write_all(header.as_bytes()).await?;
                socket.write_all(&body).await?;
            }
            anyhow::Ok(())
        });
        // Zero retries: proves fallback to a fresh export happens immediately inside the first attempt without paging.
        let ingest = super::Ingest::new(db.clone(), lb);
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        let err = ingest.index_now(id, Some(112), guard).await.unwrap_err();
        assert!(super::failure_reason(&err).unwrap().contains("accept your token"));
        tokio::time::timeout(std::time::Duration::from_secs(5), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn older_reused_export_catches_up_without_creating_new_export() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(113, "older-reuse-ok", "token").await?;
        let created = (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * 10)).to_string();
        let until = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 20)).to_string();
        let list = serde_json::json!([{
            "export_id": 77, "status": "completed", "created": created, "available_until": until
        }]).to_string().into_bytes();
        let status = serde_json::json!({
            "export_id": 77, "status": "completed", "available_until": until
        }).to_string().into_bytes();
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("listens/2026/1.jsonl", zip::write::SimpleFileOptions::default())?;
        for i in 1..=10_001 {
            let ts = i * 60;
            writeln!(zip, r#"{{"listened_at":{ts},"recording_msid":"m{i}","track_metadata":{{"artist_name":"A","track_name":"T"}}}}"#)?;
        }
        let archive = zip.finish()?.into_inner();
        let catchup = br#"{"payload":{"listens":[{"listened_at":600120,"recording_msid":"m10002","track_metadata":{"artist_name":"A","track_name":"New"}},{"listened_at":600060,"recording_msid":"m10001","track_metadata":{"artist_name":"A","track_name":"T"}}]}}"#.to_vec();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let replies = [
                ("GET /1/user/older-reuse-ok/listen-count ", "application/json", br#"{"payload":{"count":10002}}"#.to_vec()),
                ("GET /1/export/list ", "application/json", list),
                ("GET /1/export/77 ", "application/json", status),
                ("GET /1/export/77/download ", "application/zip", archive),
                ("GET /1/user/older-reuse-ok/listen-count ", "application/json", br#"{"payload":{"count":10002}}"#.to_vec()),
                ("GET /1/user/older-reuse-ok/listens?count=1000&min_ts=600059 ", "application/json", catchup),
                ("GET /1/user/older-reuse-ok/listen-count ", "application/json", br#"{"payload":{"count":10002}}"#.to_vec()),
                ("GET /1/feedback/user/older-reuse-ok/get-feedback?count=100&offset=0 ", "application/json", br#"{"feedback":[],"total_count":0}"#.to_vec()),
            ];
            for (expected, mime, body) in replies {
                let (mut socket, _) = listener.accept().await?;
                let mut req = [0; 2048];
                let n = socket.read(&mut req).await?;
                let head = String::from_utf8_lossy(&req[..n]);
                assert!(head.starts_with(expected), "expected {expected:?}, got {head:?}");
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                socket.write_all(header.as_bytes()).await?;
                socket.write_all(&body).await?;
            }
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        assert_eq!(ingest.index_now(id, Some(113), guard).await?, Some(10_002));
        let user = db.user(id).await?;
        assert!(user.indexed && user.listens == 10_002 && user.export_id.is_none() && user.lb_token.is_none());
        tokio::time::timeout(std::time::Duration::from_secs(5), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn full_update_reuses_unexpired_export_while_fresh_requests_new_export() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user_opt(114, "full-vs-fresh", "token", true).await?;
        db.finish_index(id).await?;
        sqlx::query("UPDATE users SET history_version = 0 WHERE id = $1").bind(id).execute(&db.0).await?;
        let created = (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10)).to_string();
        let until = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 29)).to_string();
        let list = serde_json::json!([{
            "export_id": 55, "status": "completed", "created": created, "available_until": until
        }]).to_string().into_bytes();
        let status = serde_json::json!({
            "export_id": 55, "status": "completed", "available_until": until
        }).to_string().into_bytes();
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("listens/2026/1.jsonl", zip::write::SimpleFileOptions::default())?;
        for i in 1..=10_001 {
            let ts = i * 60;
            writeln!(zip, r#"{{"listened_at":{ts},"recording_msid":"m{i}","track_metadata":{{"artist_name":"A","track_name":"T","additional_info":{{"music_service_name":"navidrome"}}}}}}"#)?;
        }
        let archive = zip.finish()?.into_inner();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let replies = [
                // 1) index_full(..., fresh = false): reuses export #55, no POST /1/export/.
                ("GET /1/user/full-vs-fresh/listen-count ", 200u16, "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/export/list ", 200, "application/json", list.clone()),
                ("GET /1/export/55 ", 200, "application/json", status),
                ("GET /1/export/55/download ", 200, "application/zip", archive),
                ("GET /1/user/full-vs-fresh/listen-count ", 200, "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/user/full-vs-fresh/listens?count=1000&min_ts=600059 ", 200, "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                ("GET /1/user/full-vs-fresh/listen-count ", 200, "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/feedback/user/full-vs-fresh/get-feedback?count=100&offset=0 ", 200, "application/json", br#"{"feedback":[],"total_count":0}"#.to_vec()),
                // 2) index_full(..., fresh = true): bypasses direct import and completed export #55, calling POST /1/export/.
                ("GET /1/export/list ", 200, "application/json", list),
                ("POST /1/export/ ", 401, "application/json", br#"{"error":"stop"}"#.to_vec()),
                ("GET /1/export/list ", 401, "application/json", br#"{"error":"stop"}"#.to_vec()),
            ];
            for (expected, code, mime, body) in replies {
                let (mut socket, _) = listener.accept().await?;
                let mut req = [0; 2048];
                let n = socket.read(&mut req).await?;
                let head = String::from_utf8_lossy(&req[..n]);
                assert!(head.starts_with(expected), "expected {expected:?}, got {head:?}");
                let header = format!(
                    "HTTP/1.1 {code} OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                socket.write_all(header.as_bytes()).await?;
                socket.write_all(&body).await?;
            }
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        assert_eq!(ingest.index_full(id, Some(114), guard, false).await?, Some(10_001));
        let rebuilt = db.user(id).await?;
        assert_eq!(rebuilt.history_version, crate::db::HISTORY_VERSION);
        assert!(rebuilt.lb_token.is_some());

        // Simulate a stale export_id left behind by a prior failed run; `,update fresh` must clear it and request a new export.
        db.set_export_id(id, Some(999)).await?;
        let guard = ingest.claim(rebuilt.discord_hash).unwrap();
        let err = ingest.index_full(id, Some(114), guard, true).await.unwrap_err();
        assert!(super::failure_reason(&err).unwrap().contains("accept your token"));
        tokio::time::timeout(std::time::Duration::from_secs(5), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn reused_export_with_drastic_excess_falls_back_to_fresh_export() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user_opt(115, "excess-reuse", "token", true).await?;
        db.finish_index(id).await?;
        let created = (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(48)).to_string();
        let until = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 20)).to_string();
        let list = serde_json::json!([{
            "export_id": 66, "status": "completed", "created": created, "available_until": until
        }]).to_string().into_bytes();
        let status = serde_json::json!({
            "export_id": 66, "status": "completed", "available_until": until
        }).to_string().into_bytes();
        // Old export has 10,500 listens, while ListenBrainz now has 10,001 (~5% deleted -> drastic drift).
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("listens/2026/1.jsonl", zip::write::SimpleFileOptions::default())?;
        for i in 1..=10_500 {
            let ts = i * 60;
            writeln!(zip, r#"{{"listened_at":{ts},"recording_msid":"m{i}","track_metadata":{{"artist_name":"A","track_name":"T"}}}}"#)?;
        }
        let archive = zip.finish()?.into_inner();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let replies = [
                ("GET /1/user/excess-reuse/listen-count ", 200u16, "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/export/list ", 200, "application/json", list.clone()),
                ("GET /1/export/66 ", 200, "application/json", status),
                ("GET /1/export/66/download ", 200, "application/zip", archive),
                ("GET /1/user/excess-reuse/listen-count ", 200, "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/user/excess-reuse/listens?count=1000&min_ts=629999 ", 200, "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                ("GET /1/user/excess-reuse/listen-count ", 200, "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                // Drastic excess on reused export immediately falls back to POST /1/export/.
                ("GET /1/export/list ", 200, "application/json", list),
                ("POST /1/export/ ", 401, "application/json", br#"{"error":"stop"}"#.to_vec()),
                ("GET /1/export/list ", 401, "application/json", br#"{"error":"stop"}"#.to_vec()),
            ];
            for (expected, code, mime, body) in replies {
                let (mut socket, _) = listener.accept().await?;
                let mut req = [0; 2048];
                let n = socket.read(&mut req).await?;
                let head = String::from_utf8_lossy(&req[..n]);
                assert!(head.starts_with(expected), "expected {expected:?}, got {head:?}");
                let header = format!(
                    "HTTP/1.1 {code} OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                socket.write_all(header.as_bytes()).await?;
                socket.write_all(&body).await?;
            }
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        let err = ingest.index_full(id, Some(115), guard, false).await.unwrap_err();
        assert!(super::failure_reason(&err).unwrap().contains("accept your token"));
        tokio::time::timeout(std::time::Duration::from_secs(5), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn direct_import_falls_back_to_export_on_paging_limit() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let saturated: &'static str = Box::leak(serde_json::json!({
            "payload": {"listens": (0..crate::lb::PAGE).map(|i| serde_json::json!({
                "listened_at": 100, "recording_msid": format!("m{i}"),
                "track_metadata": {"artist_name": "A", "track_name": format!("T{i}")}
            })).collect::<Vec<_>>()}
        }).to_string().into_boxed_str());
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([
            (200, 20, r#"{"payload":{"count":1000}}"#),
            (200, 19, saturated),
            (200, 18, saturated),
            (401, 17, r#"{"error":"invalid token"}"#),
        ]))).await;
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(111, "direct-fallback", "token").await?;
        let ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        let err = ingest.index_now(id, Some(111), guard).await.unwrap_err();
        assert!(super::failure_reason(&err).unwrap().contains("accept your token"));
        let paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert_eq!(paths, [
            "/1/user/direct-fallback/listen-count",
            "/1/user/direct-fallback/listens?count=1000&min_ts=1",
            "/1/user/direct-fallback/listens?count=1000&min_ts=99",
            "/1/export/list",
        ]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn export_lookup_timeout_keeps_the_request_timestamp() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(412, "export-lookup-deadline", "token").await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut request = [0; 2048];
            let n = socket.read(&mut request).await?;
            assert!(request[..n].starts_with(b"GET /1/user/export-lookup-deadline/listen-count "));
            let body = r#"{"payload":{"count":20000}}"#;
            socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).await?;
            let (mut socket, _) = listener.accept().await?;
            let n = socket.read(&mut request).await?;
            assert!(request[..n].starts_with(b"GET /1/export/list "));
            assert_eq!(socket.read(&mut request).await?, 0);
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let result = tokio::time::timeout(std::time::Duration::from_secs(3), ingest.index(
            id, Some(412), std::time::Duration::from_millis(500), super::EXPORT_VERIFICATION_BUDGET, super::IndexMode::Initial, true,
        )).await?;
        assert!(result.unwrap_err().to_string().contains("lookup or creation exceeded its deadline"));
        let user = db.user(id).await?;
        assert!(user.export_requested_at.is_some() && user.export_id.is_none());
        tokio::time::timeout(std::time::Duration::from_secs(2), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn export_status_wait_respects_the_deadline_and_keeps_the_saved_job() -> anyhow::Result<()> {
        use tokio::io::AsyncReadExt;

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(413, "poll-deadline", "token").await?;
        db.set_export_id(id, Some(42)).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut request = [0; 2048];
            let n = socket.read(&mut request).await?;
            assert!(request[..n].starts_with(b"GET /1/export/42 "));
            assert_eq!(socket.read(&mut request).await?, 0);
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(500);
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(3), ingest.wait_export("token", 42, id, false, deadline),
        ).await?;
        assert!(result.unwrap_err().to_string().contains("status exceeded its deadline"));
        assert_eq!(db.user(id).await?.export_id, Some(42));
        tokio::time::timeout(std::time::Duration::from_secs(2), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_corrupt_export_is_forgotten_without_losing_the_token() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(414, "corrupt-export", "token").await?;
        db.set_export_id(id, Some(42)).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            for (path, mime, body) in [
                ("/1/export/42", "application/json", r#"{"export_id":42,"status":"completed"}"#),
                ("/1/export/42/download", "application/zip", "broken ZIP"),
            ] {
                let (mut socket, _) = listener.accept().await?;
                let mut request = [0; 2048];
                let n = socket.read(&mut request).await?;
                assert!(request[..n].starts_with(format!("GET {path} ").as_bytes()));
                socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).await?;
            }
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let result = tokio::time::timeout(std::time::Duration::from_secs(5),
            ingest.index(id, Some(414), super::EXPORT_POLL_BUDGET, super::EXPORT_VERIFICATION_BUDGET, super::IndexMode::Initial, true)).await?;
        assert!(result.is_err());
        let user = db.user(id).await?;
        assert_eq!(user.export_id, None);
        assert!(!user.indexed && user.lb_token.is_some());
        assert_eq!(user.listens, 0);
        server.await??;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn verification_timeout_rolls_back_then_the_same_export_resumes() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let database = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = database.upsert_user(401, "resumed-export", "token").await?;
        database.store(id, Vec::new(), true).await?;
        database.set_export_id(id, Some(42)).await?;
        let first = r#"{"listened_at":100.1,"recording_msid":"first","track_metadata":{"artist_name":"Resumed","track_name":"First"}}"#;
        let next = r#"{"listened_at":100.9,"recording_msid":"next","track_metadata":{"artist_name":"Resumed","track_name":"Next"}}"#;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("listens/2024/1.jsonl", zip::write::SimpleFileOptions::default())?;
        writeln!(zip, "{first}")?;
        let archive = zip.finish()?.into_inner();
        for (stalled, upstream_count) in [(true, 2), (false, 2), (false, 1), (false, 3)] {
            if database.user(id).await?.indexed {
                database.upsert_user(401, "resumed-export", "token").await?;
                database.set_export_id(id, Some(42)).await?;
            }
            if upstream_count == 3 {
                let saved = database.intern(&[listen(50, 7), listen(60, 8), listen(70, 9)]).await?;
                database.store(id, saved, true).await?;
            }
            let archive = archive.clone();
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
            let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
            let server = tokio::spawn(async move {
                let count = format!(r#"{{"payload":{{"count":{upstream_count}}}}}"#).into_bytes();
                let replies = [
                    ("/1/export/42", "application/json", br#"{"export_id":42,"status":"completed"}"#.to_vec()),
                    ("/1/export/42/download", "application/zip", archive),
                    ("/1/user/resumed-export/listen-count", "application/json", count.clone()),
                    ("/1/user/resumed-export/listens?count=1000&min_ts=99", "application/json",
                        format!(r#"{{"payload":{{"listens":[{next},{first}]}}}}"#).into_bytes()),
                    ("/1/user/resumed-export/listen-count", "application/json", count),
                ];
                for (path, mime, body) in replies {
                    let (mut socket, _) = listener.accept().await?;
                    let mut req = [0; 2048];
                    let n = socket.read(&mut req).await?;
                    assert!(req[..n].starts_with(format!("GET {path} ").as_bytes()), "unexpected request");
                    if stalled && path.ends_with("/listen-count") {
                        assert_eq!(socket.read(&mut req).await?, 0);
                        return anyhow::Ok(());
                    }
                    let header = format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n", body.len());
                    socket.write_all(header.as_bytes()).await?;
                    socket.write_all(&body).await?;
                }
                anyhow::Ok(())
            });
            let ingest = super::Ingest::new(database.clone(), lb);
            let guard = ingest.claim(database.user(id).await?.discord_hash).unwrap();
            if stalled {
                let result = ingest.index(id, Some(401), super::EXPORT_POLL_BUDGET, std::time::Duration::from_millis(500), super::IndexMode::Initial, true).await;
                assert!(result.unwrap_err().to_string().contains("verification exceeded"));
                let user = database.user(id).await?;
                assert!(!user.indexed && user.lb_token.is_some() && user.export_id == Some(42));
                assert_eq!(user.listens, 0);
            } else if upstream_count == 3 {
                let error = ingest.index_now(id, Some(401), guard).await.unwrap_err();
                assert!(error.to_string().contains("missing listens"));
                let user = database.user(id).await?;
                assert!(!user.indexed && user.lb_token.is_some() && user.export_id.is_none());
                assert_eq!((user.listens, user.last_ts), (3, 70));
                assert_eq!(database.token_for_discord(&user, 401)?.as_deref().map(String::as_str), Some("token"));
                let (history, _) = database.history_since(&user, None, i64::MIN).await?.unwrap();
                assert_eq!(history.iter().map(|entry| entry.ts).collect::<Vec<_>>(), [50, 60, 70]);
            } else {
                assert_eq!(tokio::time::timeout(std::time::Duration::from_secs(5), ingest.index_now(id, Some(401), guard)).await??, Some(2));
                let user = database.user(id).await?;
                assert!(user.indexed && user.lb_token.is_none() && user.export_id.is_none());
                assert_eq!(user.listens, 2);
            }
            tokio::time::timeout(std::time::Duration::from_secs(2), server).await???;
        }
        database.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn verified_export_boundary_does_not_block_newer_listens() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(403, "verified-edge", "token").await?;
        let saved = vec![listen(100, 1); PAGE];
        let entries = db.intern(&saved).await?;
        let mut tx = db.begin_import(id).await?;
        crate::db::Db::write_listens(&mut tx, id, entries, false).await?;
        crate::db::Db::complete_import(&mut tx, id, true, crate::db::HISTORY_VERSION).await?;
        tx.commit().await?;

        // Fractional listens from the verified second can still fill min_ts=100.
        let old = serde_json::json!({"listened_at":100.1,"recording_msid":"m1",
            "track_metadata":{"artist_name":"A","track_name":"T"}});
        let new = serde_json::json!({"listened_at":101,"recording_msid":"m2",
            "track_metadata":{"artist_name":"A","track_name":"U"}});
        let mut blocked = vec![old.clone(); PAGE - 1];
        blocked.insert(0, new.clone());
        let full = serde_json::json!({"payload":{"listens":blocked}}).to_string().leak();
        let recent = serde_json::json!({"payload":{"listens":[new,old]}}).to_string().leak();
        let responses = Box::leak(Box::new([(200, 20, &*full), (200, 19, &*recent)]));
        let (addr, server) = crate::lb::tests::fake_lb(responses).await;
        let ingest = super::Ingest::new(db.clone(), super::Lb::with_base(&format!("http://{addr}"), String::new()));
        assert!(matches!(ingest.update(&db.user(id).await?, super::Prio::Command).await?, super::Refresh::Complete(1)));
        let user = db.user(id).await?;
        assert_eq!((user.last_ts, user.stored_rows(), user.export_boundary_verified), (101, PAGE as i64 + 1, false));
        let requests = server.await?;
        assert!(requests[0].1.ends_with("min_ts=100"));
        assert!(requests[1].1.ends_with("?count=1000"));
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_completed_job_with_a_missing_archive_is_retried_then_forgotten() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(404, "missing-archive", "token").await?;
        db.set_export_id(id, Some(42)).await?;
        const COMPLETED: &str = r#"{"export_id":42,"status":"completed"}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[
            (404, 20, "{}"), (200, 19, COMPLETED), (404, 18, "{}"), (200, 17, COMPLETED),
        ]).await;
        let ingest = super::Ingest::new(db.clone(), super::Lb::with_base(&format!("http://{addr}"), String::new()));
        assert!(ingest.download_archive("token", 42, id).await.is_err());
        assert!(db.user(id).await?.export_id.is_none());
        assert_eq!(server.await?.len(), 4);
        db.delete_user(id).await?;
        Ok(())
    }

    #[test]
    fn pager_reports_a_saturated_second() {
        let mut pager = super::Pager::new(499);
        assert!(pager.take(vec![listen(500, 1); PAGE]).is_err());
    }

    #[test]
    fn export_files_are_unlinked_before_their_open_descriptors_receive_data() -> anyhow::Result<()> {
        use std::io::{Read, Seek};

        let path = std::env::temp_dir().join(format!("lbbot-anonymous-test-{}.zip", std::process::id()));
        let mut first = super::open_unlinked_export(&path)?;
        assert!(!path.exists());
        let mut second = super::open_unlinked_export(&path)?;
        first.write_all(b"first")?;
        second.write_all(b"second")?;
        assert!(!path.exists());
        first.rewind()?;
        second.rewind()?;
        let mut first_data = String::new();
        let mut second_data = String::new();
        first.read_to_string(&mut first_data)?;
        second.read_to_string(&mut second_data)?;
        assert_eq!((first_data.as_str(), second_data.as_str()), ("first", "second"));
        Ok(())
    }

    #[test]
    fn read_export_reads_all_listen_files() {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let line = |ts: u32| format!(r#"{{"listened_at":{ts}.0,"track_metadata":{{"artist_name":"A","track_name":"T{ts}"}}}}"#);
        let fb = r#"{"recording_mbid":"5da64f24-f9a1-4800-aaee-000000000901","score":1,"created":1700000000}
{"recording_mbid":"5da64f24-f9a1-4800-aaee-000000000902","score":-1,"created":1700000001}
{"not_valid_feedback":true}"#;
        let pin = r#"{"recording_mbid":"5da64f24-f9a1-4800-aaee-000000000903","blurb_content":"On repeat!","created":1700000002,"pinned_until":1700604802}"#;
        for (name, body) in [
            ("user.json", "{}".to_owned()),
            ("listens/2024/1.jsonl", format!("{}\n{}\n", line(1), line(2))),
            ("listens/2025/12.jsonl", format!("{}\n\n", line(3))),
            ("feedback.jsonl", fb.to_owned()),
            ("pinned_recording.jsonl", pin.to_owned()),
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        let archive = zip.finish().unwrap().into_inner();

        let (tx, mut rx) = tokio::sync::mpsc::channel(4);
        let feedback = super::read_export(std::io::Cursor::new(archive), tx).unwrap();
        let mut ts = Vec::new();
        while let Ok(batch) = rx.try_recv() {
            ts.extend(batch.into_iter().map(|l| l.listened_at as i64));
        }
        assert_eq!(ts, [1, 2, 3]);
        assert_eq!(feedback.len(), 2);
        assert_eq!(feedback[0].1, 1);
        assert_eq!(feedback[1].1, -1);
    }

    #[test]
    fn read_export_sorts_reverse_ordered_listens_across_batch_split() {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let body: String = (1..=5_050)
            .rev()
            .map(|ts| format!(r#"{{"listened_at":{ts}.0,"track_metadata":{{"artist_name":"A","track_name":"T{ts}"}}}}"#))
            .collect::<Vec<_>>()
            .join("\n");
        zip.start_file("listens/2025/01.jsonl", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
        let archive = zip.finish().unwrap().into_inner();

        let (tx, mut rx) = tokio::sync::mpsc::channel(4);
        super::read_export(std::io::Cursor::new(archive), tx).unwrap();
        let mut ts = Vec::new();
        while let Ok(batch) = rx.try_recv() {
            ts.extend(batch.into_iter().map(|l| l.listened_at as i64));
        }
        assert_eq!(ts.len(), 5_050);
        assert!(ts.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn read_export_rejects_malformed_or_oversized_feedback() {
        let make_zip = |fb: &str| {
            let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            zip.start_file("listens/2025/01.jsonl", zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(br#"{"listened_at":100.0,"track_metadata":{"artist_name":"A","track_name":"T"}}"#).unwrap();
            zip.start_file("feedback.jsonl", zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(fb.as_bytes()).unwrap();
            zip.finish().unwrap().into_inner()
        };

        let (tx, _rx) = tokio::sync::mpsc::channel(4);
        let malformed = make_zip("{\"recording_mbid\":\"5da64f24-f9a1-4800-aaee-000000000901\",\"score\":1}\n{not json\n");
        let err = super::read_export(std::io::Cursor::new(malformed), tx).unwrap_err();
        assert!(err.is::<crate::lb::FeedbackIncomplete>(), "malformed feedback must return FeedbackIncomplete: {err:#}");

        let (tx, _rx) = tokio::sync::mpsc::channel(4);
        let oversized = make_zip(&"a".repeat(70_000));
        let err = super::read_export(std::io::Cursor::new(oversized), tx).unwrap_err();
        assert!(err.is::<crate::lb::FeedbackIncomplete>(), "oversized feedback line must return FeedbackIncomplete: {err:#}");
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn check_recent_detects_music_service_change() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91401, "service-sync-user", "tok").await?;
        let make = |svc: &'static str| Listen {
            listened_at: 1_700_000_000.0,
            recording_msid: Some("m-svc".into()),
            track_metadata: TrackMetadata {
                artist_name: "A".into(),
                track_name: "T".into(),
                service: Some(std::borrow::Cow::Borrowed(svc)),
                ..Default::default()
            },
        };
        let entries = db.intern(&[make("Spotify")]).await?;
        let initial_service = entries[0].service;
        let mut tx = db.begin_import(id).await?;
        crate::db::Db::write_listens(&mut tx, id, entries, false).await?;
        crate::db::Db::complete_import(&mut tx, id, false, crate::db::HISTORY_VERSION).await?;
        tx.commit().await?;

        let user = db.user(id).await?;
        let ingest = super::Ingest::new(db.clone(), super::Lb::new(String::new()));
        let status = ingest.check_recent(&user, 1, vec![make("Navidrome")]).await?;
        assert_eq!(status, Some(super::SyncStatus::Reconciled));
        let updated = db.raw_since(id, 0).await?;
        assert_eq!(updated.len(), 1);
        assert_ne!(updated[0].service, initial_service);
        db.delete_user(id).await?;
        Ok(())
    }

    #[test]
    fn drastic_drift_detects_major_history_changes_without_tripping_on_counter_lag() {
        assert_eq!(super::drastic_drift(1000, 1005), None);
        assert_eq!(super::drastic_drift(1000, 990), None);
        assert_eq!(super::drastic_drift(100, 110), None);
        assert_eq!(super::drastic_drift(400, 425), Some(25), ">=5% and >=25 rows upward");
        assert_eq!(super::drastic_drift(10_000, 10_100), Some(100), ">=100 rows upward");
        assert_eq!(super::drastic_drift(100_000, 99_800), None, "0.2% LB counter lag on a 100k account is not drastic");
        assert_eq!(super::drastic_drift(10_000, 9_850), Some(150), "1.5% downward drift with >=100 rows");
        assert_eq!(super::drastic_drift(100_000, 98_500), Some(1_500), "1.5% downward drift on a 100k account");
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn drastic_drift_flags_reexport_and_warns_tokenless_users() -> anyhow::Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91399, "drifted-user", "tok").await?;
        db.finish_index(id).await?;
        assert!(db.user(id).await?.lb_token.is_none());
        assert_eq!(db.user(id).await?.indexing_note(), None);
        db.set_reexport_needed(id, true).await?;
        let note = db.user(id).await?.indexing_note().unwrap();
        assert_eq!(note, crate::db::REEXPORT_NOTE);
        assert!(!note.contains("token"), "indexing_note must not leak token retention state");
        // Opted-in users get the same neutral footer note (token-specific guidance lives in `,update`).
        db.upsert_user_opt(91399, "drifted-user", "tok", true).await?;
        db.finish_index(id).await?;
        assert!(!db.user(id).await?.reexport_needed, "import clears reexport_needed");
        db.set_reexport_needed(id, true).await?;
        assert_eq!(db.user(id).await?.indexing_note(), Some(note));
        db.delete_user(id).await?;
        Ok(())
    }
}
