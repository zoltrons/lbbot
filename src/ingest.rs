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
    lb::{Lb, Listen, PAGE, Prio, RequestFailure},
};

const REFRESH_TTL: Duration = Duration::from_secs(30);
const COMMAND_FETCH_LIMIT: Duration = Duration::from_secs(5);
const SCHEDULED_FETCH_LIMIT: Duration = Duration::from_secs(15);
const MAX_INCREMENTAL_PAGES: usize = 10;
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
            Phase::Requesting => "asking ListenBrainz for an export of the history".into(),
            Phase::Preparing => "ListenBrainz is preparing the export (usually the longest step)".into(),
            Phase::Queued => "waiting for other imports to finish".into(),
            Phase::Downloading => "downloading the export".into(),
            Phase::Reading => "reading the listens".into(),
            Phase::Verifying => "checking the import against ListenBrainz's listen count".into(),
            Phase::Retrying(at, why) => format!("trying again <t:{at}:R> after a failed attempt ({})", why.trim_end_matches('.')),
        }
    }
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

/// Why an import failed, in words for the user; `None` when the cause isn't one they can act on.
pub fn failure_reason(error: &anyhow::Error) -> Option<&'static str> {
    let text = format!("{error:#}");
    if token_refused(error) {
        Some("ListenBrainz rejected the token, perhaps because it was reset. Copy the current **User token** from your ListenBrainz settings and run `/login` again.")
    } else if text.contains("still pending after") {
        Some("ListenBrainz didn't finish preparing the export within 2 hours.")
    } else if text.contains("missing listens") {
        Some("The export had fewer listens than ListenBrainz's own count.")
    } else if crate::lb::unavailable(error) {
        Some("ListenBrainz couldn't be reached.")
    } else {
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SyncStatus {
    /// ListenBrainz reports as many rows as are stored.
    Current,
    /// ListenBrainz reports more rows than are stored: a backdated import, or listens behind the cursor.
    MissingRows,
    Reconciled,
    /// ListenBrainz's counter reports this many fewer rows. On every account checked it ran a little behind the
    /// listens LB returns (0.05–0.25%); deletions there, which the stored history keeps, also lower it.
    DeletedRows(i64),
    NeedsExport,
    Unverified,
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
    /// Full indexes processed at the same time: download and parse (or page through) a whole history and write it.
    /// The rest wait their turn in order, so many logins at once don't spike memory and disk.
    heavy: Semaphore,
    idle: tokio::sync::Notify,
    /// Running full imports by user id: the phase and when the import started.
    progress: Mutex<HashMap<i32, (Phase, i64)>>,
    /// A failed full import is tried this many more times, this far apart, before the user hears it failed.
    /// Off in tests, whose fake servers answer one attempt.
    retry: (u32, Duration),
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
        Arc::new(Self { db, lb, busy: Mutex::default(), recent: moka::sync::Cache::builder().max_capacity(4096).time_to_live(REFRESH_TTL).build(), heavy: Semaphore::new(2), idle: tokio::sync::Notify::new(), progress: Mutex::default(), retry: (if cfg!(test) { 0 } else { 2 }, Duration::from_secs(10 * 60)) })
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

    /// Indexes the whole history from scratch. Runs in the background.
    pub fn spawn_index(self: &Arc<Self>, user_id: i32) {
        let this = self.clone();
        tokio::spawn(async move {
            if let Ok(user) = this.db.user(user_id).await
                && let Some(guard) = this.claim(user.discord_hash)
            {
                let _ = this.index_now(user_id, guard).await;
            }
        });
    }

    /// Hold the same claim from account changes through the import. Failures that a later attempt can fix
    /// (ListenBrainz down, a slow or failed export) are retried before they are reported.
    pub(crate) async fn index_now(self: &Arc<Self>, user_id: i32, mut guard: BusyGuard) -> Result<Option<i32>> {
        let discord_hash = guard.1;
        self.progress.lock().unwrap().insert(user_id, (Phase::Requesting, crate::hist::now()));
        let mut retries = 0;
        let result = loop {
            let result = self.index(user_id, EXPORT_POLL_BUDGET, EXPORT_VERIFICATION_BUDGET).await;
            match result {
                Err(e) if retries < self.retry.0 && !token_refused(&e) && !account_gone(&e) => {
                    retries += 1;
                    tracing::warn!(user_id, retries, error = %crate::bot::redacted(e.as_ref()), "index failed, retrying");
                    let at = crate::hist::now() + self.retry.1.as_secs() as i64;
                    self.set_phase(user_id, Phase::Retrying(at, failure_reason(&e).unwrap_or("An unexpected error stopped it.")));
                    // The claim is free while waiting, so `/remove` isn't blocked by a retry. A deleted account ends
                    // the wait within seconds, freeing its notification for a new `/login`.
                    drop(guard);
                    let wake = tokio::time::Instant::now() + self.retry.1;
                    while tokio::time::Instant::now() < wake {
                        tokio::time::sleep_until(wake.min(tokio::time::Instant::now() + Duration::from_secs(10))).await;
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
        drop(guard);
        self.progress.lock().unwrap().remove(&user_id);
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

    /// A running full import's phase and start, as a sentence; `None` when none is running.
    pub fn import_status(&self, user_id: i32) -> Option<String> {
        let (phase, started) = *self.progress.lock().unwrap().get(&user_id)?;
        Some(format!("Step: {}. Started <t:{started}:R>.", phase.describe()))
    }

    async fn index(&self, user_id: i32, export_budget: Duration, verification_budget: Duration) -> Result<Option<i32>> {
        self.recent.invalidate(&user_id);
        let user = self.db.user(user_id).await?;
        if user.indexed || user.lb_token.is_none() {
            return Ok(None);
        }
        let token = self.db.token(&user)?.context("no token stored; run /login again")?;
        let export_deadline = tokio::time::Instant::now() + export_budget;
        let export_id = match user.export_id {
            Some(id) => id,
            None => {
                self.set_phase(user_id, Phase::Requesting);
                self.db.begin_export_request(user_id).await?;
                let id = tokio::time::timeout_at(export_deadline, self.lb.export(&token, user.export_requested_at))
                    .await.context("export lookup or creation exceeded its deadline")??;
                self.db.set_export_id(user_id, Some(id)).await?;
                id
            }
        };
        self.set_phase(user_id, Phase::Preparing);
        self.wait_export(
            &token, export_id, user_id, user.export_id.is_none() && user.export_requested_at.is_none(),
            export_deadline,
        ).await?;
        self.set_phase(user_id, Phase::Queued);
        let _permit = self.heavy.acquire().await?;
        self.set_phase(user_id, Phase::Downloading);
        let archive = tokio::time::timeout(EXPORT_DOWNLOAD_BUDGET, self.download_archive(&token, export_id, user_id))
            .await.context("export download exceeded its time budget")??;
        self.set_phase(user_id, Phase::Reading);
        let mut entries = match self.import_archive(archive).await {
            Ok(entries) => entries,
            Err(error) if error.is::<InvalidExport>() => {
                self.db.set_export_id(user_id, None).await?;
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        self.set_phase(user_id, Phase::Verifying);
        let verification = tokio::time::timeout(
            verification_budget, self.verify_import(&user, &mut entries),
        ).await.context("export verification exceeded its time budget")?;
        let verified_boundary = match verification {
            Ok(Some(verified_boundary)) => verified_boundary,
            Ok(None) => {
                self.db.set_export_id(user_id, None).await?;
                anyhow::bail!("export and catch-up are missing listens from the ListenBrainz count");
            }
            Err(error) if error.is::<PagingLimit>() => {
                self.db.set_export_id(user_id, None).await?;
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        // Hold the import transaction only for the final local write, not across archive streaming or HTTP checks.
        let mut tx = self.db.begin_import(user_id).await?;
        let total = i32::try_from(Db::write_listens(&mut tx, user_id, entries, false).await?)?;
        Db::complete_import(&mut tx, user_id, verified_boundary).await?;
        tx.commit().await?;
        Ok(Some(total))
    }

    async fn verify_import(&self, user: &User, entries: &mut Vec<Entry>) -> Result<Option<bool>> {
        for _ in 0..2 {
            let last_ts = entries.last().map_or(0, |e| e.ts);
            let before = self.lb.listen_count(&user.lb_name, Prio::Background).await?;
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
                    Some(PagingLimit::SaturatedSecond(_)) => return Ok((added, SyncStatus::NeedsExport)),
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
                    return Ok((added, status));
                }
                let stored = local.stored_rows();
                let status = match after.cmp(&stored) {
                    std::cmp::Ordering::Equal => SyncStatus::Current,
                    std::cmp::Ordering::Greater => SyncStatus::MissingRows,
                    std::cmp::Ordering::Less => SyncStatus::DeletedRows(stored - after),
                };
                if status == SyncStatus::Current { self.mark_recent(fresh.id); }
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
                e.half_length, e.heard, e.uncounted == Some(crate::history::Uncounted::Skip));
            stored.sort_by_key(key);
            recent.sort_by_key(key);
            if stored.iter().map(key).eq(recent.iter().map(key)) {
                return Ok(None);
            }
            prefix_len = user.stored_rows() - stored.len() as i64;
        }
        // Do not replace data on a partial page, stale counter, or ambiguous boundary.
        if prefix_len + recent.len() as i64 != count {
            return Ok(Some(SyncStatus::Unverified));
        }
        let _permit = self.heavy.acquire().await?;
        let mut entries = if from == 0 { Vec::new() } else {
            let mut prefix = self.db.raw_since(user.id, 0).await?;
            prefix.retain(|e| e.ts < from);
            prefix
        };
        entries.extend(recent);
        if entries.len() as i64 != count {
            return Ok(Some(SyncStatus::Unverified));
        }
        self.replace_checked(user, entries).await?;
        Ok(Some(SyncStatus::Reconciled))
    }

    async fn replace_checked(&self, user: &User, entries: Vec<Entry>) -> Result<usize> {
        let mut tx = self.db.begin_import(user.id).await?;
        let counted = Db::write_listens(&mut tx, user.id, entries, false).await?;
        Db::complete_import(&mut tx, user.id, false).await?;
        tx.commit().await?;
        self.mark_recent(user.id);
        Ok(counted)
    }

    pub async fn full_sync(self: &Arc<Self>, user: &User) -> Result<Option<usize>> {
        let Some(_guard) = self.claim(user.discord_hash) else { return Ok(None) };
        let Some(user) = self.db.indexed_account(user).await? else { return Ok(None) };
        let _permit = self.heavy.acquire().await?;
        let before = self.lb.listen_count(&user.lb_name, Prio::Command).await?;
        let (entries, complete) = self.read_pages(&user.lb_name, 0, false, Prio::Command,
            Some(tokio::time::Instant::now() + EXPORT_VERIFICATION_BUDGET), &mut None, usize::MAX).await;
        match complete {
            Ok(true) => {}
            Ok(false) => return Ok(None),
            Err(e) if e.is::<PagingLimit>() => return Ok(None),
            Err(e) => return Err(e),
        }
        let after = self.lb.listen_count(&user.lb_name, Prio::Command).await?;
        if before != after || entries.len() as i64 != after {
            return Ok(None);
        }
        Ok(Some(self.replace_checked(&user, entries).await?))
    }

    async fn update(self: &Arc<Self>, user: &User, prio: Prio) -> Result<Refresh> {
        if !user.indexed {
            return Ok(Refresh::Skipped);
        }
        let Some(_guard) = self.claim(user.discord_hash) else { return Ok(Refresh::Busy) };
        if self.recent.contains_key(&user.id) {
            return Ok(Refresh::Skipped);
        }
        let Some(fresh) = self.db.indexed_account(user).await? else { return Ok(Refresh::Skipped) };
        let limit = match prio {
            Prio::Command => COMMAND_FETCH_LIMIT,
            Prio::Background => SCHEDULED_FETCH_LIMIT,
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

    /// Wait briefly for fresh counts and let an already-started refresh finish in the background. A quick pass
    /// (`later`) doesn't wait at all: the card goes out with the stored counts and the enrichment brings new ones.
    pub async fn refresh_for_command(self: &Arc<Self>, user: &User) -> Result<Option<usize>> {
        if self.recent.contains_key(&user.id) {
            return Ok(Some(0));
        }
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
        });
        match tokio::time::timeout(crate::later::quick_wait(Duration::from_secs(2), Duration::ZERO), &mut task).await {
            Ok(result) => result?,
            Err(_) => {
                // Rerun unless the refresh surely added nothing: a timed-out or failed one may have stored listens
                // before it stopped, and doesn't say how many.
                crate::later::defer(async move { !matches!(task.await, Ok(Ok(Some(0)))) });
                Ok(None)
            }
        }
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
                    anyhow::bail!("export {id} failed");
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

    async fn import_archive(&self, archive: std::fs::File) -> Result<Vec<Entry>> {
        let (sender, mut receiver) = mpsc::channel::<Vec<Listen>>(2);
        let reader = tokio::task::spawn_blocking(move || read_export(archive, sender));
        let mut entries = Vec::new();
        while let Some(batch) = receiver.recv().await {
            entries.extend(self.db.intern(&batch).await?);
        }
        if let Err(error) = reader.await? {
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
        entries.sort_by_key(|e| e.ts);
        Ok(entries)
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
/// everyone's current counts. Users who ran a command meanwhile only cost one request.
/// Rebuilds, one account at a time, histories stored before the current counting rules (`db::COUNTING_VERSION`).
/// Listens are public, so this needs no token: accounts keep working on their old history until theirs is done.
/// An account busy with a login, update or command is tried again on the next pass; one that failed (paging came
/// back short, or a second held more listens than a page) keeps its old history until the next start.
pub async fn rebuild_loop(ingest: Arc<Ingest>) {
    let mut failed = std::collections::HashSet::new();
    loop {
        let users = match ingest.db.outdated_users().await {
            Ok(users) => users.into_iter().filter(|id| !failed.contains(id)).collect::<Vec<_>>(),
            Err(error) => return tracing::warn!(error = %crate::bot::redacted(error.as_ref()), "rebuild: listing users failed"),
        };
        if users.is_empty() {
            return;
        }
        for user_id in users {
            match ingest.rebuild(user_id).await {
                Ok(Some(counted)) => tracing::info!(user_id, counted, "rebuilt history with the current counting rules"),
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(user_id, error = %crate::bot::redacted(error.as_ref()), "history rebuild failed");
                    failed.insert(user_id);
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(600)).await;
    }
}

/// Once per account indexed before credits were stored: reads its listens from ListenBrainz again, only so that
/// `Db::intern` stores the tracks' credited artists (migration 0016). History and counters aren't touched: the
/// counters read the credits when queried. An account that fails is tried again on the next start.
pub async fn credits_loop(ingest: Arc<Ingest>) {
    let users = match ingest.db.unscanned_credit_users().await {
        Ok(users) => users,
        Err(error) => return tracing::warn!(error = %crate::bot::redacted(error.as_ref()), "credits: listing users failed"),
    };
    for user_id in users {
        match ingest.scan_credits(user_id).await {
            Ok(read) => tracing::info!(user_id, read, "read credited artists"),
            Err(error) => tracing::warn!(user_id, error = %crate::bot::redacted(error.as_ref()), "reading credited artists failed"),
        }
    }
}

impl Ingest {
    async fn scan_credits(&self, user_id: i32) -> Result<usize> {
        let user = self.db.user(user_id).await?;
        let _permit = self.heavy.acquire().await?;
        let (mut cursor, mut read) = (0, 0);
        loop {
            let (entries, complete) = self.read_pages(&user.lb_name, cursor, false, Prio::Background, None, &mut None, usize::MAX).await;
            read += entries.len();
            match complete {
                // A second that fills a page: read the one page the API gives for it, then go on after it. The rest of
                // that second is only in an export, which needs the account's token, long gone after its import.
                // After `cursor = ts` the second's fractional listens can fill a page again: then step one more
                // second, so the cursor always moves on. The pager drops listens in the cursor's own second, so
                // that second's fractional listens are read here; its whole-second ones no request can return.
                Err(error) if let Some(&PagingLimit::SaturatedSecond(ts)) = error.downcast_ref() => {
                    let page = self.lb.listens_after(&user.lb_name, cursor.max(ts - 1), Prio::Background, &mut None).await?;
                    read += self.db.intern(&page).await?.len();
                    tracing::warn!(user_id, second = ts, "credited artists: read only the first page of a full second");
                    cursor = if ts > cursor { ts } else {
                        let next = self.lb.listens_after(&user.lb_name, cursor + 1, Prio::Background, &mut None).await?;
                        read += self.db.intern(&next).await?.len();
                        cursor + 1
                    };
                }
                result => { result?; break; }
            }
        }
        self.db.mark_credits_scanned(user_id).await?;
        Ok(read)
    }

    async fn rebuild(self: &Arc<Self>, user_id: i32) -> Result<Option<usize>> {
        let user = self.db.user(user_id).await?;
        if !user.indexed || user.counting_version >= crate::db::COUNTING_VERSION {
            return Ok(None);
        }
        // Re-read the account under the claim in case a new login completed during lookup.
        let Some(_guard) = self.claim(user.discord_hash) else { return Ok(None) };
        let Some(user) = self.db.indexed_account(&user).await? else { return Ok(None) };
        if user.counting_version >= crate::db::COUNTING_VERSION { return Ok(None); }
        let _permit = self.heavy.acquire().await?;
        // Paging a long history takes minutes and the account may scrobble meanwhile, which only adds rows; LB's
        // counter runs a little behind the rows it returns, so the rows must at least reach the starting count.
        let before = self.lb.listen_count(&user.lb_name, Prio::Background).await?;
        let (entries, complete) = self.read_pages(&user.lb_name, 0, false, Prio::Background, None, &mut None, usize::MAX).await;
        complete?;
        anyhow::ensure!(entries.len() as i64 >= before, "paging returned {} of {before} listens", entries.len());
        Ok(Some(self.replace_checked(&user, entries).await?))
    }
}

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
        let (completed, added) = ingest.refresh_users(users, morning).await;
        tracing::info!(users = total, completed, added, "refreshed listens");
    }
}

impl Ingest {
    async fn refresh_users(self: &Arc<Self>, users: Vec<User>, check_edits: bool) -> (usize, usize) {
        let verified = Mutex::new(HashMap::new());
        let updates = stream::iter(users).map(|user: User| {
            let verified = &verified;
            let ingest = self;
            async move {
                let result = if check_edits {
                    match ingest.sync_with_priority(&user, Prio::Background).await {
                        Ok((added, SyncStatus::Current | SyncStatus::Reconciled)) => {
                            verified.lock().unwrap().insert(user.id, user.lb_name);
                            Ok(Refresh::Complete(added))
                        }
                        Ok((added, status)) => {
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
        let totals = finish_refreshes(updates).await;
        if check_edits && let Err(error) = self.db.refresh_crowns(&verified.into_inner().unwrap()).await {
            tracing::warn!(error = %crate::bot::redacted(error.as_ref()), "daily crown check failed");
        }
        totals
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

fn read_export(file: impl Read + Seek, tx: mpsc::Sender<Vec<Listen>>) -> Result<()> {
    const MAX_EXPORT_ENTRIES: usize = 10_000;
    let mut zip = zip::ZipArchive::new(file)?;
    if zip.len() > MAX_EXPORT_ENTRIES {
        return Err(anyhow::anyhow!("export archive has too many entries").context(InvalidExport));
    }
    let mut batch = Vec::with_capacity(5000);
    let mut months = Vec::new();
    let mut seen_months = foldhash::HashSet::default();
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
    Ok(())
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

    #[tokio::test]
    async fn scheduled_refresh_can_finish_other_accounts_while_one_response_waits() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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

    #[tokio::test]
    async fn scheduled_refresh_stops_on_persistent_http_503() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let (addr, server) = crate::lb::tests::fake_lb(&[(503, 25, r#"{"error":"unavailable"}"#); 30]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let result = outage_refresh(&url, lb, 370).await;
        server.abort();
        assert_eq!(result?, (5, 0));
        Ok(())
    }

    #[tokio::test]
    async fn scheduled_refresh_stops_on_persistent_bot_check_html() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 25, "<html>bot check</html>"); 30]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let result = outage_refresh(&url, lb, 901).await;
        server.abort();
        assert_eq!(result?, (5, 0));
        Ok(())
    }

    #[tokio::test]
    async fn scheduled_refresh_stops_on_cold_connection_refusals() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        drop(listener);
        assert_eq!(outage_refresh(&url, lb, 377).await?, (5, 0));
        Ok(())
    }

    #[tokio::test]
    async fn scheduled_refresh_stops_on_cold_connections_closing_without_headers() -> anyhow::Result<()> {
        use tokio::io::AsyncReadExt;

        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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

    #[tokio::test]
    async fn scheduled_refresh_stops_when_connections_close_without_a_response() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let mut request = [0; 1024];
            let (mut socket, _) = listener.accept().await?;
            assert!(socket.read(&mut request).await? > 0);
            let body = r#"{"payload":{"count":0}}"#;
            let headers = format!("HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 25\r\nX-RateLimit-Reset-In: 60\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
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

    #[tokio::test]
    async fn a_later_page_error_keeps_complete_seconds_and_reports_the_error() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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

    #[tokio::test]
    async fn timed_out_refresh_saves_complete_seconds_and_resumes() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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

    #[tokio::test]
    async fn automatic_refreshes_release_the_account_after_a_slow_fetch() -> anyhow::Result<()> {
        let (command, scheduled) = tokio::join!(
            slow_refresh_releases_account(365, super::Prio::Command),
            slow_refresh_releases_account(366, super::Prio::Background),
        );
        command?;
        scheduled
    }

    async fn slow_refresh_releases_account(discord: i64, prio: super::Prio) -> anyhow::Result<()> {
        use tokio::io::AsyncReadExt;
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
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
        let ingest = super::Ingest::new(db.clone(), lb);
        if prio == super::Prio::Command {
            ingest.refresh_for_command(&user).await?;
            assert!(ingest.is_busy(user.discord_hash), "command returns before the fetch deadline");
        } else {
            let result = tokio::time::timeout(
                super::SCHEDULED_FETCH_LIMIT + std::time::Duration::from_secs(2), ingest.update(&user, prio),
            ).await?;
            assert!(matches!(result?, super::Refresh::TimedOut { added: 0, last_failure: Some(crate::lb::RequestFailure::Transport) }));
        }
        tokio::time::timeout(super::COMMAND_FETCH_LIMIT, server).await???;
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

    #[tokio::test]
    async fn morning_refresh_replaces_a_deleted_listen_even_with_unchanged_total() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91372, "morning-edit", "tok").await?;
        db.store(id, db.intern(&[listen(100, 1), listen(200, 2)]).await?, true).await?;
        db.finish_index(id).await?;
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
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn full_update_checks_counts_before_replacement() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91371, "full-check", "tok").await?;
        db.store(id, db.intern(&[listen(50, 1)]).await?, true).await?;
        db.finish_index(id).await?;
        const ONE: &str = r#"{"payload":{"count":1}}"#;
        const TWO: &str = r#"{"payload":{"count":2}}"#;
        const PAGE_ONE: &str = r#"{"payload":{"listens":[{"listened_at":100,"track_metadata":{"artist_name":"A","track_name":"Changed"}}]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[
            (200, 20, ONE), (200, 19, PAGE_ONE), (200, 18, TWO),
            (200, 17, ONE), (200, 16, PAGE_ONE), (200, 15, ONE),
        ]).await;
        let ingest = super::Ingest::new(db.clone(), super::Lb::with_base(&format!("http://{addr}"), String::new()));
        let user = db.user(id).await?;
        assert_eq!(ingest.full_sync(&user).await?, None);
        assert_eq!(db.user(id).await?.last_ts, 50);
        assert_eq!(ingest.full_sync(&user).await?, Some(1));
        assert_eq!(db.user(id).await?.last_ts, 100);
        assert_eq!(server.await?.len(), 6);
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn recent_edit_keeps_every_row_in_the_cut_second() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91373, "cut-second", "tok").await?;
        let mut all = vec![listen(100, 1), listen(100, 2)];
        all.extend((1..PAGE).map(|i| listen(100 + i as i64 * 60, 3)));
        db.store(id, db.intern(&all).await?, true).await?;
        db.finish_index(id).await?;
        let user = db.user(id).await?;
        let ingest = super::Ingest::new(db.clone(), super::Lb::new(String::new()));
        let mut page = all[1..].to_vec();
        page[1] = listen(161, 4);
        page.reverse();
        assert_eq!(ingest.check_recent(&user, all.len() as i64, page).await?, Some(super::SyncStatus::Reconciled));
        let saved = db.raw_since(id, 0).await?;
        assert_eq!(saved.len(), all.len());
        assert_eq!([saved[0].ts, saved[1].ts, saved[2].ts], [100, 100, 161]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn edited_recent_history_and_dormant_accounts() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(91370, "edited-recent", "tok").await?;
        db.store(id, db.intern(&[listen(100, 1), listen(200, 2)]).await?, true).await?;
        db.finish_index(id).await?;
        let user = db.user(id).await?;
        assert!(db.scheduled_users(true).await?.iter().any(|u| u.id == id));
        assert!(!db.scheduled_users(false).await?.iter().any(|u| u.id == id));
        let minute = crate::hist::now() / 60;
        assert!(!db.warm_users(minute, &[]).await?.iter().any(|u| u.id == id));
        assert!(db.warm_users(minute, &[id]).await?.iter().any(|u| u.id == id));
        let ingest = super::Ingest::new(db.clone(), super::Lb::new(String::new()));
        let edit = vec![listen(200, 2), listen(120, 3)];
        assert_eq!(ingest.check_recent(&user, 2, edit).await?, Some(super::SyncStatus::Reconciled));
        let rows = db.raw_since(id, 0).await?;
        assert_eq!(rows[0].ts, 120);
        assert_eq!(ingest.check_recent(&user, 2, vec![listen(120, 3)]).await?, Some(super::SyncStatus::Unverified));
        assert_eq!(db.raw_since(id, 0).await?, rows);
        assert_eq!(ingest.check_recent(&user, 1, vec![listen(120, 3)]).await?, Some(super::SyncStatus::Reconciled));
        assert_eq!(db.user(id).await?.listens, 1);
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn repeated_refresh_reuses_recent_data_but_explicit_sync_checks_counts() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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

    /// A second that fills a page, then its fractional listens filling another: the credit scan reads the page the
    /// API gives for each, goes on after them, and marks the account done.
    #[tokio::test]
    async fn credit_scan_reads_on_past_full_seconds() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let page = |ts: &str| -> &'static str {
            let listen = format!(r#"{{"listened_at":{ts},"track_metadata":{{"artist_name":"Full Second","track_name":"Same"}}}}"#);
            Box::leak(format!(r#"{{"payload":{{"listens":[{}]}}}}"#, vec![listen; crate::lb::PAGE].join(",")).into_boxed_str())
        };
        // In the second after the cursor steps to: the pager alone would drop it.
        const LAST: &str = r#"{"payload":{"listens":[{"listened_at":101.5,"track_metadata":{"artist_name":"Scan Main","track_name":"After",
            "mbid_mapping":{"artists":[{"artist_credit_name":"Scan Main"},{"artist_credit_name":"Scan Guest"}],
            "recording_name":"After","recording_mbid":"5da64f24-f9a1-4800-aaee-000000000301"}}}]}}"#;
        let (whole, fraction) = (page("100"), page("100.5"));
        // Reads: the second fills a page (twice, as the pager meets it), its one page; the fraction, its one page, the
        // next second's page; the rest.
        let responses: &'static [(u16, u32, &'static str)] = Box::leak(Box::new([(200, 50, whole), (200, 50, whole),
            (200, 50, whole), (200, 50, fraction), (200, 50, fraction), (200, 50, LAST), (200, 50, LAST)]));
        let (addr, server) = crate::lb::tests::fake_lb(responses).await;
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        // Credits outlive accounts: a row from an earlier run would make the check below pass without a read.
        sqlx::query("DELETE FROM track_credits WHERE recording = '5da64f24-f9a1-4800-aaee-000000000301'").execute(&db.0).await?;
        let id = db.upsert_user(354, "credit-scan", "token").await?;
        db.finish_index(id).await?;
        sqlx::query("UPDATE users SET credits_scanned = false WHERE id = $1").bind(id).execute(&db.0).await?;
        let ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        ingest.scan_credits(id).await?;
        assert!(!db.unscanned_credit_users().await?.contains(&id));
        let credited: i64 = sqlx::query_scalar("SELECT count(*) FROM track_credits WHERE recording = '5da64f24-f9a1-4800-aaee-000000000301'")
            .fetch_one(&db.0).await?;
        assert_eq!(credited, 1, "the listen after the full seconds was read");
        assert_eq!(server.await?.len(), 7);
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
        let entries = ingest.import_archive(std::fs::File::open(zip)?).await?;
        let mut tx = db.begin_import(id).await?;
        crate::db::Db::write_listens(&mut tx, id, entries, false).await?;
        tx.commit().await?;
        let user = db.user(id).await?;
        println!("rows {} counted {} skipped {} duplicates {}", user.stored_rows(), user.listens, user.skipped, user.duplicates);
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn rebuild_rewrites_an_old_history_from_public_listens() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(408, "rebuilt-history", "token").await?;
        let old = db.intern(&[listen(10, 1), listen(11, 2)]).await?;
        db.store(id, old, true).await?;
        db.finish_index(id).await?;
        sqlx::query("UPDATE users SET counting_version = 0 WHERE id = $1").bind(id).execute(&db.0).await?;
        // The same play from two scrobblers, then a skip from Spotify's history.
        let page = serde_json::json!({"payload": {"listens": [
            {"listened_at": 300, "recording_msid": "c", "track_metadata": {"artist_name": "R", "track_name": "Skipped",
                "additional_info": {"submission_client": "ListenBrainz Archive Importer", "ms_played": 5000, "duration_ms": 200_000}}},
            {"listened_at": 105, "recording_msid": "b", "track_metadata": {"artist_name": "R", "track_name": "Song"}},
            {"listened_at": 100, "recording_msid": "a", "track_metadata": {"artist_name": "R", "track_name": "Song"}},
        ]}}).to_string().leak();
        let count = r#"{"payload":{"count":3}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([(200, 20, count), (200, 20, &*page)]))).await;
        let ingest = super::Ingest::new(db.clone(), super::Lb::with_base(&format!("http://{addr}"), String::new()));
        assert_eq!(db.outdated_users().await?, [id]);
        assert_eq!(ingest.rebuild(id).await?, Some(1));
        let user = db.user(id).await?;
        assert_eq!((user.listens, user.skipped, user.duplicates, user.counting_version), (1, 1, 1, crate::db::COUNTING_VERSION));
        assert!(db.outdated_users().await?.is_empty());
        assert!(server.await?[1].1.contains("min_ts=1"));
        assert_eq!(ingest.rebuild(id).await?, None, "a current history is left alone");
        // Paging that comes back short keeps the old history.
        sqlx::query("UPDATE users SET counting_version = 0 WHERE id = $1").bind(id).execute(&db.0).await?;
        let more = r#"{"payload":{"count":4}}"#;
        let (addr, _server) = crate::lb::tests::fake_lb(Box::leak(Box::new([(200, 20, more), (200, 20, &*page)]))).await;
        let ingest = super::Ingest::new(db.clone(), super::Lb::with_base(&format!("http://{addr}"), String::new()));
        assert!(ingest.rebuild(id).await.is_err());
        assert_eq!(db.user(id).await?.counting_version, 0);
        db.delete_user(id).await?;
        Ok(())
    }

    type Server = tokio::task::JoinHandle<Vec<(tokio::time::Instant, String)>>;
    type Task = tokio::task::JoinHandle<anyhow::Result<Option<i32>>>;

    /// An account waiting on export 42, its import running with retries `delay` apart, against a fake ListenBrainz.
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
            async move { ingest.index_now(id, guard).await }
        });
        Ok((db, ingest, id, hash, server, task))
    }

    /// The claim the first failed attempt frees for its wait, as `/login` or `/remove` would take it.
    async fn take_freed_claim(ingest: &std::sync::Arc<super::Ingest>, hash: i64) -> super::BusyGuard {
        let take = async {
            loop {
                if let Some(guard) = ingest.claim(hash) { return guard }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(std::time::Duration::from_secs(5), take).await.expect("the failed attempt never freed the claim for its wait")
    }

    /// The export failed (worth another try); the retry finds the token revoked (not worth one).
    const FAILED_THEN_REVOKED: &[(u16, u32, &str)] =
        &[(200, 20, r#"{"export_id":42,"status":"failed"}"#), (401, 20, r#"{"error":"invalid token"}"#)];

    #[tokio::test]
    async fn failed_import_is_retried_until_listenbrainz_refuses_the_token() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let (db, ingest, id, _, server, task) = retrying_import(&url, FAILED_THEN_REVOKED, 103, std::time::Duration::ZERO).await?;
        let error = task.await?.unwrap_err();
        assert!(super::failure_reason(&error).unwrap().contains("rejected the token"));
        assert!(ingest.import_status(id).is_none());
        let paths: Vec<String> = server.await?.into_iter().map(|(_, path)| path).collect();
        assert_eq!(paths, ["/1/export/42", "/1/export/list"]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn retry_waits_for_whoever_holds_the_claim() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        // A wait long enough that the test surely takes the claim first, even on a loaded machine.
        let (db, ingest, id, hash, server, task) = retrying_import(&url, FAILED_THEN_REVOKED, 104, std::time::Duration::from_secs(1)).await?;
        let held = take_freed_claim(&ingest, hash).await;
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
        assert!(!task.is_finished(), "the retry gave up instead of waiting for the claim");
        assert!(ingest.import_status(id).unwrap().contains("trying again"));
        drop(held);
        let error = tokio::time::timeout(std::time::Duration::from_secs(5), task).await??.unwrap_err();
        assert!(super::failure_reason(&error).unwrap().contains("rejected the token"));
        let paths: Vec<String> = server.await?.into_iter().map(|(_, path)| path).collect();
        assert_eq!(paths, ["/1/export/42", "/1/export/list"]);
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn deleting_the_account_ends_the_retry_wait() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let failed = &[(200, 20, r#"{"export_id":42,"status":"failed"}"#)];
        let (db, ingest, id, hash, server, task) = retrying_import(&url, failed, 105, std::time::Duration::from_secs(600)).await?;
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

    #[tokio::test]
    async fn index_does_not_page_when_export_fails() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let (addr, server) = crate::lb::tests::fake_lb(&[(404, 20, "{}")]).await;
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(102, "export-failure", "token").await?;
        let ingest = super::Ingest::new(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let guard = ingest.claim(db.user(id).await?.discord_hash).unwrap();
        assert!(ingest.index_now(id, guard).await.is_err());
        let user = db.user(id).await?;
        assert!(!user.indexed && user.lb_token.is_some());
        assert_eq!(server.await?.len(), 1);
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn export_lookup_timeout_keeps_the_request_timestamp() -> anyhow::Result<()> {
        use tokio::io::AsyncReadExt;

        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(412, "export-lookup-deadline", "token").await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut request = [0; 2048];
            let n = socket.read(&mut request).await?;
            assert!(request[..n].starts_with(b"GET /1/export/list "));
            assert_eq!(socket.read(&mut request).await?, 0);
            anyhow::Ok(())
        });
        let ingest = super::Ingest::new(db.clone(), lb);
        let result = tokio::time::timeout(std::time::Duration::from_secs(3), ingest.index(
            id, std::time::Duration::from_millis(500), super::EXPORT_VERIFICATION_BUDGET,
        )).await?;
        assert!(result.unwrap_err().to_string().contains("lookup or creation exceeded its deadline"));
        let user = db.user(id).await?;
        assert!(user.export_requested_at.is_some() && user.export_id.is_none());
        tokio::time::timeout(std::time::Duration::from_secs(2), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn export_status_wait_respects_the_deadline_and_keeps_the_saved_job() -> anyhow::Result<()> {
        use tokio::io::AsyncReadExt;

        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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

    #[tokio::test]
    async fn a_corrupt_export_is_forgotten_without_losing_the_token() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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
            ingest.index(id, super::EXPORT_POLL_BUDGET, super::EXPORT_VERIFICATION_BUDGET)).await?;
        assert!(result.is_err());
        let user = db.user(id).await?;
        assert_eq!(user.export_id, None);
        assert!(!user.indexed && user.lb_token.is_some());
        assert_eq!(user.listens, 0);
        server.await??;
        db.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn verification_timeout_rolls_back_then_the_same_export_resumes() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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
                let result = ingest.index(id, super::EXPORT_POLL_BUDGET, std::time::Duration::from_millis(500)).await;
                assert!(result.unwrap_err().to_string().contains("verification exceeded"));
                let user = database.user(id).await?;
                assert!(!user.indexed && user.lb_token.is_some() && user.export_id == Some(42));
                assert_eq!(user.listens, 0);
            } else if upstream_count == 3 {
                let error = ingest.index_now(id, guard).await.unwrap_err();
                assert!(error.to_string().contains("missing listens"));
                let user = database.user(id).await?;
                assert!(!user.indexed && user.lb_token.is_some() && user.export_id.is_none());
                assert_eq!((user.listens, user.last_ts), (3, 70));
                assert_eq!(database.token(&user)?.as_deref(), Some("token"));
                let (history, _) = database.history_since(&user, None, i64::MIN).await?.unwrap();
                assert_eq!(history.iter().map(|entry| entry.ts).collect::<Vec<_>>(), [50, 60, 70]);
            } else {
                assert_eq!(tokio::time::timeout(std::time::Duration::from_secs(5), ingest.index_now(id, guard)).await??, Some(2));
                let user = database.user(id).await?;
                assert!(user.indexed && user.lb_token.is_none() && user.export_id.is_none());
                assert_eq!(user.listens, 2);
            }
            tokio::time::timeout(std::time::Duration::from_secs(2), server).await???;
        }
        database.delete_user(id).await?;
        Ok(())
    }

    #[tokio::test]
    async fn verified_export_boundary_does_not_block_newer_listens() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(403, "verified-edge", "token").await?;
        let saved = vec![listen(100, 1); PAGE];
        let entries = db.intern(&saved).await?;
        let mut tx = db.begin_import(id).await?;
        crate::db::Db::write_listens(&mut tx, id, entries, false).await?;
        crate::db::Db::complete_import(&mut tx, id, true).await?;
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

    #[tokio::test]
    async fn a_completed_job_with_a_missing_archive_is_retried_then_forgotten() -> anyhow::Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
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
        for (name, body) in [
            ("user.json", "{}".to_owned()),
            ("listens/2024/1.jsonl", format!("{}\n{}\n", line(1), line(2))),
            ("listens/2025/12.jsonl", format!("{}\n\n", line(3))),
            ("feedback.jsonl", line(9)),
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        let archive = zip.finish().unwrap().into_inner();

        let (tx, mut rx) = tokio::sync::mpsc::channel(4);
        super::read_export(std::io::Cursor::new(archive), tx).unwrap();
        let mut ts = Vec::new();
        while let Ok(batch) = rx.try_recv() {
            ts.extend(batch.into_iter().map(|l| l.listened_at as i64));
        }
        assert_eq!(ts, [1, 2, 3]);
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
}
