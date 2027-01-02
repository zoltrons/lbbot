//! All SQL lives here. Bulk operations run as one query over unnest arrays.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, RwLock},
};

use anyhow::Result;
use sqlx::{AssertSqlSafe, PgConnection, PgPool, Postgres, Transaction, postgres::PgPoolOptions};

use crate::crypto::Crypto;
use crate::history::{self, CHUNK, Entry};
use crate::lb::Listen;

pub type Tx<'a> = Transaction<'a, Postgres>;

/// Methods take raw Discord ids and hash them here (see `Crypto::id`); the database never sees a raw id.
/// The map tracks registered `discord_hash -> last_command_at` so command touches skip Postgres within an hour.
#[derive(Clone)]
pub struct Db(pub PgPool, pub Arc<Crypto>, pub(crate) Arc<RwLock<HashMap<i64, i64>>>);

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: i32,
    pub discord_hash: i64,
    pub lb_name: String,
    /// Encrypted. Kept after the import when `keep_token` is set.
    pub lb_token: Option<Vec<u8>>,
    pub last_ts: i64,
    pub export_boundary_verified: bool,
    pub listens: i32,
    pub export_id: Option<i64>,
    pub export_requested_at: Option<i64>,
    pub indexed: bool,
    /// IANA time zone name; `None` = UTC.
    pub tz: Option<String>,
    /// Stored rows left out of the counts (see `history::Uncounted`).
    pub skipped: i32,
    pub duplicates: i32,
    /// `COUNTING_VERSION` once the history follows the current counting rules.
    pub counting_version: i16,
    /// `HISTORY_VERSION` once stored history chunks include the latest metadata fields (e.g. listen services).
    pub history_version: i16,
    /// The default at `/login`: keep the encrypted token after import for future Export API rebuilds.
    pub keep_token: bool,
    /// Set when sync detects drastic history divergence and a fresh ListenBrainz export is recommended.
    pub reexport_needed: bool,
}

/// Accounts with no bot commands for 90 days are deleted during the daily cleanup.
pub const INACTIVE_USER_TTL_SECS: i64 = 90 * 86_400;

/// Bumped when the rules that decide which rows count change; older histories are rebuilt.
pub const COUNTING_VERSION: i16 = 2;
/// Bumped when stored history chunks gain new metadata fields (v1 = format 4 listen services).
pub const HISTORY_VERSION: i16 = 1;

#[derive(Debug, thiserror::Error)]
#[error("This ListenBrainz account is already linked to another Discord account.")]
pub struct AlreadyLinked;

// A legacy link may renew its token, but no new owner may join that profile.
const LINK_CONFLICT: &str = "SELECT EXISTS (SELECT 1 FROM users WHERE lower(lb_name) = lower($1))
    AND NOT EXISTS (SELECT 1 FROM users WHERE discord_hash = $2 AND lower(lb_name) = lower($1))";

/// Footer note shown when drastic history drift requires a fresh export.
/// Neutral phrasing because cards can be viewed for another member (never leaks whether they kept a token).
pub const REEXPORT_NOTE: &str = "This history looks out of sync with ListenBrainz. Run /update to refresh it.";

impl User {
    /// Rows ListenBrainz holds for this account, counted or not; what its listen count compares with.
    pub fn stored_rows(&self) -> i64 {
        i64::from(self.listens) + i64::from(self.skipped) + i64::from(self.duplicates)
    }

    /// True when stored history lacks metadata added in a newer version (e.g. listen sources) or uses older counting rules.
    pub fn needs_history_backfill(&self) -> bool {
        self.indexed
            && self.stored_rows() > 0
            && (self.history_version < HISTORY_VERSION || self.counting_version < COUNTING_VERSION)
    }

    /// What ListenBrainz has that the counts leave out, as a friendly sentence; empty when nothing is left out.
    pub fn uncounted_note(&self) -> String {
        let count = |n: i32, one: &str, many: &str| format!("{} {}", crate::bot::num(n), if n == 1 { one } else { many });
        let mut parts = Vec::new();
        if self.skipped > 0 {
            parts.push(format!("{} (under 30s or half the song)", count(self.skipped, "short skip", "short skips")));
        }
        if self.duplicates > 0 {
            parts.push(format!("{} (double-tracking or overlapping imports)", count(self.duplicates, "duplicate play", "duplicate plays")));
        }
        if parts.is_empty() { String::new() } else { format!(" Not counted (like Last.fm): {}.", parts.join(" and ")) }
    }

    /// Footer note while the first import runs, or when drastic history drift requires a fresh export.
    /// Neutral phrasing because cards can be viewed for another member (never leaks whether they kept a token).
    pub fn indexing_note(&self) -> Option<&'static str> {
        if !self.indexed {
            Some("Still downloading this history. Play counts will fill in once it's done.")
        } else if self.reexport_needed {
            Some(REEXPORT_NOTE)
        } else {
            None
        }
    }
}

/// One row from `featured_log`, enriched with the user's current account/privacy info and optional server display name.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct FeaturedEntry {
    pub featured_at: i64,
    pub user_id: Option<i32>,
    pub lb_name: Option<String>,
    pub private: bool,
    pub member_name: Option<String>,
    pub mode: i16,
    pub release_group: String,
    pub album_name: String,
    pub artist_name: String,
    pub artist_mbid: Option<String>,
    pub cover_url: String,
    pub avatar_hash: Option<String>,
    pub total: i64,
}

#[derive(Clone, Copy, Debug)]
pub enum FeaturedScope {
    Global,
    User(i32),
    Guild(i64),
}

/// What the stats commands know about a track (see migration 0005).
#[derive(Clone, Debug, PartialEq)]
pub struct TrackFacts {
    pub mbid: Option<String>,
    pub length_ms: Option<i32>,
    /// yyyymmdd; `None` = not looked up yet, 0 = unknown.
    pub released: Option<i32>,
}

/// What players said about an album (see `Db::claim_album_release`).
#[derive(Debug, Default, sqlx::FromRow)]
pub struct AlbumRelease {
    pub group_mbid: Option<String>,
    pub release_hint: Option<String>,
    pub spotify_album: Option<String>,
}

/// Stored cover hints and resolved fallback cover for an album (see `Db::album_covers`).
#[derive(Debug, Default, Clone)]
pub struct AlbumCover {
    pub release: Option<String>,
    pub group: Option<String>,
    pub spotify_album: Option<String>,
    pub cover_url: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct WkRow {
    pub user_id: i32,
    pub name: String,
    pub lb_name: String,
    pub discord_hash: i64,
    pub plays: i32,
    pub listeners: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct GuildSettings {
    pub crown_min_plays: i32,
    pub crowns_enabled: bool,
}

impl Default for GuildSettings {
    fn default() -> Self {
        Self { crown_min_plays: 30, crowns_enabled: true }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrownStatus {
    pub holder_id: i32,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrownSeedResult {
    pub created: i64,
    pub updated: i64,
    pub total: i64,
    pub min_plays: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ServerSort {
    #[default]
    Plays,
    Listeners,
    Avg,
}

impl ServerSort {
    pub fn code(self) -> &'static str {
        match self { Self::Plays => "p", Self::Listeners => "l", Self::Avg => "a" }
    }

    pub fn arg(self) -> &'static str {
        match self { Self::Plays => "plays", Self::Listeners => "listeners", Self::Avg => "avg" }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "p" => Some(Self::Plays),
            "l" => Some(Self::Listeners),
            "a" => Some(Self::Avg),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Artist,
    Album,
    Track,
}

/// SQL predicate: whether `tracks` row `t` belongs to an artist name that matches multiple MusicBrainz artists.
macro_rules! ambiguous_track_artist {
    () => { "EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = t.artist_id)" };
}

#[derive(Debug, PartialEq)]
pub enum IdentityMatch {
    Missing,
    Unresolved,
    Found(i32, String),
}

pub async fn connect(url: &str, crypto: Arc<Crypto>) -> Result<Db> {
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .acquire_time_level(tracing::log::LevelFilter::Debug)
        .after_connect(|conn, _meta| Box::pin(async move {
            // Small-host defaults: avoid LLVM JIT startup latency, prevent parallel hash workers from
            // exhausting small /dev/shm mounts, and prefer index-only scans for cached/SSD working sets.
            sqlx::raw_sql("SET jit = off; SET max_parallel_workers_per_gather = 0; SET random_page_cost = 1.1;")
                .execute(conn)
                .await?;
            Ok(())
        }))
        .connect(url)
        .await?;
    // Before migrating: a migration this release adds would stop 92c089e, the release that converts them, from starting.
    refuse_unconverted_ids(&pool).await?;
    sqlx::migrate!().run(&pool).await?;
    let mut db = Db(pool, crypto, Arc::default());
    db.migrate_hashed_ids().await?;
    db.backfill_recording_counts().await?;
    db.trim_stored_sources().await?;
    let registered: Vec<(i64, i64)> = sqlx::query_as("SELECT discord_hash, last_command_at FROM users").fetch_all(&db.0).await?;
    db.2 = Arc::new(RwLock::new(registered.into_iter().collect()));
    Ok(db)
}

/// Databases from before migration 0003 hold raw Discord ids and old-format tokens. Releases up to 92c089e convert
/// them at startup; this one can't, so it refuses them without touching the database.
async fn refuse_unconverted_ids(pool: &PgPool) -> Result<()> {
    // `users`, `guilds` and `guild_members` all come from migration 0001; `app_state` from 0003.
    let (schema, state): (Option<String>, Option<String>) = sqlx::query_as("SELECT to_regclass('users')::text, to_regclass('app_state')::text")
        .fetch_one(pool).await?;
    if schema.is_none() {
        return Ok(());
    }
    let converted = match state {
        Some(_) => sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_state WHERE name = 'hashed_ids')").fetch_one(pool).await?,
        None => false,
    };
    let rows: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users) OR EXISTS (SELECT 1 FROM guilds) OR EXISTS (SELECT 1 FROM guild_members)")
        .fetch_one(pool).await?;
    anyhow::ensure!(converted || !rows, "this database still has raw Discord ids and old-format tokens; run lbbot 92c089e once to convert them, then this version");
    Ok(())
}

impl Db {
    pub fn is_registered(&self, discord_id: i64) -> bool {
        self.2.read().unwrap().contains_key(&self.1.id(discord_id))
    }

    /// Histories written before `trim_sources` keep every listen's source; drop the ones never read, once. One
    /// transaction and one chunk at a time per user, so a big history needs neither the memory nor the disk to be
    /// rewritten at once, and a stop partway keeps what is done (chunks already trimmed are skipped next time).
    async fn trim_stored_sources(&self) -> Result<()> {
        let done: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_state WHERE name = 'trimmed_sources')")
            .fetch_one(&self.0).await?;
        if done {
            return Ok(());
        }
        let users: Vec<i32> = sqlx::query_scalar("SELECT DISTINCT user_id FROM history ORDER BY user_id").fetch_all(&self.0).await?;
        for user in users {
            self.trim_user_sources(user).await?;
        }
        sqlx::query("INSERT INTO app_state VALUES ('trimmed_sources') ON CONFLICT DO NOTHING").execute(&self.0).await?;
        Ok(())
    }

    async fn trim_user_sources(&self, user: i32) -> Result<()> {
        let mut tx = self.0.begin().await?;
        // An append from another process (an older release during a rollout) must not land between read and write.
        sqlx::query("SELECT id FROM users WHERE id = $1 FOR NO KEY UPDATE").bind(user).execute(&mut *tx).await?;
        let seqs: Vec<i32> = sqlx::query_scalar("SELECT seq FROM history WHERE user_id = $1 ORDER BY seq").bind(user).fetch_all(&mut *tx).await?;
        let mut newest = None;
        for &seq in seqs.iter().rev() {
            // Saving space must not keep the bot from starting: a chunk that doesn't decode is left as it is.
            let data: Vec<u8> = sqlx::query_scalar("SELECT data FROM history WHERE user_id = $1 AND seq = $2")
                .bind(user).bind(seq).fetch_one(&mut *tx).await?;
            let mut entries = match history::decode(&data) {
                Ok(entries) => entries,
                Err(error) => {
                    tracing::warn!(user, seq, error = %crate::bot::redacted(error.as_ref()), "history chunk not trimmed: it doesn't decode");
                    continue;
                }
            };
            // Chunks go newest first, so the first one with listens holds the newest second.
            let Some(last) = entries.last() else { continue };
            let newest = *newest.get_or_insert(last.ts);
            if !entries.iter().any(|e| e.source != 0 && e.ts < newest) {
                continue;
            }
            trim_sources(&mut entries, newest);
            let trimmed = history::encode(&entries);
            if trimmed.len() < data.len() {
                sqlx::query("UPDATE history SET data = $3 WHERE user_id = $1 AND seq = $2")
                    .bind(user).bind(seq).bind(trimmed).execute(&mut *tx).await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }

    /// Extended history already has recording identities; rebuild their counters once on upgrade.
    async fn backfill_recording_counts(&self) -> Result<()> {
        let mut tx = self.0.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock(7262872)").execute(&mut *tx).await?;
        let done: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_state WHERE name = 'recording_counts')")
            .fetch_one(&mut *tx).await?;
        if !done {
            let users: Vec<i32> = sqlx::query_scalar("SELECT DISTINCT user_id FROM history ORDER BY user_id")
                .fetch_all(&mut *tx).await?;
            for user in users {
                let chunks: Vec<Vec<u8>> = sqlx::query_scalar("SELECT data FROM history WHERE user_id = $1 ORDER BY seq")
                    .bind(user).fetch_all(&mut *tx).await?;
                let mut counts = HashMap::new();
                for chunk in chunks {
                    for entry in history::decode(&chunk)? {
                        if entry.counted() && entry.recording != 0 { *counts.entry(entry.recording).or_default() += 1; }
                    }
                }
                if !counts.is_empty() {
                    bump(&mut tx, "user_recording_identities", "track_id", user, &counts).await?;
                }
            }
            sqlx::query("INSERT INTO app_state VALUES ('recording_counts')").execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }
    /// Checks `TOKEN_KEY` against the one this database was set up with, and marks a new database's ids as hashed.
    async fn migrate_hashed_ids(&self) -> Result<()> {
        let mut tx = self.0.begin().await?;
        // Two processes starting together must not both record the key.
        sqlx::query("SELECT pg_advisory_xact_lock(7262871)").execute(&mut *tx).await?;
        // Hashes made with a different key match nobody; refuse to start instead of orphaning every user.
        let check = format!("key:{}", self.1.key_check());
        let keys: Vec<String> = sqlx::query_scalar("SELECT name FROM app_state WHERE name LIKE 'key:%'").fetch_all(&mut *tx).await?;
        anyhow::ensure!(keys.iter().all(|k| *k == check), "TOKEN_KEY differs from the key this database was set up with");
        if keys.is_empty() {
            sqlx::query("INSERT INTO app_state VALUES ($1)").bind(&check).execute(&mut *tx).await?;
        }
        let enc_check = format!("enc:{}", self.1.enc_key_check());
        let enc_keys: Vec<String> = sqlx::query_scalar("SELECT name FROM app_state WHERE name LIKE 'enc:%'").fetch_all(&mut *tx).await?;
        anyhow::ensure!(
            enc_keys.iter().all(|k| *k == enc_check),
            "TOKEN_ENC_KEY differs from the key this database was set up with",
        );
        if enc_keys.is_empty() {
            // Record the TOKEN_V3 key fingerprint once TOKEN_ENC_KEY is supplied or any TOKEN_V3 row exists.
            let has_v3: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM users WHERE lb_token IS NOT NULL AND get_byte(lb_token, 0) = 3)",
            ).fetch_one(&mut *tx).await?;
            if self.1.has_enc_key() || has_v3 {
                sqlx::query("INSERT INTO app_state VALUES ($1)").bind(&enc_check).execute(&mut *tx).await?;
            }
        }
        let done: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_state WHERE name = 'hashed_ids')").fetch_one(&mut *tx).await?;
        // `refuse_unconverted_ids` already turned away a database with rows and no marker.
        if !done {
            sqlx::query("INSERT INTO app_state VALUES ('hashed_ids')").execute(&mut *tx).await?;
        }
        Ok(tx.commit().await?)
    }

    pub async fn user_count(&self) -> Result<i64> {
        Ok(sqlx::query_scalar("SELECT count(*) FROM users").fetch_one(&self.0).await?)
    }

    pub async fn user_by_discord(&self, discord_id: i64) -> Result<Option<User>> {
        Ok(sqlx::query_as("SELECT * FROM users WHERE discord_hash = $1").bind(self.1.id(discord_id)).fetch_optional(&self.0).await?)
    }

    /// Decrypts the user's stored token into a `Zeroizing<String>`. `TOKEN_V3` ciphertexts require the live
    /// raw `discord_id` from Discord; legacy `TOKEN_V2` ciphertexts still decrypt when `discord_id` is `None`.
    pub fn token_for_user(&self, user: &User, discord_id: Option<i64>) -> Result<Option<zeroize::Zeroizing<String>>> {
        user.lb_token
            .as_ref()
            .map(|t| self.1.decrypt_for_user(t, discord_id, user.discord_hash, &user.lb_name))
            .transpose()
    }

    pub fn token_for_discord(&self, user: &User, discord_id: i64) -> Result<Option<zeroize::Zeroizing<String>>> {
        self.token_for_user(user, Some(discord_id))
    }

    pub async fn user(&self, id: i32) -> Result<User> {
        Ok(sqlx::query_as("SELECT * FROM users WHERE id = $1").bind(id).fetch_one(&self.0).await?)
    }

    pub async fn indexed_account(&self, user: &User) -> Result<Option<User>> {
        Ok(self.current_account(user).await?.filter(|u| u.indexed))
    }

    pub async fn current_account(&self, user: &User) -> Result<Option<User>> {
        Ok(sqlx::query_as("SELECT * FROM users WHERE id = $1 AND lb_name = $2")
            .bind(user.id).bind(&user.lb_name).fetch_optional(&self.0).await?)
    }

    pub async fn unindexed_users(&self) -> Result<Vec<i32>> {
        Ok(sqlx::query_scalar("SELECT id FROM users WHERE NOT indexed AND lb_token IS NOT NULL").fetch_all(&self.0).await?)
    }

    /// Imported accounts whose token was to be deleted when a full rebuild ended, but the bot stopped first.
    pub async fn leftover_tokens(&self) -> Result<Vec<i32>> {
        Ok(sqlx::query_scalar("SELECT id FROM users WHERE indexed AND NOT keep_token AND lb_token IS NOT NULL").fetch_all(&self.0).await?)
    }

    /// New user, or a switch to another LB account: the history is indexed from scratch.
    #[cfg(test)]
    pub async fn upsert_user(&self, discord_id: i64, lb_name: &str, token: &str) -> Result<i32> {
        self.upsert_user_opt(discord_id, lb_name, token, false).await
    }

    /// Same as `upsert_user`, with optional retention of the encrypted token after import finishes.
    pub async fn upsert_user_opt(&self, discord_id: i64, lb_name: &str, token: &str, keep_token: bool) -> Result<i32> {
        let hash = self.1.id(discord_id);
        let token = self.1.encrypt_for_user(token, discord_id, hash, lb_name);
        let mut tx = self.0.begin().await?;
        // Serialize claims even on upgraded installations with pre-existing duplicate links.
        sqlx::query("SELECT pg_advisory_xact_lock(23142, hashtext(lower($1)))")
            .bind(lb_name).execute(&mut *tx).await?;
        let linked: bool = sqlx::query_scalar(LINK_CONFLICT).bind(lb_name).bind(hash).fetch_one(&mut *tx).await?;
        if linked {
            return Err(AlreadyLinked.into());
        }
        let inserted: Option<i32> = sqlx::query_scalar(
            "INSERT INTO users (discord_hash, lb_name, lb_token, keep_token) VALUES ($1, $2, $3, $4)
             ON CONFLICT (discord_hash) DO NOTHING RETURNING id",
        )
        .bind(hash).bind(lb_name).bind(&token).bind(keep_token).fetch_optional(&mut *tx).await?;
        let id = match inserted {
            Some(id) => id,
            None => {
                let old: User = sqlx::query_as("SELECT * FROM users WHERE discord_hash = $1 FOR NO KEY UPDATE")
                    .bind(hash).fetch_one(&mut *tx).await?;
                if !old.lb_name.eq_ignore_ascii_case(lb_name) {
                    sqlx::query("DELETE FROM guild_crowns WHERE user_id = $1").bind(old.id).execute(&mut *tx).await?;
                    sqlx::query("UPDATE featured_log SET user_id = NULL WHERE user_id = $1").bind(old.id).execute(&mut *tx).await?;
                    sqlx::query("DELETE FROM user_feedback WHERE user_id = $1").bind(old.id).execute(&mut *tx).await?;
                    sqlx::query("UPDATE users SET obscurity = NULL WHERE id = $1").bind(old.id).execute(&mut *tx).await?;
                    clear_listening_data(&mut tx, old.id).await?;
                }
                sqlx::query("UPDATE users SET lb_name = $2, lb_token = $3, keep_token = $4, indexed = false, export_id = NULL, export_requested_at = NULL WHERE id = $1")
                    .bind(old.id).bind(lb_name).bind(&token).bind(keep_token).execute(&mut *tx).await?;
                old.id
            }
        };
        tx.commit().await?;
        self.2.write().unwrap().insert(hash, crate::hist::now());
        Ok(id)
    }

    pub async fn touch_command(&self, discord_id: i64, now: i64) -> Result<()> {
        let hash = self.1.id(discord_id);
        match self.2.read().unwrap().get(&hash).copied() {
            None => return Ok(()),
            Some(last) if now - last < 3600 => return Ok(()),
            Some(_) => {}
        }
        sqlx::query("UPDATE users SET last_command_at = $2 WHERE discord_hash = $1 AND last_command_at < $2 - 3600")
            .bind(hash)
            .bind(now)
            .execute(&self.0)
            .await?;
        self.2.write().unwrap().insert(hash, now);
        Ok(())
    }

    pub async fn inactive_users(&self, cutoff: i64) -> Result<Vec<(i32, i64, String)>> {
        Ok(sqlx::query_as("SELECT id, discord_hash, lb_name FROM users WHERE last_command_at < $1")
            .bind(cutoff)
            .fetch_all(&self.0)
            .await?)
    }

    pub async fn delete_if_inactive(&self, id: i32, cutoff: i64) -> Result<bool> {
        self.delete_user_if(id, Some(cutoff)).await
    }

    pub async fn delete_user(&self, id: i32) -> Result<()> {
        self.delete_user_if(id, None).await?;
        Ok(())
    }

    async fn delete_user_if(&self, id: i32, inactive_before: Option<i64>) -> Result<bool> {
        let mut tx = self.0.begin().await?;
        let row: Option<i32> = sqlx::query_scalar(
            "SELECT id FROM users WHERE id = $1 AND ($2::bigint IS NULL OR last_command_at < $2) FOR UPDATE",
        )
        .bind(id)
        .bind(inactive_before)
        .fetch_optional(&mut *tx)
        .await?;
        if row.is_none() {
            return Ok(false);
        }
        sqlx::query("DELETE FROM user_feedback WHERE user_id = $1").bind(id).execute(&mut *tx).await?;
        clear_listening_data(&mut tx, id).await?;
        let hash: i64 = sqlx::query_scalar("DELETE FROM users WHERE id = $1 RETURNING discord_hash")
            .bind(id).fetch_one(&mut *tx).await?;
        tx.commit().await?;
        self.2.write().unwrap().remove(&hash);
        Ok(true)
    }

    /// The morning run also checks dormant and empty accounts so a returning listener is discovered.
    pub async fn scheduled_users(&self, include_dormant: bool) -> Result<Vec<User>> {
        Ok(sqlx::query_as("SELECT * FROM users WHERE indexed AND ($1 OR last_ts > extract(epoch FROM now())::bigint - 30 * 86400)
                           ORDER BY last_ts DESC")
            .bind(include_dormant).fetch_all(&self.0).await?)
    }

    /// Spread idle listeners over ticks. Currently playing accounts stay on the fast path.
    pub async fn warm_users(&self, minute: i64, playing: &[i32]) -> Result<Vec<User>> {
        Ok(sqlx::query_as(
            "SELECT * FROM users WHERE indexed AND (id = ANY($2) OR (
                last_ts > $1::bigint * 60 - 30 * 86400 AND
                ($1 - id) % CASE
                    WHEN last_ts > $1 * 60 - 3600 THEN 5
                    WHEN last_ts > $1 * 60 - 86400 THEN 30
                    WHEN last_ts > $1 * 60 - 7 * 86400 THEN 240
                    ELSE 720 END = 0))",
        ).bind(minute).bind(playing).fetch_all(&self.0).await?)
    }

    /// A random user for the bot's avatar: indexed, not private, listened in the last 30 days, excluding `tried`.
    /// Prefers users not featured in the last 24 hours; also returns a random number 0..4 for the pick mode.
    pub async fn featured_user(&self, tried: &[i32]) -> Result<Option<(i32, String, i32)>> {
        Ok(sqlx::query_as(
            "SELECT id, lb_name, floor(random() * 4)::int FROM ranked_users
             WHERE indexed AND NOT private AND last_ts > extract(epoch FROM now())::bigint - 30 * 86400
               AND NOT (id = ANY($1))
             ORDER BY EXISTS (
                 SELECT 1 FROM featured_log fl
                 WHERE fl.user_id = ranked_users.id
                   AND fl.featured_at > extract(epoch FROM now())::bigint - 86400
             ) ASC, random()
             LIMIT 1",
        )
        .bind(tried)
        .fetch_optional(&self.0).await?)
    }

    pub async fn featured_blocked(&self) -> Result<HashSet<String>> {
        let rows: Vec<String> = sqlx::query_scalar("SELECT release_group FROM featured_block").fetch_all(&self.0).await?;
        Ok(rows.into_iter().collect())
    }

    /// Release groups featured within the last `window_secs` seconds (28-day non-repeat guard).
    pub async fn featured_recent_groups(&self, window_secs: i64) -> Result<HashSet<String>> {
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT release_group FROM featured_log
             WHERE featured_at > extract(epoch FROM now())::bigint - $1",
        )
        .bind(window_secs)
        .fetch_all(&self.0).await?;
        Ok(rows.into_iter().collect())
    }

    /// Atomically records a featured rotation in `featured_log` and updates (or clears) `featured_avatar`.
    pub async fn save_featured(
        &self, featured_at: i64, user_id: i32, mode: i16, album: &crate::lb::FeaturedAlbum, avatar_hash: Option<&str>,
    ) -> Result<i32> {
        let mut tx = self.0.begin().await?;
        let log_id: i32 = sqlx::query_scalar(
            "INSERT INTO featured_log (featured_at, user_id, mode, release_group, album_name, artist_name, artist_mbid, cover_url)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING id",
        )
        .bind(featured_at)
        .bind(user_id)
        .bind(mode)
        .bind(&album.release_group)
        .bind(&album.album)
        .bind(&album.artist)
        .bind(album.artist_mbid.as_deref())
        .bind(&album.cover)
        .fetch_one(&mut *tx).await?;
        match avatar_hash {
            Some(hash) => {
                sqlx::query(
                    "INSERT INTO featured_avatar (release_group, avatar_hash, log_id) VALUES ($1, $2, $3)
                     ON CONFLICT (singleton) DO UPDATE SET release_group = $1, avatar_hash = $2, log_id = $3",
                )
                .bind(&album.release_group).bind(hash).bind(log_id).execute(&mut *tx).await?;
            }
            None => { sqlx::query("DELETE FROM featured_avatar").execute(&mut *tx).await?; }
        }
        tx.commit().await?;
        Ok(log_id)
    }

    pub async fn featured_avatar(&self) -> Result<Option<(String, String)>> {
        Ok(sqlx::query_as("SELECT release_group, avatar_hash FROM featured_avatar WHERE singleton")
            .fetch_optional(&self.0).await?)
    }

    /// Clears a stale `avatar_hash` when Discord's live bot avatar no longer matches the saved one,
    /// so `/featured` falls back to `cover_url` instead of pointing at a 404 CDN hash.
    pub async fn clear_stale_featured_avatar_hash(&self, live_hash: &str) -> Result<()> {
        sqlx::query("UPDATE featured_avatar SET avatar_hash = '' WHERE singleton AND avatar_hash <> $1")
            .bind(live_hash)
            .execute(&self.0)
            .await?;
        Ok(())
    }

    pub async fn set_featured_avatar(&self, current: Option<(&str, &str)>) -> Result<()> {
        match current {
            Some((release_group, hash)) => {
                sqlx::query(
                    "INSERT INTO featured_avatar (release_group, avatar_hash, log_id) VALUES ($1, $2, NULL)
                     ON CONFLICT (singleton) DO UPDATE SET release_group = $1, avatar_hash = $2, log_id = NULL",
                )
                .bind(release_group).bind(hash).execute(&self.0).await?;
            }
            None => { sqlx::query("DELETE FROM featured_avatar").execute(&self.0).await?; }
        }
        Ok(())
    }

    /// Currently active featured album with its log entry (if not blocked).
    pub async fn current_featured(&self) -> Result<Option<FeaturedEntry>> {
        Ok(sqlx::query_as(
            "SELECT fl.featured_at, fl.user_id, u.lb_name, COALESCE(u.private, false) AS private,
                    NULL::text AS member_name, fl.mode, fl.release_group, fl.album_name, fl.artist_name,
                    fl.artist_mbid, fl.cover_url, fa.avatar_hash, 1::bigint AS total
             FROM featured_avatar fa
             JOIN featured_log fl ON fl.id = fa.log_id
             LEFT JOIN users u ON u.id = fl.user_id
             WHERE fa.singleton
               AND NOT EXISTS (SELECT 1 FROM featured_block fb WHERE fb.release_group = fl.release_group)",
        )
        .fetch_optional(&self.0).await?)
    }

    /// Paginated featured history for a scope, newest first, excluding blocked release groups.
    /// Runs a single query with `count(*) OVER ()` on the common path; if `offset > 0` lands past a
    /// shrinking list, fetches the count once so the caller can clamp to the last page.
    pub async fn featured_log_page(&self, scope: FeaturedScope, limit: i64, offset: i64) -> Result<(Vec<FeaturedEntry>, i64)> {
        const COLS: &str = "fl.featured_at, fl.user_id, u.lb_name, COALESCE(u.private, false) AS private";
        const TAIL: &str = "fl.mode, fl.release_group, fl.album_name, fl.artist_name, fl.artist_mbid, fl.cover_url, NULL::text AS avatar_hash, count(*) OVER () AS total";
        const UNBLOCKED: &str = "NOT EXISTS (SELECT 1 FROM featured_block fb WHERE fb.release_group = fl.release_group)";
        let (member_col, from_where, bind_key) = match scope {
            FeaturedScope::Global => (
                "NULL::text",
                format!("FROM featured_log fl LEFT JOIN users u ON u.id = fl.user_id WHERE {UNBLOCKED}"),
                None,
            ),
            FeaturedScope::User(uid) => (
                "NULL::text",
                format!("FROM featured_log fl LEFT JOIN users u ON u.id = fl.user_id WHERE fl.user_id = $3 AND {UNBLOCKED}"),
                Some(uid as i64),
            ),
            FeaturedScope::Guild(guild) => (
                "gm.name",
                format!(
                    "FROM featured_log fl
                     JOIN guild_members gm ON gm.guild_hash = $3 AND gm.user_id = fl.user_id
                     LEFT JOIN users u ON u.id = fl.user_id
                     WHERE NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $3 AND gb.user_id = gm.user_id)
                       AND {UNBLOCKED}"
                ),
                Some(self.1.id(guild)),
            ),
        };
        let sql = format!("SELECT {COLS}, {member_col} AS member_name, {TAIL} {from_where} ORDER BY fl.featured_at DESC, fl.id DESC LIMIT $1 OFFSET $2");
        let q = sqlx::query_as::<_, FeaturedEntry>(AssertSqlSafe(sql)).bind(limit).bind(offset);
        let rows = match (scope, bind_key) {
            (FeaturedScope::User(uid), _) => q.bind(uid).fetch_all(&self.0).await?,
            (FeaturedScope::Guild(_), Some(gh)) => q.bind(gh).fetch_all(&self.0).await?,
            _ => q.fetch_all(&self.0).await?,
        };
        if let Some(total) = rows.first().map(|r| r.total) {
            return Ok((rows, total));
        }
        if offset == 0 {
            return Ok((rows, 0));
        }
        let count_sql = format!("SELECT count(*) {}", from_where.replace("$3", "$1"));
        let cq = sqlx::query_scalar::<_, i64>(AssertSqlSafe(count_sql));
        let total = match (scope, bind_key) {
            (FeaturedScope::User(uid), _) => cq.bind(uid).fetch_one(&self.0).await?,
            (FeaturedScope::Guild(_), Some(gh)) => cq.bind(gh).fetch_one(&self.0).await?,
            _ => cq.fetch_one(&self.0).await?,
        };
        Ok((rows, total))
    }

    /// Number of times a user has been featured (non-blocked entries), for `/profile`.
    pub async fn user_featured_count(&self, user_id: i32) -> Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT count(*) FROM featured_log fl
             WHERE fl.user_id = $1
               AND NOT EXISTS (SELECT 1 FROM featured_block fb WHERE fb.release_group = fl.release_group)",
        )
        .bind(user_id).fetch_one(&self.0).await?)
    }

    /// Display name of a member in a server only if they are not blocked/self-blocked there.
    pub async fn visible_member_name(&self, guild: i64, user_id: i32) -> Result<Option<String>> {
        let gh = self.1.id(guild);
        Ok(sqlx::query_scalar(
            "SELECT gm.name FROM guild_members gm
             WHERE gm.guild_hash = $1 AND gm.user_id = $2
               AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)",
        )
        .bind(gh).bind(user_id).fetch_optional(&self.0).await?)
    }

    pub async fn block_featured(&self, release_group: &str) -> Result<()> {
        sqlx::query("INSERT INTO featured_block VALUES ($1) ON CONFLICT DO NOTHING").bind(release_group).execute(&self.0).await?;
        Ok(())
    }

    pub async fn toggle_private(&self, id: i32) -> Result<bool> {
        Ok(sqlx::query_scalar("UPDATE users SET private = NOT private WHERE id = $1 RETURNING private")
            .bind(id).fetch_one(&self.0).await?)
    }

    pub async fn is_private(&self, id: i32) -> Result<bool> {
        Ok(sqlx::query_scalar("SELECT private FROM users WHERE id = $1").bind(id).fetch_one(&self.0).await?)
    }

    pub async fn set_private(&self, id: i32, private: bool) -> Result<bool> {
        Ok(sqlx::query_scalar("UPDATE users SET private = $2 WHERE id = $1 RETURNING private")
            .bind(id).bind(private).fetch_one(&self.0).await?)
    }

    /// Saves or renews the encrypted ListenBrainz token for an already-linked account without resetting
    /// `indexed` or listening history. Returns `Ok(None)` if the user is not linked to `lb_name`.
    pub async fn save_user_token(&self, discord_id: i64, lb_name: &str, token: &str) -> Result<Option<User>> {
        let hash = self.1.id(discord_id);
        let encrypted = self.1.encrypt_for_user(token, discord_id, hash, lb_name);
        Ok(sqlx::query_as(
            "UPDATE users SET lb_name = $2, lb_token = $3, keep_token = TRUE
             WHERE discord_hash = $1 AND lower(lb_name) = lower($2)
             RETURNING *",
        )
        .bind(hash)
        .bind(lb_name)
        .bind(&encrypted)
        .fetch_optional(&self.0)
        .await?)
    }

    /// Drops the user's stored LB token while keeping their account and listening history.
    /// When `defer` is true (an import is in flight), clears `keep_token` so the import drops it when it ends.
    pub async fn clear_stored_token(&self, user_id: i32, defer: bool) -> Result<bool> {
        let rows = if defer {
            sqlx::query("UPDATE users SET keep_token = FALSE WHERE id = $1 AND keep_token")
                .bind(user_id).execute(&self.0).await?.rows_affected()
        } else {
            sqlx::query("UPDATE users SET lb_token = NULL, keep_token = FALSE WHERE id = $1 AND (lb_token IS NOT NULL OR keep_token)")
                .bind(user_id).execute(&self.0).await?.rows_affected()
        };
        Ok(rows > 0)
    }

    /// Drops the user's stored LB token only if the stored ciphertext still equals `expected_encrypted`,
    /// so a delayed 401 for an older token cannot wipe a newly saved or re-linked token.
    pub async fn clear_stored_token_if_matches(&self, user_id: i32, expected_encrypted: &[u8], defer: bool) -> Result<bool> {
        let rows = if defer {
            sqlx::query("UPDATE users SET keep_token = FALSE WHERE id = $1 AND lb_token = $2 AND keep_token")
                .bind(user_id).bind(expected_encrypted).execute(&self.0).await?.rows_affected()
        } else {
            sqlx::query("UPDATE users SET lb_token = NULL, keep_token = FALSE WHERE id = $1 AND lb_token = $2")
                .bind(user_id).bind(expected_encrypted).execute(&self.0).await?.rows_affected()
        };
        Ok(rows > 0)
    }

    /// Deletes a token whose `keep_token` was cleared while an import was using it.
    pub async fn drop_unkept_token(&self, user_id: i32) -> Result<()> {
        sqlx::query("UPDATE users SET lb_token = NULL WHERE id = $1 AND NOT keep_token AND lb_token IS NOT NULL")
            .bind(user_id).execute(&self.0).await?;
        Ok(())
    }

    /// Turns names into ids and inserts the missing ones. The result is in the same order as `listens`.
    pub async fn intern(&self, listens: &[Listen]) -> Result<Vec<Entry>> {
        let mut artist_names: Vec<&str> = listens.iter()
            .flat_map(|l| std::iter::once(&l.track_metadata.artist_name).chain(l.track_metadata.credits.iter().map(|c| &c.0)))
            .map(String::as_str).collect();
        artist_names.sort_unstable();
        artist_names.dedup();
        let mut service_names: Vec<&str> = listens.iter()
            .filter_map(|l| l.track_metadata.service.as_deref())
            .filter(|s| !s.is_empty())
            .collect();
        service_names.sort_unstable();
        service_names.dedup();

        let (artists, services) = tokio::try_join!(
            async {
                sqlx::query(
                    "INSERT INTO artists (name)
                     SELECT DISTINCT ON (lower(x)) x FROM unnest($1::text[]) x
                     WHERE NOT EXISTS (SELECT 1 FROM artists a WHERE a.base_id IS NULL AND lower(a.name) = lower(x))
                     ORDER BY lower(x), x ON CONFLICT DO NOTHING",
                )
                .bind(&artist_names).execute(&self.0).await?;
                let rows: Vec<(String, i32)> = sqlx::query_as(
                    "SELECT x, a.id FROM unnest($1::text[]) x JOIN artists a ON a.base_id IS NULL AND lower(a.name) = lower(x)",
                )
                .bind(&artist_names).fetch_all(&self.0).await?;
                Ok::<foldhash::HashMap<String, i32>, anyhow::Error>(rows.into_iter().collect())
            },
            async {
                if service_names.is_empty() {
                    return Ok(foldhash::HashMap::default());
                }
                sqlx::query(
                    "INSERT INTO services (name)
                     SELECT DISTINCT ON (lower(x)) x FROM unnest($1::text[]) x
                     WHERE NOT EXISTS (SELECT 1 FROM services s WHERE lower(s.name) = lower(x))
                     ORDER BY lower(x), x ON CONFLICT DO NOTHING",
                )
                .bind(&service_names).execute(&self.0).await?;
                let rows: Vec<(String, i32)> = sqlx::query_as(
                    "SELECT x, s.id FROM unnest($1::text[]) x JOIN services s ON lower(s.name) = lower(x)",
                )
                .bind(&service_names).fetch_all(&self.0).await?;
                Ok::<foldhash::HashMap<String, i32>, anyhow::Error>(rows.into_iter().collect())
            },
        )?;

        let artist_of = |l: &Listen| artists[&l.track_metadata.artist_name];
        let (albums, tracks) = tokio::try_join!(
            self.intern_child("albums", listens.iter().filter_map(|l| {
                l.track_metadata.release_name.as_deref().filter(|n| !n.trim().is_empty()).map(|n| (artist_of(l), n))
            })),
            self.intern_child("tracks", listens.iter().map(|l| (artist_of(l), l.track_metadata.track_name.as_str()))),
        )?;
        // The ids are extras that a lookup fills in later; a failure here (a deadlock with another user's index
        // writing the same rows) must not fail the download.
        let (mapping_res, hints_res) = tokio::join!(
            self.save_mapping(listens, &artists, &tracks),
            self.save_album_hints(listens, &artists, &albums),
        );
        if let Err(e) = mapping_res {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "storing mapping ids failed");
        }
        if let Err(e) = hints_res {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "storing album hints failed");
        }

        let mut artist_mbids: Vec<(i32, &str)> = Vec::new();
        for l in listens {
            let m = &l.track_metadata;
            artist_mbids.extend(m.artist_mbid.as_deref().map(|mbid| (artist_of(l), mbid)));
            artist_mbids.extend(m.credits.iter().filter_map(|(name, mbid)| Some((artists[name], mbid.as_deref()?))));
        }
        let artist_ids = self.intern_identities("artists", artist_mbids.into_iter()).await?;
        let (_, track_ids) = tokio::try_join!(
            self.save_credits(listens, &artists, &artist_ids),
            self.intern_track_identities(listens.iter().filter_map(|l| {
                let m = &l.track_metadata;
                let base = nested_get(&tracks, artist_of(l), &m.track_name)?;
                m.recording_mbid.as_deref().map(|mbid| (base, mbid, m.length_ms))
            })),
        )?;

        Ok(listens
            .iter()
            .map(|l| {
                let a = artist_of(l);
                let m = &l.track_metadata;
                let identity = |ids: &NestedIdMap, base, mbid: &Option<String>| {
                    mbid.as_deref().and_then(|mbid| nested_get(ids, base, mbid)).unwrap_or(0)
                };
                let track = nested_get(&tracks, a, &m.track_name).expect("interned track");
                Entry {
                    ts: l.listened_at as i64,
                    uncounted: m.skipped().then_some(history::Uncounted::Skip),
                    started_before: m.start_offset().clamp(0, u16::MAX.into()) as u16,
                    // Last.fm counts a play after half the track or 4 minutes, so a replay can start that soon.
                    half_length: m.length_ms.map_or(0, |ms| (ms / 2000).clamp(0, 240) as u8),
                    service: m.service.as_deref().and_then(|s| services.get(s).copied()).unwrap_or(0),
                    heard: m.heard,
                    track,
                    album: m.release_name.as_deref().and_then(|n| nested_get(&albums, a, n)).unwrap_or(0),
                    recording: identity(&track_ids, track, &m.recording_mbid),
                    artist: identity(&artist_ids, a, &m.artist_mbid),
                    source: l.recording_msid.as_deref().filter(|s| !s.is_empty()).map_or(0, |msid| {
                        u64::from_le_bytes(blake3::hash(msid.as_bytes()).as_bytes()[..8].try_into().unwrap()).max(1)
                    }),
                }
            })
            .collect())
    }

    /// Resolves interned listening service IDs (`Entry::service`) to their display names.
    pub async fn service_names(&self, ids: &[i32]) -> Result<HashMap<i32, String>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        Ok(sqlx::query_as("SELECT id, name FROM services WHERE id = ANY($1)")
            .bind(ids).fetch_all(&self.0).await?.into_iter().collect())
    }

    /// The other artists credited on each recording (see migration 0016). A credit's exact identity is filled in by
    /// the first listen that names one. A listen without a recording id has no place to keep its credits.
    async fn save_credits(&self, listens: &[Listen], artists: &foldhash::HashMap<String, i32>, identities: &NestedIdMap) -> Result<()> {
        // Sorted, so concurrent writers lock rows in the same order.
        let mut rows: std::collections::BTreeMap<(&str, i32), Option<i32>> = Default::default();
        for l in listens {
            let m = &l.track_metadata;
            let Some(recording) = m.recording_mbid.as_deref() else { continue };
            let main = artists[&m.artist_name];
            for (name, mbid) in &m.credits {
                let artist = artists[name];
                if artist == main { continue; }
                let identity = mbid.as_deref().and_then(|mbid| nested_get(identities, artist, mbid));
                let row = rows.entry((recording, artist)).or_default();
                *row = row.or(identity);
            }
        }
        if rows.is_empty() {
            return Ok(());
        }
        let (keys, identity): (Vec<(&str, i32)>, Vec<Option<i32>>) = rows.into_iter().unzip();
        let (recording, artist): (Vec<&str>, Vec<i32>) = keys.into_iter().unzip();
        sqlx::query(
            "INSERT INTO track_credits (recording, artist_id, identity_id)
             SELECT r::uuid, a, i FROM unnest($1::text[], $2::int[], $3::int[]) x(r, a, i)
             ON CONFLICT (recording, artist_id) DO UPDATE SET identity_id = EXCLUDED.identity_id
             WHERE track_credits.identity_id IS NULL AND EXCLUDED.identity_id IS NOT NULL",
        )
        .bind(&recording).bind(&artist).bind(&identity).execute(&self.0).await?;
        Ok(())
    }

    /// The other artists credited on each recording identity (`Entry::recording`): (base artist, exact identity or
    /// the base artist again). The artist the recording's track is filed under is left out.
    pub async fn track_credits(&self, recordings: &[i32]) -> Result<HashMap<i32, Vec<(i32, i32)>>> {
        let rows: Vec<(i32, i32, i32)> = sqlx::query_as(
            "SELECT r.id, c.artist_id, coalesce(c.identity_id, c.artist_id)
             FROM tracks r JOIN track_credits c ON c.recording = r.mbid
             WHERE r.id = ANY($1) AND r.base_id IS NOT NULL AND r.artist_id <> c.artist_id ORDER BY r.id, c.artist_id",
        ).bind(recordings).fetch_all(&self.0).await?;
        let mut out: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
        for (recording, artist, identity) in rows {
            out.entry(recording).or_default().push((artist, identity));
        }
        Ok(out)
    }

    async fn intern_identities<'a>(
        &self, table: &str, pairs: impl Iterator<Item = (i32, &'a str)>,
    ) -> Result<NestedIdMap> {
        let mut sorted: Vec<(i32, &str)> = pairs.collect();
        if sorted.is_empty() {
            return Ok(NestedIdMap::default());
        }
        sorted.sort_unstable();
        sorted.dedup();
        let (ids, mbids): (Vec<_>, Vec<_>) = sorted.into_iter().unzip();
        let extra = if table == "tracks" { ", artist_id" } else { "" };
        let select_extra = if table == "tracks" { ", t.artist_id" } else { "" };
        sqlx::query(AssertSqlSafe(format!(
            "INSERT INTO {table} (base_id, mbid, name{extra})
             SELECT x.id, x.mbid::uuid, t.name{select_extra}
             FROM unnest($1::int[], $2::text[]) x(id, mbid) JOIN {table} t ON t.id = x.id
             WHERE NOT EXISTS (SELECT 1 FROM {table} v WHERE v.base_id = x.id AND v.mbid = x.mbid::uuid)
             ORDER BY x.id, x.mbid ON CONFLICT DO NOTHING"
        ))).bind(&ids).bind(&mbids).execute(&self.0).await?;
        let rows: Vec<(i32, String, i32)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT t.base_id, t.mbid::text, t.id FROM unnest($1::int[], $2::text[]) x(id, mbid)
             JOIN {table} t ON t.base_id = x.id AND t.mbid = x.mbid::uuid"
        ))).bind(&ids).bind(&mbids).fetch_all(&self.0).await?;
        Ok(to_nested(rows))
    }

    /// Interns recording identities (`tracks` rows with `base_id IS NOT NULL`), storing `length_ms` on insert so
    /// new recordings never need a follow-up UPDATE, and only updating pre-existing rows whose `length_ms` is unset.
    async fn intern_track_identities<'a>(
        &self, triples: impl Iterator<Item = (i32, &'a str, Option<i32>)>,
    ) -> Result<NestedIdMap> {
        let mut map: std::collections::BTreeMap<(i32, &str), Option<i32>> = Default::default();
        for (base, mbid, len) in triples {
            let entry = map.entry((base, mbid)).or_insert(None);
            if entry.is_none() && len.is_some() {
                *entry = len;
            }
        }
        if map.is_empty() {
            return Ok(NestedIdMap::default());
        }
        let mut ids = Vec::with_capacity(map.len());
        let mut mbids = Vec::with_capacity(map.len());
        let mut lengths = Vec::with_capacity(map.len());
        for ((id, mbid), len) in &map {
            ids.push(*id);
            mbids.push(*mbid);
            lengths.push(*len);
        }
        sqlx::query(
            "INSERT INTO tracks (base_id, mbid, name, artist_id, length_ms)
             SELECT x.id, x.mbid::uuid, t.name, t.artist_id, x.len
             FROM unnest($1::int[], $2::text[], $3::int[]) x(id, mbid, len) JOIN tracks t ON t.id = x.id
             WHERE NOT EXISTS (SELECT 1 FROM tracks v WHERE v.base_id = x.id AND v.mbid = x.mbid::uuid)
             ORDER BY x.id, x.mbid ON CONFLICT DO NOTHING",
        ).bind(&ids).bind(&mbids).bind(&lengths).execute(&self.0).await?;
        let rows: Vec<(i32, String, i32, i32)> = sqlx::query_as(
            "SELECT t.base_id, t.mbid::text, t.id, coalesce(t.length_ms, 0)
             FROM unnest($1::int[], $2::text[]) x(id, mbid)
             JOIN tracks t ON t.base_id = x.id AND t.mbid = x.mbid::uuid",
        ).bind(&ids).bind(&mbids).fetch_all(&self.0).await?;
        let mut missing_lens: Vec<(i32, i32)> = Vec::new();
        let mut out = NestedIdMap::default();
        for (base, mbid, id, cur_len) in rows {
            if cur_len == 0
                && let Some(Some(len)) = map.get(&(base, mbid.as_str()))
                && *len > 0
            {
                missing_lens.push((id, *len));
            }
            out.entry(base).or_default().insert(mbid, id);
        }
        if !missing_lens.is_empty() {
            missing_lens.sort_unstable_by_key(|(id, _)| *id);
            let (missing_len_ids, missing_len_vals): (Vec<i32>, Vec<i32>) = missing_lens.into_iter().unzip();
            sqlx::query(
                "UPDATE tracks t SET length_ms = x.len
                 FROM unnest($1::int[], $2::int[]) x(id, len)
                 WHERE t.id = x.id AND coalesce(t.length_ms, 0) = 0",
            ).bind(&missing_len_ids).bind(&missing_len_vals).execute(&self.0).await?;
        }
        Ok(out)
    }

    /// MusicBrainz ids and lengths that came with the listens. Authoritative LB `mbid_mapping` ids
    /// supersede earlier fuzzy lookup ids (and reset cached facts when the recording id changes).
    async fn save_mapping(&self, listens: &[Listen], artists: &foldhash::HashMap<String, i32>, tracks: &NestedIdMap) -> Result<()> {
        // Sorted, so concurrent writers lock rows in the same order.
        // Value: (mbid, authoritative_from_lb_mapping)
        let mut artist_ids: std::collections::BTreeMap<i32, (&str, bool)> = Default::default();
        // Value: (mbid, authoritative_from_lb_mapping, length_ms)
        let mut track_rows: std::collections::BTreeMap<i32, (Option<&str>, bool, Option<i32>)> = Default::default();
        for l in listens {
            let m = &l.track_metadata;
            let a = artists[&m.artist_name];
            if let Some(mbid) = &m.artist_mbid {
                artist_ids
                    .entry(a)
                    .and_modify(|e| {
                        if m.artist_mbid_mapped && !e.1 {
                            *e = (mbid.as_str(), true);
                        }
                    })
                    .or_insert((mbid.as_str(), m.artist_mbid_mapped));
            }
            for (name, mbid) in &m.credits {
                if let Some(mbid) = mbid {
                    // Credited artist MBIDs only come from LB's mapping (names.rs:100).
                    artist_ids.insert(artists[name], (mbid.as_str(), true));
                }
            }
            if m.recording_mbid.is_some() || m.length_ms.is_some() {
                let row = track_rows.entry(nested_get(tracks, a, &m.track_name).expect("interned track")).or_default();
                if let Some(mbid) = m.recording_mbid.as_deref()
                    && (row.0.is_none() || (m.recording_mbid_mapped && !row.1))
                {
                    row.0 = Some(mbid);
                    row.1 = m.recording_mbid_mapped;
                }
                row.2 = row.2.or(m.length_ms);
            }
        }
        let artist_fut = async {
            if artist_ids.is_empty() {
                return Ok::<(), sqlx::Error>(());
            }
            let ids: Vec<i32> = artist_ids.keys().copied().collect();
            let mbids: Vec<&str> = ids.iter().map(|i| artist_ids[i].0).collect();
            let mapped: Vec<bool> = ids.iter().map(|i| artist_ids[i].1).collect();
            sqlx::query(
                "UPDATE artists a SET mbid = x.m::uuid, mbid_fuzzy = NOT x.mapped
                 FROM unnest($1::int[], $2::text[], $3::boolean[]) x(id, m, mapped)
                 WHERE a.id = x.id AND (a.mbid IS NULL OR (a.mbid_fuzzy AND x.mapped))",
            )
            .bind(&ids).bind(&mbids).bind(&mapped).execute(&self.0).await?;
            Ok(())
        };
        let track_fut = async {
            if track_rows.is_empty() {
                return Ok::<(), sqlx::Error>(());
            }
            let ids: Vec<i32> = track_rows.keys().copied().collect();
            let mbids: Vec<Option<&str>> = ids.iter().map(|i| track_rows[i].0).collect();
            let mapped: Vec<bool> = ids.iter().map(|i| track_rows[i].1).collect();
            let lengths: Vec<Option<i32>> = ids.iter().map(|i| track_rows[i].2).collect();
            sqlx::query(
                "UPDATE tracks t SET
                     mbid = CASE WHEN x.m IS NOT NULL AND (t.mbid IS NULL OR (t.mbid_fuzzy AND x.mapped)) THEN x.m::uuid ELSE t.mbid END,
                     mbid_fuzzy = CASE WHEN x.m IS NOT NULL AND (t.mbid IS NULL OR (t.mbid_fuzzy AND x.mapped)) THEN NOT x.mapped ELSE t.mbid_fuzzy END,
                     released = CASE WHEN x.m IS NOT NULL AND (t.mbid IS NULL OR (t.mbid_fuzzy AND x.mapped AND t.mbid IS DISTINCT FROM x.m::uuid)) THEN NULL ELSE t.released END,
                     facts_retry_after = CASE WHEN x.m IS NOT NULL AND t.mbid_fuzzy AND x.mapped AND t.mbid IS DISTINCT FROM x.m::uuid THEN NULL ELSE t.facts_retry_after END,
                     length_ms = CASE WHEN coalesce(t.length_ms, 0) = 0 THEN coalesce(x.l, t.length_ms) ELSE t.length_ms END
                 FROM unnest($1::int[], $2::text[], $3::boolean[], $4::int[]) x(id, m, mapped, l)
                 WHERE t.id = x.id AND (
                     (x.m IS NOT NULL AND (t.mbid IS NULL OR (t.mbid_fuzzy AND x.mapped)))
                     OR (coalesce(t.length_ms, 0) = 0 AND x.l IS NOT NULL)
                 )",
            )
            .bind(&ids).bind(&mbids).bind(&mapped).bind(&lengths).execute(&self.0).await?;
            Ok(())
        };
        tokio::try_join!(artist_fut, track_fut)?;
        Ok(())
    }

    /// What players said about each album (see migration 0014), kept from the first listen that said it.
    async fn save_album_hints(
        &self, listens: &[Listen], artists: &foldhash::HashMap<String, i32>, albums: &NestedIdMap,
    ) -> Result<()> {
        // Sorted, so concurrent writers lock rows in the same order.
        type Hints<'a> = (Option<&'a str>, Option<&'a str>, Option<&'a str>);
        let mut hints: std::collections::BTreeMap<i32, Hints> = Default::default();
        for l in listens {
            let m = &l.track_metadata;
            let Some(name) = m.release_name.as_deref() else { continue };
            let Some(album) = nested_get(albums, artists[&m.artist_name], name) else { continue };
            if m.release_group_mbid.is_none() && m.release_mbid.is_none() && m.spotify_album.is_none() {
                continue;
            }
            let row = hints.entry(album).or_default();
            row.0 = row.0.or(m.release_group_mbid.as_deref());
            row.1 = row.1.or(m.release_mbid.as_deref());
            row.2 = row.2.or(m.spotify_album.as_deref());
        }
        if hints.is_empty() {
            return Ok(());
        }
        let ids: Vec<i32> = hints.keys().copied().collect();
        let groups: Vec<Option<&str>> = hints.values().map(|h| h.0).collect();
        let releases: Vec<Option<&str>> = hints.values().map(|h| h.1).collect();
        let spotify: Vec<Option<&str>> = hints.values().map(|h| h.2).collect();
        sqlx::query(
            "UPDATE albums a SET mbid = coalesce(a.mbid, x.g::uuid), release_hint = coalesce(a.release_hint, x.r::uuid),
                 spotify_album = coalesce(a.spotify_album, x.s)
             FROM unnest($1::int[], $2::text[], $3::text[], $4::text[]) x(id, g, r, s)
             WHERE a.id = x.id AND ((a.mbid IS NULL AND x.g IS NOT NULL) OR (a.release_hint IS NULL AND x.r IS NOT NULL)
                 OR (a.spotify_album IS NULL AND x.s IS NOT NULL))",
        )
        .bind(&ids).bind(&groups).bind(&releases).bind(&spotify).execute(&self.0).await?;
        Ok(())
    }

    /// The digital release chosen for an album, if any yet.
    pub async fn album_release(&self, album: i32) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT release::text FROM albums WHERE id = $1").bind(album).fetch_optional(&self.0).await?.flatten())
    }

    /// Claims the album's release lookup: its hints when it has some, no release yet and no lookup in the last day.
    /// The claim is the check time, so concurrent cards start one lookup.
    pub async fn claim_album_release(&self, album: i32) -> Result<Option<AlbumRelease>> {
        Ok(sqlx::query_as(
            "UPDATE albums SET release_checked = now()
             WHERE id = $1 AND release IS NULL AND (mbid IS NOT NULL OR release_hint IS NOT NULL OR spotify_album IS NOT NULL)
                 AND (release_checked IS NULL OR release_checked < now() - interval '1 day')
             RETURNING mbid::text AS group_mbid, release_hint::text, spotify_album",
        ).bind(album).fetch_optional(&self.0).await?)
    }

    /// Gives a claimed lookup back after an error (MusicBrainz busy), so the next card tries again.
    pub async fn release_album_claim(&self, album: i32) -> Result<()> {
        sqlx::query("UPDATE albums SET release_checked = NULL WHERE id = $1 AND release IS NULL").bind(album).execute(&self.0).await?;
        Ok(())
    }

    pub async fn set_album_release(&self, album: i32, release: &str) -> Result<()> {
        sqlx::query("UPDATE albums SET release = $2::uuid WHERE id = $1").bind(album).bind(release).execute(&self.0).await?;
        Ok(())
    }

    pub async fn set_album_cover_url(&self, album: i32, url: &str) -> Result<()> {
        sqlx::query("UPDATE albums SET cover_url = $2 WHERE id = $1 AND cover_url IS DISTINCT FROM $2")
            .bind(album).bind(url).execute(&self.0).await?;
        Ok(())
    }

    /// Per album: the digital release already chosen, the release group the player named,
    /// its Spotify album id, and any resolved fallback cover URL.
    pub async fn album_covers(&self, albums: &[i32]) -> Result<HashMap<i32, AlbumCover>> {
        type Row = (i32, Option<String>, Option<String>, Option<String>, Option<String>);
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT id, release::text, mbid::text, spotify_album, cover_url FROM albums
             WHERE id = ANY($1)
               AND (release IS NOT NULL OR mbid IS NOT NULL OR spotify_album IS NOT NULL OR cover_url IS NOT NULL)",
        ).bind(albums).fetch_all(&self.0).await?;
        Ok(rows.into_iter().map(|(id, release, group, spotify_album, cover_url)| {
            (id, AlbumCover { release, group, spotify_album, cover_url })
        }).collect())
    }

    /// Sets the MusicBrainz id of artists that have none (from fuzzy name lookups; can be superseded by LB `mbid_mapping`).
    pub async fn set_artist_mbids(&self, ids: &[i32], mbids: &[&str]) -> Result<()> {
        sqlx::query(
            "UPDATE artists a SET mbid = x.m::uuid, mbid_fuzzy = true FROM unnest($1::int[], $2::text[]) x(id, m) WHERE a.id = x.id AND a.mbid IS NULL",
        )
        .bind(ids).bind(mbids).execute(&self.0).await?;
        Ok(())
    }

    pub async fn artist_mbids(&self, ids: &[i32]) -> Result<HashMap<i32, String>> {
        Ok(sqlx::query_as("SELECT a.id, a.mbid::text FROM artists a WHERE a.id = ANY($1) AND a.mbid IS NOT NULL
             AND NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id)")
            .bind(ids).fetch_all(&self.0).await?.into_iter().collect())
    }

    /// Unambiguous artist MBID for an already-identified `(artist, track)` pair, including tracks with
    /// multiple recordings (remasters/edits) by the same unambiguous artist.
    pub async fn artist_mbid_for_track(&self, artist: &str, track: &str) -> Result<Option<String>> {
        let artist = crate::names::artist_key(artist);
        let track = crate::names::title_key(track);
        Ok(sqlx::query_scalar(
            "SELECT a.mbid::text
             FROM tracks t
             JOIN artists a ON a.id = t.artist_id
             WHERE a.base_id IS NULL AND t.base_id IS NULL
               AND lower(a.name) = lower($1) AND lower(t.name) = lower($2)
               AND a.mbid IS NOT NULL
               AND NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id)
               AND (t.mbid IS NOT NULL OR EXISTS (SELECT 1 FROM tracks v WHERE v.base_id = t.id))",
        )
        .bind(&artist)
        .bind(&track)
        .fetch_optional(&self.0)
        .await?)
    }

    pub async fn track_facts(&self, ids: &[i32]) -> Result<HashMap<i32, TrackFacts>> {
        type Row = (i32, Option<String>, Option<i32>, Option<i32>);
        let rows: Vec<Row> = sqlx::query_as("SELECT t.id,
                    CASE WHEN v.conflict THEN NULL ELSE t.mbid::text END,
                    CASE WHEN v.conflict THEN NULL ELSE t.length_ms END,
                    CASE WHEN v.conflict OR (t.mbid IS NULL AND t.lookup_retry_after > now()) THEN 0 ELSE t.released END
             FROM tracks t CROSS JOIN LATERAL (
                 SELECT (
                     EXISTS (SELECT 1 FROM tracks v WHERE v.base_id = t.id AND v.mbid <> t.mbid)
                     OR (t.mbid IS NULL AND (SELECT count(*) FROM tracks v WHERE v.base_id = t.id) > 1)
                 ) AS conflict
             ) v WHERE t.id = ANY($1)").bind(ids).fetch_all(&self.0).await?;
        Ok(rows.into_iter().map(|(id, mbid, length_ms, released)| (id, TrackFacts { mbid, length_ms, released })).collect())
    }

    pub async fn retry_track_lookups_later(&self, ids: &[i32]) -> Result<()> {
        sqlx::query("UPDATE tracks SET lookup_retry_after = now() + interval '1 day' WHERE id = ANY($1) AND mbid IS NULL")
            .bind(ids).execute(&self.0).await?;
        Ok(())
    }

    pub async fn due_track_facts(&self, ids: &[i32]) -> Result<HashSet<i32>> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        Ok(sqlx::query_scalar("SELECT id FROM tracks WHERE id = ANY($1)
             AND (released IS NULL OR released = 0 OR coalesce(length_ms, 0) = 0)
             AND (facts_retry_after IS NULL OR facts_retry_after <= now())")
            .bind(ids).fetch_all(&self.0).await?.into_iter().collect())
    }

    /// Record successful fuzzy name lookups and clear any previous retry delay.
    pub async fn set_track_mbids(&self, ids: &[i32], mbids: &[&str]) -> Result<()> {
        sqlx::query(
            "UPDATE tracks t SET mbid = x.m::uuid, mbid_fuzzy = true, released = NULL, lookup_retry_after = NULL, facts_retry_after = NULL
             FROM unnest($1::int[], $2::text[]) x(id, m) WHERE t.id = x.id AND t.mbid IS NULL",
        )
        .bind(ids).bind(mbids).execute(&self.0).await?;
        Ok(())
    }

    /// Facts read from MusicBrainz, for tracks that have none yet (a slower concurrent command doesn't overwrite).
    /// A known length from MusicBrainz replaces the player's.
    pub async fn set_track_facts(&self, ids: &[i32], facts: &[crate::lb::RecordingFacts]) -> Result<()> {
        let lengths: Vec<i32> = facts.iter().map(|f| f.length_ms).collect();
        let released: Vec<i32> = facts.iter().map(|f| f.released).collect();
        sqlx::query(
            "UPDATE tracks t SET released = CASE WHEN x.r > 0 THEN x.r ELSE coalesce(t.released, 0) END,
                 length_ms = CASE WHEN x.l > 0 THEN x.l ELSE coalesce(t.length_ms, 0) END,
                 facts_retry_after = now() + interval '1 day'
             FROM unnest($1::int[], $2::int[], $3::int[]) x(id, l, r) WHERE t.id = x.id
                 AND (t.facts_retry_after IS NULL OR t.facts_retry_after <= now())
                 AND (t.released IS NULL OR t.released = 0 OR coalesce(t.length_ms, 0) = 0)",
        )
        .bind(ids).bind(&lengths).bind(&released).execute(&self.0).await?;
        Ok(())
    }

    /// The most played track that fits the lookup contract for each eligible artist.
    pub async fn artist_lookup_tracks(&self, artists: &[i32]) -> Result<HashMap<i32, i32>> {
        Ok(sqlx::query_as(
            "SELECT DISTINCT ON (t.artist_id) t.artist_id, t.id FROM tracks t JOIN user_tracks c ON c.track_id = t.id
             JOIN artists a ON a.id = t.artist_id
             WHERE t.artist_id = ANY($1) AND t.base_id IS NULL AND a.mbid IS NULL AND
                 length(a.name) + length(t.name) <= $2 AND btrim(a.name) <> '' AND btrim(t.name) <> '' AND
                 (a.lookup_retry_after IS NULL OR a.lookup_retry_after <= now())
             GROUP BY t.artist_id, t.id ORDER BY t.artist_id, sum(c.plays) DESC, t.id",
        )
        .bind(artists).bind(crate::lb::MAX_LOOKUP_CHARS).fetch_all(&self.0).await?.into_iter().collect())
    }

    pub async fn retry_artist_lookups_later(&self, ids: &[i32]) -> Result<()> {
        sqlx::query("UPDATE artists SET lookup_retry_after = now() + interval '1 day'
                     WHERE id = ANY($1) AND mbid IS NULL")
            .bind(ids).execute(&self.0).await?;
        Ok(())
    }

    /// The server's most played artists, from the members' pre-resolved counters: (artist, plays).
    pub async fn server_artist_counts(&self, guild: i64) -> Result<Vec<(i32, i64)>> {
        Ok(sqlx::query_as(
            "WITH eligible AS MATERIALIZED (
                 SELECT gm.user_id FROM ranked_members gm
                 WHERE gm.guild_hash = $1
                   AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
             )
             SELECT min(c.artist_id), sum(c.plays)::bigint
             FROM eligible e
             JOIN user_resolved_artists c ON c.user_id = e.user_id
             GROUP BY c.mbid, CASE WHEN c.mbid IS NULL THEN c.artist_id END
             ORDER BY 2 DESC, 1",
        )
        .bind(self.1.id(guild)).fetch_all(&self.0).await?)
    }

    pub async fn set_tz(&self, user_id: i32, tz: Option<&str>) -> Result<()> {
        sqlx::query("UPDATE users SET tz = $2 WHERE id = $1").bind(user_id).bind(tz).execute(&self.0).await?;
        Ok(())
    }

    /// Only while the user is still on `lb_name`: a score computed before a switch of account is dropped.
    pub async fn set_obscurity(&self, user_id: i32, lb_name: &str, score: i16) -> Result<()> {
        sqlx::query("UPDATE users SET obscurity = $2 WHERE id = $1 AND lb_name = $3").bind(user_id).bind(score).bind(lb_name).execute(&self.0).await?;
        Ok(())
    }

    /// Server members who ran `,obscurity`, most underground first: (user id, name, score).
    pub async fn member_obscurity(&self, guild: i64) -> Result<Vec<(i32, String, i16)>> {
        Ok(sqlx::query_as(
            "SELECT u.id, gm.name, u.obscurity FROM ranked_members gm JOIN users u ON u.id = gm.user_id
             WHERE gm.guild_hash = $1 AND u.obscurity IS NOT NULL
               AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
             ORDER BY u.obscurity DESC, u.id",
        )
        .bind(self.1.id(guild)).fetch_all(&self.0).await?)
    }

    async fn intern_child<'a>(
        &self,
        table: &str,
        pairs: impl Iterator<Item = (i32, &'a str)>,
    ) -> Result<NestedIdMap> {
        let mut sorted: Vec<(i32, &str)> = pairs.collect();
        if sorted.is_empty() {
            return Ok(NestedIdMap::default());
        }
        sorted.sort_unstable();
        sorted.dedup();
        let (ids, names): (Vec<i32>, Vec<&str>) = sorted.into_iter().unzip();
        let base_only = if table == "tracks" { " AND t.base_id IS NULL" } else { "" };
        sqlx::query(AssertSqlSafe(format!(
            "INSERT INTO {table} (artist_id, name)
             SELECT DISTINCT ON (x.a, lower(x.n)) x.a, x.n FROM unnest($1::int[], $2::text[]) x(a, n)
             WHERE NOT EXISTS (SELECT 1 FROM {table} t WHERE t.artist_id = x.a AND lower(t.name) = lower(x.n){base_only})
             ORDER BY x.a, lower(x.n), x.n ON CONFLICT DO NOTHING"
        )))
        .bind(&ids).bind(&names).execute(&self.0).await?;
        let rows: Vec<(i32, String, i32)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT x.a, x.n, t.id FROM unnest($1::int[], $2::text[]) x(a, n)
             JOIN {table} t ON t.artist_id = x.a AND lower(t.name) = lower(x.n){base_only}"
        )))
        .bind(&ids).bind(&names).fetch_all(&self.0).await?;
        Ok(to_nested(rows))
    }

    pub async fn begin_export_request(&self, user_id: i32) -> Result<()> {
        sqlx::query("UPDATE users SET export_requested_at =
            coalesce(export_requested_at, extract(epoch FROM clock_timestamp())::bigint - 1)
            WHERE id = $1")
            .bind(user_id).execute(&self.0).await?;
        Ok(())
    }

    pub async fn set_export_id(&self, user_id: i32, export_id: Option<i64>) -> Result<()> {
        sqlx::query("UPDATE users SET export_id = $2, export_requested_at = NULL WHERE id = $1")
            .bind(user_id).bind(export_id).execute(&self.0).await?;
        Ok(())
    }

    pub async fn set_reexport_needed(&self, user_id: i32, needed: bool) -> Result<()> {
        sqlx::query("UPDATE users SET reexport_needed = $2 WHERE id = $1 AND reexport_needed IS DISTINCT FROM $2")
            .bind(user_id).bind(needed).execute(&self.0).await?;
        Ok(())
    }

    /// Include skipped and duplicate rows when comparing with the public API.
    pub async fn raw_since(&self, id: i32, from: i64) -> Result<Vec<Entry>> {
        let chunks: Vec<Vec<u8>> = sqlx::query_scalar(
            "SELECT data FROM history WHERE user_id = $1 AND (max_ts IS NULL OR max_ts >= $2) ORDER BY seq",
        ).bind(id).bind(from).fetch_all(&self.0).await?;
        tokio::task::spawn_blocking(move || {
            let mut rows = Vec::new();
            for chunk in chunks {
                rows.extend(history::decode(&chunk)?.into_iter().filter(|e| e.ts >= from));
            }
            Ok(rows)
        }).await?
    }

    pub async fn begin_import(&self, user_id: i32) -> Result<Tx<'static>> {
        let mut tx = self.0.begin().await?;
        // Membership writes only need a key-share lock. Import never changes the user key.
        sqlx::query("SELECT id FROM users WHERE id = $1 FOR NO KEY UPDATE").bind(user_id).fetch_one(&mut *tx).await?;
        clear_listening_data(&mut tx, user_id).await?;
        Ok(tx)
    }

    /// Appends a bounded page set, reconciling overlap with the last stored second.
    pub async fn append_listens(&self, user_id: i32, entries: Vec<Entry>) -> Result<usize> {
        let mut tx = self.0.begin().await?;
        sqlx::query("SELECT id FROM users WHERE id = $1 FOR NO KEY UPDATE").bind(user_id).fetch_one(&mut *tx).await?;
        let added = Self::write_listens(&mut tx, user_id, entries, true).await?;
        tx.commit().await?;
        Ok(added)
    }

    #[cfg(all(test, feature = "db-tests"))]
    pub async fn store(&self, user_id: i32, entries: Vec<Entry>, replace: bool) -> Result<()> {
        if replace {
            let mut tx = self.begin_import(user_id).await?;
            Self::write_listens(&mut tx, user_id, entries, false).await?;
            tx.commit().await?;
        } else {
            self.append_listens(user_id, entries).await?;
        }
        Ok(())
    }

    /// The caller holds the user's row lock. Export batches are ordered and already disjoint.
    pub async fn write_listens(tx: &mut Tx<'_>, user_id: i32, mut entries: Vec<Entry>, overlap: bool) -> Result<usize> {
        if entries.is_empty() {
            return Ok(0);
        }
        entries.sort_by_key(|e| e.ts);
        // Open the last chunk and write it back together with the new listens.
        let last: Option<(i32, Vec<u8>)> =
            sqlx::query_as("SELECT seq, data FROM history WHERE user_id = $1 ORDER BY seq DESC LIMIT 1")
                .bind(user_id).fetch_optional(&mut **tx).await?;
        let (seq, mut pending) = match last {
            Some((seq, data)) => (seq, history::decode(&data)?),
            None => (0, Vec::new()),
        };
        let newest_stored = pending.last().map_or(i64::MIN, |e| e.ts);
        if overlap {
            let mut edge = Vec::new();
            if entries[0].ts <= newest_stored {
                let mut previous = seq;
                let mut page = &pending;
                let mut older;
                loop {
                    edge.extend(page.iter().rev().take_while(|e| e.ts == newest_stored).copied());
                    if previous == 0 || page.first().is_none_or(|e| e.ts < newest_stored) {
                        break;
                    }
                    previous -= 1;
                    let data: Vec<u8> = sqlx::query_scalar("SELECT data FROM history WHERE user_id = $1 AND seq = $2")
                        .bind(user_id).bind(previous).fetch_one(&mut **tx).await?;
                    older = history::decode(&data)?;
                    page = &older;
                }
            }
            entries = reconcile_overlap(&edge, newest_stored, entries);
        } else {
            anyhow::ensure!(entries[0].ts >= newest_stored, "export listens are out of order");
        }
        if entries.is_empty() {
            return Ok(0);
        }
        // Dense imports can put multiple chunk boundaries inside the repeat window.
        let since = history::repeat_since(&entries);
        let mut earlier = Vec::new();
        if seq > 0 && pending.first().is_some_and(|first| first.ts >= since) {
            let chunks: Vec<Vec<u8>> = sqlx::query_scalar(
                "SELECT data FROM history WHERE user_id = $1 AND seq < $2 AND (max_ts IS NULL OR max_ts >= $3) ORDER BY seq",
            ).bind(user_id).bind(seq).bind(since).fetch_all(&mut **tx).await?;
            for chunk in chunks {
                earlier.extend(history::decode(&chunk)?);
            }
        }
        history::mark_repeats_against(&[&earlier, &pending], &mut entries);
        pending.extend_from_slice(&entries);
        let newest = pending.last().map_or(i64::MIN, |e| e.ts);
        trim_sources(&mut pending, newest);
        let parent = tracing::Span::current();
        let encoded: Vec<(Vec<u8>, Option<i64>)> = tokio::task::spawn_blocking(move || {
            let chunks = pending.len().div_ceil(CHUNK);
            let span = tracing::info_span!(
                parent: &parent, "history", label = "encode",
                chunks, entries = pending.len(),
                raw_bytes = tracing::field::Empty, compressed_bytes = tracing::field::Empty,
            );
            let _entered = span.enter();
            let (mut raw_bytes, mut compressed_bytes) = (0usize, 0usize);
            let out: Vec<_> = pending.chunks(CHUNK).map(|c| {
                let (data, raw) = history::encode_measured(c);
                raw_bytes += raw;
                compressed_bytes += data.len();
                (data, c.last().map(|e| e.ts))
            }).collect();
            span.record("raw_bytes", raw_bytes as u64);
            span.record("compressed_bytes", compressed_bytes as u64);
            out
        }).await?;
        for (batch, chunks) in encoded.chunks(32).enumerate() {
            let start = seq + (batch * 32) as i32;
            let (data, max_ts): (Vec<&[u8]>, Vec<Option<i64>>) = chunks.iter().map(|(d, m)| (d.as_slice(), *m)).unzip();
            sqlx::query("INSERT INTO history (user_id, seq, data, max_ts)
                         SELECT $1, $2 + ord::int - 1, data, max_ts FROM unnest($3::bytea[], $4::bigint[]) WITH ORDINALITY AS x(data, max_ts, ord)
                         ON CONFLICT (user_id, seq) DO UPDATE SET data = EXCLUDED.data, max_ts = EXCLUDED.max_ts")
                .bind(user_id).bind(start).bind(&data).bind(&max_ts).execute(&mut **tx).await?;
        }

        let mut tracks: foldhash::HashMap<i32, i32> = foldhash::HashMap::default();
        let mut albums: foldhash::HashMap<i32, i32> = foldhash::HashMap::default();
        let mut identities: foldhash::HashMap<i32, i32> = foldhash::HashMap::default();
        let mut recordings: foldhash::HashMap<i32, i32> = foldhash::HashMap::default();
        let (mut skipped, mut duplicates) = (0, 0);
        for e in &entries {
            match e.uncounted {
                Some(history::Uncounted::Skip) => { skipped += 1; continue; }
                Some(history::Uncounted::Duplicate) => { duplicates += 1; continue; }
                None => {}
            }
            if e.recording != 0 { *recordings.entry(e.recording).or_default() += 1; }
            *tracks.entry(e.track).or_default() += 1;
            if e.artist != 0 {
                *identities.entry(e.artist).or_default() += 1;
            }
            if e.album != 0 {
                *albums.entry(e.album).or_default() += 1;
            }
        }
        if !overlap {
            sqlx::query("SET LOCAL lbbot.defer_resolved = 'on'").execute(&mut **tx).await?;
        }
        if !tracks.is_empty() {
            bump(tx, "user_tracks", "track_id", user_id, &tracks).await?;
        }
        if !albums.is_empty() {
            bump(tx, "user_albums", "album_id", user_id, &albums).await?;
        }
        if !recordings.is_empty() {
            bump(tx, "user_recording_identities", "track_id", user_id, &recordings).await?;
        }
        if !identities.is_empty() {
            bump(tx, "user_artist_identities", "artist_id", user_id, &identities).await?;
        }
        if !tracks.is_empty() {
            let mut sorted_tracks: Vec<(i32, i32)> = tracks.into_iter().collect();
            sorted_tracks.sort_unstable_by_key(|(id, _)| *id);
            let (track_ids, track_plays): (Vec<i32>, Vec<i32>) = sorted_tracks.into_iter().unzip();
            sqlx::query(
                "INSERT INTO user_artists (artist_id, user_id, plays)
                 SELECT t.artist_id, $1, sum(x.p) FROM unnest($2::int[], $3::int[]) x(t, p) JOIN tracks t ON t.id = x.t
                 GROUP BY t.artist_id
                 ORDER BY t.artist_id
                 ON CONFLICT (artist_id, user_id) DO UPDATE SET plays = user_artists.plays + EXCLUDED.plays",
            )
            .bind(user_id).bind(&track_ids).bind(&track_plays).execute(&mut **tx).await?;
        }
        if !overlap {
            sqlx::query("SET LOCAL lbbot.defer_resolved = 'off'").execute(&mut **tx).await?;
            sqlx::query("SELECT refresh_user_resolved_artists_full($1)").bind(user_id).execute(&mut **tx).await?;
        }

        let newest = entries.last().map(|e| e.ts).unwrap_or(0);
        let counted = entries.len() as i32 - skipped - duplicates;
        sqlx::query("UPDATE users SET last_ts = greatest(last_ts, $2), listens = listens + $3, skipped = skipped + $4,
                duplicates = duplicates + $5, export_boundary_verified = export_boundary_verified AND last_ts >= $2 WHERE id = $1")
            .bind(user_id).bind(newest).bind(counted).bind(skipped).bind(duplicates).execute(&mut **tx).await?;
        Ok(counted as usize)
    }

    pub async fn complete_import(tx: &mut Tx<'_>, user_id: i32, verified_boundary: bool, history_version: i16) -> Result<()> {
        sqlx::query("UPDATE users SET indexed = true,
                            lb_token = CASE WHEN keep_token THEN lb_token ELSE NULL END,
                            export_id = NULL, export_requested_at = NULL, reexport_needed = false,
                            export_boundary_verified = $2, counting_version = $3, history_version = $4 WHERE id = $1")
            .bind(user_id).bind(verified_boundary).bind(COUNTING_VERSION).bind(history_version).execute(&mut **tx).await?;
        // Lock guilds in the same order for concurrent imports.
        let held: Vec<(i64, i32)> = sqlx::query_as(
            "SELECT guild_hash, artist_id FROM guild_crowns WHERE user_id = $1 ORDER BY guild_hash, artist_id",
        ).bind(user_id).fetch_all(&mut **tx).await?;
        for (guild, artist) in held {
            Self::reconcile_in_tx(tx, guild, artist, 2, None).await?;
        }
        Ok(())
    }

    /// Replaces the stored love/hate feedback with an export ZIP's, which holds all of it.
    pub async fn write_feedback(tx: &mut Tx<'_>, user_id: i32, feedback: &[(String, i16, i64)]) -> Result<()> {
        sqlx::query("DELETE FROM user_feedback WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
        if feedback.is_empty() {
            return Ok(());
        }
        let mut dedup: std::collections::BTreeMap<&str, (i16, i64)> = Default::default();
        for (rec, score, created) in feedback {
            dedup.entry(rec.as_str())
                .and_modify(|cur| if *created >= cur.1 { *cur = (*score, *created); })
                .or_insert((*score, *created));
        }
        let recs: Vec<&str> = dedup.keys().copied().collect();
        let scores: Vec<i16> = dedup.values().map(|v| v.0).collect();
        let created: Vec<i64> = dedup.values().map(|v| v.1).collect();
        sqlx::query(
            "INSERT INTO user_feedback (user_id, recording, score, created)
             SELECT $1, r::uuid, s, c FROM unnest($2::text[], $3::smallint[], $4::bigint[]) AS x(r, s, c)",
        )
        .bind(user_id).bind(&recs).bind(&scores).bind(&created).execute(&mut **tx).await?;
        Ok(())
    }

    /// Lowercased recording MBIDs explicitly hated (`score = -1`) by this user.
    pub async fn hated_recordings(&self, user_id: i32) -> Result<HashSet<String>> {
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT recording::text FROM user_feedback WHERE user_id = $1 AND score = -1",
        ).bind(user_id).fetch_all(&self.0).await?;
        Ok(rows.into_iter().map(|s| s.to_ascii_lowercase()).collect())
    }

    /// Keep different recordings of the same title separate, even across multiple spelling variants.
    pub async fn recording_context(&self, user: &User, ids: &[&str]) -> Result<HashMap<String, (i64, i16)>> {
        if ids.is_empty() { return Ok(HashMap::new()) }
        let rows: Vec<(String, i64, i16)> = sqlx::query_as(
            "WITH wanted AS (SELECT DISTINCT id::uuid AS mbid FROM unnest($2::text[]) AS x(id))
             SELECT w.mbid::text, coalesce(sum(p.plays), 0)::bigint, coalesce(f.score, 0)::smallint
             FROM wanted w JOIN users u ON u.id = $1 AND u.lb_name = $3
             LEFT JOIN tracks t ON t.mbid = w.mbid AND t.base_id IS NOT NULL
             LEFT JOIN user_recording_identities p ON p.track_id = t.id AND p.user_id = $1
             LEFT JOIN user_feedback f ON f.recording = w.mbid AND f.user_id = $1
             GROUP BY w.mbid, f.score",
        ).bind(user.id).bind(ids).bind(&user.lb_name).fetch_all(&self.0).await?;
        Ok(rows.into_iter().map(|(id, plays, score)| (id, (plays, score))).collect())
    }

    /// Stored feedback score (`1` = love, `-1` = hate) for one recording, if imported.
    pub async fn stored_feedback(&self, user_id: i32, recording_mbid: &str) -> Result<Option<i16>> {
        Ok(sqlx::query_scalar(
            "SELECT score FROM user_feedback WHERE user_id = $1 AND recording = $2::uuid",
        ).bind(user_id).bind(recording_mbid).fetch_optional(&self.0).await?)
    }

    /// Upserts (`1` = love, `-1` = hate) or removes (`0`) a single recording's feedback in the local cache,
    /// only while the user is still linked to `lb_name` (so a delayed write after an account switch is dropped).
    pub async fn set_feedback(&self, user_id: i32, lb_name: &str, recording_mbid: &str, score: i16, created: i64) -> Result<()> {
        if score == 0 {
            sqlx::query(
                "DELETE FROM user_feedback WHERE user_id = $1 AND recording = $2::uuid
                 AND EXISTS (SELECT 1 FROM users WHERE id = $1 AND lb_name = $3)",
            )
            .bind(user_id)
            .bind(recording_mbid)
            .bind(lb_name)
            .execute(&self.0)
            .await?;
        } else {
            sqlx::query(
                "INSERT INTO user_feedback (user_id, recording, score, created)
                 SELECT $1, $2::uuid, $3, $4 FROM users WHERE id = $1 AND lb_name = $5
                 ON CONFLICT (user_id, recording) DO UPDATE SET score = EXCLUDED.score, created = EXCLUDED.created",
            )
            .bind(user_id)
            .bind(recording_mbid)
            .bind(score)
            .bind(created)
            .bind(lb_name)
            .execute(&self.0)
            .await?;
        }
        Ok(())
    }

    #[cfg(all(test, feature = "db-tests"))]
    pub async fn finish_index(&self, user_id: i32) -> Result<()> {
        let mut tx = self.0.begin().await?;
        Self::complete_import(&mut tx, user_id, false, HISTORY_VERSION).await?;
        Ok(tx.commit().await?)
    }

    /// Artist id for `artist`; for an album or track, the id of the (artist, name) pair.
    /// A typed query is made canonical the same way as listens (see `lb::TrackMetadata`).
    pub async fn find(&self, kind: Kind, artist: &str, name: Option<&str>) -> Result<Option<(i32, String)>> {
        let artist = &crate::names::artist_key(artist);
        let name = name.map(|n| if matches!(kind, Kind::Album) { crate::names::album_key(n) } else { crate::names::title_key(n) });
        let name = name.as_deref();
        let row = match (kind, name) {
            (Kind::Artist, _) => {
                sqlx::query_as("SELECT id, name FROM artists WHERE base_id IS NULL AND lower(name) = lower($1)").bind(artist).fetch_optional(&self.0).await?
            }
            (Kind::Album | Kind::Track, Some(name)) => {
                let table = if matches!(kind, Kind::Album) { "albums" } else { "tracks" };
                let base_only = if kind == Kind::Track { " AND t.base_id IS NULL" } else { "" };
                sqlx::query_as(AssertSqlSafe(format!(
                    "SELECT t.id, a.name || ' - ' || t.name FROM {table} t JOIN artists a ON a.id = t.artist_id
                     WHERE a.base_id IS NULL AND lower(a.name) = lower($1) AND lower(t.name) = lower($2){base_only}"
                )))
                .bind(artist).bind(name).fetch_optional(&self.0).await?
            }
            _ => None,
        };
        Ok(row)
    }

    pub async fn history_identities(&self, kind: Kind, ids: &[i32]) -> Result<HashMap<i32, i32>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let sql = match kind {
            Kind::Artist => "SELECT v.id, CASE WHEN EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = v.base_id)
                     THEN v.id ELSE v.base_id END
                 FROM artists v WHERE v.id = ANY($1) AND v.base_id IS NOT NULL",
            // Different recordings of one artist's title (remasters, album vs single edits) are one track;
            // only keep recording identities separate when the artist name itself matches multiple artists.
            Kind::Track => concat!(
                "SELECT t.id, CASE WHEN ", ambiguous_track_artist!(), "
                     AND EXISTS (SELECT 1 FROM tracks other
                     WHERE (other.base_id = t.base_id OR other.id = t.base_id) AND other.mbid <> t.mbid)
                     THEN t.id ELSE t.base_id END
                 FROM tracks t WHERE t.id = ANY($1) AND t.base_id IS NOT NULL"
            ),
            Kind::Album => return Ok(HashMap::new()),
        };
        Ok(sqlx::query_as(sql).bind(ids).fetch_all(&self.0).await?.into_iter().collect())
    }

    pub async fn ambiguous_name(&self, kind: Kind, id: i32) -> Result<bool> {
        match kind {
            Kind::Album => Ok(false),
            Kind::Artist => Ok(sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM ambiguous_artists WHERE base_id = $1)",
            ).bind(id).fetch_one(&self.0).await?),
            Kind::Track => Ok(sqlx::query_scalar(concat!(
                "SELECT EXISTS (SELECT 1 FROM tracks t WHERE t.id = $1 AND ", ambiguous_track_artist!(), ")
                    AND (SELECT count(DISTINCT mbid) > 1 FROM tracks WHERE id = $1 OR base_id = $1)"
            )).bind(id).fetch_one(&self.0).await?),
        }
    }

    /// Use the playing listen's identity instead of combining known namesakes.
    pub async fn find_mapped(&self, kind: Kind, artist: &str, name: Option<&str>, mapping: &serde_json::Value) -> Result<IdentityMatch> {
        let Some((base, title)) = self.find(kind, artist, name).await? else { return Ok(IdentityMatch::Missing) };
        let artist_mbid = crate::names::uuid(&mapping["artist_mbids"][0])
            .or_else(|| crate::names::uuid(&mapping["artists"][0]["artist_mbid"]));
        let mbid = match kind {
            Kind::Artist => artist_mbid.clone(),
            Kind::Track => crate::names::uuid(&mapping["recording_mbid"]),
            Kind::Album => None,
        };
        let Some(mbid) = mbid else {
            return Ok(if self.ambiguous_name(kind, base).await? { IdentityMatch::Unresolved } else { IdentityMatch::Found(base, title) });
        };
        let table = if kind == Kind::Artist { "artists" } else { "tracks" };
        let exact: Option<i32> = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT id FROM {table} WHERE (base_id = $1 OR id = $1) AND mbid = $2::uuid ORDER BY (base_id IS NULL), id LIMIT 1"
        ))).bind(base).bind(&mbid).fetch_optional(&self.0).await?;
        let Some(exact) = exact else {
            // Another recording (remaster, single edit) of a track by the same unambiguous artist is still the same track.
            if kind == Kind::Track
                && let Some(artist_mbid) = artist_mbid.as_deref()
                && self.track_matches_unambiguous_artist(base, artist_mbid).await?
            {
                return Ok(IdentityMatch::Found(base, title));
            }
            return Ok(IdentityMatch::Unresolved);
        };
        let resolved = self.history_identities(kind, &[exact]).await?.get(&exact).copied().unwrap_or(exact);
        Ok(IdentityMatch::Found(resolved, title))
    }

    async fn track_matches_unambiguous_artist(&self, track_base_id: i32, artist_mbid: &str) -> Result<bool> {
        Ok(sqlx::query_scalar(concat!(
            "SELECT EXISTS (
                 SELECT 1 FROM tracks t
                 WHERE t.id = $1
                   AND NOT ", ambiguous_track_artist!(), "
                   AND EXISTS (SELECT 1 FROM artists a WHERE (a.id = t.artist_id OR a.base_id = t.artist_id) AND a.mbid = $2::uuid)
             )"
        )).bind(track_base_id).bind(artist_mbid).fetch_one(&self.0).await?)
    }

    /// The counter table of an album or track; an artist's plays are read through `artist_rows`.
    async fn selected_counter(&self, kind: Kind, id: i32) -> Result<(&'static str, &'static str)> {
        if kind == Kind::Track {
            let exact: bool = sqlx::query_scalar("SELECT base_id IS NOT NULL FROM tracks WHERE id = $1")
                .bind(id).fetch_optional(&self.0).await?.unwrap_or(false);
            if exact {
                return Ok(("user_recording_identities", "track_id"));
            }
        }
        Ok(counter_table(kind))
    }

    /// Distinct exact MusicBrainz identities (`base_id IS NOT NULL`) for an ambiguous artist or track name,
    /// scoped to WhoKnows visibility: (identity id, hint label, visible plays in the guild or bot-wide).
    /// Only child identity rows are returned because `who_knows_page` / `who_knows_and_reconcile_crown`
    /// only isolate exact identities on `base_id IS NOT NULL` rows.
    pub async fn namesake_candidates(&self, kind: Kind, base_id: i32, guild: Option<i64>) -> Result<Vec<(i32, String, i64)>> {
        let (table, counter, col, hint, group_extra) = match kind {
            Kind::Artist => ("artists", "artist_identity_plays", "artist_id", "left(c.mbid::text, 8)", ""),
            Kind::Track => (
                "tracks",
                "user_recording_identities",
                "track_id",
                "coalesce(CASE WHEN c.released > 0 THEN (c.released / 10000)::text END, left(c.mbid::text, 8))",
                ", c.released",
            ),
            Kind::Album => return Ok(Vec::new()),
        };
        let (vis_join, vis_where) = if guild.is_some() {
            (
                "JOIN ranked_members gm ON gm.user_id = p.user_id AND gm.guild_hash = $2",
                "AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $2 AND gb.user_id = gm.user_id)",
            )
        } else {
            ("JOIN ranked_users u ON u.id = p.user_id AND NOT u.private", "")
        };
        let sql = format!(
            "SELECT c.id,
                    {hint} AS hint,
                    sum(p.plays)::bigint AS plays
             FROM {table} c
             JOIN {counter} p ON p.{col} = c.id
             {vis_join}
             WHERE c.base_id = $1 AND c.mbid IS NOT NULL {vis_where}
             GROUP BY c.id, c.mbid{group_extra}
             HAVING sum(p.plays)::bigint > 0
             ORDER BY plays DESC, c.id LIMIT 25"
        );
        let q = sqlx::query_as(AssertSqlSafe(sql)).bind(base_id);
        let rows = match guild {
            Some(g) => q.bind(self.1.id(g)).fetch_all(&self.0).await?,
            None => q.fetch_all(&self.0).await?,
        };
        Ok(rows)
    }

    /// All artist IDs sharing the same unambiguous MusicBrainz ID (or just `[id]`), lowest first.
    pub async fn artist_alias_ids(&self, id: i32) -> Result<Vec<i32>> {
        Self::alias_ids(&mut *self.0.acquire().await?, id).await
    }

    async fn alias_ids(conn: &mut PgConnection, id: i32) -> Result<Vec<i32>> {
        let Some(mbid) = Self::artist_alias_mbid(&mut *conn, id).await? else {
            return Ok(vec![id]);
        };
        let ids: Vec<i32> = sqlx::query_scalar(
            "SELECT a.id FROM artists a
             WHERE a.mbid = $1::uuid
               AND (a.base_id IS NOT NULL OR NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id))
             ORDER BY a.id",
        ).bind(&mbid).fetch_all(conn).await?;
        Ok(if ids.is_empty() { vec![id] } else { ids })
    }

    /// Maps each unambiguous artist ID in `ids` to the canonical (lowest) artist ID sharing its MBID.
    pub async fn artist_canonical_ids(&self, ids: &[i32]) -> Result<HashMap<i32, i32>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows: Vec<(i32, i32)> = sqlx::query_as(
            "WITH input AS (
                 SELECT a.id, a.mbid
                 FROM artists a
                 WHERE a.id = ANY($1) AND a.mbid IS NOT NULL
                   AND (a.base_id IS NOT NULL OR NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id))
             ),
             canon AS (
                 SELECT o.mbid, min(o.id) AS canonical
                 FROM artists o
                 WHERE o.mbid IN (SELECT DISTINCT mbid FROM input)
                   AND (o.base_id IS NOT NULL OR NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = o.id))
                 GROUP BY o.mbid
             )
             SELECT i.id, c.canonical
             FROM input i
             JOIN canon c ON c.mbid = i.mbid",
        ).bind(ids).fetch_all(&self.0).await?;
        Ok(rows.into_iter().collect())
    }

    /// The unambiguous MusicBrainz ID for an artist row (either an exact identity or an unambiguous base artist).
    async fn artist_alias_mbid(db: impl sqlx::PgExecutor<'_>, id: i32) -> Result<Option<String>> {
        Ok(sqlx::query_scalar(
            "SELECT a.mbid::text FROM artists a
             WHERE a.id = $1 AND a.mbid IS NOT NULL
               AND (a.base_id IS NOT NULL OR NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id))",
        ).bind(id).fetch_optional(db).await?.flatten())
    }

    /// The rows an artist's plays are counted under: base artists with no other identity, and the exact identities
    /// whose base isn't one of them; all that share the artist's MBID, or just the artist itself.
    /// Read first so the counter views are filtered by id (`= ANY`): Postgres can't push a subquery filter into their
    /// GROUP BY and totals every artist instead (60x slower in prod).
    async fn artist_rows(conn: &mut PgConnection, id: i32) -> Result<ArtistRows> {
        if let Some(mbid) = Self::artist_alias_mbid(&mut *conn, id).await? {
            return Ok(sqlx::query_as(
                "WITH alias_bases AS (
                     SELECT a.id FROM artists a
                     WHERE a.base_id IS NULL AND a.mbid = $1::uuid
                       AND NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id)
                 ), alias_exact AS (
                     SELECT a.id FROM artists a
                     WHERE a.base_id IS NOT NULL AND a.mbid = $1::uuid
                       AND a.base_id NOT IN (SELECT id FROM alias_bases)
                 )
                 SELECT ARRAY(SELECT id FROM alias_bases), ARRAY(SELECT id FROM alias_exact)",
            ).bind(mbid).fetch_one(conn).await?);
        }
        let exact: bool = sqlx::query_scalar("SELECT base_id IS NOT NULL FROM artists WHERE id = $1")
            .bind(id).fetch_optional(conn).await?.unwrap_or(false);
        Ok(if exact { (Vec::new(), vec![id]) } else { (vec![id], Vec::new()) })
    }

    /// One page of listeners, most plays first: of a server, or bot-wide without private users. `counts` is the
    /// query for `(user_id, plays)`; it reads the ids as `$1` and `$2`.
    async fn listeners(
        db: impl sqlx::PgExecutor<'_>, counts: &str, ids: &ArtistRows, guild_hash: Option<i64>, offset: i64, limit: i64,
    ) -> Result<Vec<WkRow>> {
        let (name, from) = if guild_hash.is_some() {
            ("gm.name", "ranked_members gm ON gm.user_id = c.user_id AND gm.guild_hash = $3 JOIN users u ON u.id = c.user_id
              WHERE NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $3 AND gb.user_id = u.id)")
        } else {
            ("u.lb_name AS name", "ranked_users u ON u.id = c.user_id WHERE NOT u.private")
        };
        Ok(sqlx::query_as(AssertSqlSafe(format!(
            "WITH c AS ({counts})
             SELECT u.id AS user_id, {name}, u.lb_name, u.discord_hash, c.plays, count(*) OVER () AS listeners, sum(c.plays) OVER () AS total
             FROM c JOIN {from}
             ORDER BY c.plays DESC, u.id LIMIT $4 OFFSET $5"
        ))).bind(&ids.0).bind(&ids.1).bind(guild_hash).bind(limit).bind(offset).fetch_all(db).await?)
    }

    /// Server WhoKnows when `guild` is given, otherwise bot-wide (private users excluded).
    #[cfg(all(test, feature = "db-tests"))]
    pub async fn who_knows(&self, kind: Kind, id: i32, guild: Option<i64>) -> Result<Vec<WkRow>> {
        self.who_knows_page(kind, id, guild, 0, 15).await
    }

    /// Paginated WhoKnows; merges MBID aliases for artists and excludes server-blocked members in guilds.
    pub async fn who_knows_page(&self, kind: Kind, id: i32, guild: Option<i64>, offset: i64, limit: i64) -> Result<Vec<WkRow>> {
        let guild = guild.map(|g| self.1.id(g));
        if kind == Kind::Artist {
            let mut conn = self.0.acquire().await?;
            let ids = Self::artist_rows(&mut conn, id).await?;
            return Self::listeners(&mut *conn, ARTIST_COUNTS, &ids, guild, offset, limit).await;
        }
        let (table, col) = self.selected_counter(kind, id).await?;
        let counts = format!("SELECT user_id, plays FROM {table} WHERE {col} = ANY($1)");
        Self::listeners(&self.0, &counts, &(vec![id], Vec::new()), guild, offset, limit).await
    }

    /// Caller's own plays for WhoKnows, returning 0 when a server caller is blocked or not in the guild.
    pub async fn plays_in_scope(&self, kind: Kind, id: i32, user_id: i32, guild: Option<i64>, global: bool) -> Result<i32> {
        if let Some(guild) = guild {
            let gh = self.1.id(guild);
            let eligible: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM ranked_members gm WHERE gm.guild_hash = $1 AND gm.user_id = $2)
                    AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = $2)",
            )
            .bind(gh)
            .bind(user_id)
            .fetch_one(&self.0)
            .await?;
            if !eligible {
                return Ok(0);
            }
        }
        if global && !sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM ranked_users WHERE id = $1)")
            .bind(user_id).fetch_one(&self.0).await? {
            return Ok(0);
        }
        self.plays(kind, id, user_id, global).await
    }

    pub async fn plays(&self, kind: Kind, id: i32, user_id: i32, global: bool) -> Result<i32> {
        if kind == Kind::Artist {
            let mut conn = self.0.acquire().await?;
            let (bases, exact) = Self::artist_rows(&mut conn, id).await?;
            return Ok(sqlx::query_scalar(
                "SELECT coalesce(sum(x.plays), 0)::int FROM (
                     SELECT plays FROM artist_plays WHERE user_id = $3 AND artist_id = ANY($1)
                     UNION ALL
                     SELECT plays FROM artist_identity_plays WHERE user_id = $3 AND artist_id = ANY($2)
                 ) x JOIN users u ON u.id = $3 WHERE NOT $4 OR NOT u.private",
            ).bind(&bases).bind(&exact).bind(user_id).bind(global).fetch_optional(&mut *conn).await?.unwrap_or(0));
        }
        let (table, col) = self.selected_counter(kind, id).await?;
        Ok(sqlx::query_scalar(AssertSqlSafe(format!("SELECT c.plays FROM {table} c JOIN users u ON u.id = c.user_id WHERE c.{col} = $1 AND u.id = $2 AND (NOT $3 OR NOT u.private)")))
            .bind(id).bind(user_id).bind(global).fetch_optional(&self.0).await?.unwrap_or(0))
    }

    #[cfg(all(test, feature = "db-tests"))]
    async fn history(&self, user: &User, guild: Option<i64>) -> Result<Option<Vec<Entry>>> {
        Ok(self.history_since(user, guild, i64::MIN).await?.map(|(entries, _)| entries))
    }

    /// The selected listens and the account's total in the same database snapshot.
    pub async fn history_since(&self, user: &User, guild: Option<i64>, from: i64) -> Result<Option<(Vec<Entry>, i32)>> {
        use tracing::Instrument as _;
        let span = tracing::info_span!("phase", label = "history_load", windowed = from != i64::MIN);
        async {
            let guild = guild.map(|id| self.1.id(id));
            if from == i64::MIN {
                let rows = Self::history_chunks(&self.0, user, guild, None, None, None).await?;
                let Some(&(total, _, _)) = rows.first() else { return Ok(None) };
                let parent = tracing::Span::current();
                let entries = tokio::task::spawn_blocking(move || -> Result<Vec<Entry>> {
                    let span = tracing::info_span!(
                        parent: &parent, "history", label = "decode",
                        chunks = tracing::field::Empty, entries = tracing::field::Empty,
                        compressed_bytes = tracing::field::Empty, raw_bytes = tracing::field::Empty,
                    );
                    let _entered = span.enter();
                    let (mut chunks, mut compressed_bytes, mut raw_bytes) = (0usize, 0usize, 0usize);
                    let mut entries = Vec::with_capacity(rows.len() * CHUNK);
                    for (_, _, data) in rows.into_iter().rev() {
                        if let Some(data) = data {
                            chunks += 1;
                            compressed_bytes += data.len();
                            let (decoded, raw) = history::decode_measured(&data)?;
                            raw_bytes += raw;
                            entries.extend(decoded.into_iter().filter(Entry::counted));
                        }
                    }
                    span.record("chunks", chunks as u64);
                    span.record("entries", entries.len() as u64);
                    span.record("compressed_bytes", compressed_bytes as u64);
                    span.record("raw_bytes", raw_bytes as u64);
                    Ok(entries)
                }).await??;
                return Ok(Some((entries, total)));
            }

            const BATCH: i64 = 16;
            let mut tx = self.0.begin().await?;
            sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY").execute(&mut *tx).await?;
            let (mut total, mut before) = (None, None);
            let mut entries = Vec::new();
            loop {
                let rows = Self::history_chunks(&mut *tx, user, guild, before, Some(BATCH), Some(from)).await?;
                let count = rows.len();
                let parent = tracing::Span::current();
                let (batch_total, batch_entries, next_before, done) = tokio::task::spawn_blocking(move || -> Result<_> {
                    let span = tracing::info_span!(
                        parent: &parent, "history", label = "decode",
                        chunks = tracing::field::Empty, entries = tracing::field::Empty,
                        compressed_bytes = tracing::field::Empty, raw_bytes = tracing::field::Empty,
                    );
                    let _entered = span.enter();
                    let (mut chunks, mut compressed_bytes, mut raw_bytes) = (0usize, 0usize, 0usize);
                    let (mut t, mut b, mut done) = (None, None, false);
                    let mut out = Vec::new();
                    for (listens, seq, data) in rows {
                        t = Some(listens);
                        let (Some(seq), Some(data)) = (seq, data) else { done = true; break };
                        chunks += 1;
                        compressed_bytes += data.len();
                        let (chunk, raw) = history::decode_measured(&data)?;
                        raw_bytes += raw;
                        let first = chunk.partition_point(|entry| entry.ts < from);
                        out.extend(chunk[first..].iter().rev().filter(|e| e.counted()).copied());
                        if first > 0 || seq == 0 {
                            done = true;
                            break;
                        }
                        b = Some(seq);
                    }
                    span.record("chunks", chunks as u64);
                    span.record("entries", out.len() as u64);
                    span.record("compressed_bytes", compressed_bytes as u64);
                    span.record("raw_bytes", raw_bytes as u64);
                    Ok((t, out, b, done))
                }).await??;
                if let Some(t) = batch_total {
                    total = Some(t);
                }
                entries.extend(batch_entries);
                if done || count < BATCH as usize {
                    break;
                }
                before = next_before;
            }
            tx.commit().await?;
            entries.reverse();
            Ok(total.map(|total| (entries, total)))
        }.instrument(span).await
    }

    async fn history_chunks<'e>(
        executor: impl sqlx::PgExecutor<'e>, user: &User, guild: Option<i64>, before: Option<i32>, limit: Option<i64>, from: Option<i64>,
    ) -> Result<Vec<(i32, Option<i32>, Option<Vec<u8>>)>> {
        Ok(sqlx::query_as(
            "SELECT u.listens, h.seq, h.data FROM users u LEFT JOIN LATERAL (
                 SELECT seq, data FROM history
                 WHERE user_id = u.id AND ($4::int IS NULL OR seq < $4) AND ($6::bigint IS NULL OR max_ts IS NULL OR max_ts >= $6)
                 ORDER BY seq DESC LIMIT $5
             ) h ON true
             WHERE u.id = $1 AND u.lb_name = $2 AND ($3::bigint IS NULL OR EXISTS (
                 SELECT 1 FROM guild_members m WHERE m.guild_hash = $3 AND m.user_id = u.id
             )) ORDER BY h.seq DESC",
        ).bind(user.id).bind(&user.lb_name).bind(guild).bind(before).bind(limit).bind(from).fetch_all(executor).await?)
    }

    /// Only the requested history block is decoded. The count and block share one snapshot.
    #[cfg(all(test, feature = "db-tests"))]
    pub async fn milestone(&self, user: &User, requested: Option<i64>) -> Result<Option<(i64, i64, Option<Entry>)>> {
        self.milestone_in_guild(user, None, requested).await
    }

    /// Like `milestone`, and when `guild` is set requires the target user to still be a member of that guild.
    pub async fn milestone_in_guild(&self, user: &User, guild: Option<i64>, requested: Option<i64>) -> Result<Option<(i64, i64, Option<Entry>)>> {
        let guild = guild.map(|id| self.1.id(id));
        let mut tx = self.0.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY").execute(&mut *tx).await?;
        let counts: Option<(i32, i32)> = sqlx::query_as(
            "SELECT u.listens, u.skipped + u.duplicates FROM users u
             WHERE u.id = $1 AND u.lb_name = $2
               AND ($3::bigint IS NULL OR EXISTS (
                   SELECT 1 FROM guild_members m WHERE m.guild_hash = $3 AND m.user_id = u.id
               ))",
        )
        .bind(user.id).bind(&user.lb_name).bind(guild).fetch_optional(&mut *tx).await?;
        let Some((total, uncounted)) = counts.map(|(t, u)| (i64::from(t), u)) else {
            tx.commit().await?;
            return Ok(None);
        };
        let n = requested.unwrap_or_else(|| crate::stats::last_milestone(total));
        let entry = if !(1..=total).contains(&n) {
            None
        } else if uncounted == 0 {
            // Every row counts, so the nth listen is the nth row: only its block is decoded.
            let i = (n - 1) as usize;
            let data: Option<Vec<u8>> = sqlx::query_scalar("SELECT data FROM history WHERE user_id = $1 AND seq = $2")
                .bind(user.id).bind((i / CHUNK) as i32).fetch_optional(&mut *tx).await?;
            match data {
                Some(data) => {
                    let span = tracing::info_span!(
                        "history", label = "decode",
                        chunks = 1u64, entries = tracing::field::Empty,
                        compressed_bytes = data.len() as u64, raw_bytes = tracing::field::Empty,
                    );
                    let _entered = span.enter();
                    let (decoded, raw) = history::decode_measured(&data)?;
                    span.record("entries", decoded.len() as u64);
                    span.record("raw_bytes", raw as u64);
                    decoded.get(i % CHUNK).copied()
                }
                None => None,
            }
        } else {
            use futures_util::TryStreamExt as _;
            use tracing::Instrument as _;
            let mut blocks = sqlx::query_scalar::<_, Vec<u8>>("SELECT data FROM history WHERE user_id = $1 ORDER BY seq")
                .bind(user.id).fetch(&mut *tx);
            let mut left = n;
            let mut found = None;
            let span = tracing::info_span!(
                "phase", label = "history_load",
                chunks = tracing::field::Empty, entries = tracing::field::Empty,
                compressed_bytes = tracing::field::Empty, raw_bytes = tracing::field::Empty,
            );
            async {
                let (mut chunks, mut entries_n, mut compressed_bytes, mut raw_bytes) = (0u64, 0u64, 0u64, 0u64);
                while let Some(data) = blocks.try_next().await? {
                    chunks += 1;
                    compressed_bytes += data.len() as u64;
                    let (decoded, raw) = history::decode_measured(&data)?;
                    raw_bytes += raw as u64;
                    let counted: Vec<Entry> = decoded.into_iter().filter(Entry::counted).collect();
                    entries_n += counted.len() as u64;
                    if left <= counted.len() as i64 {
                        found = Some(counted[(left - 1) as usize]);
                        break;
                    }
                    left -= counted.len() as i64;
                }
                let current = tracing::Span::current();
                current.record("chunks", chunks);
                current.record("entries", entries_n);
                current.record("compressed_bytes", compressed_bytes);
                current.record("raw_bytes", raw_bytes);
                anyhow::Ok(())
            }.instrument(span).await?;
            found
        };
        tx.commit().await?;
        Ok(Some((total, n, entry)))
    }

    fn name_sql(kind: Kind) -> (&'static str, &'static str, &'static str) {
        match kind {
            Kind::Artist => ("artists", "item.name", ""),
            Kind::Album => ("albums", "a.name || ' - ' || item.name", "JOIN artists a ON a.id = item.artist_id"),
            Kind::Track => ("tracks", "a.name || ' - ' || item.name", "JOIN artists a ON a.id = item.artist_id"),
        }
    }

    /// Search the caller's complete name counters, including items below the autocomplete cutoff.
    pub async fn search_library(&self, user: &User, kind: Kind, terms: &[String], limit: i64) -> Result<Vec<(String, i32)>> {
        let (counters, id) = counter_table(kind);
        let (table, title, artist) = Self::name_sql(kind);
        Ok(sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {title}, c.plays FROM users u
             JOIN {counters} c ON c.user_id = u.id
             JOIN {table} item ON item.id = c.{id} {artist}
             WHERE u.id = $1 AND u.lb_name = $2 AND c.plays > 0
               AND NOT EXISTS (SELECT 1 FROM unnest($3::text[]) AS q(term)
                               WHERE strpos(lower({title}), lower(q.term)) = 0)
             ORDER BY c.plays DESC, item.id LIMIT $4"
        ))).bind(user.id).bind(&user.lb_name).bind(terms).bind(limit).fetch_all(&self.0).await?)
    }

    pub async fn top_names(&self, user: &User, kind: Kind, limit: i64) -> Result<Vec<(String, u32)>> {
        let (counters, id) = counter_table(kind);
        let (table, title, artist) = Self::name_sql(kind);
        let rows: Vec<(String, i32)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {title}, top.plays FROM users u
             CROSS JOIN LATERAL (
                 SELECT c.{id} AS id, c.plays FROM {counters} c WHERE c.user_id = u.id
                 ORDER BY c.plays DESC, c.{id} LIMIT $3
             ) top
             JOIN {table} item ON item.id = top.id {artist}
             WHERE u.id = $1 AND u.lb_name = $2 ORDER BY top.plays DESC, top.id",
        ))).bind(user.id).bind(&user.lb_name).bind(limit).fetch_all(&self.0).await?;
        Ok(rows.into_iter().map(|(name, plays)| (name, plays as u32)).collect())
    }

    /// The artist of each track.
    pub async fn track_artists(&self, tracks: &[i32]) -> Result<HashMap<i32, i32>> {
        Ok(sqlx::query_as("SELECT id, artist_id FROM tracks WHERE id = ANY($1)").bind(tracks).fetch_all(&self.0).await?.into_iter().collect())
    }

    /// Display names: the artist, or `Artist - Name` for albums and tracks.
    pub async fn names(&self, kind: Kind, ids: &[i32]) -> Result<HashMap<i32, String>> {
        if kind == Kind::Artist {
            return Ok(sqlx::query_as("SELECT id, name FROM artists WHERE id = ANY($1)").bind(ids).fetch_all(&self.0).await?.into_iter().collect());
        }
        Ok(self.name_parts(kind, ids).await?.into_iter().map(|(id, (artist, name))| (id, format!("{artist} - {name}"))).collect())
    }

    /// (artist, name) of albums or tracks.
    pub async fn name_parts(&self, kind: Kind, ids: &[i32]) -> Result<HashMap<i32, (String, String)>> {
        let table = if kind == Kind::Album { "albums" } else { "tracks" };
        let sql = format!("SELECT t.id, a.name, t.name FROM {table} t JOIN artists a ON a.id = t.artist_id WHERE t.id = ANY($1)");
        let rows: Vec<(i32, String, String)> = sqlx::query_as(AssertSqlSafe(sql)).bind(ids).fetch_all(&self.0).await?;
        Ok(rows.into_iter().map(|(id, artist, name)| (id, (artist, name))).collect())
    }

    /// Server members' plays of the given artists, with their name and total artist plays (listens, plus once more
    /// for each other credited artist): (user id, name, total, artist, plays).
    /// Limits the counters to the requested artists.
    pub async fn member_artist_plays(&self, guild: i64, artists: &[i32]) -> Result<Vec<(i32, String, i64, i32, i64)>> {
        Ok(sqlx::query_as(
            "WITH members AS MATERIALIZED (
                 SELECT gm.user_id, gm.name FROM ranked_members gm
                 WHERE gm.guild_hash = $1 AND NOT EXISTS (
                     SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id
                 )
             ), target_identities AS (
                 SELECT id, base_id FROM artists WHERE base_id = ANY($2)
                 UNION
                 SELECT id, base_id FROM artists WHERE id = ANY($2) AND base_id IS NOT NULL
             ), exact AS (
                 SELECT c.user_id, c.artist_id, a.base_id, c.plays::bigint,
                     (aa.base_id IS NOT NULL) AS ambiguous
                 FROM target_identities a
                 JOIN artist_identity_plays_cache c ON c.artist_id = a.id
                 JOIN members gm ON gm.user_id = c.user_id
                 LEFT JOIN ambiguous_artists aa ON aa.base_id = a.base_id
             ), ambiguous_plays AS (
                 SELECT user_id, base_id, sum(plays)::bigint AS plays FROM exact WHERE ambiguous GROUP BY user_id, base_id
             ), counts AS (
                 SELECT c.user_id, c.artist_id, c.plays::bigint - coalesce(a.plays, 0) AS plays
                 FROM artist_plays_cache c JOIN members gm ON gm.user_id = c.user_id
                 LEFT JOIN ambiguous_plays a ON a.user_id = c.user_id AND a.base_id = c.artist_id
                 WHERE c.artist_id = ANY($2)
                 UNION ALL
                 SELECT user_id, artist_id, plays FROM exact WHERE ambiguous AND artist_id = ANY($2)
             )
             SELECT u.id, gm.name, u.listens::bigint + coalesce(cr.plays, 0), c.artist_id, c.plays
             FROM counts c JOIN members gm ON gm.user_id = c.user_id
             JOIN users u ON u.id = c.user_id LEFT JOIN user_credited_totals cr ON cr.user_id = u.id
             WHERE c.plays > 0",
        )
        .bind(self.1.id(guild)).bind(artists).fetch_all(&self.0).await?)
    }

    /// Whether the bot has this registered user in the server's member list.
    pub async fn is_member(&self, guild: i64, user_id: i32) -> Result<bool> {
        Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM guild_members WHERE guild_hash = $1 AND user_id = $2)")
            .bind(self.1.id(guild)).bind(user_id).fetch_one(&self.0).await?)
    }

    /// Only users registered with the bot are kept.
    pub async fn add_members(&self, guild: i64, members: &[(i64, String)]) -> Result<()> {
        let hashed: Vec<(i64, &str)> = members.iter().map(|(id, name)| (self.1.id(*id), name.as_str())).collect();
        self.write_members(&self.0, guild, &hashed).await
    }

    pub async fn replace_members(&self, guild: i64, members: Vec<(i64, String)>) -> Result<()> {
        let mut tx = self.0.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(self.1.id(guild)).execute(&mut *tx).await?;
        let hashed: Vec<(i64, &str)> = members.iter().map(|(id, name)| (self.1.id(*id), name.as_str())).collect();
        let ids: Vec<i64> = hashed.iter().map(|(id, _)| *id).collect();
        sqlx::query("DELETE FROM guild_members gm WHERE gm.guild_hash = $1 AND NOT EXISTS (
                     SELECT 1 FROM users u JOIN unnest($2::bigint[]) h ON h = u.discord_hash WHERE u.id = gm.user_id)")
            .bind(self.1.id(guild)).bind(&ids).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM guild_crowns gc WHERE gc.guild_hash = $1 AND NOT EXISTS (
                     SELECT 1 FROM guild_members gm WHERE gm.guild_hash = $1 AND gm.user_id = gc.user_id)")
            .bind(self.1.id(guild)).execute(&mut *tx).await?;
        self.write_members(&mut *tx, guild, &hashed).await?;
        Ok(tx.commit().await?)
    }

    async fn write_members<'e>(&self, executor: impl sqlx::PgExecutor<'e>, guild: i64, members: &[(i64, &str)]) -> Result<()> {
        let (ids, names): (Vec<i64>, Vec<&str>) = members.iter().copied().unzip();
        sqlx::query(
            "INSERT INTO guild_members (guild_hash, user_id, name)
             SELECT $1, u.id, m.n FROM unnest($2::bigint[], $3::text[]) m(d, n) JOIN users u ON u.discord_hash = m.d
             ORDER BY u.id FOR KEY SHARE OF u
             ON CONFLICT (guild_hash, user_id) DO UPDATE SET name = EXCLUDED.name WHERE guild_members.name <> EXCLUDED.name",
        )
        .bind(self.1.id(guild)).bind(&ids).bind(&names).execute(executor).await?;
        Ok(())
    }

    pub async fn remove_member(&self, guild: i64, discord_id: i64) -> Result<()> {
        let mut tx = self.0.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(self.1.id(guild)).execute(&mut *tx).await?;
        let gh = self.1.id(guild);
        let dh = self.1.id(discord_id);
        sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = $1 AND user_id = (SELECT id FROM users WHERE discord_hash = $2)")
            .bind(gh).bind(dh).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM guild_members WHERE guild_hash = $1 AND user_id = (SELECT id FROM users WHERE discord_hash = $2)")
            .bind(gh).bind(dh).execute(&mut *tx).await?;
        Ok(tx.commit().await?)
    }

    /// The bot was removed from a server: drop its member list, crowns, blocks and prefix.
    pub async fn forget_guild(&self, guild: i64) -> Result<()> {
        let mut tx = self.0.begin().await?;
        Self::forget_guild_hashes(&mut tx, &[self.1.id(guild)]).await?;
        Ok(tx.commit().await?)
    }

    /// Keep the snapshot through deletion so a rejoin cannot lose rows saved after the scan.
    pub async fn stored_guilds(&self) -> Result<(Tx<'static>, Vec<i64>)> {
        let mut tx = self.0.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ").execute(&mut *tx).await?;
        let hashes = sqlx::query_scalar(
            "SELECT guild_hash FROM guilds UNION SELECT guild_hash FROM guild_members
             UNION SELECT guild_hash FROM guild_crowns UNION SELECT guild_hash FROM guild_blocks",
        ).fetch_all(&mut *tx).await?;
        Ok((tx, hashes))
    }

    /// Keep the original snapshot. If a rejoin changed a row, isolate that guild and leave it alone.
    pub async fn forget_departed(mut tx: Tx<'_>, mut hashes: Vec<i64>) -> Result<usize> {
        use sqlx::Acquire;
        hashes.sort_unstable();
        let mut pending = vec![hashes.as_slice()];
        let mut removed = 0;
        while let Some(batch) = pending.pop() {
            let mut savepoint = tx.begin().await?;
            match Self::forget_guild_hashes(&mut savepoint, batch).await {
                Ok(()) => {
                    savepoint.commit().await?;
                    removed += batch.len();
                }
                Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("40001") => {
                    savepoint.rollback().await?;
                    if batch.len() > 1 {
                        let (first, last) = batch.split_at(batch.len() / 2);
                        pending.extend([last, first]);
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
        tx.commit().await?;
        Ok(removed)
    }

    async fn forget_guild_hashes(tx: &mut Tx<'_>, hashes: &[i64]) -> sqlx::Result<()> {
        if hashes.is_empty() { return Ok(()) }
        // Overlapping cleanup jobs must acquire the locks in the same order.
        sqlx::query("SELECT pg_advisory_xact_lock(gh) FROM unnest($1::bigint[]) AS g(gh) ORDER BY gh")
            .bind(hashes).execute(&mut **tx).await?;
        sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = ANY($1)").bind(hashes).execute(&mut **tx).await?;
        sqlx::query("DELETE FROM guild_blocks WHERE guild_hash = ANY($1)").bind(hashes).execute(&mut **tx).await?;
        sqlx::query("DELETE FROM guild_members WHERE guild_hash = ANY($1)").bind(hashes).execute(&mut **tx).await?;
        sqlx::query("DELETE FROM guilds WHERE guild_hash = ANY($1)").bind(hashes).execute(&mut **tx).await?;
        Ok(())
    }

    pub async fn prefix(&self, guild: i64) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT prefix FROM guilds WHERE guild_hash = $1").bind(self.1.id(guild)).fetch_optional(&self.0).await?)
    }

    pub async fn set_prefix(&self, guild: i64, prefix: &str) -> Result<()> {
        sqlx::query("INSERT INTO guilds (guild_hash, prefix) VALUES ($1, $2) ON CONFLICT (guild_hash) DO UPDATE SET prefix = $2")
            .bind(self.1.id(guild)).bind(prefix).execute(&self.0).await?;
        Ok(())
    }

    pub async fn guild_settings(&self, guild: i64) -> Result<GuildSettings> {
        Ok(sqlx::query_as("SELECT crown_min_plays, crowns_enabled FROM guilds WHERE guild_hash = $1")
            .bind(self.1.id(guild)).fetch_optional(&self.0).await?.unwrap_or_default())
    }

    /// Atomically updates guild crown settings. Disabling crowns retires existing crowns in the same transaction.
    pub async fn set_crown_settings(&self, guild: i64, min_plays: Option<i32>, enabled: Option<bool>) -> Result<GuildSettings> {
        let min_plays = min_plays.map(|v| v.clamp(1, 10_000));
        let gh = self.1.id(guild);
        let mut tx = self.0.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(gh).execute(&mut *tx).await?;
        let settings: GuildSettings = sqlx::query_as(
            "INSERT INTO guilds (guild_hash, crown_min_plays, crowns_enabled)
             VALUES ($1, coalesce($2, 30), coalesce($3, true))
             ON CONFLICT (guild_hash) DO UPDATE SET
                 crown_min_plays = coalesce($2, guilds.crown_min_plays),
                 crowns_enabled = coalesce($3, guilds.crowns_enabled)
             RETURNING crown_min_plays, crowns_enabled",
        )
        .bind(gh).bind(min_plays).bind(enabled).fetch_one(&mut *tx).await?;
        if !settings.crowns_enabled {
            sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = $1").bind(gh).execute(&mut *tx).await?;
        } else if min_plays.is_some() {
            // The saved play count can lag behind the member's current artist counters.
            let held: Vec<i32> = sqlx::query_scalar("SELECT artist_id FROM guild_crowns WHERE guild_hash = $1")
                .bind(gh).fetch_all(&mut *tx).await?;
            for artist in held {
                Self::reconcile_in_tx(&mut tx, gh, artist, 2, None).await?;
            }
        }
        tx.commit().await?;
        Ok(settings)
    }

    pub async fn block_member(&self, guild: i64, user_id: i32, self_blocked: bool) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let gh = self.1.id(guild);
        // Serialize with crown reconciliation in the same guild so a concurrent WhoKnows can't recreate a deleted crown.
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(gh).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO guild_blocks (guild_hash, user_id, self_blocked) VALUES ($1, $2, $3)
             ON CONFLICT (guild_hash, user_id) DO UPDATE SET self_blocked = guild_blocks.self_blocked AND EXCLUDED.self_blocked",
        )
        .bind(gh).bind(user_id).bind(self_blocked).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = $1 AND user_id = $2")
            .bind(gh).bind(user_id).execute(&mut *tx).await?;
        Ok(tx.commit().await?)
    }

    pub async fn unblock_member(&self, guild: i64, user_id: i32, self_only: bool) -> Result<bool> {
        let rows = if self_only {
            sqlx::query("DELETE FROM guild_blocks WHERE guild_hash = $1 AND user_id = $2 AND self_blocked")
                .bind(self.1.id(guild)).bind(user_id).execute(&self.0).await?.rows_affected()
        } else {
            sqlx::query("DELETE FROM guild_blocks WHERE guild_hash = $1 AND user_id = $2")
                .bind(self.1.id(guild)).bind(user_id).execute(&self.0).await?.rows_affected()
        };
        Ok(rows > 0)
    }

    pub async fn blocked_members(&self, guild: i64) -> Result<Vec<(i32, String, bool)>> {
        Ok(sqlx::query_as(
            "SELECT gb.user_id, coalesce(gm.name, u.lb_name), gb.self_blocked
             FROM guild_blocks gb JOIN users u ON u.id = gb.user_id
             LEFT JOIN guild_members gm ON gm.guild_hash = gb.guild_hash AND gm.user_id = gb.user_id
             WHERE gb.guild_hash = $1 ORDER BY gb.blocked_at DESC",
        ).bind(self.1.id(guild)).fetch_all(&self.0).await?)
    }

    pub async fn crown_holder_ids(&self, guild: i64, artist: i32) -> Result<Vec<i32>> {
        let aliases = self.artist_alias_ids(artist).await?;
        Ok(sqlx::query_scalar("SELECT user_id FROM guild_crowns WHERE guild_hash = $1 AND artist_id = ANY($2)")
            .bind(self.1.id(guild)).bind(aliases).fetch_all(&self.0).await?)
    }

    /// Revisit existing competitions after the morning check. Never seed a new
    /// competition or restore a crown removed while this batch was running.
    pub async fn refresh_crowns(&self, verified: &HashMap<i32, String>) -> Result<()> {
        if verified.len() < 2 { return Ok(()); }
        let held: Vec<(i64, i32)> = sqlx::query_as(
            "SELECT guild_hash, artist_id FROM guild_crowns ORDER BY guild_hash, artist_id",
        ).fetch_all(&self.0).await?;
        for (gh, artist) in held {
            let mut tx = self.0.begin().await?;
            sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(gh).execute(&mut *tx).await?;
            if sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS (SELECT 1 FROM guild_crowns WHERE guild_hash = $1 AND artist_id = $2)",
            ).bind(gh).bind(artist).fetch_one(&mut *tx).await? {
                Self::reconcile_in_tx(&mut tx, gh, artist, 2, Some(verified)).await?;
            }
            tx.commit().await?;
        }
        Ok(())
    }

    /// Reads page 1 of server artist WhoKnows and reconciles the persistent crown inside one serialized transaction.
    /// Consolidates any existing crowns across MBID aliases and never writes from stale rankings after a block.
    pub async fn who_knows_and_reconcile_crown(
        &self, guild: i64, artist_id: i32, limit: i64, verified: &HashMap<i32, String>,
    ) -> Result<(Vec<WkRow>, Option<CrownStatus>)> {
        let gh = self.1.id(guild);
        let mut tx = self.0.begin().await?;
        let result = Self::reconcile_in_tx(&mut tx, gh, artist_id, limit, Some(verified)).await?;
        tx.commit().await?;
        Ok(result)
    }

    async fn reconcile_in_tx(
        tx: &mut Tx<'_>, gh: i64, artist_id: i32, limit: i64, verified: Option<&HashMap<i32, String>>,
    ) -> Result<(Vec<WkRow>, Option<CrownStatus>)> {
        // Same guild-level lock as `block_member`, so blocks and crown writes are strictly serialized.
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(gh).execute(&mut **tx).await?;

        let settings: GuildSettings = sqlx::query_as("SELECT crown_min_plays, crowns_enabled FROM guilds WHERE guild_hash = $1")
            .bind(gh).fetch_optional(&mut **tx).await?.unwrap_or_default();

        let alias_ids = Self::alias_ids(tx, artist_id).await?;
        let canonical_id = alias_ids[0];
        let artist_rows = Self::artist_rows(tx, artist_id).await?;
        let rows = Self::listeners(&mut **tx, ARTIST_COUNTS, &artist_rows, Some(gh), 0, limit).await?;

        // The leader or incumbent may have changed while remote checks were in flight.
        if let Some(verified) = verified && settings.crowns_enabled {
            let holders: Vec<i32> = sqlx::query_scalar(
                "SELECT user_id FROM guild_crowns WHERE guild_hash = $1 AND artist_id = ANY($2)",
            ).bind(gh).bind(&alias_ids).fetch_all(&mut **tx).await?;
            // A Discord user can switch profiles while a daily pass is still running.
            // Skip a busy profile instead of waiting on an import that needs this guild lock.
            let mut ids = holders;
            ids.extend(rows.iter().take(2).map(|r| r.user_id));
            ids.sort_unstable();
            ids.dedup();
            let locked: Vec<(i32, String)> = sqlx::query_as(
                "SELECT id, lb_name FROM users WHERE indexed AND id = ANY($1) FOR SHARE SKIP LOCKED",
            ).bind(&ids).fetch_all(&mut **tx).await?;
            if locked.len() != ids.len() || locked.iter().any(|(id, name)| verified.get(id) != Some(name))
                || rows.iter().take(2).any(|r| verified.get(&r.user_id) != Some(&r.lb_name)) {
                return Ok((rows, None));
            }
        }
        if !settings.crowns_enabled || rows.len() < 2 || rows[0].plays < settings.crown_min_plays {
            sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = $1 AND artist_id = ANY($2)")
                .bind(gh).bind(&alias_ids).execute(&mut **tx).await?;
            return Ok((rows, None));
        }

        // Read existing crown across all aliases (preferring the canonical row, else newest claimed) and consolidate.
        let existing: Option<(i32, i32, String, i32)> = sqlx::query_as(
            "SELECT gc.artist_id, gc.user_id, coalesce(gm.name, u.lb_name), gc.plays
             FROM guild_crowns gc JOIN users u ON u.id = gc.user_id
             LEFT JOIN ranked_members gm ON gm.guild_hash = gc.guild_hash AND gm.user_id = gc.user_id
             WHERE gc.guild_hash = $1 AND gc.artist_id = ANY($2)
             ORDER BY (gc.artist_id = $3) DESC, gc.claimed_at DESC LIMIT 1",
        ).bind(gh).bind(&alias_ids).bind(canonical_id).fetch_optional(&mut **tx).await?;

        // Remove any duplicate alias crown rows outside the canonical ID.
        if alias_ids.len() > 1 {
            sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = $1 AND artist_id = ANY($2) AND artist_id <> $3")
                .bind(gh).bind(&alias_ids).bind(canonical_id).execute(&mut **tx).await?;
        }

        let top_plays = rows[0].plays;
        // If the incumbent is still tied for #1 among eligible members (even outside page 1), they retain the crown.
        let incumbent_tied = if let Some((_, incumbent_id, _, _)) = &existing {
            if rows.iter().any(|r| r.user_id == *incumbent_id && r.plays == top_plays) {
                true
            } else if rows.len() as i64 >= limit && rows.last().is_some_and(|r| r.plays == top_plays) {
                let incumbent_plays: i32 = sqlx::query_scalar(
                    "SELECT coalesce(sum(x.plays), 0)::int FROM (
                         SELECT plays FROM artist_plays WHERE user_id = $4 AND artist_id = ANY($1)
                         UNION ALL
                         SELECT plays FROM artist_identity_plays WHERE user_id = $4 AND artist_id = ANY($2)
                     ) x
                     WHERE EXISTS (SELECT 1 FROM ranked_members gm WHERE gm.guild_hash = $3 AND gm.user_id = $4)
                       AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $3 AND gb.user_id = $4)",
                ).bind(&artist_rows.0).bind(&artist_rows.1).bind(gh).bind(*incumbent_id).fetch_one(&mut **tx).await?;
                incumbent_plays == top_plays
            } else {
                false
            }
        } else {
            false
        };
        if incumbent_tied && let Some((stored_artist, incumbent_id, _, prev_plays)) = &existing {
            if *stored_artist != canonical_id || *prev_plays != top_plays {
                sqlx::query(
                    "INSERT INTO guild_crowns (guild_hash, artist_id, user_id, plays) VALUES ($1, $2, $3, $4)
                     ON CONFLICT (guild_hash, artist_id) DO UPDATE SET user_id = $3, plays = $4",
                )
                .bind(gh).bind(canonical_id).bind(*incumbent_id).bind(top_plays).execute(&mut **tx).await?;
            }
            return Ok((rows, Some(CrownStatus { holder_id: *incumbent_id, note: None })));
        }

        // Imports may retire an invalid crown but must never award one from cached rankings.
        if verified.is_none() {
            sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = $1 AND artist_id = ANY($2)")
                .bind(gh).bind(&alias_ids).execute(&mut **tx).await?;
            return Ok((rows, None));
        }
        let (winner_id, winner_plays, winner_name) = (rows[0].user_id, rows[0].plays, rows[0].name.clone());
        sqlx::query(
            "INSERT INTO guild_crowns (guild_hash, artist_id, user_id, plays) VALUES ($1, $2, $3, $4)
             ON CONFLICT (guild_hash, artist_id) DO UPDATE SET user_id = $3, plays = $4, claimed_at = now()",
        )
        .bind(gh).bind(canonical_id).bind(winner_id).bind(winner_plays).execute(&mut **tx).await?;

        let note = match existing {
            Some((_, prev_id, prev_name, _)) if prev_id != winner_id => {
                Some(format!("👑 {winner_name} claimed the crown from {prev_name}"))
            }
            None => Some(format!("👑 {winner_name} claimed the crown")),
            _ => None,
        };
        Ok((rows, Some(CrownStatus { holder_id: winner_id, note })))
    }

    #[cfg(all(test, feature = "db-tests"))]
    pub async fn reconcile_crown(&self, guild: i64, artist_id: i32, rows: &[WkRow]) -> Result<Option<CrownStatus>> {
        let ids = rows.iter().map(|r| (r.user_id, r.lb_name.clone())).collect();
        Ok(self.who_knows_and_reconcile_crown(guild, artist_id, 15, &ids).await?.1)
    }

    pub async fn user_crowns(&self, guild: i64, user_id: i32, offset: i64, limit: i64) -> Result<(Vec<(i32, String, i32)>, i64)> {
        let gh = self.1.id(guild);
        let total: i64 = sqlx::query_scalar("SELECT count(*) FROM ranked_crowns WHERE guild_hash = $1 AND user_id = $2")
            .bind(gh).bind(user_id).fetch_one(&self.0).await?;
        // An old button can ask for a page past a list that has become shorter: show the last one.
        let offset = offset.min((total - 1).max(0) / limit * limit);
        let rows = sqlx::query_as(
            "SELECT gc.artist_id, a.name, gc.plays
             FROM ranked_crowns gc JOIN artists a ON a.id = gc.artist_id
             WHERE gc.guild_hash = $1 AND gc.user_id = $2
             ORDER BY gc.plays DESC, gc.artist_id LIMIT $3 OFFSET $4",
        ).bind(gh).bind(user_id).bind(limit).bind(offset).fetch_all(&self.0).await?;
        Ok((rows, total))
    }

    pub async fn crown_leaderboard(&self, guild: i64, limit: i64) -> Result<Vec<(i32, String, String, i64)>> {
        Ok(sqlx::query_as(
            "SELECT gc.user_id, gm.name, u.lb_name, count(*)::bigint AS crowns
             FROM guild_crowns gc
             JOIN ranked_members gm ON gm.guild_hash = gc.guild_hash AND gm.user_id = gc.user_id
             JOIN users u ON u.id = gc.user_id
             WHERE gc.guild_hash = $1
               AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gc.user_id)
             GROUP BY gc.user_id, gm.name, u.lb_name
             ORDER BY crowns DESC, gc.user_id LIMIT $2",
        ).bind(self.1.id(guild)).bind(limit).fetch_all(&self.0).await?)
    }

    /// Seeds and updates all qualifying artist crowns for a server from indexed members' counters.
    /// Returns `None` when crowns are disabled for the server.
    pub async fn seed_crowns(&self, guild: i64) -> Result<Option<CrownSeedResult>> {
        let gh = self.1.id(guild);
        let mut tx = self.0.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(gh).execute(&mut *tx).await?;
        let settings: GuildSettings = sqlx::query_as("SELECT crown_min_plays, crowns_enabled FROM guilds WHERE guild_hash = $1")
            .bind(gh).fetch_optional(&mut *tx).await?.unwrap_or_default();
        if !settings.crowns_enabled {
            tx.commit().await?;
            return Ok(None);
        }
        let (created, updated, _touched): (i64, i64, i64) = sqlx::query_as(
            "WITH eligible AS MATERIALIZED (
                 SELECT gm.user_id
                 FROM ranked_members gm
                 JOIN users u ON u.id = gm.user_id
                 WHERE gm.guild_hash = $1
                   AND u.indexed
                   AND NOT EXISTS (
                       SELECT 1 FROM guild_blocks gb
                       WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id
                   )
             ),
             guild_plays AS MATERIALIZED (
                 SELECT c.user_id, c.artist_id, c.mbid, c.plays
                 FROM eligible e
                 JOIN user_resolved_artists c ON c.user_id = e.user_id
             ),
             artist_groups AS (
                 SELECT
                     mbid,
                     CASE WHEN mbid IS NULL THEN artist_id END AS raw_artist_id,
                     min(artist_id) AS fallback_artist_id,
                     max(plays) AS top_plays
                 FROM guild_plays
                 GROUP BY mbid, CASE WHEN mbid IS NULL THEN artist_id END
                 HAVING count(*) >= 2 AND max(plays) >= $2
             ),
             canonical_groups AS (
                 SELECT
                     g.mbid,
                     g.raw_artist_id,
                     g.top_plays,
                     CASE
                         WHEN g.mbid IS NULL THEN g.raw_artist_id
                         ELSE coalesce(
                             (SELECT min(a.id)
                              FROM artists a
                              WHERE a.mbid = g.mbid
                                AND (a.base_id IS NOT NULL OR NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id))),
                             g.fallback_artist_id
                         )
                     END AS canonical_id
                 FROM artist_groups g
             ),
             existing_mapped AS (
                 SELECT
                     gc.artist_id,
                     gc.user_id,
                     gc.plays,
                     gc.claimed_at,
                     CASE
                         WHEN a.mbid IS NOT NULL
                              AND (a.base_id IS NOT NULL OR NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a.id))
                         THEN coalesce(
                             (SELECT min(a2.id)
                              FROM artists a2
                              WHERE a2.mbid = a.mbid
                                AND (a2.base_id IS NOT NULL OR NOT EXISTS (SELECT 1 FROM ambiguous_artists aa WHERE aa.base_id = a2.id))),
                             gc.artist_id
                         )
                         ELSE gc.artist_id
                     END AS canonical_id
                 FROM guild_crowns gc
                 JOIN artists a ON a.id = gc.artist_id
                 WHERE gc.guild_hash = $1
             ),
             existing_best AS (
                 SELECT DISTINCT ON (canonical_id)
                     canonical_id,
                     artist_id AS stored_artist_id,
                     user_id AS incumbent_id,
                     plays AS incumbent_plays,
                     claimed_at AS incumbent_claimed_at
                 FROM existing_mapped
                 ORDER BY canonical_id, (artist_id = canonical_id) DESC, claimed_at DESC
             ),
             top_candidates AS (
                 SELECT cg.canonical_id, gp.user_id, cg.top_plays
                 FROM canonical_groups cg
                 JOIN guild_plays gp
                   ON cg.mbid IS NOT NULL AND gp.mbid = cg.mbid AND gp.plays = cg.top_plays
                 UNION ALL
                 SELECT cg.canonical_id, gp.user_id, cg.top_plays
                 FROM canonical_groups cg
                 JOIN guild_plays gp
                   ON cg.mbid IS NULL AND gp.mbid IS NULL AND gp.artist_id = cg.raw_artist_id AND gp.plays = cg.top_plays
             ),
             winners AS (
                 SELECT DISTINCT ON (tc.canonical_id)
                     tc.canonical_id,
                     tc.user_id AS winner_id,
                     tc.top_plays AS winner_plays,
                     eb.incumbent_id,
                     eb.incumbent_plays,
                     eb.stored_artist_id,
                     eb.incumbent_claimed_at
                 FROM top_candidates tc
                 LEFT JOIN existing_best eb ON eb.canonical_id = tc.canonical_id
                 ORDER BY tc.canonical_id, (tc.user_id = eb.incumbent_id) DESC NULLS LAST, tc.user_id ASC
             ),
             del_aliases AS (
                 DELETE FROM guild_crowns gc
                 WHERE gc.guild_hash = $1
                   AND gc.artist_id IN (
                       SELECT em.artist_id
                       FROM existing_mapped em
                       JOIN winners w ON w.canonical_id = em.canonical_id
                       WHERE em.artist_id <> em.canonical_id
                   )
                 RETURNING gc.artist_id
             ),
             upserted AS (
                 INSERT INTO guild_crowns (guild_hash, artist_id, user_id, plays, claimed_at)
                 SELECT
                     $1,
                     w.canonical_id,
                     w.winner_id,
                     w.winner_plays,
                     CASE
                         WHEN w.incumbent_id = w.winner_id THEN coalesce(w.incumbent_claimed_at, now())
                         ELSE now()
                     END
                 FROM winners w
                 WHERE w.incumbent_id IS NULL
                    OR w.incumbent_id <> w.winner_id
                    OR w.incumbent_plays <> w.winner_plays
                    OR w.stored_artist_id <> w.canonical_id
                 ON CONFLICT (guild_hash, artist_id) DO UPDATE SET
                     user_id = EXCLUDED.user_id,
                     plays = EXCLUDED.plays,
                     claimed_at = CASE
                         WHEN guild_crowns.user_id = EXCLUDED.user_id THEN guild_crowns.claimed_at
                         ELSE now()
                     END
                 RETURNING artist_id
             )
             SELECT
                 count(*) FILTER (WHERE w.incumbent_id IS NULL)::bigint,
                 count(*) FILTER (WHERE w.incumbent_id IS NOT NULL
                                    AND (w.incumbent_id <> w.winner_id
                                      OR w.incumbent_plays <> w.winner_plays
                                      OR w.stored_artist_id <> w.canonical_id))::bigint,
                 (SELECT count(*) FROM del_aliases) + (SELECT count(*) FROM upserted)
             FROM winners w",
        )
        .bind(gh)
        .bind(settings.crown_min_plays)
        .fetch_one(&mut *tx)
        .await?;
        let total: i64 = sqlx::query_scalar("SELECT count(*) FROM ranked_crowns WHERE guild_hash = $1")
            .bind(gh)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(Some(CrownSeedResult {
            created,
            updated,
            total,
            min_plays: settings.crown_min_plays,
        }))
    }

    /// Total stored crowns in a server.
    pub async fn guild_crown_count(&self, guild: i64) -> Result<i64> {
        Ok(sqlx::query_scalar("SELECT count(*) FROM guild_crowns WHERE guild_hash = $1")
            .bind(self.1.id(guild))
            .fetch_one(&self.0)
            .await?)
    }

    /// Removes all crowns for a server atomically and returns how many were removed.
    pub async fn reset_crowns(&self, guild: i64) -> Result<i64> {
        let gh = self.1.id(guild);
        let mut tx = self.0.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(gh).execute(&mut *tx).await?;
        let removed = sqlx::query("DELETE FROM guild_crowns WHERE guild_hash = $1")
            .bind(gh)
            .execute(&mut *tx)
            .await?
            .rows_affected() as i64;
        tx.commit().await?;
        Ok(removed)
    }

    /// All-time top artists, albums or tracks across non-blocked server members: (id, display_name, total_plays, listeners).
    pub async fn server_top_alltime(&self, guild: i64, kind: Kind, sort: ServerSort, limit: i64) -> Result<Vec<(i32, String, i64, i64)>> {
        let gh = self.1.id(guild);
        let sort_key: i16 = match sort {
            ServerSort::Plays => 0,
            ServerSort::Listeners => 1,
            ServerSort::Avg => 2,
        };
        let rows = match kind {
            Kind::Artist => sqlx::query_as(
                "WITH eligible AS MATERIALIZED (
                     SELECT gm.user_id FROM ranked_members gm
                     WHERE gm.guild_hash = $1
                       AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
                 ), ranked AS (
                     SELECT min(c.artist_id) AS artist_id, sum(c.plays)::bigint AS plays, count(*)::bigint AS listeners
                     FROM eligible e
                     JOIN user_resolved_artists c ON c.user_id = e.user_id
                     GROUP BY c.mbid, CASE WHEN c.mbid IS NULL THEN c.artist_id END
                     ORDER BY CASE $3
                         WHEN 1 THEN count(*)::double precision
                         WHEN 2 THEN sum(c.plays)::double precision / GREATEST(count(*), 1)
                         ELSE sum(c.plays)::double precision
                     END DESC, plays DESC, listeners DESC, min(c.artist_id) LIMIT $2
                 )
                 SELECT r.artist_id, a.name, r.plays, r.listeners
                 FROM ranked r JOIN artists a ON a.id = r.artist_id
                 ORDER BY CASE $3
                     WHEN 1 THEN r.listeners::double precision
                     WHEN 2 THEN r.plays::double precision / GREATEST(r.listeners, 1)
                     ELSE r.plays::double precision
                 END DESC, r.plays DESC, r.listeners DESC, r.artist_id",
            ).bind(gh).bind(limit).bind(sort_key).fetch_all(&self.0).await?,
            Kind::Album => sqlx::query_as(
                "WITH eligible AS MATERIALIZED (
                     SELECT gm.user_id FROM ranked_members gm
                     WHERE gm.guild_hash = $1
                       AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
                 ), top AS (
                     SELECT c.album_id, sum(c.plays)::bigint AS plays, count(*)::bigint AS listeners
                     FROM eligible e JOIN user_albums c ON c.user_id = e.user_id
                     GROUP BY c.album_id
                     ORDER BY CASE $3
                         WHEN 1 THEN count(*)::double precision
                         WHEN 2 THEN sum(c.plays)::double precision / GREATEST(count(*), 1)
                         ELSE sum(c.plays)::double precision
                     END DESC, plays DESC, listeners DESC, c.album_id LIMIT $2
                 )
                 SELECT al.id, a.name || ' - ' || al.name, top.plays, top.listeners
                 FROM top JOIN albums al ON al.id = top.album_id JOIN artists a ON a.id = al.artist_id
                 ORDER BY CASE $3
                     WHEN 1 THEN top.listeners::double precision
                     WHEN 2 THEN top.plays::double precision / GREATEST(top.listeners, 1)
                     ELSE top.plays::double precision
                 END DESC, top.plays DESC, top.listeners DESC, al.id",
            ).bind(gh).bind(limit).bind(sort_key).fetch_all(&self.0).await?,
            Kind::Track => sqlx::query_as(
                "WITH eligible AS MATERIALIZED (
                     SELECT gm.user_id FROM ranked_members gm
                     WHERE gm.guild_hash = $1
                       AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
                 ), top AS (
                     SELECT c.track_id, sum(c.plays)::bigint AS plays, count(*)::bigint AS listeners
                     FROM eligible e JOIN user_tracks c ON c.user_id = e.user_id
                     GROUP BY c.track_id
                     ORDER BY CASE $3
                         WHEN 1 THEN count(*)::double precision
                         WHEN 2 THEN sum(c.plays)::double precision / GREATEST(count(*), 1)
                         ELSE sum(c.plays)::double precision
                     END DESC, plays DESC, listeners DESC, c.track_id LIMIT $2
                 )
                 SELECT t.id, a.name || ' - ' || t.name, top.plays, top.listeners
                 FROM top JOIN tracks t ON t.id = top.track_id JOIN artists a ON a.id = t.artist_id
                 ORDER BY CASE $3
                     WHEN 1 THEN top.listeners::double precision
                     WHEN 2 THEN top.plays::double precision / GREATEST(top.listeners, 1)
                     ELSE top.plays::double precision
                 END DESC, top.plays DESC, top.listeners DESC, t.id",
            ).bind(gh).bind(limit).bind(sort_key).fetch_all(&self.0).await?,
        };
        Ok(rows)
    }

    /// Server members ranked by total listens (excluding blocked members): (user_id, name, lb_name, listens).
    pub async fn server_members(&self, guild: i64, limit: i64) -> Result<Vec<(i32, String, String, i32)>> {
        Ok(sqlx::query_as(
            "SELECT u.id, gm.name, u.lb_name, u.listens
             FROM ranked_members gm JOIN users u ON u.id = gm.user_id
             WHERE gm.guild_hash = $1
               AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
             ORDER BY u.listens DESC, u.id LIMIT $2",
        ).bind(self.1.id(guild)).bind(limit).fetch_all(&self.0).await?)
    }

    /// Non-blocked server members who listened since `since`, for windowed server leaderboards.
    pub async fn guild_active_members(&self, guild: i64, since: i64) -> Result<Vec<(User, String)>> {
        let gh = self.1.id(guild);
        let rows: Vec<User> = sqlx::query_as(
            "SELECT u.* FROM ranked_members gm JOIN users u ON u.id = gm.user_id
             WHERE gm.guild_hash = $1 AND u.last_ts >= $2
               AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
             ORDER BY u.last_ts DESC, u.id",
        ).bind(gh).bind(since).fetch_all(&self.0).await?;
        let ids: Vec<i32> = rows.iter().map(|u| u.id).collect();
        let names: HashMap<i32, String> = sqlx::query_as(
            "SELECT user_id, name FROM guild_members WHERE guild_hash = $1 AND user_id = ANY($2)",
        ).bind(gh).bind(&ids).fetch_all(&self.0).await?.into_iter().collect();
        Ok(rows.into_iter().map(|u| {
            let name = names.get(&u.id).cloned().unwrap_or_else(|| u.lb_name.clone());
            (u, name)
        }).collect())
    }

    /// Display name of a registered user in a server, if they are a member.
    pub async fn member_name(&self, guild: i64, user_id: i32) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT name FROM guild_members WHERE guild_hash = $1 AND user_id = $2")
            .bind(self.1.id(guild)).bind(user_id).fetch_optional(&self.0).await?)
    }

    /// The user's total crown count in a server.
    pub async fn user_crown_count(&self, guild: i64, user_id: i32) -> Result<i64> {
        Ok(sqlx::query_scalar("SELECT count(*) FROM ranked_crowns WHERE guild_hash = $1 AND user_id = $2")
            .bind(self.1.id(guild)).bind(user_id).fetch_one(&self.0).await?)
    }

    /// The user's stored obscurity score, if computed.
    pub async fn user_obscurity(&self, user_id: i32) -> Result<Option<i16>> {
        Ok(sqlx::query_scalar("SELECT obscurity FROM users WHERE id = $1").bind(user_id).fetch_optional(&self.0).await?.flatten())
    }

    /// Member with the most unique artists in a server (excluding blocked members): (user_id, name, unique_artists).
    pub async fn server_eclectic_leader(&self, guild: i64) -> Result<Option<(i32, String, i64)>> {
        Ok(sqlx::query_as(
            "SELECT gm.user_id, gm.name, count(*)::bigint AS unique_artists
             FROM ranked_members gm JOIN user_artists ua ON ua.user_id = gm.user_id
             WHERE gm.guild_hash = $1
               AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
             GROUP BY gm.user_id, gm.name ORDER BY unique_artists DESC, gm.user_id LIMIT 1",
        ).bind(self.1.id(guild)).fetch_optional(&self.0).await?)
    }

    /// Random favorite track (>= 5 plays) from a sampled non-blocked server member that `exclude_user` has 0 plays on:
    /// (member_name, "Artist - Track", their_plays). Samples members first so Postgres never sorts the whole guild's tracks.
    pub async fn random_server_pick(&self, guild: i64, exclude_user: i32) -> Result<Option<(String, String, i32)>> {
        Ok(sqlx::query_as(
            "WITH sampled AS (
                 SELECT gm.user_id, gm.name FROM ranked_members gm
                 WHERE gm.guild_hash = $1 AND gm.user_id <> $2
                   AND NOT EXISTS (SELECT 1 FROM guild_blocks gb WHERE gb.guild_hash = $1 AND gb.user_id = gm.user_id)
                 ORDER BY random() LIMIT 8
             )
             SELECT s.name, a.name || ' - ' || t.name, ut.plays
             FROM sampled s
             JOIN user_tracks ut ON ut.user_id = s.user_id AND ut.plays >= 5
             JOIN tracks t ON t.id = ut.track_id AND t.base_id IS NULL
             JOIN artists a ON a.id = t.artist_id
             WHERE NOT EXISTS (SELECT 1 FROM user_tracks mine WHERE mine.user_id = $2 AND mine.track_id = ut.track_id)
             ORDER BY random() LIMIT 1",
        ).bind(self.1.id(guild)).bind(exclude_user).fetch_optional(&self.0).await?)
    }
}

/// Only the newest second's sources are read back (`reconcile_overlap`); older ones made up 41% of a stored
/// history (prod, Dec 2026), as a random 64-bit fingerprint per listen. A zero costs next to nothing compressed.
fn trim_sources(entries: &mut [Entry], newest: i64) {
    for e in entries.iter_mut().filter(|e| e.ts < newest) {
        e.source = 0;
    }
}

/// Filters `entries` against stored listens at `newest_stored`, matching recording MSIDs first then (track, album) counts.
pub(crate) fn reconcile_overlap(edge: &[Entry], newest_stored: i64, entries: Vec<Entry>) -> Vec<Entry> {
    let mut sources = HashMap::<u64, Vec<(i32, i32)>>::new();
    let mut names = HashMap::<(i32, i32, bool), usize>::new();
    for e in edge {
        if e.ts == newest_stored {
            if e.source != 0 {
                sources.entry(e.source).or_default().push((e.track, e.album));
            }
            *names.entry((e.track, e.album, e.source != 0)).or_default() += 1;
        }
    }
    let mut unmatched = Vec::new();
    for e in entries {
        if e.ts > newest_stored {
            unmatched.push(e);
        } else if e.ts == newest_stored {
            let matched = (e.source != 0).then(|| sources.get_mut(&e.source)).flatten().and_then(Vec::pop);
            if let Some((track, album)) = matched {
                // A mapping can change the names after import. Consume the stored names.
                *names.get_mut(&(track, album, true)).expect("stored source has names") -= 1;
            } else {
                unmatched.push(e);
            }
        }
    }
    unmatched.retain(|e| {
        if e.ts != newest_stored {
            return true;
        }
        for known in [false, true] {
            if known && e.source != 0 {
                break;
            }
            if let Some(count) = names.get_mut(&(e.track, e.album, known)) && *count > 0 {
                *count -= 1;
                return false;
            }
        }
        true
    });
    unmatched
}

/// See `Db::artist_rows`.
type ArtistRows = (Vec<i32>, Vec<i32>);

/// Each user's plays of an artist, from its `ArtistRows` in `$1` and `$2`.
const ARTIST_COUNTS: &str = "SELECT user_id, sum(plays)::int AS plays FROM (
     SELECT user_id, plays FROM artist_plays WHERE artist_id = ANY($1)
     UNION ALL
     SELECT user_id, plays FROM artist_identity_plays WHERE artist_id = ANY($2)
 ) x GROUP BY user_id";

fn counter_table(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Artist => ("artist_plays", "artist_id"),
        Kind::Album => ("user_albums", "album_id"),
        Kind::Track => ("user_tracks", "track_id"),
    }
}

type NestedIdMap = foldhash::HashMap<i32, foldhash::HashMap<String, i32>>;

fn nested_get(map: &NestedIdMap, parent: i32, key: &str) -> Option<i32> {
    map.get(&parent).and_then(|inner| inner.get(key)).copied()
}

fn to_nested(rows: Vec<(i32, String, i32)>) -> NestedIdMap {
    let mut out = NestedIdMap::default();
    for (parent, key, id) in rows {
        out.entry(parent).or_default().insert(key, id);
    }
    out
}

async fn bump<S: std::hash::BuildHasher>(
    tx: &mut Tx<'_>, table: &str, col: &str, user_id: i32, counts: &HashMap<i32, i32, S>,
) -> Result<()> {
    let mut sorted: Vec<(i32, i32)> = counts.iter().map(|(k, v)| (*k, *v)).collect();
    sorted.sort_unstable_by_key(|(id, _)| *id);
    let (ids, plays): (Vec<i32>, Vec<i32>) = sorted.into_iter().unzip();
    sqlx::query(AssertSqlSafe(format!(
        "INSERT INTO {table} ({col}, user_id, plays) SELECT x.i, $1, x.p FROM unnest($2::int[], $3::int[]) x(i, p)
         ON CONFLICT ({col}, user_id) DO UPDATE SET plays = {table}.plays + EXCLUDED.plays"
    )))
    .bind(user_id).bind(&ids).bind(&plays).execute(&mut **tx).await?;
    Ok(())
}

/// The history and its counters, also before a rebuild writes them again. What a rebuild can't bring back
/// (feedback, the obscurity score) is cleared by the callers that mean to.
async fn clear_listening_data(tx: &mut Tx<'_>, user_id: i32) -> Result<()> {
    sqlx::query("SET LOCAL lbbot.skip_cache_triggers = 'on'").execute(&mut **tx).await?;
    sqlx::query("DELETE FROM user_recording_identities WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM user_tracks WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM user_albums WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM user_artist_identities WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM user_artists WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM artist_plays_cache WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM artist_identity_plays_cache WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM user_credited_totals WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM user_resolved_artists WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM history WHERE user_id = $1").bind(user_id).execute(&mut **tx).await?;
    sqlx::query("SET LOCAL lbbot.skip_cache_triggers = 'off'").execute(&mut **tx).await?;
    sqlx::query("UPDATE users SET listens = 0, skipped = 0, duplicates = 0, last_ts = 0, export_boundary_verified = false WHERE id = $1").bind(user_id).execute(&mut **tx).await?;
    Ok(())
}

fn hit_ratio(hit: i64, read: i64) -> Option<f64> {
    crate::telemetry::hit_rate(u64::try_from(hit).unwrap_or(0), u64::try_from(read).unwrap_or(0))
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[derive(sqlx::FromRow)]
struct DbOverviewRow {
    size_bytes: i64,
    numbackends: i32,
    blks_hit: i64,
    blks_read: i64,
    xact_commit: i64,
    xact_rollback: i64,
    temp_files: i64,
    temp_bytes: i64,
    deadlocks: i64,
}

#[derive(sqlx::FromRow)]
struct TableStatRow {
    name: String,
    total_bytes: i64,
    table_bytes: i64,
    index_bytes: i64,
    toast_bytes: i64,
    live_tuples: i64,
    dead_tuples: i64,
    hot_updates: i64,
    updates: i64,
    seq_scan: i64,
    seq_tup_read: i64,
    idx_scan: i64,
    idx_tup_fetch: i64,
    last_autovacuum: Option<String>,
    autovacuum_count: i64,
    blks_hit: i64,
    blks_read: i64,
}

#[derive(sqlx::FromRow)]
struct IndexStatRow {
    table: String,
    name: String,
    bytes: i64,
    idx_scan: i64,
    idx_tup_read: i64,
    idx_tup_fetch: i64,
    blks_hit: i64,
    blks_read: i64,
}

#[derive(sqlx::FromRow)]
struct HistoryChunkRow {
    chunks: i64,
    total_bytes: i64,
    avg_bytes: f64,
    p95_bytes: f64,
    max_bytes: i64,
    small_chunks: i64,
    null_max_ts: i64,
}

#[derive(sqlx::FromRow)]
struct WalStatRow {
    wal_records: i64,
    wal_fpi: i64,
    wal_bytes: i64,
    wal_buffers_full: i64,
    stats_reset: Option<String>,
}

#[derive(sqlx::FromRow)]
struct CheckpointerStatRow {
    num_timed: i64,
    num_requested: i64,
    write_time: f64,
    sync_time: f64,
    buffers_written: i64,
    stats_reset: Option<String>,
}

#[derive(sqlx::FromRow)]
struct ActivityRow {
    state: String,
    wait_event_type: Option<String>,
    wait_event: Option<String>,
    count: i64,
    max_xact_secs: f64,
    max_query_secs: f64,
}

#[derive(sqlx::FromRow)]
struct StatementRow {
    query: String,
    calls: i64,
    total_exec_time: f64,
    mean_exec_time: f64,
    max_exec_time: f64,
    rows: i64,
    shared_blks_hit: i64,
    shared_blks_read: i64,
    temp_blks_written: i64,
}

impl Db {
    /// Current PgPool usage and lifetime acquire stats, for MCP `status` and `db_stats`.
    pub fn pool_stats(&self) -> serde_json::Value {
        serde_json::json!({
            "size": self.0.size(),
            "idle": self.0.num_idle(),
            "max_connections": self.0.options().get_max_connections(),
            "acquire": crate::telemetry::recorder().pool_acquire_stats(),
        })
    }

    /// On-demand PostgreSQL storage and query-performance snapshot for MCP `db_stats`.
    /// Aggregate database metadata only; contains no per-user or Discord-identifying data.
    pub async fn db_stats(&self, include_orphans: bool) -> Result<serde_json::Value> {
        let overview: DbOverviewRow = sqlx::query_as(
            "SELECT
                 pg_database_size(current_database())::bigint AS size_bytes,
                 numbackends,
                 COALESCE(blks_hit, 0)::bigint AS blks_hit,
                 COALESCE(blks_read, 0)::bigint AS blks_read,
                 COALESCE(xact_commit, 0)::bigint AS xact_commit,
                 COALESCE(xact_rollback, 0)::bigint AS xact_rollback,
                 COALESCE(temp_files, 0)::bigint AS temp_files,
                 COALESCE(temp_bytes, 0)::bigint AS temp_bytes,
                 COALESCE(deadlocks, 0)::bigint AS deadlocks
             FROM pg_stat_database
             WHERE datname = current_database()",
        ).fetch_one(&self.0).await?;

        let tables: Vec<TableStatRow> = sqlx::query_as(
            "SELECT
                 t.relname::text AS name,
                 pg_total_relation_size(t.relid)::bigint AS total_bytes,
                 pg_relation_size(t.relid)::bigint AS table_bytes,
                 pg_indexes_size(t.relid)::bigint AS index_bytes,
                 COALESCE(pg_total_relation_size(c.reltoastrelid), 0)::bigint AS toast_bytes,
                 COALESCE(t.n_live_tup, 0)::bigint AS live_tuples,
                 COALESCE(t.n_dead_tup, 0)::bigint AS dead_tuples,
                 COALESCE(t.n_tup_hot_upd, 0)::bigint AS hot_updates,
                 COALESCE(t.n_tup_upd, 0)::bigint AS updates,
                 COALESCE(t.seq_scan, 0)::bigint AS seq_scan,
                 COALESCE(t.seq_tup_read, 0)::bigint AS seq_tup_read,
                 COALESCE(t.idx_scan, 0)::bigint AS idx_scan,
                 COALESCE(t.idx_tup_fetch, 0)::bigint AS idx_tup_fetch,
                 t.last_autovacuum::text AS last_autovacuum,
                 COALESCE(t.autovacuum_count, 0)::bigint AS autovacuum_count,
                 (COALESCE(io.heap_blks_hit, 0) + COALESCE(io.idx_blks_hit, 0) + COALESCE(io.toast_blks_hit, 0))::bigint AS blks_hit,
                 (COALESCE(io.heap_blks_read, 0) + COALESCE(io.idx_blks_read, 0) + COALESCE(io.toast_blks_read, 0))::bigint AS blks_read
             FROM pg_stat_user_tables t
             JOIN pg_statio_user_tables io ON io.relid = t.relid
             JOIN pg_class c ON c.oid = t.relid
             ORDER BY total_bytes DESC",
        ).fetch_all(&self.0).await?;

        let indexes: Vec<IndexStatRow> = sqlx::query_as(
            "SELECT
                 i.relname::text AS table,
                 i.indexrelname::text AS name,
                 pg_relation_size(i.indexrelid)::bigint AS bytes,
                 COALESCE(i.idx_scan, 0)::bigint AS idx_scan,
                 COALESCE(i.idx_tup_read, 0)::bigint AS idx_tup_read,
                 COALESCE(i.idx_tup_fetch, 0)::bigint AS idx_tup_fetch,
                 COALESCE(io.idx_blks_hit, 0)::bigint AS blks_hit,
                 COALESCE(io.idx_blks_read, 0)::bigint AS blks_read
             FROM pg_stat_user_indexes i
             JOIN pg_statio_user_indexes io ON io.indexrelid = i.indexrelid
             ORDER BY bytes DESC",
        ).fetch_all(&self.0).await?;

        let hist: HistoryChunkRow = sqlx::query_as(
            "SELECT
                 COUNT(*)::bigint AS chunks,
                 COALESCE(SUM(octet_length(data)), 0)::bigint AS total_bytes,
                 COALESCE(AVG(octet_length(data))::double precision, 0) AS avg_bytes,
                 COALESCE(percentile_cont(0.95) WITHIN GROUP (ORDER BY octet_length(data)), 0)::double precision AS p95_bytes,
                 COALESCE(MAX(octet_length(data)), 0)::bigint AS max_bytes,
                 COUNT(*) FILTER (WHERE octet_length(data) < 4096)::bigint AS small_chunks,
                 COUNT(*) FILTER (WHERE max_ts IS NULL)::bigint AS null_max_ts
             FROM history",
        ).fetch_one(&self.0).await?;

        // Slice only byte 0 (`substring(data FROM 1 FOR 1)`) so Postgres doesn't detoast entire 10-40 KiB chunks.
        let formats: Vec<(i32, i64, i64)> = sqlx::query_as(
            "SELECT
                 CASE WHEN b BETWEEN 1 AND 4 THEN b ELSE 0 END AS fmt,
                 COUNT(*)::bigint AS chunks,
                 COALESCE(SUM(len), 0)::bigint AS bytes
             FROM (
                 SELECT
                     octet_length(data) AS len,
                     CASE WHEN octet_length(data) > 0
                          THEN get_byte(substring(data FROM 1 FOR 1), 0) ELSE 0 END AS b
                 FROM history
             ) h
             GROUP BY 1 ORDER BY 1",
        ).fetch_all(&self.0).await?;

        let (users, listens, skipped, duplicates): (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT
                 COUNT(*)::bigint,
                 COALESCE(SUM(listens), 0)::bigint,
                 COALESCE(SUM(skipped), 0)::bigint,
                 COALESCE(SUM(duplicates), 0)::bigint
             FROM users",
        ).fetch_one(&self.0).await?;

        let stored_rows = listens + skipped + duplicates;
        let bytes_per_stored_row = (stored_rows > 0).then(|| ((hist.total_bytes as f64 / stored_rows as f64) * 100.0).round() / 100.0);
        let uncounted_pct = (stored_rows > 0).then(|| round1((skipped + duplicates) as f64 * 100.0 / stored_rows as f64));
        let avg_rows_per_chunk = (hist.chunks > 0).then(|| round1(stored_rows as f64 / hist.chunks as f64));
        let small_chunks_pct = (hist.chunks > 0).then(|| round1(hist.small_chunks as f64 * 100.0 / hist.chunks as f64));

        let wal = self.pg_stat_wal().await;
        let checkpointer = self.pg_stat_checkpointer().await;
        let activity = self.pg_stat_activity().await;
        let orphans = if include_orphans { Some(self.orphan_dictionary_stats().await?) } else { None };
        let statements = self.pg_stat_statements().await;

        let tables_json: Vec<serde_json::Value> = tables.into_iter().map(|t| {
            let total_tup = t.live_tuples.saturating_add(t.dead_tuples);
            let dead_pct = (total_tup > 0).then(|| round1(t.dead_tuples as f64 * 100.0 / total_tup as f64));
            let hot_pct = (t.updates > 0).then(|| round1(t.hot_updates as f64 * 100.0 / t.updates as f64));
            serde_json::json!({
                "name": t.name,
                "total_bytes": t.total_bytes,
                "table_bytes": t.table_bytes,
                "index_bytes": t.index_bytes,
                "toast_bytes": t.toast_bytes,
                "live_tuples": t.live_tuples,
                "dead_tuples": t.dead_tuples,
                "dead_pct": dead_pct,
                "hot_updates": t.hot_updates,
                "updates": t.updates,
                "hot_pct": hot_pct,
                "seq_scan": t.seq_scan,
                "seq_tup_read": t.seq_tup_read,
                "idx_scan": t.idx_scan,
                "idx_tup_fetch": t.idx_tup_fetch,
                "cache_hit_ratio": hit_ratio(t.blks_hit, t.blks_read),
                "last_autovacuum": t.last_autovacuum,
                "autovacuum_count": t.autovacuum_count,
            })
        }).collect();

        let indexes_json: Vec<serde_json::Value> = indexes.into_iter().map(|i| {
            serde_json::json!({
                "table": i.table,
                "name": i.name,
                "bytes": i.bytes,
                "idx_scan": i.idx_scan,
                "idx_tup_read": i.idx_tup_read,
                "idx_tup_fetch": i.idx_tup_fetch,
                "cache_hit_ratio": hit_ratio(i.blks_hit, i.blks_read),
            })
        }).collect();

        let formats_json: serde_json::Map<String, serde_json::Value> = formats.into_iter().map(|(fmt, chunks, bytes)| {
            (format!("v{fmt}"), serde_json::json!({ "chunks": chunks, "bytes": bytes }))
        }).collect();

        Ok(serde_json::json!({
            "pool": self.pool_stats(),
            "database": {
                "size_bytes": overview.size_bytes,
                "numbackends": overview.numbackends,
                "blks_hit": overview.blks_hit,
                "blks_read": overview.blks_read,
                "cache_hit_ratio": hit_ratio(overview.blks_hit, overview.blks_read),
                "xact_commit": overview.xact_commit,
                "xact_rollback": overview.xact_rollback,
                "temp_files": overview.temp_files,
                "temp_bytes": overview.temp_bytes,
                "deadlocks": overview.deadlocks,
            },
            "tables": tables_json,
            "indexes": indexes_json,
            "history": {
                "chunks": hist.chunks,
                "total_bytes": hist.total_bytes,
                "avg_bytes": round1(hist.avg_bytes),
                "p95_bytes": round1(hist.p95_bytes),
                "max_bytes": hist.max_bytes,
                "small_chunks": hist.small_chunks,
                "small_chunks_pct": small_chunks_pct,
                "null_max_ts": hist.null_max_ts,
                "users": users,
                "counted_listens": listens,
                "skipped": skipped,
                "duplicates": duplicates,
                "stored_rows": stored_rows,
                "uncounted_pct": uncounted_pct,
                "avg_rows_per_chunk": avg_rows_per_chunk,
                "bytes_per_stored_row": bytes_per_stored_row,
                "formats": formats_json,
            },
            "wal": wal,
            "checkpointer": checkpointer,
            "activity": activity,
            "orphans": orphans,
            "statements": statements,
        }))
    }

    async fn pg_stat_wal(&self) -> serde_json::Value {
        let row: Result<WalStatRow, _> = sqlx::query_as(
            "SELECT
                 COALESCE(wal_records, 0)::bigint AS wal_records,
                 COALESCE(wal_fpi, 0)::bigint AS wal_fpi,
                 COALESCE(wal_bytes, 0)::bigint AS wal_bytes,
                 COALESCE(wal_buffers_full, 0)::bigint AS wal_buffers_full,
                 stats_reset::text AS stats_reset
             FROM pg_stat_wal",
        ).fetch_one(&self.0).await;
        match row {
            Ok(w) => serde_json::json!({
                "available": true,
                "wal_records": w.wal_records,
                "wal_fpi": w.wal_fpi,
                "wal_bytes": w.wal_bytes,
                "wal_buffers_full": w.wal_buffers_full,
                "stats_reset": w.stats_reset,
            }),
            Err(e) => serde_json::json!({ "available": false, "reason": e.to_string() }),
        }
    }

    async fn pg_stat_checkpointer(&self) -> serde_json::Value {
        let row: Result<CheckpointerStatRow, _> = sqlx::query_as(
            "SELECT
                 COALESCE(num_timed, 0)::bigint AS num_timed,
                 COALESCE(num_requested, 0)::bigint AS num_requested,
                 COALESCE(write_time, 0)::double precision AS write_time,
                 COALESCE(sync_time, 0)::double precision AS sync_time,
                 COALESCE(buffers_written, 0)::bigint AS buffers_written,
                 stats_reset::text AS stats_reset
             FROM pg_stat_checkpointer",
        ).fetch_one(&self.0).await;
        match row {
            Ok(c) => serde_json::json!({
                "available": true,
                "num_timed": c.num_timed,
                "num_requested": c.num_requested,
                "write_time_ms": round1(c.write_time),
                "sync_time_ms": round1(c.sync_time),
                "buffers_written": c.buffers_written,
                "stats_reset": c.stats_reset,
            }),
            Err(e) => serde_json::json!({ "available": false, "reason": e.to_string() }),
        }
    }

    async fn pg_stat_activity(&self) -> serde_json::Value {
        let rows: Result<Vec<ActivityRow>, _> = sqlx::query_as(
            "SELECT
                 COALESCE(state, 'unknown')::text AS state,
                 wait_event_type::text AS wait_event_type,
                 wait_event::text AS wait_event,
                 COUNT(*)::bigint AS count,
                 COALESCE(MAX(EXTRACT(EPOCH FROM (now() - xact_start))), 0)::double precision AS max_xact_secs,
                 COALESCE(MAX(EXTRACT(EPOCH FROM (now() - query_start))) FILTER (WHERE state <> 'idle'), 0)::double precision AS max_query_secs
             FROM pg_stat_activity
             WHERE datname = current_database() AND pid <> pg_backend_pid()
             GROUP BY 1, 2, 3
             ORDER BY count DESC",
        ).fetch_all(&self.0).await;
        match rows {
            Ok(rows) => {
                let longest_xact_secs = rows.iter().map(|r| r.max_xact_secs).fold(0.0_f64, f64::max);
                let lock_waits: i64 = rows.iter()
                    .filter(|r| r.wait_event_type.as_deref() == Some("Lock"))
                    .map(|r| r.count)
                    .sum();
                let states: Vec<serde_json::Value> = rows.into_iter().map(|r| serde_json::json!({
                    "state": r.state,
                    "wait_event_type": r.wait_event_type,
                    "wait_event": r.wait_event,
                    "count": r.count,
                    "max_xact_secs": round1(r.max_xact_secs),
                    "max_query_secs": round1(r.max_query_secs),
                })).collect();
                serde_json::json!({
                    "available": true,
                    "lock_waits": lock_waits,
                    "longest_xact_secs": round1(longest_xact_secs),
                    "states": states,
                })
            }
            Err(e) => serde_json::json!({ "available": false, "reason": e.to_string() }),
        }
    }

    async fn orphan_dictionary_stats(&self) -> Result<serde_json::Value> {
        let ratio = |total: i64, orphans: i64| serde_json::json!({
            "total": total,
            "orphans": orphans,
            "orphan_pct": (total > 0).then(|| round1(orphans as f64 * 100.0 / total as f64)),
        });
        // Put NOT EXISTS in WHERE (not COUNT FILTER), so Postgres pulls them up into Hash Anti Joins.
        let (artists_total, artists_orphans): (i64, i64) = sqlx::query_as(
            "SELECT
                 (SELECT COUNT(*)::bigint FROM artists),
                 (SELECT COUNT(*)::bigint FROM artists a WHERE
                     NOT EXISTS (SELECT 1 FROM user_artists ua WHERE ua.artist_id = a.id)
                     AND NOT EXISTS (SELECT 1 FROM user_artist_identities uai WHERE uai.artist_id = a.id)
                     AND NOT EXISTS (
                         SELECT 1 FROM artists child
                         JOIN user_artist_identities uai ON uai.artist_id = child.id
                         WHERE child.base_id = a.id
                     )
                     AND NOT EXISTS (SELECT 1 FROM guild_crowns gc WHERE gc.artist_id = a.id)
                     AND NOT EXISTS (SELECT 1 FROM track_credits tc WHERE tc.artist_id = a.id)
                     AND NOT EXISTS (SELECT 1 FROM track_credits tc WHERE tc.identity_id = a.id)
                 )",
        ).fetch_one(&self.0).await?;
        let (albums_total, albums_orphans): (i64, i64) = sqlx::query_as(
            "SELECT
                 (SELECT COUNT(*)::bigint FROM albums),
                 (SELECT COUNT(*)::bigint FROM albums a WHERE
                     NOT EXISTS (SELECT 1 FROM user_albums ua WHERE ua.album_id = a.id)
                 )",
        ).fetch_one(&self.0).await?;
        let (tracks_total, tracks_orphans): (i64, i64) = sqlx::query_as(
            "SELECT
                 (SELECT COUNT(*)::bigint FROM tracks),
                 (SELECT COUNT(*)::bigint FROM tracks t WHERE
                     NOT EXISTS (SELECT 1 FROM user_tracks ut WHERE ut.track_id = t.id)
                     AND NOT EXISTS (SELECT 1 FROM user_recording_identities uri WHERE uri.track_id = t.id)
                     AND NOT EXISTS (
                         SELECT 1 FROM tracks child
                         JOIN user_recording_identities uri ON uri.track_id = child.id
                         WHERE child.base_id = t.id
                     )
                 )",
        ).fetch_one(&self.0).await?;
        let (credits_total, credits_orphans): (i64, i64) = sqlx::query_as(
            "SELECT
                 (SELECT COUNT(*)::bigint FROM track_credits),
                 (SELECT COUNT(*)::bigint FROM track_credits tc WHERE NOT EXISTS (
                     SELECT 1 FROM tracks r
                     JOIN user_recording_identities uri ON uri.track_id = r.id
                     WHERE r.mbid = tc.recording AND r.base_id IS NOT NULL
                 ))",
        ).fetch_one(&self.0).await?;
        Ok(serde_json::json!({
            "artists": ratio(artists_total, artists_orphans),
            "albums": ratio(albums_total, albums_orphans),
            "tracks": ratio(tracks_total, tracks_orphans),
            "track_credits": ratio(credits_total, credits_orphans),
        }))
    }

    async fn pg_stat_statements(&self) -> serde_json::Value {
        let preload: String = sqlx::query_scalar("SHOW shared_preload_libraries")
            .fetch_one(&self.0).await.unwrap_or_default();
        if !preload.split(',').any(|s| s.trim() == "pg_stat_statements") {
            return serde_json::json!({
                "available": false,
                "reason": "pg_stat_statements is not in shared_preload_libraries (restart Postgres with updated docker-compose.yml)",
            });
        }
        // Best-effort extension creation once preloaded; harmless if already installed or non-superuser.
        let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass('pg_stat_statements')::text")
            .fetch_one(&self.0).await.ok().flatten();
        if exists.is_none() {
            let _ = sqlx::query("CREATE EXTENSION IF NOT EXISTS pg_stat_statements").execute(&self.0).await;
        }
        let rows: Result<Vec<StatementRow>, _> = sqlx::query_as(
            "SELECT
                 query,
                 calls,
                 total_exec_time,
                 mean_exec_time,
                 max_exec_time,
                 rows,
                 shared_blks_hit,
                 shared_blks_read,
                 temp_blks_written
             FROM pg_stat_statements
             WHERE dbid = (SELECT oid FROM pg_database WHERE datname = current_database())
             ORDER BY total_exec_time DESC
             LIMIT 25",
        ).fetch_all(&self.0).await;
        match rows {
            Ok(rows) => {
                let items: Vec<serde_json::Value> = rows.into_iter().map(|r| {
                    serde_json::json!({
                        "query": r.query,
                        "calls": r.calls,
                        "total_ms": round1(r.total_exec_time),
                        "mean_ms": round1(r.mean_exec_time),
                        "max_ms": round1(r.max_exec_time),
                        "rows": r.rows,
                        "shared_blks_hit": r.shared_blks_hit,
                        "shared_blks_read": r.shared_blks_read,
                        "cache_hit_ratio": hit_ratio(r.shared_blks_hit, r.shared_blks_read),
                        "temp_blks_written": r.temp_blks_written,
                    })
                }).collect();
                serde_json::json!({ "available": true, "top": items })
            }
            Err(e) => serde_json::json!({ "available": false, "reason": e.to_string() }),
        }
    }
}

#[cfg(all(test, feature = "db-tests"))]
pub(crate) fn test_database_url() -> String {
    std::env::var("TEST_DATABASE_URL")
        .expect("TEST_DATABASE_URL must be set when running with --features db-tests")
}

#[cfg(all(test, feature = "db-tests"))]
mod tests {
    use super::*;
    use crate::lb::{Listen, TrackMetadata};

    /// Rows a minute apart: plays of one track any closer are repeats of one play (see `history::mark_repeats`).
    #[cfg(feature = "db-tests")]
    fn spaced(entries: Vec<Entry>) -> Vec<Entry> {
        entries.into_iter().enumerate().map(|(i, e)| Entry { ts: e.ts + 60 * i as i64, ..e }).collect()
    }

    #[cfg(feature = "db-tests")]
    fn listen(ts: i64, artist: &str, track: &str, album: Option<&str>) -> Listen {
        Listen {
            listened_at: ts as f64,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: artist.into(),
                track_name: track.into(),
                release_name: album.map(Into::into),
                ..Default::default()
            },
        }
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn history_grouping_preserves_exact_metadata_when_base_mapping_is_missing() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(9011, "exact-metadata-regression", "token").await?;
        let recording = "5da64f24-f9a1-4800-aaee-000000000111";
        let artist = "5da64f24-f9a1-4800-aaee-000000000110";
        let entry = db.intern(&[Listen { listened_at: 100.0, recording_msid: None,
            track_metadata: TrackMetadata { artist_name: "Exact Metadata Artist".into(),
                track_name: "Mapped recording".into(), recording_mbid: Some(recording.into()),
                artist_mbid: Some(artist.into()), length_ms: Some(600_000), ..Default::default() } }]).await?[0];
        let legacy = Entry { ts: 1000, artist: 0, recording: 0, ..entry };
        db.store(id, vec![entry, legacy], true).await?;
        // intern tolerates a failed base mapping write before creating the exact identity rows.
        sqlx::query("UPDATE tracks SET mbid = NULL, length_ms = NULL WHERE id = $1").bind(entry.track).execute(&db.0).await?;
        let named_artist = db.find(Kind::Artist, "Exact Metadata Artist", None).await?.unwrap().0;
        sqlx::query("UPDATE artists SET mbid = NULL WHERE id = $1").bind(named_artist).execute(&db.0).await?;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        let h = bot.load(&db.user(id).await?).await?.unwrap();
        assert_eq!(h.entries, [entry, legacy]);
        assert_eq!(crate::stats::top(&h.entries, h.key(Kind::Track)), [(entry.track, 2)]);
        assert_eq!(crate::stats::top(&h.entries, h.key(Kind::Artist)), [(named_artist, 2)]);
        let facts = db.track_facts(&[entry.recording, entry.track]).await?;
        assert_eq!(facts[&h.entries[0].recording_key()].mbid.as_deref(), Some(recording));
        assert_eq!(crate::stats::average_length(&h.entries, |track| facts.get(&track).and_then(|f| f.length_ms).map(i64::from)), Some((600_000.0, 0.5)));
        db.delete_user(id).await?;
        Ok(())
    }

    /// A listen counts for every credited artist: the release's credit the player's tags carry, too.
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn credited_artists_count_in_counters_and_history() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(9021, "credited-artists", "token").await?;
        let (hart, reid, band) = ("5da64f24-f9a1-4800-aaee-000000000201", "5da64f24-f9a1-4800-aaee-000000000202", "5da64f24-f9a1-4800-aaee-000000000203");
        let meta: TrackMetadata = serde_json::from_value(serde_json::json!({
            "artist_name": "Credit Band, Credit Composer", "track_name": "Credit Song",
            "additional_info": {"artist_names": ["Credit Band", "Credit Composer"], "artist_mbids": [hart, band]},
            "mbid_mapping": {"artists": [{"artist_credit_name": "Credit Composer", "artist_mbid": hart},
                                         {"artist_credit_name": "Credit Actor", "artist_mbid": reid}],
                             "recording_name": "Credit Song", "recording_mbid": "5da64f24-f9a1-4800-aaee-000000000204"}}))?;
        let listens: Vec<Listen> = (0..3).map(|i| Listen { listened_at: 1000.0 + 600.0 * f64::from(i), recording_msid: None, track_metadata: meta.clone() }).collect();
        let entries = db.intern(&listens).await?;
        db.store(id, entries, true).await?;
        let find = |name: &'static str| { let db = db.clone(); async move { db.find(Kind::Artist, name, None).await.map(|f| f.unwrap().0) } };
        let (composer, actor, credited_band) = (find("Credit Composer").await?, find("Credit Actor").await?, find("Credit Band").await?);
        for artist in [composer, actor, credited_band] {
            assert_eq!(db.plays(Kind::Artist, artist, id, false).await?, 3, "artist {artist}");
            assert_eq!(db.who_knows(Kind::Artist, artist, None).await?.len(), 1);
        }
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        let h = bot.load(&db.user(id).await?).await?.unwrap();
        let mut top: Vec<u32> = crate::stats::top(&h.entries, h.key(Kind::Artist)).into_iter().map(|r| r.1).collect();
        top.sort_unstable();
        assert_eq!(top, [3, 3, 3], "each credited artist once per listen");
        assert!(h.entries.iter().all(|e| h.credits_artist(e, credited_band)));
        // Shares compare with all artist plays: 3 listens, each also counted for two other credited artists.
        db.add_members(9022, &[(9021, "Credited".into())]).await?;
        assert_eq!(db.member_artist_plays(9022, &[composer]).await?, [(id, "Credited".into(), 9, composer, 3)]);
        db.finish_index(id).await?;

        // "Song (feat. Guest)" shares the track row of the solo "Song" but not its credits: the guest gets only its
        // own recording's plays.
        let solo: TrackMetadata = serde_json::from_value(serde_json::json!({"artist_name": "Credit Composer", "track_name": "Feat Song",
            "mbid_mapping": {"artists": [{"artist_credit_name": "Credit Composer", "artist_mbid": hart}],
                             "recording_name": "Feat Song", "recording_mbid": "5da64f24-f9a1-4800-aaee-000000000205"}}))?;
        let featured: TrackMetadata = serde_json::from_value(serde_json::json!({"artist_name": "Credit Composer", "track_name": "Feat Song (feat. Credit Guest)",
            "mbid_mapping": {"artists": [{"artist_credit_name": "Credit Composer", "artist_mbid": hart}, {"artist_credit_name": "Credit Guest"}],
                             "recording_name": "Feat Song (feat. Credit Guest)", "recording_mbid": "5da64f24-f9a1-4800-aaee-000000000206"}}))?;
        let listens: Vec<Listen> = [solo.clone(), solo, featured].into_iter().enumerate()
            .map(|(i, m)| Listen { listened_at: 5000.0 + 600.0 * i as f64, recording_msid: None, track_metadata: m }).collect();
        let entries = db.intern(&listens).await?;
        assert_eq!(entries[0].track, entries[2].track, "one track row");
        db.store(id, entries, false).await?;
        let guest = find("Credit Guest").await?;
        assert_eq!(db.plays(Kind::Artist, guest, id, false).await?, 1);
        let h = bot.load(&db.user(id).await?).await?.unwrap();
        assert_eq!(crate::stats::top(&h.entries, h.key(Kind::Artist)).into_iter().find(|r| r.0 == guest).map(|r| r.1), Some(1));
        let solo = "5da64f24-f9a1-4800-aaee-000000000205";
        let guest = "5da64f24-f9a1-4800-aaee-000000000206";
        let mut tx = db.0.begin().await?;
        Db::write_feedback(&mut tx, id, &[(solo.into(), -1, 123), (guest.into(), 1, 124)]).await?;
        tx.commit().await?;
        let user = db.user(id).await?;
        let context = db.recording_context(&user, &[solo, guest, guest]).await?;
        assert_eq!(context[solo], (2, -1));
        assert_eq!(context[guest], (1, 1));
        let card = bot.collaborations(&h, 0, "Example", "all time").await?.build();
        let desc = card.description.unwrap();
        assert!(desc.contains("2 lineups") && desc.contains("66.7%") && desc.contains("Credit Guest"), "{desc}");
        assert!(desc.find("Credit Song").unwrap() < desc.find("Credit Guest").unwrap());
        for from in [6199, 6200, 6201] {
            let card = bot.collaborations(&h, from, "Example", "window").await?.build();
            assert_eq!(card.description.unwrap().contains("Credit Guest"), from <= 6200);
        }
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 20, r#"{"payload":{"listens":[{"track_metadata":{"artist_name":"A","track_name":"Now"}}]}}"#)]).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        bot.ingest.mark_recent(id);
        let ctx = crate::bot::Ctx { discord_id: 9021, guild: None, name: "Example".into(), received: std::time::Instant::now() };
        let recent = bot.recent(&ctx, &user, "").await?.embed;
        assert!(recent.footer.unwrap().text.contains("3 different tracks"));
        assert!(recent.description.unwrap().contains("2×"));
        server.await?;
        assert!(h.credit_summary(&h.entries).unwrap().contains("4 plays"));
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn recent_history_keeps_order_total_and_membership_across_chunks() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(351, "history-window", "token").await?;
        let first = db.intern(&[listen(100, "History Window", "Track", None)]).await?[0];
        let length = CHUNK * 6 + 1;
        let entries: Vec<_> = (0..length).map(|i| Entry { ts: first.ts + 60 * i as i64, ..first }).collect();
        db.store(id, entries.clone(), true).await?;
        let user = db.user(id).await?;
        db.add_members(352, &[(351, "History Window".into())]).await?;
        let start = CHUNK + 10;
        let cut = entries[start].ts;
        assert_eq!(db.history_since(&user, Some(352), cut).await?, Some((entries[start..].to_vec(), length as i32)));
        assert_eq!(db.history_since(&user, None, entries[length - 1].ts + 1).await?, Some((Vec::new(), length as i32)));
        let boundary = (CHUNK + 1) as i64;
        assert_eq!(db.milestone(&user, Some(boundary)).await?, Some((length as i64, boundary, Some(entries[CHUNK]))));
        assert_eq!(db.milestone(&user, Some(0)).await?, Some((length as i64, 0, None)));
        let default = crate::stats::last_milestone(length as i64);
        assert_eq!(db.milestone(&user, None).await?, Some((length as i64, default, Some(entries[default as usize - 1]))));
        db.remove_member(352, 351).await?;
        assert!(db.history_since(&user, Some(352), cut).await?.is_none());
        db.delete_user(id).await?;
        Ok(())
    }

    /// Needs a real Postgres: skipped when `TEST_DATABASE_URL` is not set.
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn store_who_knows_and_clear() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let a = db.upsert_user(1, "alice", "token-a").await?;
        let b = db.upsert_user(2, "bob", "token-b").await?;
        assert_eq!(db.token_for_discord(&db.user(a).await?, 1)?.as_deref().map(String::as_str), Some("token-a"));
        let raw: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE discord_hash IN (1, 2)").fetch_one(&db.0).await?;
        assert_eq!(raw, 0, "raw discord ids must not be stored");
        db.add_members(10, &[(1, "Alice".into()), (2, "Bob".into())]).await?;

        let first = vec![listen(100, "Radiohead", "Creep", Some("Pablo Honey")), listen(200, "radiohead", "creep", None)];
        db.store(a, db.intern(&first).await?, true).await?;
        db.store(a, db.intern(&[listen(300, "Radiohead", "Airbag", Some("OK Computer"))]).await?, false).await?;
        // A repeated timestamp is not counted.
        db.store(a, db.intern(&[listen(300, "Radiohead", "Airbag", Some("OK Computer"))]).await?, false).await?;
        db.store(b, db.intern(&[listen(150, "Radiohead", "Creep", None)]).await?, true).await?;

        let (artist, _) = db.find(Kind::Artist, "RADIOHEAD", None).await?.unwrap();
        let rows = db.who_knows(Kind::Artist, artist, Some(10)).await?;
        assert_eq!(rows.iter().map(|r| (r.name.as_str(), r.plays)).collect::<Vec<_>>(), [("Alice", 3), ("Bob", 1)]);
        assert_eq!((rows[0].listeners, rows[0].total), (2, 4));
        let (track, _) = db.find(Kind::Track, "radiohead", Some("CREEP")).await?.unwrap();
        assert_eq!(db.plays(Kind::Track, track, a, false).await?, 2);
        // History commands read the blobs back and name what they count.
        assert_eq!(db.history(&db.user(a).await?, None).await?.unwrap().iter().map(|e| e.ts).collect::<Vec<_>>(), [100, 200, 300]);
        assert_eq!(db.track_artists(&[track]).await?[&track], artist);
        assert!(db.names(Kind::Track, &[track]).await?[&track].eq_ignore_ascii_case("Radiohead - Creep"));
        assert!(db.names(Kind::Artist, &[artist]).await?[&artist].eq_ignore_ascii_case("Radiohead"));
        let user = db.user(a).await?;
        let artist_suggestions = db.top_names(&user, Kind::Artist, 1).await?;
        assert_eq!(artist_suggestions[0].1, 3);
        assert!(artist_suggestions[0].0.eq_ignore_ascii_case("Radiohead"));
        let track_suggestions = db.top_names(&user, Kind::Track, 1).await?;
        assert_eq!(track_suggestions[0].1, 2);
        assert!(track_suggestions[0].0.eq_ignore_ascii_case("Radiohead - Creep"));
        let album_suggestions = db.top_names(&user, Kind::Album, 5).await?;
        assert_eq!(album_suggestions.iter().map(|(_, plays)| *plays).collect::<Vec<_>>(), [1, 1]);
        assert!(album_suggestions.iter().any(|(name, _)| name.eq_ignore_ascii_case("Radiohead - Pablo Honey")));
        let mut plays = db.member_artist_plays(10, &[artist]).await?;
        plays.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(plays, [(a, "Alice".into(), 3, artist, 3), (b, "Bob".into(), 1, artist, 1)]);
        assert!(db.is_member(10, b).await? && !db.is_member(11, b).await?);
        // A hand-typed query is cleaned the same way as stored listens.
        assert_eq!(db.find(Kind::Track, "Radiohead feat. X", Some("Creep (Remastered)")).await?.map(|r| r.0), Some(track));
        assert_eq!(db.user(a).await?.last_ts, 300);
        assert_eq!(db.user(a).await?.listens, 3, "duplicate timestamp must not be counted");
        db.finish_index(a).await?;
        assert!(db.user(a).await?.indexed);
        assert_eq!(db.user(a).await?.lb_token, None, "the token is deleted once the first index is done");
        // Only users who listened in the last 30 days get the afternoon refresh.
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
        sqlx::query("UPDATE users SET indexed = true WHERE id = $1").bind(b).execute(&db.0).await?;
        db.store(b, db.intern(&[listen(now, "Radiohead", "Creep", None)]).await?, false).await?;
        let active: Vec<i32> = db.scheduled_users(false).await?.iter().map(|u| u.id).collect();
        assert!(active.contains(&b) && !active.contains(&a), "{active:?}");

        // Clearing an account must not depend on being able to decode its history.
        sqlx::query("UPDATE history SET data = $2 WHERE user_id = $1")
            .bind(a).bind(&b"corrupt history"[..]).execute(&db.0).await?;
        db.delete_user(a).await?;
        let rows = db.who_knows(Kind::Artist, artist, None).await?;
        assert_eq!(rows.iter().map(|r| r.plays).collect::<Vec<_>>(), [2], "only bob is left, with his two listens");
        let left: i64 = sqlx::query_scalar("SELECT count(*) FROM user_tracks WHERE user_id = $1").bind(a).fetch_one(&db.0).await?;
        assert_eq!(left, 0);
        let albums_left: i64 = sqlx::query_scalar("SELECT count(*) FROM user_albums WHERE user_id = $1").bind(a).fetch_one(&db.0).await?;
        assert_eq!(albums_left, 0);
        db.delete_user(b).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn membership_write_finishes_during_an_import() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let discord_id = 108;
        let id = db.upsert_user(discord_id, "membership-import-test", "token").await?;
        let import = db.begin_import(id).await?;
        let result = tokio::time::timeout(std::time::Duration::from_secs(2),
            db.add_members(108, &[(discord_id, "Display name".into())]),
        ).await;
        import.rollback().await?;
        let is_member = db.is_member(108, id).await?;
        db.delete_user(id).await?;
        result??;
        assert!(is_member);
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn concurrent_membership_write_cannot_survive_account_deletion() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let discord_id = 106;
        let id = db.upsert_user(discord_id, "membership-delete-test", "token").await?;
        let members = [(discord_id, "Display name".into())];
        db.add_members(106, &members).await?;

        let mut deletion = db.0.begin().await?;
        sqlx::query("DELETE FROM users WHERE id = $1").bind(id).execute(&mut *deletion).await?;
        let write = db.add_members(107, &members);
        tokio::pin!(write);
        // A different guild has no row to contend on. The writer must wait for the parent user.
        tokio::select! {
            result = &mut write => panic!("membership write finished before deletion committed: {result:?}"),
            _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {}
        }
        deletion.commit().await?;
        tokio::time::timeout(std::time::Duration::from_secs(5), write).await??;

        let remaining: i64 = sqlx::query_scalar("SELECT count(*) FROM guild_members WHERE user_id = $1")
            .bind(id).fetch_one(&db.0).await?;
        assert_eq!(remaining, 0);
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn legacy_profile_links_count_once_per_scope() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let mut tx = db.0.begin().await?;
        // Isolate a pre-0021 installation from concurrent tests and the unique index.
        sqlx::raw_sql("CREATE TEMP TABLE users(id int, lb_name text, discord_hash bigint);
            CREATE TEMP TABLE guild_members(guild_hash bigint, user_id int);
            CREATE TEMP TABLE guild_crowns(guild_hash bigint, user_id int);
            INSERT INTO users VALUES (1,'Ana',11),(2,'ANA',22),(3,'Bob',33);
            INSERT INTO guild_members VALUES (10,1),(10,2),(10,3),(20,2);
            INSERT INTO guild_crowns VALUES (10,2),(20,2);").execute(&mut *tx).await?;
        sqlx::raw_sql(AssertSqlSafe(include_str!("../migrations/0022_ranked_listeners.sql").replace("CREATE VIEW", "CREATE TEMP VIEW")))
            .execute(&mut *tx).await?;
        for (hash, conflict) in [(11_i64, false), (22, false), (33, true), (44, true)] {
            assert_eq!(sqlx::query_scalar::<_, bool>(LINK_CONFLICT).bind("ana").bind(hash)
                .fetch_one(&mut *tx).await?, conflict);
        }
        let ids: Vec<i32> = sqlx::query_scalar("SELECT id FROM ranked_users ORDER BY id").fetch_all(&mut *tx).await?;
        assert_eq!(ids, [1, 3]);
        let memberships: Vec<(i64, i32)> = sqlx::query_as("SELECT * FROM ranked_members ORDER BY 1,2").fetch_all(&mut *tx).await?;
        assert_eq!(memberships, [(10, 1), (10, 3), (20, 2)]);
        let crowns: Vec<i64> = sqlx::query_scalar("SELECT guild_hash FROM ranked_crowns").fetch_all(&mut *tx).await?;
        assert_eq!(crowns, [20]);
        sqlx::query("DELETE FROM users WHERE id = 1").execute(&mut *tx).await?;
        assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM ranked_users").fetch_one(&mut *tx).await?, 2);
        tx.rollback().await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn reindex_accounts_and_private_rows() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let discord_id = 101;
        let id = db.upsert_user(discord_id, "first", "token").await?;
        let history = db.intern(&[listen(200, "Audit Artist", "Song", None)]).await?;
        let track = history[0].track;
        db.store(id, history.clone(), true).await?;
        db.finish_index(id).await?;
        let first = db.user(id).await?;

        db.toggle_private(id).await?;
        assert_eq!(db.plays(Kind::Track, track, id, true).await?, 0);
        assert_eq!(db.plays(Kind::Track, track, id, false).await?, 1);
        db.add_members(110, &[(discord_id, "Old name".into())]).await?;
        assert_eq!(db.history(&first, Some(110)).await?, Some(history.clone()));
        db.replace_members(110, Vec::new()).await?;
        assert!(db.history(&first, Some(110)).await?.is_none());
        assert!(!db.is_member(110, id).await?);
        db.set_prefix(110, "!").await?;
        db.add_members(110, &[(discord_id, "Previous installation".into())]).await?;
        db.forget_guild(110).await?;
        assert!(db.prefix(110).await?.is_none());
        assert!(!db.is_member(110, id).await?);

        db.store(id, vec![Entry { ts: 100, ..history[0] }], true).await?;
        assert_eq!(db.user(id).await?.last_ts, 100);
        db.store(id, Vec::new(), true).await?;
        assert_eq!(db.user(id).await?.last_ts, 0);
        assert!(db.history(&first, None).await?.unwrap().is_empty());
        assert_eq!(db.upsert_user(discord_id, "second", "token").await?, id);
        assert!(!db.user(id).await?.indexed);
        db.finish_index(id).await?;
        db.store(id, history.clone(), false).await?;
        assert!(db.history(&first, None).await?.is_none());
        assert_eq!(db.history(&db.user(id).await?, None).await?, Some(history.clone()));
        assert!(db.indexed_account(&first).await?.is_none());
        assert!(db.current_account(&first).await?.is_none());
        let rec = "5da64f24-f9a1-4800-aaee-000000000205";
        let mut tx = db.0.begin().await?;
        Db::write_feedback(&mut tx, id, &[(rec.into(), 1, 123)]).await?;
        tx.commit().await?;
        assert!(db.recording_context(&first, &[rec]).await?.is_empty());
        assert_eq!(db.recording_context(&db.user(id).await?, &[rec]).await?[rec].1, 1);
        db.delete_user(id).await?;
        assert!(db.store(id, history, false).await.is_err());
        assert!(db.history(&first, None).await?.is_none());
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn incomplete_recording_facts_retry_without_losing_known_fields() -> Result<()> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let entries = db.intern(&[listen(1, "Metadata Retry Audit", "Missing date", None),
            listen(1, "Metadata Retry Audit", "Missing duration", None)]).await?;
        let ids: Vec<_> = entries.iter().map(|e| e.track).collect();
        db.set_track_mbids(&ids, &["5da64f24-f9a1-4800-aaee-000000000001", "5da64f24-f9a1-4800-aaee-000000000002"]).await?;
        use crate::lb::RecordingFacts;
        db.set_track_facts(&ids, &[RecordingFacts { length_ms: 200_000, released: 0 },
            RecordingFacts { length_ms: 0, released: 19_940_822 }]).await?;
        assert!(db.due_track_facts(&ids).await?.is_empty());
        sqlx::query("UPDATE tracks SET facts_retry_after = now() - interval '1 second' WHERE id = ANY($1)")
            .bind(&ids).execute(&db.0).await?;
        assert_eq!(db.due_track_facts(&ids).await?.len(), 2);
        const RESPONSE: &str = r#"{
            "5da64f24-f9a1-4800-aaee-000000000001": {"recording": {"first_release_date": "1994-08-22"}},
            "5da64f24-f9a1-4800-aaee-000000000002": {"recording": {"length": 200000}}
        }"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 10, RESPONSE)]).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let facts = bot.track_facts(&ids, crate::meta::TrackField::RecordingDetails).await?;
        for facts in facts.values() {
            assert_eq!((facts.length_ms, facts.released), (Some(200_000), Some(19_940_822)));
        }
        assert!(db.due_track_facts(&ids).await?.is_empty());
        assert_eq!(server.await?.len(), 1);
        // Return the reusable dictionary fixtures to an unqueried state for another run.
        sqlx::query("UPDATE tracks SET length_ms = NULL, released = NULL, facts_retry_after = NULL WHERE id = ANY($1)")
            .bind(&ids).execute(&db.0).await?;
        Ok(())
    }

    /// Ids and lengths that come with listens are kept; lookups and facts fill in the rest. Needs Postgres.
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn name_counters_and_exact_identities_survive_the_same_second() -> Result<()> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(402, "exact-identities", "token").await?;
        db.add_members(402, &[(402, "Exact".into())]).await?;
        let mapped = |n: u32| Listen {
            listened_at: 100.0 + f64::from(n) / 10.0,
            recording_msid: Some(format!("source-{n}")),
            track_metadata: crate::lb::TrackMetadata {
                artist_name: "Exact Namesakes".into(),
                track_name: "Same title".into(),
                artist_mbid: Some(format!("35a89430-bac3-4172-9c87-{n:012x}")),
                recording_mbid: Some(format!("3cc2a71a-9376-4c4e-8563-{n:012x}")),
                ..Default::default()
            },
        };
        let entries = db.intern(&[mapped(1), mapped(2)]).await?;
        assert_eq!(entries[0].track, entries[1].track);
        assert_ne!(entries[0].recording_key(), entries[1].recording_key());
        assert_ne!(entries[0].artist, entries[1].artist);
        db.store(id, vec![entries[0]], true).await?;
        assert_eq!(db.append_listens(id, entries.clone()).await?, 1);
        assert_eq!(db.append_listens(id, entries.clone()).await?, 0);
        let user = db.user(id).await?;
        assert_eq!(db.history(&user, None).await?.unwrap(), entries);
        assert_eq!(db.plays(Kind::Track, entries[0].track, id, false).await?, 2);
        assert!(db.track_facts(&[entries[0].track]).await?[&entries[0].track].mbid.is_none());
        assert_eq!(db.server_artist_counts(402).await?, [(entries[0].artist.min(entries[1].artist), 1), (entries[0].artist.max(entries[1].artist), 1)]);
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        let h = bot.load(&user).await?.unwrap();
        for kind in [Kind::Artist, Kind::Track] {
            assert_eq!(crate::stats::top(&h.entries, h.key(kind)).len(), 2);
            assert_eq!(crate::stats::streak(&h.entries, h.key(kind)).unwrap().1, 1);
        }
        for entry in &entries {
            for (kind, exact) in [(Kind::Artist, entry.artist), (Kind::Track, entry.recording)] {
                assert_eq!(db.plays(kind, exact, id, false).await?, 1);
                let rows = db.who_knows(kind, exact, Some(402)).await?;
                assert_eq!((rows[0].plays, rows[0].total), (1, 1));
            }
        }
        let mapping = serde_json::json!({"recording_mbid": mapped(2).track_metadata.recording_mbid,
            "artist_mbids": [mapped(2).track_metadata.artist_mbid]});
        assert!(matches!(db.find_mapped(Kind::Track, "Exact Namesakes", Some("Same title"), &mapping).await?, IdentityMatch::Found(id, _) if id == entries[1].recording));
        assert!(matches!(db.find_mapped(Kind::Artist, "Exact Namesakes", None, &mapping).await?, IdentityMatch::Found(id, _) if id == entries[1].artist));
        assert_eq!(db.find_mapped(Kind::Artist, "Exact Namesakes", None, &serde_json::Value::Null).await?, IdentityMatch::Unresolved);
        assert!(bot.subject(&user, Kind::Artist, Some("Exact Namesakes".into())).await?.is_err());
        let artists = [entries[0].artist, entries[1].artist];
        assert_eq!(db.member_artist_plays(402, &artists).await?.len(), 2);
        // Unmapped legacy listens remain separate when the name is ambiguous.
        db.append_listens(id, vec![Entry { ts: 200, artist: 0, recording: 0, ..entries[0] }]).await?;
        let h = bot.load(&db.user(id).await?).await?.unwrap();
        assert_eq!(crate::stats::top(&h.entries, h.key(Kind::Artist)).len(), 3);
        let base_artist = db.find(Kind::Artist, "Exact Namesakes", None).await?.unwrap().0;
        assert_eq!(db.member_artist_plays(402, &[base_artist]).await?[0].4, 1);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn artist_rankings_merge_legacy_and_exact_rows_before_limiting() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(405, "merged-ranking", "token").await?;
        db.add_members(405, &[(405, "Merged".into())]).await?;
        let branded = format!("Merged Artist {}", std::process::id());
        let other = format!("Other Artist {}", std::process::id());
        let mut first = listen(100, &branded, "Song", None);
        first.track_metadata.artist_mbid = Some("bafcac03-4635-4b1c-86ef-9842b41dbf7d".into());
        first.track_metadata.recording_mbid = Some("5da64f24-f9a1-4800-aaee-000000000004".into());
        let mut second = listen(100, &other, "Other", None);
        second.track_metadata.artist_mbid = Some("2758e04b-16f9-491e-b653-2ac5aa1ceb8c".into());
        let exact = db.intern(&[first, second]).await?;
        let old = Entry { artist: 0, recording: 0, ..exact[0] };
        let entries = [vec![old; 30], vec![exact[0]; 20], vec![exact[1]; 40]].concat();
        db.store(id, spaced(entries), true).await?;
        let named = db.find(Kind::Artist, &branded, None).await?.unwrap().0;
        assert_eq!(db.server_artist_counts(405).await?.first(), Some(&(named, 50)));
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        assert_eq!(bot.ranked_artists(vec![(exact[1].artist, 40), (named, 30), (exact[0].artist, 20)], 1).await?.0, [(named, 50)]);
        let h = bot.load(&db.user(id).await?).await?.unwrap();
        assert_eq!(crate::stats::top(&h.entries, h.key(Kind::Artist))[0], (named, 50));
        assert_eq!(crate::stats::top(&h.entries, h.key(Kind::Track))[0], (exact[0].track, 50));
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn server_ranking_resolves_aliases_before_selecting_the_winner() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(406, "ranking-alias", "token").await?;
        db.add_members(406, &[(406, "Alias".into())]).await?;
        let alias = format!("Artist Alias {}", std::process::id());
        let mbid = "bafcac03-4635-4b1c-86ef-9842b41dbf7d";
        let mut artist = listen(100, "Ranked Artist", "Song", None);
        artist.track_metadata.artist_mbid = Some(mbid.into());
        let mut other = listen(100, "Ranked Other", "Other", None);
        other.track_metadata.artist_mbid = Some("2758e04b-16f9-491e-b653-2ac5aa1ceb8c".into());
        let entries = db.intern(&[artist, other, listen(100, &alias, "Another Song", None)]).await?;
        db.store(id, spaced([vec![entries[0]; 30], vec![entries[1]; 40], vec![entries[2]; 20]].concat()), true).await?;
        let candidates = db.server_artist_counts(406).await?;
        assert_eq!(candidates[0], (entries[1].artist, 40));
        let response: &'static str = format!(r#"[{{"index":0,"artist_credit_name":"{alias}","artist_mbids":["{mbid}"],"recording_mbid":"d08a3fd4-93c4-49fc-b3ac-827c543124c0"}}]"#).leak();
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([(200, 20, response)]))).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let (ranked, mbids) = bot.ranked_artists(candidates, 1).await?;
        assert_eq!(ranked, [(entries[0].artist, 50)]);
        assert_eq!(mbids[&ranked[0].0], mbid);
        assert_eq!(server.await?.len(), 1);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn mapping_facts_and_settings() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        // Names are new on every run: the name tables are shared and keep what earlier runs found.
        let tag = std::process::id();
        let (mapped_artist, other_artist) = (format!("Mapped {tag}"), format!("Unmapped {tag}"));
        let u = db.upsert_user(201, "carol", "token-c").await?;
        db.add_members(210, &[(201, "Carol".into())]).await?;
        let (artist_mbid, recording_mbid) = ("8f6bd1e4-fbe1-4f50-aa9b-94c450ec0f11", "e97f805a-ab48-4c52-855e-07049142113d");
        let mut mapped = listen(100, &mapped_artist, "Song", None);
        mapped.track_metadata.artist_mbid = Some(artist_mbid.into());
        mapped.track_metadata.recording_mbid = Some(recording_mbid.into());
        let mut timed = listen(200, &other_artist, "Tune", None);
        timed.track_metadata.length_ms = Some(180_000);
        let listens = [mapped, timed, listen(300, &other_artist, "Tune", None), listen(400, &other_artist, "Other", None)];
        db.store(u, db.intern(&listens).await?, true).await?;

        let (a, _) = db.find(Kind::Artist, &mapped_artist, None).await?.unwrap();
        let (o, _) = db.find(Kind::Artist, &other_artist, None).await?.unwrap();
        let (song, _) = db.find(Kind::Track, &mapped_artist, Some("Song")).await?.unwrap();
        let (tune, _) = db.find(Kind::Track, &other_artist, Some("Tune")).await?.unwrap();
        let (lone, _) = db.find(Kind::Track, &other_artist, Some("Other")).await?.unwrap();
        assert_eq!(db.artist_mbids(&[a, o]).await?, HashMap::from([(a, artist_mbid.to_owned())]));
        let facts = db.track_facts(&[song, tune, lone]).await?;
        assert_eq!(facts[&song], TrackFacts { mbid: Some(recording_mbid.into()), length_ms: None, released: None });
        assert_eq!(facts[&tune], TrackFacts { mbid: None, length_ms: Some(180_000), released: None });

        // A lookup that finds nothing marks the track as looked up; one that finds an id leaves its facts to fetch.
        let found = "13dd61c7-0000-4000-8000-000000000001";
        db.retry_track_lookups_later(&[tune]).await?;
        db.set_track_mbids(&[lone], &[found]).await?;
        db.set_track_facts(&[song], &[crate::lb::RecordingFacts { length_ms: 200_000, released: 19_940_822 }]).await?;
        // A late answer for the same track doesn't replace what is known.
        db.set_track_facts(&[song], &[crate::lb::RecordingFacts::default()]).await?;
        let facts = db.track_facts(&[song, tune, lone]).await?;
        assert_eq!(facts[&song], TrackFacts { mbid: Some(recording_mbid.into()), length_ms: Some(200_000), released: Some(19_940_822) });
        assert_eq!(facts[&tune], TrackFacts { mbid: None, length_ms: Some(180_000), released: Some(0) });
        assert_eq!(facts[&lone], TrackFacts { mbid: Some(found.into()), length_ms: None, released: None });

        assert_eq!(db.artist_lookup_tracks(&[o]).await?[&o], tune, "two plays beat one");
        let exact = db.history(&db.user(u).await?, None).await?.unwrap()[0].artist;
        assert_ne!(a, exact);
        assert_eq!(db.server_artist_counts(210).await?, [(o, 3), (exact, 1)]);
        db.set_tz(u, Some("Europe/Istanbul")).await?;
        assert_eq!(db.user(u).await?.tz.as_deref(), Some("Europe/Istanbul"));
        db.set_obscurity(u, "carol", 63).await?;
        db.set_obscurity(u, "carols-old-account", 5).await?;
        assert_eq!(db.member_obscurity(210).await?, [(u, "Carol".to_owned(), 63)]);
        db.delete_user(u).await?;
        Ok(())
    }

    /// Startup checks: counters are rebuilt once, a different `TOKEN_KEY` is refused, and so is a database whose
    /// rows predate hashed ids. Uses its own database, because it rewrites `app_state`.
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn startup_checks_key_ids_and_rebuilds_counters_once() -> Result<()> {
        let url = crate::db::test_database_url();
        let name = format!("lbbot_migration_test_{}", std::process::id());
        let admin = PgPoolOptions::new().max_connections(1).connect(&url).await?;
        sqlx::query(AssertSqlSafe(format!("DROP DATABASE IF EXISTS {name}"))).execute(&admin).await?;
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {name}"))).execute(&admin).await?;
        let (base, _) = url.rsplit_once('/').expect("database url has a path");
        let db = connect(&format!("{base}/{name}"), Arc::new(crate::crypto::test_crypto())).await?;

        let id = db.upsert_user(555, "startup", "token").await?;
        let mut mapped = listen(100, "Migration Artist", "Existing recording", None);
        mapped.track_metadata.recording_mbid = Some("5da64f24-f9a1-4800-aaee-000000000003".into());
        let entry = db.intern(&[mapped]).await?[0];
        db.store(id, vec![entry], true).await?;
        // Simulate extended history written before recording counters existed.
        sqlx::query("DELETE FROM user_recording_identities").execute(&db.0).await?;
        sqlx::query("DELETE FROM app_state WHERE name = 'recording_counts'").execute(&db.0).await?;
        db.backfill_recording_counts().await?;
        db.backfill_recording_counts().await?; // a second start must not count twice
        assert_eq!(db.plays(Kind::Track, entry.recording, id, false).await?, 1);
        db.migrate_hashed_ids().await?;

        let other = Db(
            db.0.clone(),
            Arc::new(crate::crypto::Crypto::from_base64("HxwdHh8AAQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRo=")?),
            Arc::default(),
        );
        assert!(other.migrate_hashed_ids().await.is_err(), "a different TOKEN_KEY must be refused");
        db.0.close().await;

        // A database from before migration 0003 is refused before any migration runs, so 92c089e can still open it.
        sqlx::query(AssertSqlSafe(format!("DROP DATABASE {name}"))).execute(&admin).await?;
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {name}"))).execute(&admin).await?;
        let old = PgPoolOptions::new().max_connections(1).connect(&format!("{base}/{name}")).await?;
        sqlx::raw_sql("CREATE TABLE users (id serial PRIMARY KEY, discord_id bigint); CREATE TABLE guilds (id bigint);
                       CREATE TABLE guild_members (guild_id bigint); INSERT INTO users (discord_id) VALUES (555)").execute(&old).await?;
        let refused = connect(&format!("{base}/{name}"), Arc::new(crate::crypto::test_crypto())).await.err().expect("refused").to_string();
        assert!(refused.contains("92c089e"), "{refused}");
        let migrated: Option<String> = sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations')::text").fetch_one(&old).await?;
        assert_eq!(migrated, None, "no migration ran");
        old.close().await;
        sqlx::query(AssertSqlSafe(format!("DROP DATABASE {name}"))).execute(&admin).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn single_exact_track_identity_does_not_conflict_with_null_base_and_is_excluded_from_artist_lookup() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let u = db.upsert_user(212, "single-identity", "token").await?;
        assert!(db.is_registered(212));

        let uniq = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let artist = format!("Identity Conflict Artist {uniq}");
        let unmapped = listen(100, &artist, "Exact First", None);
        let entries = db.intern(&[unmapped]).await?;
        let track = entries[0].track;
        db.store(u, entries, true).await?;

        let exact_mbid = "7a3c9e00-0000-4000-8000-000000000001";
        // intern_identities + save_mapping would set base mbid via save_mapping; simulate a base row whose
        // mbid stays NULL while a single exact identity row exists for the base track.
        db.intern_identities("tracks", std::iter::once((track, exact_mbid))).await?;
        let facts = db.track_facts(&[track]).await?;
        assert_eq!(facts[&track], TrackFacts { mbid: None, length_ms: None, released: None });

        let (artist_id, _) = db.find(Kind::Artist, &artist, None).await?.unwrap();
        let identity_id: i32 = sqlx::query_scalar("SELECT id FROM tracks WHERE base_id = $1").bind(track).fetch_one(&db.0).await?;
        assert_ne!(identity_id, track);
        // If only identity rows appear with no eligible base track, artist_lookup_tracks must not return an identity row.
        sqlx::query("UPDATE tracks SET name = '   ' WHERE id = $1").bind(track).execute(&db.0).await?;
        assert!(db.artist_lookup_tracks(&[artist_id]).await?.is_empty());

        db.delete_user(u).await?;
        assert!(!db.is_registered(212));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn only_the_newest_second_keeps_its_source() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let u = db.upsert_user(214, "trimmed-sources", "token").await?;
        let mut batch = vec![listen(100, "Trim Artist", "Old", None), listen(200, "Trim Artist", "New", None)];
        for (i, l) in batch.iter_mut().enumerate() {
            l.recording_msid = Some(format!("trim-msid-{i}"));
        }
        db.store(u, db.intern(&batch).await?, true).await?;
        let stored = |db: Db| async move {
            let data: Vec<u8> = sqlx::query_scalar("SELECT data FROM history WHERE user_id = $1 AND seq = 0").bind(u).fetch_one(&db.0).await?;
            anyhow::Ok(history::decode(&data)?.iter().map(|e| (e.ts, e.source != 0)).collect::<Vec<_>>())
        };
        assert_eq!(stored(db.clone()).await?, [(100, false), (200, true)]);
        // The newest second still deduplicates by source.
        assert_eq!(db.append_listens(u, db.intern(&batch[1..]).await?).await?, 0);

        // A history written before trimming is trimmed once at startup. Test this user directly so parallel
        // tests on the shared DB never lose the global `trimmed_sources` flag or have their users locked.
        let full = db.intern(&batch).await?;
        sqlx::query("UPDATE history SET data = $2 WHERE user_id = $1 AND seq = 0").bind(u).bind(history::encode(&full)).execute(&db.0).await?;
        db.trim_user_sources(u).await?;
        assert_eq!(stored(db.clone()).await?, [(100, false), (200, true)]);

        // An empty newest chunk doesn't stop the older ones from being trimmed.
        sqlx::query("UPDATE history SET data = $2 WHERE user_id = $1 AND seq = 0").bind(u).bind(history::encode(&full)).execute(&db.0).await?;
        sqlx::query("INSERT INTO history (user_id, seq, data) VALUES ($1, 1, $2)").bind(u).bind(history::encode(&[])).execute(&db.0).await?;
        db.trim_user_sources(u).await?;
        assert_eq!(stored(db.clone()).await?, [(100, false), (200, true)]);
        sqlx::query("DELETE FROM history WHERE user_id = $1 AND seq = 1").bind(u).execute(&db.0).await?;

        // A chunk that doesn't decode is left alone instead of stopping the bot from starting.
        sqlx::query("UPDATE history SET data = '\\x02ff' WHERE user_id = $1 AND seq = 0").bind(u).execute(&db.0).await?;
        db.trim_user_sources(u).await?;
        db.delete_user(u).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn cross_chunk_same_second_overlap_reconciles() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let u = db.upsert_user(213, "chunk-edge", "token").await?;
        // Store CHUNK + 2 listens all at ts=500 so seq 0 and seq 1 both hold ts=500.
        let mut batch = vec![listen(500, "Edge Artist", "Edge Track", None); CHUNK + 2];
        for (i, l) in batch.iter_mut().enumerate() {
            l.recording_msid = Some(format!("msid-{i}"));
        }
        let entries = db.intern(&batch).await?;
        db.store(u, entries, true).await?;

        // Appending the trailing listen again (same second and msid) must deduplicate across chunks.
        let overlap = db.intern(&[batch.last().unwrap().clone()]).await?;
        assert_eq!(db.append_listens(u, overlap).await?, 0);
        // All rows are kept; one track repeated within a second counts once.
        assert_eq!(db.user(u).await?.stored_rows(), CHUNK as i64 + 2);
        assert_eq!(db.user(u).await?.listens, 1);
        db.delete_user(u).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn skips_and_repeats_are_stored_but_never_counted() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(407, "uncounted-rows", "token").await?;
        let played = |ts: i64, track: &str, played_ms: Option<i32>| {
            let mut l = listen(ts, "Uncounted Artist", track, Some("Album"));
            l.track_metadata.length_ms = Some(200_000);
            l.track_metadata.played_ms = played_ms;
            l
        };
        // A full play, its copy from a second scrobbler, a 10 s skip, then a real replay.
        let rows = db.intern(&[played(1000, "Song", None), played(1010, "Song", None), played(1300, "Other", Some(10_000)),
            played(1400, "Song", Some(190_000))]).await?;
        assert_eq!(rows[2].uncounted, Some(crate::history::Uncounted::Skip));
        db.store(id, rows.clone(), true).await?;
        let user = db.user(id).await?;
        assert_eq!((user.listens, user.skipped, user.duplicates, user.stored_rows()), (2, 1, 1, 4));
        assert_eq!(db.plays(Kind::Track, rows[0].track, id, false).await?, 2);
        assert_eq!(db.plays(Kind::Track, rows[2].track, id, false).await?, 0);
        assert_eq!(db.plays(Kind::Album, rows[0].album, id, false).await?, 2);
        let artist = db.find(Kind::Artist, "Uncounted Artist", None).await?.unwrap().0;
        assert_eq!(db.plays(Kind::Artist, artist, id, false).await?, 2);
        let history = db.history(&user, None).await?.unwrap();
        assert_eq!(history.iter().map(|e| e.ts).collect::<Vec<_>>(), [1000, 1400]);
        assert_eq!(db.milestone(&user, Some(2)).await?.map(|m| m.2.map(|e| e.ts)), Some(Some(1400)));
        assert_eq!(user.uncounted_note(), " Not counted (like Last.fm): 1 short skip (under 30s or half the song) and 1 duplicate play (double-tracking or overlapping imports).");
        // A 10 minute track restarted after 4½ minutes is a second play: Last.fm counts one after 4 minutes.
        let mut long = played(5000, "Long", None);
        long.track_metadata.length_ms = Some(600_000);
        let mut again = long.clone();
        again.listened_at = 5270.0;
        let long_rows = db.intern(&[long, again]).await?;
        assert_eq!(long_rows[0].half_length, 240);
        db.append_listens(id, long_rows).await?;
        assert_eq!(db.user(id).await?.listens, 4);
        // A re-sent copy right after the stored tail is a repeat too.
        assert_eq!(db.append_listens(id, db.intern(&[played(5280, "Long", None)]).await?).await?, 0);
        assert_eq!(db.user(id).await?.duplicates, 2);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn album_hints_are_kept_and_one_lookup_claims_them() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let artist = format!("Hinted Artist {}", std::process::id());
        let mut tagged = listen(100, &artist, "Song", Some("Hinted Album"));
        tagged.track_metadata.release_mbid = Some("d0b24c41-8562-47fb-bfe7-5f03397c41c7".into());
        let mut spotify = listen(200, &artist, "Song", Some("Hinted Album"));
        spotify.track_metadata.spotify_album = Some("7dUxfVqKIjBK0vqR1GxAjr".into());
        let rows = db.intern(&[tagged, spotify]).await?;
        assert_eq!(rows[0].album, rows[1].album);
        let album = rows[0].album;
        let hints = db.claim_album_release(album).await?.expect("hints to look up");
        assert_eq!((hints.release_hint.as_deref(), hints.spotify_album.as_deref(), hints.group_mbid), (Some("d0b24c41-8562-47fb-bfe7-5f03397c41c7"), Some("7dUxfVqKIjBK0vqR1GxAjr"), None));
        assert!(db.claim_album_release(album).await?.is_none(), "a second card doesn't start another lookup");
        db.release_album_claim(album).await?;
        assert!(db.claim_album_release(album).await?.is_some(), "a failed lookup is tried again");
        db.set_album_release(album, "16687dd5-e875-4db5-9423-30fd80363c7e").await?;
        assert_eq!(db.album_release(album).await?.as_deref(), Some("16687dd5-e875-4db5-9423-30fd80363c7e"));
        db.set_album_cover_url(album, "https://image-cdn-fa.spotifycdn.com/image/testcover").await?;
        let cover = &db.album_covers(&[album]).await?[&album];
        assert_eq!(cover.release.as_deref(), Some("16687dd5-e875-4db5-9423-30fd80363c7e"));
        assert_eq!(cover.spotify_album.as_deref(), Some("7dUxfVqKIjBK0vqR1GxAjr"));
        assert_eq!(cover.cover_url.as_deref(), Some("https://image-cdn-fa.spotifycdn.com/image/testcover"));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_repeat_right_after_a_chunk_boundary_is_found() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(410, "chunk-boundary-repeat", "token").await?;
        let artist = format!("Boundary Artist {}", std::process::id());
        let rows = db.intern(&[listen(0, &artist, "Filler", None), listen(0, &artist, "Last", None)]).await?;
        // "Last" ends a full first chunk; the second chunk holds one other play.
        let mut first: Vec<Entry> = (0..CHUNK as i64 - 1).map(|i| Entry { ts: 60 * i, track: rows[0].track + 1_000_000 + i as i32, ..rows[0] }).collect();
        let end = 60 * CHUNK as i64;
        first.push(Entry { ts: end, ..rows[1] });
        first.push(Entry { ts: end + 5, track: rows[0].track, ..rows[0] });
        db.store(id, first, true).await?;
        // A second scrobbler's copy of "Last" arrives in a later update.
        assert_eq!(db.append_listens(id, vec![Entry { ts: end + 10, ..rows[1] }]).await?, 0);
        assert_eq!(db.user(id).await?.duplicates, 1);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn crowns_blocks_and_wk_alias_merging() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let guild = 880_000 + i64::from(tag);
        let u1 = db.upsert_user(880_001 + i64::from(tag), &format!("crown-a-{tag}"), "tok").await?;
        let u2 = db.upsert_user(880_002 + i64::from(tag), &format!("crown-b-{tag}"), "tok").await?;
        db.add_members(guild, &[(880_001 + i64::from(tag), "Alice".into()), (880_002 + i64::from(tag), "Bob".into())]).await?;

        // Two spellings sharing one MBID must merge in WhoKnows and plays().
        let mbid = "5da64f24-f9a1-4800-aaee-000000000999";
        let mut a1 = listen(100, &format!("Alias One {tag}"), "Track A", Some("Alb"));
        a1.track_metadata.artist_mbid = Some(mbid.into());
        let mut a2 = listen(100, &format!("Alias Two {tag}"), "Track B", Some("Alb"));
        a2.track_metadata.artist_mbid = Some(mbid.into());
        let e1 = db.intern(&[a1]).await?[0];
        let e2 = db.intern(&[a2]).await?[0];
        db.store(u1, spaced(vec![e1; 20].into_iter().chain(vec![e2; 15]).collect()), true).await?;
        db.store(u2, spaced(vec![e2; 30]), true).await?;

        let artist_id = db.find(Kind::Artist, &format!("Alias One {tag}"), None).await?.unwrap().0;
        assert_eq!(db.plays(Kind::Artist, artist_id, u1, false).await?, 35);
        assert_eq!(db.plays(Kind::Artist, artist_id, u2, false).await?, 30);
        let wk = db.who_knows(Kind::Artist, artist_id, Some(guild)).await?;
        assert_eq!(wk.len(), 2);
        assert_eq!((wk[0].user_id, wk[0].plays), (u1, 35));
        assert_eq!((wk[1].user_id, wk[1].plays), (u2, 30));

        db.finish_index(u1).await?;
        db.finish_index(u2).await?;
        let verified = HashMap::from([(u1, db.user(u1).await?.lb_name), (u2, db.user(u2).await?.lb_name)]);
        // Alice claims the crown.
        let claimed = db.reconcile_crown(guild, artist_id, &wk).await?.expect("crown claimed");
        assert_eq!(claimed.holder_id, u1);
        assert!(claimed.note.as_deref().is_some_and(|n| n.contains("Alice")));

        // Bob ties Alice at 35: incumbent Alice keeps the crown!
        db.append_listens(u2, spaced((0..5).map(|i| Entry { ts: 500_000 + i * 60, ..e2 }).collect())).await?;
        let wk_tie = db.who_knows(Kind::Artist, artist_id, Some(guild)).await?;
        let kept = db.reconcile_crown(guild, artist_id, &wk_tie).await?.expect("crown kept");
        assert_eq!(kept.holder_id, u1);
        assert!(kept.note.is_none());

        // Bob passes Alice at 36: Bob steals the crown.
        db.append_listens(u2, vec![Entry { ts: 600_000, ..e2 }]).await?;
        let wk_steal = db.who_knows(Kind::Artist, artist_id, Some(guild)).await?;
        let stolen = db.reconcile_crown(guild, artist_id, &wk_steal).await?.expect("crown stolen");
        assert_eq!(stolen.holder_id, u2);
        assert!(stolen.note.as_deref().is_some_and(|n| n.contains("Bob") && n.contains("Alice")));
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        assert_eq!(db.crown_leaderboard(guild, 10).await?[0].0, u2);
        // Reconciling via the second alias ID must not create a duplicate crown.
        let alias_two_id = db.find(Kind::Artist, &format!("Alias Two {tag}"), None).await?.unwrap().0;
        let _ = db.reconcile_crown(guild, alias_two_id, &wk_steal).await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        // server_top_alltime merges artist aliases and counts distinct listeners.
        let top_srv = db.server_top_alltime(guild, Kind::Artist, ServerSort::Plays, 5).await?;
        assert_eq!((top_srv[0].2, top_srv[0].3), (71, 2));
        let top_by_listeners = db.server_top_alltime(guild, Kind::Artist, ServerSort::Listeners, 5).await?;
        assert_eq!((top_by_listeners[0].2, top_by_listeners[0].3), (71, 2));
        let top_by_avg = db.server_top_alltime(guild, Kind::Artist, ServerSort::Avg, 5).await?;
        assert_eq!((top_by_avg[0].2, top_by_avg[0].3), (71, 2));
        // Eclectic leader & server roulette pick.
        assert!(db.server_eclectic_leader(guild).await?.is_some());
        assert!(db.random_server_pick(guild, u2).await?.is_some(), "u1 has Track A with 20 plays, unheard by u2");

        // A refresh cannot transfer the crown if the holder was not checked.
        let (_, deferred) = db.who_knows_and_reconcile_crown(guild, artist_id, 15, &HashMap::from([(u1, verified[&u1].clone())])).await?;
        assert!(deferred.is_none());
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        db.finish_index(u2).await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        // A scheduled run skips an unchecked incumbent, then transfers to a verified leader.
        db.append_listens(u1, spaced(vec![Entry { ts: 700_000, ..e1 }; 2])).await?;
        let mut stale = verified.clone();
        stale.insert(u2, "previous-profile".to_owned());
        db.refresh_crowns(&stale).await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        let pending = db.begin_import(u1).await?;
        db.refresh_crowns(&verified).await?;
        pending.rollback().await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        db.refresh_crowns(&verified).await?;
        assert_eq!(db.user_crown_count(guild, u1).await?, 1);
        db.append_listens(u2, spaced(vec![Entry { ts: 800_000, ..e2 }; 2])).await?;
        db.refresh_crowns(&verified).await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        db.append_listens(u2, vec![Entry { ts: 900_000, ..e2 }]).await?;
        db.set_crown_settings(guild, Some(39), None).await?;
        assert_eq!(db.user_crowns(guild, u2, 0, 10).await?.0[0].2, 39);
        // Blocking Bob removes his crowns and hides him from server WK and leaderboards.
        db.block_member(guild, u2, false).await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 0);
        assert_eq!(db.who_knows(Kind::Artist, artist_id, Some(guild)).await?.len(), 1);
        assert!(!db.unblock_member(guild, u2, true).await?, "mod block cannot be self-unblocked");
        assert!(db.unblock_member(guild, u2, false).await?);

        db.reconcile_crown(guild, artist_id, &wk_steal).await?;
        db.set_crown_settings(guild, Some(50), None).await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 0);
        db.set_crown_settings(guild, Some(30), None).await?;
        db.reconcile_crown(guild, artist_id, &wk_steal).await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        let discord = 880_002 + i64::from(tag);
        let err = db.upsert_user(discord, &format!("CROWN-A-{tag}"), "tok").await.unwrap_err();
        assert!(err.is::<AlreadyLinked>());
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        db.upsert_user(discord, &format!("switched-{tag}"), "tok").await?;
        assert_eq!(db.user_crown_count(guild, u2).await?, 0);

        // Disabling crowns suppresses crown awards.
        let s = db.set_crown_settings(guild, Some(50), Some(false)).await?;
        assert_eq!((s.crown_min_plays, s.crowns_enabled), (50, false));
        assert!(db.reconcile_crown(guild, artist_id, &wk_steal).await?.is_none());

        db.forget_guild(guild).await?;
        db.delete_user(u1).await?;
        db.delete_user(u2).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn seed_crowns_respects_rules_ties_and_aliases() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let guild = 890_000 + i64::from(tag);
        let d1 = 890_001 + i64::from(tag);
        let d2 = 890_002 + i64::from(tag);
        let d3 = 890_003 + i64::from(tag);
        let u1 = db.upsert_user(d1, &format!("seed-a-{tag}"), "tok").await?;
        let u2 = db.upsert_user(d2, &format!("seed-b-{tag}"), "tok").await?;
        let u3 = db.upsert_user(d3, &format!("seed-c-{tag}"), "tok").await?;
        db.add_members(guild, &[
            (d1, "Alice".into()),
            (d2, "Bob".into()),
            (d3, "Cara".into()),
        ]).await?;

        // 1. MBID-aliased artist: u2 leads (35) over u1 (30) across two spellings.
        let mbid = "5da64f24-f9a1-4800-aaee-000000000888";
        let mut a1 = listen(100, &format!("Seed Alias One {tag}"), "Track A", Some("Alb"));
        a1.track_metadata.artist_mbid = Some(mbid.into());
        let mut a2 = listen(100, &format!("Seed Alias Two {tag}"), "Track B", Some("Alb"));
        a2.track_metadata.artist_mbid = Some(mbid.into());
        let e1 = db.intern(&[a1]).await?[0];
        let e2 = db.intern(&[a2]).await?[0];

        // 2. Non-MBID artist: u1 has 40, u2 has 5 -> u1 wins.
        let e_plain = db.intern(&[listen(100, &format!("Seed Plain {tag}"), "Song", Some("Alb"))]).await?[0];
        // 3. Single-listener artist: u1 has 50, nobody else -> must NOT be seeded.
        let e_solo = db.intern(&[listen(100, &format!("Seed Solo {tag}"), "Solo", Some("Alb"))]).await?[0];
        // 4. Below min_plays artist: u1 has 20, u2 has 10 (default min 30) -> must NOT be seeded.
        let e_low = db.intern(&[listen(100, &format!("Seed Low {tag}"), "Low", Some("Alb"))]).await?[0];
        // 5. Artist where u3 (unindexed) has 60 and u1 has 10 -> must NOT be seeded until u3 is indexed.
        let e_unidx = db.intern(&[listen(100, &format!("Seed Unindexed {tag}"), "Wait", Some("Alb"))]).await?[0];

        db.store(u1, spaced(
            vec![e1; 30].into_iter()
                .chain(vec![e_plain; 40])
                .chain(vec![e_solo; 50])
                .chain(vec![e_low; 20])
                .chain(vec![e_unidx; 10])
                .collect(),
        ), true).await?;
        db.store(u2, spaced(
            vec![e1; 20].into_iter()
                .chain(vec![e2; 15])
                .chain(vec![e_plain; 5])
                .chain(vec![e_low; 10])
                .collect(),
        ), true).await?;
        db.store(u3, spaced(vec![e_unidx; 60]), true).await?;

        db.finish_index(u1).await?;
        db.finish_index(u2).await?;
        // u3 intentionally stays unindexed.

        let r1 = db.seed_crowns(guild).await?.expect("crowns enabled");
        assert_eq!(r1, CrownSeedResult { created: 2, updated: 0, total: 2, min_plays: 30 });
        assert_eq!(db.user_crown_count(guild, u1).await?, 1);
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);
        assert_eq!(db.user_crown_count(guild, u3).await?, 0);

        // Running again with no changes is a no-op.
        let r2 = db.seed_crowns(guild).await?.expect("crowns enabled");
        assert_eq!(r2, CrownSeedResult { created: 0, updated: 0, total: 2, min_plays: 30 });

        // Tie test: u1 (lower user_id) ties incumbent u2 at 35 -> incumbent u2 keeps the crown!
        db.append_listens(u1, spaced((0..5).map(|i| Entry { ts: 500_000 + i * 60, ..e1 }).collect())).await?;
        let r_tie = db.seed_crowns(guild).await?.expect("crowns enabled");
        assert_eq!(r_tie, CrownSeedResult { created: 0, updated: 0, total: 2, min_plays: 30 });
        assert_eq!(db.user_crown_count(guild, u2).await?, 1);

        // u1 passes u2 at 36 -> u1 takes the crown.
        db.append_listens(u1, vec![Entry { ts: 600_000, ..e1 }]).await?;
        let r_steal = db.seed_crowns(guild).await?.expect("crowns enabled");
        assert_eq!(r_steal, CrownSeedResult { created: 0, updated: 1, total: 2, min_plays: 30 });
        assert_eq!(db.user_crown_count(guild, u1).await?, 2);
        assert_eq!(db.user_crown_count(guild, u2).await?, 0);

        // Indexing u3 unlocks the unindexed artist crown, unless u3 is blocked.
        db.finish_index(u3).await?;
        db.block_member(guild, u3, false).await?;
        let r_blocked = db.seed_crowns(guild).await?.expect("crowns enabled");
        assert_eq!(r_blocked, CrownSeedResult { created: 0, updated: 0, total: 2, min_plays: 30 });
        db.unblock_member(guild, u3, false).await?;
        let r_unblocked = db.seed_crowns(guild).await?.expect("crowns enabled");
        assert_eq!(r_unblocked, CrownSeedResult { created: 1, updated: 0, total: 3, min_plays: 30 });
        assert_eq!(db.user_crown_count(guild, u3).await?, 1);

        // Resetting crowns clears all server crowns and returns the removed count.
        assert_eq!(db.guild_crown_count(guild).await?, 3);
        assert_eq!(db.reset_crowns(guild).await?, 3);
        assert_eq!(db.guild_crown_count(guild).await?, 0);
        assert_eq!(db.reset_crowns(guild).await?, 0);

        // Pre-existing non-canonical alias crown is consolidated onto the canonical artist_id without duplicates.
        let alias_two = db.find(Kind::Artist, &format!("Seed Alias Two {tag}"), None).await?.unwrap().0;
        let alias_one = db.find(Kind::Artist, &format!("Seed Alias One {tag}"), None).await?.unwrap().0;
        let canonical = alias_one.min(alias_two);
        let non_canonical = alias_one.max(alias_two);
        sqlx::query("INSERT INTO guild_crowns (guild_hash, artist_id, user_id, plays) VALUES ($1, $2, $3, $4)")
            .bind(db.1.id(guild)).bind(non_canonical).bind(u1).bind(36).execute(&db.0).await?;
        let r_consol = db.seed_crowns(guild).await?.expect("crowns enabled");
        assert_eq!(r_consol, CrownSeedResult { created: 2, updated: 1, total: 3, min_plays: 30 });
        let alias_crown_ids: Vec<i32> = sqlx::query_scalar(
            "SELECT artist_id FROM guild_crowns WHERE guild_hash = $1 AND artist_id = ANY($2)",
        ).bind(db.1.id(guild)).bind([canonical, non_canonical]).fetch_all(&db.0).await?;
        assert_eq!(alias_crown_ids, [canonical]);

        // Disabling crowns returns None.
        db.set_crown_settings(guild, None, Some(false)).await?;
        assert!(db.seed_crowns(guild).await?.is_none());

        db.forget_guild(guild).await?;
        db.delete_user(u1).await?;
        db.delete_user(u2).await?;
        db.delete_user(u3).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn history_max_ts_skips_older_chunks_and_keeps_legacy_nulls() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let discord = 9_990_018_000 + i64::from(tag);
        let uid = db.upsert_user(discord, &format!("maxts-{tag}"), "tok").await?;
        let user = db.user_by_discord(discord).await?.unwrap();
        let entries = db.intern(&[listen(1000, "MaxTs Artist", "Track", None)]).await?;
        let base = entries[0];

        // Write two full chunks + 1 entry so we have seq 0 (ts 1..=CHUNK), seq 1 (CHUNK+1..=2*CHUNK), seq 2 (2*CHUNK+1).
        let total = CHUNK * 2 + 1;
        let all: Vec<Entry> = (1..=total as i64).map(|i| Entry { ts: i * 100, ..base }).collect();
        db.store(uid, all, true).await?;

        let bounds: Vec<(i32, Option<i64>)> =
            sqlx::query_as("SELECT seq, max_ts FROM history WHERE user_id = $1 ORDER BY seq").bind(uid).fetch_all(&db.0).await?;
        assert_eq!(bounds.len(), 3);
        assert_eq!(bounds[0].1, Some(CHUNK as i64 * 100));
        assert_eq!(bounds[1].1, Some((CHUNK * 2) as i64 * 100));
        assert_eq!(bounds[2].1, Some(total as i64 * 100));

        // Window starting inside seq 2 returns only seq 2's entry.
        let (recent, count) = db.history_since(&user, None, total as i64 * 100).await?.unwrap();
        assert_eq!(count, total as i32);
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].ts, total as i64 * 100);

        // Simulate a pre-migration NULL max_ts on seq 1 and verify windowed read across seq 1 + seq 2 still matches.
        sqlx::query("UPDATE history SET max_ts = NULL WHERE user_id = $1 AND seq = 1").bind(uid).execute(&db.0).await?;
        let cutoff = (CHUNK * 2 - 4) as i64 * 100;
        let (window, _) = db.history_since(&user, None, cutoff).await?.unwrap();
        assert_eq!(window.len(), 6);
        assert_eq!(window.first().unwrap().ts, cutoff);
        assert_eq!(window.last().unwrap().ts, total as i64 * 100);

        db.delete_user(uid).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn artist_canonical_ids_and_namesake_candidates_isolate_identities() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let discord = 9_990_019_000 + i64::from(tag);
        let guild = 9_990_019_500 + i64::from(tag);
        let uid = db.upsert_user(discord, &format!("canon-{tag}"), "tok").await?;
        db.add_members(guild, &[(discord, "CanonUser".into())]).await?;

        // 1) artist_canonical_ids merges two unambiguous aliases sharing one MBID to the lowest id.
        let mbid_shared = format!("00000000-0000-4000-8000-{tag:012x}");
        let alias1 = format!("Canon Alias One {tag}");
        let alias2 = format!("Canon Alias Two {tag}");
        let mut l1 = listen(100, &alias1, "T1", None);
        l1.track_metadata.artist_mbid = Some(mbid_shared.clone());
        let mut l2 = listen(200, &alias2, "T2", None);
        l2.track_metadata.artist_mbid = Some(mbid_shared.clone());
        let entries = db.intern(&[l1, l2]).await?;
        let (a1, a2) = (entries[0].artist, entries[1].artist);
        let base1 = db.find(Kind::Artist, &alias1, None).await?.unwrap().0;
        let base2 = db.find(Kind::Artist, &alias2, None).await?.unwrap().0;
        let expected = base1.min(base2);
        let canon = db.artist_canonical_ids(&[a1, a2, base1, base2]).await?;
        assert_eq!(canon.get(&a1), Some(&expected));
        assert_eq!(canon.get(&a2), Some(&expected));
        assert_eq!(canon.get(&base1), Some(&expected));
        assert_eq!(canon.get(&base2), Some(&expected));

        // 2) namesake_candidates returns only exact child identities (never the ambiguous base row).
        let name = format!("Namesake Test {tag}");
        let mbid_base = format!("11111111-0000-4000-8000-{tag:012x}");
        let mbid_child = format!("22222222-0000-4000-8000-{tag:012x}");
        let unlinked = listen(300, &name, "Old Song", None);
        let mut mapped = listen(400, &name, "New Song", None);
        mapped.track_metadata.artist_mbid = Some(mbid_child.clone());
        let ns_entries = db.intern(&[unlinked, mapped]).await?;
        db.store(uid, ns_entries, true).await?;
        let base_id = db.find(Kind::Artist, &name, None).await?.unwrap().0;
        sqlx::query("UPDATE artists SET mbid = $2::uuid WHERE id = $1").bind(base_id).bind(&mbid_base).execute(&db.0).await?;

        let candidates = db.namesake_candidates(Kind::Artist, base_id, Some(guild)).await?;
        assert_eq!(candidates.len(), 1);
        assert_ne!(candidates[0].0, base_id, "ambiguous base row must not be returned as a picker candidate");
        assert_eq!(candidates[0].2, 1);

        // Picking the returned child ID in who_knows_page only counts that identity (1 play), not the combined base (2 plays).
        let wk = db.who_knows_page(Kind::Artist, candidates[0].0, Some(guild), 0, 15).await?;
        assert_eq!(wk.len(), 1);
        assert_eq!(wk[0].plays, 1);

        db.forget_guild(guild).await?;
        db.delete_user(uid).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn multiple_recordings_of_one_artist_share_track_counts_and_keep_metadata() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let u1 = db.upsert_user(9_990_020_000 + i64::from(tag), &format!("rec-u1-{tag}"), "tok").await?;
        let u2 = db.upsert_user(9_990_020_500 + i64::from(tag), &format!("rec-u2-{tag}"), "tok").await?;
        let artist = format!("Single Artist {tag}");
        let track = format!("Comfortably Shared {tag}");
        let artist_mbid = format!("83d91898-0000-4000-8000-{tag:012x}");
        let rec_a = format!("9ffabbe4-0000-4000-8000-{tag:012x}");
        let rec_b = format!("d3528f95-0000-4000-8000-{tag:012x}");
        let rec_new = format!("aaaaaaaa-0000-4000-8000-{tag:012x}");
        let other_artist = format!("bbbbbbbb-0000-4000-8000-{tag:012x}");

        let make = |ts: f64, rec: &str, len: i32| Listen {
            listened_at: ts,
            recording_msid: Some(format!("msid-{ts}")),
            track_metadata: crate::lb::TrackMetadata {
                artist_name: artist.clone(),
                track_name: track.clone(),
                artist_mbid: Some(artist_mbid.clone()),
                recording_mbid: Some(rec.into()),
                length_ms: Some(len),
                ..Default::default()
            },
        };
        let e1 = db.intern(&[make(100.0, &rec_a, 382_280)]).await?;
        let e2 = db.intern(&[make(200.0, &rec_b, 409_493)]).await?;
        db.store(u1, vec![e1[0]], true).await?;
        db.store(u2, vec![e2[0]], true).await?;

        let (base, _) = db.find(Kind::Track, &artist, Some(&track)).await?.unwrap();
        assert!(!db.ambiguous_name(Kind::Track, base).await?, "one artist with two recording MBIDs is not a namesake");
        let resolved = db.history_identities(Kind::Track, &[e1[0].recording, e2[0].recording]).await?;
        assert_eq!(resolved[&e1[0].recording], base);
        assert_eq!(resolved[&e2[0].recording], base);

        // Unmapped playing-now, artist-only mapping, either stored recording, and an unseen remaster all resolve to base.
        for mapping in [
            serde_json::Value::Null,
            serde_json::json!({"artist_mbids": [&artist_mbid]}),
            serde_json::json!({"artist_mbids": [&artist_mbid], "recording_mbid": &rec_a}),
            serde_json::json!({"artist_mbids": [&artist_mbid], "recording_mbid": &rec_b}),
            serde_json::json!({"artist_mbids": [&artist_mbid], "recording_mbid": &rec_new}),
        ] {
            assert!(
                matches!(db.find_mapped(Kind::Track, &artist, Some(&track), &mapping).await?, IdentityMatch::Found(id, _) if id == base),
                "expected base track for {mapping}"
            );
        }
        // A different artist MBID sharing the name must still be rejected as unresolved.
        let namesake_mapping = serde_json::json!({"artist_mbids": [&other_artist], "recording_mbid": &rec_new});
        assert_eq!(db.find_mapped(Kind::Track, &artist, Some(&track), &namesake_mapping).await?, IdentityMatch::Unresolved);

        // An unambiguous track (single recording MBID) under an ambiguous artist still resolves without a recording MBID.
        let amb_artist = format!("Dual Artist {tag}");
        let unique_track = format!("Only One Band Has This {tag}");
        let am_a = format!("cccccccc-0000-4000-8000-{tag:012x}");
        let am_b = format!("dddddddd-0000-4000-8000-{tag:012x}");
        let rm_unique = format!("eeeeeeee-0000-4000-8000-{tag:012x}");
        let rm_other = format!("ffffffff-0000-4000-8000-{tag:012x}");
        db.intern(&[
            Listen {
                listened_at: 300.0,
                recording_msid: Some(format!("msid-amb-a-{tag}")),
                track_metadata: crate::lb::TrackMetadata {
                    artist_name: amb_artist.clone(),
                    track_name: unique_track.clone(),
                    artist_mbid: Some(am_a.clone()),
                    recording_mbid: Some(rm_unique),
                    ..Default::default()
                },
            },
            Listen {
                listened_at: 400.0,
                recording_msid: Some(format!("msid-amb-b-{tag}")),
                track_metadata: crate::lb::TrackMetadata {
                    artist_name: amb_artist.clone(),
                    track_name: format!("Other Song {tag}"),
                    artist_mbid: Some(am_b),
                    recording_mbid: Some(rm_other),
                    ..Default::default()
                },
            },
        ]).await?;
        let (unique_base, _) = db.find(Kind::Track, &amb_artist, Some(&unique_track)).await?.unwrap();
        assert!(!db.ambiguous_name(Kind::Track, unique_base).await?);
        assert!(matches!(
            db.find_mapped(Kind::Track, &amb_artist, Some(&unique_track), &serde_json::json!({"artist_mbids": [&am_a]})).await?,
            IdentityMatch::Found(id, _) if id == unique_base
        ));

        // Global WhoKnows merges both listeners' plays under the shared track, while per-recording facts stay distinct.
        let wk = db.who_knows(Kind::Track, base, None).await?;
        assert_eq!(wk.len(), 2);
        assert_eq!(wk[0].total, 2);
        let facts = db.track_facts(&[e1[0].recording, e2[0].recording]).await?;
        assert_eq!(facts[&e1[0].recording].length_ms, Some(382_280));
        assert_eq!(facts[&e2[0].recording].length_ms, Some(409_493));

        db.delete_user(u1).await?;
        db.delete_user(u2).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn fuzzy_mbid_is_superseded_by_authoritative_mapping() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos();
        let artist = format!("Fuzzy Artist {tag}");
        let track = format!("Fuzzy Track {tag}");
        let wrong_artist = format!("00000000-0000-4000-8000-{tag:012x}");
        let right_artist = format!("11111111-1111-4000-8000-{tag:012x}");
        let wrong_rec = format!("22222222-2222-4000-8000-{tag:012x}");
        let right_rec = format!("33333333-3333-4000-8000-{tag:012x}");

        // Initial unmapped listen creates base rows; fuzzy lookup poisons both with wrong MBIDs.
        let unmapped = Listen {
            listened_at: 100.0,
            recording_msid: None,
            track_metadata: crate::lb::TrackMetadata { artist_name: artist.clone(), track_name: track.clone(), ..Default::default() },
        };
        let entries = db.intern(&[unmapped]).await?;
        let (artist_id, _) = db.find(Kind::Artist, &artist, None).await?.unwrap();
        let track_id = entries[0].track;
        db.set_artist_mbids(&[artist_id], &[&wrong_artist]).await?;
        db.set_track_mbids(&[track_id], &[&wrong_rec]).await?;
        db.set_track_facts(&[track_id], &[crate::lb::RecordingFacts { length_ms: 120_000, released: 19990101 }]).await?;

        // An authoritative ListenBrainz mbid_mapping replaces the fuzzy MBIDs and clears stale release facts.
        let mapped: Listen = serde_json::from_value(serde_json::json!({
            "listened_at": 200,
            "track_metadata": {
                "artist_name": artist,
                "track_name": track,
                "mbid_mapping": {
                    "artists": [{"artist_credit_name": artist, "artist_mbid": right_artist}],
                    "recording_name": track,
                    "recording_mbid": right_rec,
                }
            }
        }))?;
        db.intern(&[mapped]).await?;
        assert_eq!(db.artist_mbids(&[artist_id]).await?.get(&artist_id).map(String::as_str), Some(right_artist.as_str()));
        let facts = db.track_facts(&[track_id]).await?;
        assert_eq!(facts[&track_id].mbid.as_deref(), Some(right_rec.as_str()));
        assert_eq!(facts[&track_id].released, None, "changing recording MBID clears stale release date");
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn services_roundtrip_through_history_chunks() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let discord = 885_000 + i64::from(tag);
        let u = db.upsert_user(discord, &format!("sources-test-{tag}"), "tok").await?;
        let mk = |ts: i64, service: Option<&str>| Listen {
            listened_at: ts as f64,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: format!("Sources Artist {tag}"),
                track_name: format!("Track {ts}"),
                service: service.map(|s| std::borrow::Cow::Owned(s.to_owned())),
                ..Default::default()
            },
        };
        let entries = db.intern(&[mk(100, Some("Spotify")), mk(400, Some("Navidrome")), mk(700, None)]).await?;
        assert!(entries[0].service > 0 && entries[1].service > 0 && entries[0].service != entries[1].service);
        assert_eq!(entries[2].service, 0);
        db.store(u, entries, true).await?;
        let user = db.user(u).await?;
        let (stored, _) = db.history_since(&user, None, i64::MIN).await?.expect("stored history");
        let ids: Vec<i32> = stored.iter().map(|e| e.service).filter(|&id| id != 0).collect();
        let names = db.service_names(&ids).await?;
        assert_eq!(names.get(&stored[0].service).map(String::as_str), Some("Spotify"));
        assert_eq!(names.get(&stored[1].service).map(String::as_str), Some("Navidrome"));
        assert_eq!(stored[2].service, 0);
        db.delete_user(u).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn migration_0033_marks_only_all_v4_three_plus_chunk_accounts() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let base = 886_000 + i64::from(tag) * 10;
        let v4 = history::encode(&[Entry { ts: 100, track: 1, service: 1, ..Entry::default() }]);
        let v3 = history::encode(&[Entry { ts: 100, track: 1, heard: 1, ..Entry::default() }]);
        assert_eq!(v4[0], 4);
        assert_eq!(v3[0], 3);

        let u_3v4 = db.upsert_user(base + 1, &format!("m33-3v4-{tag}"), "tok").await?;
        let u_2v4 = db.upsert_user(base + 2, &format!("m33-2v4-{tag}"), "tok").await?;
        let u_mix = db.upsert_user(base + 3, &format!("m33-mix-{tag}"), "tok").await?;
        let u_empty = db.upsert_user(base + 4, &format!("m33-empty-{tag}"), "tok").await?;
        for u in [u_3v4, u_2v4, u_mix, u_empty] {
            db.finish_index(u).await?;
            sqlx::query("UPDATE users SET history_version = 0 WHERE id = $1").bind(u).execute(&db.0).await?;
        }
        for (u, chunks) in [
            (u_3v4, vec![&v4, &v4, &v4]),
            (u_2v4, vec![&v4, &v4]),
            (u_mix, vec![&v3, &v3, &v4]),
        ] {
            for (seq, data) in chunks.into_iter().enumerate() {
                sqlx::query("INSERT INTO history (user_id, seq, data, max_ts) VALUES ($1, $2, $3, 100)")
                    .bind(u).bind(seq as i32).bind(data.as_slice()).execute(&db.0).await?;
            }
        }
        sqlx::query(include_str!("../migrations/0033_backfill_v4_history_version.sql")).execute(&db.0).await?;

        assert_eq!(db.user(u_3v4).await?.history_version, 1, "3+ all-v4 chunks must be marked v1");
        assert_eq!(db.user(u_2v4).await?.history_version, 0, "2-chunk account could be partial check_recent overlap");
        assert_eq!(db.user(u_mix).await?.history_version, 0, "mixed v3/v4 chunks still need backfill");
        assert_eq!(db.user(u_empty).await?.history_version, 0, "0-chunk account stays 0");
        for u in [u_3v4, u_2v4, u_mix, u_empty] {
            db.delete_user(u).await?;
        }
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn db_stats_queries_succeed_and_report_history_formats() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let stats = db.db_stats(true).await?;
        assert!(stats["database"]["size_bytes"].as_i64().unwrap() > 0);
        assert!(stats["tables"].as_array().unwrap().iter().any(|t| t["name"] == "history"));
        assert!(stats["indexes"].as_array().unwrap().iter().any(|i| i["table"] == "history"));
        assert_eq!(stats["pool"]["max_connections"], 8);
        assert!(stats["history"]["chunks"].is_i64());
        assert!(stats["wal"]["available"].is_boolean());
        assert!(stats["checkpointer"]["available"].is_boolean());
        assert!(stats["activity"]["available"].is_boolean());
        assert!(stats["orphans"]["artists"]["total"].is_i64());
        assert!(stats["statements"]["available"].is_boolean());
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn clear_stored_token_if_matches_preserves_newer_token() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user_opt(91402, "token-race-user", "token-a", true).await?;
        let enc_a = db.user(id).await?.lb_token.expect("token A stored");
        db.save_user_token(91402, "token-race-user", "token-b").await?;
        let enc_b = db.user(id).await?.lb_token.expect("token B stored");
        assert_ne!(enc_a, enc_b);

        assert!(!db.clear_stored_token_if_matches(id, &enc_a, false).await?);
        assert_eq!(db.user(id).await?.lb_token.as_deref(), Some(enc_b.as_slice()));

        assert!(db.clear_stored_token_if_matches(id, &enc_b, false).await?);
        assert!(db.user(id).await?.lb_token.is_none());
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn set_feedback_ignores_stale_account_name() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let rec = "5da64f24-f9a1-4800-aaee-000000000955";
        let id = db.upsert_user_opt(91403, "fb-account-a", "tok-a", true).await?;
        db.upsert_user_opt(91403, "fb-account-b", "tok-b", true).await?;

        // Delayed love from account A must not land in account B's history.
        db.set_feedback(id, "fb-account-a", rec, 1, 100).await?;
        assert_eq!(db.stored_feedback(id, rec).await?, None);

        // Current account B write succeeds, and a delayed removal from account A must not delete it.
        db.set_feedback(id, "fb-account-b", rec, 1, 101).await?;
        assert_eq!(db.stored_feedback(id, rec).await?, Some(1));
        db.set_feedback(id, "fb-account-a", rec, 0, 102).await?;
        assert_eq!(db.stored_feedback(id, rec).await?, Some(1));

        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn inactive_users_respects_command_touch_and_cutoff() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let active = db.upsert_user_opt(91404, "inactive-active", "tok", true).await?;
        let stale = db.upsert_user_opt(91405, "inactive-stale", "tok", true).await?;
        let now = crate::hist::now();
        let cutoff = now - INACTIVE_USER_TTL_SECS;

        // Backdate both past the cutoff, then touch only `active` (past the 1-hour in-memory throttle).
        sqlx::query("UPDATE users SET last_command_at = $1 WHERE id = ANY($2)")
            .bind(cutoff - 10)
            .bind([active, stale].as_slice())
            .execute(&db.0)
            .await?;
        db.touch_command(91404, now + 3601).await?;

        let found = db.inactive_users(cutoff).await?;
        assert!(found.iter().any(|(id, _, _)| *id == stale));
        assert!(!found.iter().any(|(id, _, _)| *id == active));

        // Active user is spared even if targeted; stale user is deleted.
        assert!(!db.delete_if_inactive(active, cutoff).await?);
        assert!(db.delete_if_inactive(stale, cutoff).await?);
        assert!(db.user_by_discord(91405).await?.is_none());
        assert!(db.user_by_discord(91404).await?.is_some());

        db.delete_user(active).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn cache_triggers_stay_in_sync_across_mutations() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let uid = db.upsert_user_opt(91499, "cache-trigger-sync", "tok", true).await?;

        let rec = "5da64f24-f9a1-4800-aaee-000000000999";
        let m1 = "11111111-1111-4111-8111-000000000991";
        let m2 = "11111111-1111-4111-8111-000000000992";
        let mc = "22222222-2222-4222-8222-000000000993";

        // 1. Insert direct plays + credit without identity_id, then bump via ON CONFLICT DO UPDATE.
        let mut l1 = listen(1000, "CacheMain", "CacheSong", Some("CacheAlb"));
        l1.track_metadata.artist_mbid = Some(m1.into());
        l1.track_metadata.recording_mbid = Some(rec.into());
        l1.track_metadata.credits = vec![("CacheGuest".into(), None)];
        let e1 = db.intern(&[l1]).await?;
        db.append_listens(uid, e1).await?;

        // 2. Second listen fills in the credited artist's exact identity_id (NULL -> Some) and bumps counts.
        let mut l2 = listen(1200, "CacheMain", "CacheSong", Some("CacheAlb"));
        l2.track_metadata.artist_mbid = Some(m1.into());
        l2.track_metadata.recording_mbid = Some(rec.into());
        l2.track_metadata.credits = vec![("CacheGuest".into(), Some(mc.into()))];
        let e2 = db.intern(&[l2]).await?;
        db.append_listens(uid, e2).await?;

        let assert_in_sync = |pool: PgPool| async move {
            let named_diff: i64 = sqlx::query_scalar(
                "WITH raw AS (
                     SELECT user_id, artist_id, sum(plays)::int AS plays FROM (
                         SELECT user_id, artist_id, plays FROM user_artists WHERE user_id = $1
                         UNION ALL
                         SELECT user_id, artist_id, plays FROM credited_plays WHERE user_id = $1
                     ) x GROUP BY user_id, artist_id HAVING sum(plays) > 0
                 )
                 SELECT count(*) FROM (
                     (SELECT user_id, artist_id, plays FROM raw EXCEPT SELECT user_id, artist_id, plays FROM artist_plays_cache WHERE user_id = $1)
                     UNION ALL
                     (SELECT user_id, artist_id, plays FROM artist_plays_cache WHERE user_id = $1 EXCEPT SELECT user_id, artist_id, plays FROM raw)
                 ) d",
            ).bind(uid).fetch_one(&pool).await?;
            assert_eq!(named_diff, 0, "artist_plays_cache out of sync");

            let ident_diff: i64 = sqlx::query_scalar(
                "WITH raw AS (
                     SELECT user_id, artist_id, sum(plays)::int AS plays FROM (
                         SELECT user_id, artist_id, plays FROM user_artist_identities WHERE user_id = $1
                         UNION ALL
                         SELECT user_id, identity_id AS artist_id, plays FROM credited_plays WHERE user_id = $1 AND identity_id IS NOT NULL
                     ) x GROUP BY user_id, artist_id HAVING sum(plays) > 0
                 )
                 SELECT count(*) FROM (
                     (SELECT user_id, artist_id, plays FROM raw EXCEPT SELECT user_id, artist_id, plays FROM artist_identity_plays_cache WHERE user_id = $1)
                     UNION ALL
                     (SELECT user_id, artist_id, plays FROM artist_identity_plays_cache WHERE user_id = $1 EXCEPT SELECT user_id, artist_id, plays FROM raw)
                 ) d",
            ).bind(uid).fetch_one(&pool).await?;
            assert_eq!(ident_diff, 0, "artist_identity_plays_cache out of sync");

            let raw_cr: i64 = sqlx::query_scalar("SELECT coalesce(sum(plays), 0)::bigint FROM credited_plays WHERE user_id = $1")
                .bind(uid).fetch_one(&pool).await?;
            let cached_cr: i64 = sqlx::query_scalar("SELECT coalesce(sum(plays), 0)::bigint FROM user_credited_totals WHERE user_id = $1")
                .bind(uid).fetch_one(&pool).await?;
            assert_eq!(cached_cr, raw_cr, "user_credited_totals out of sync");

            let resolved_diff: i64 = sqlx::query_scalar(
                "WITH exact AS (
                     SELECT c.user_id, c.artist_id, c.plays, a.base_id, a.mbid
                     FROM artist_identity_plays_cache c JOIN artists a ON a.id = c.artist_id
                     WHERE c.user_id = $1
                 ), known AS (
                     SELECT user_id, base_id, sum(plays)::int AS plays FROM exact GROUP BY user_id, base_id
                 ), named_rem AS (
                     SELECT c.user_id, c.artist_id, c.plays - coalesce(k.plays, 0) AS plays,
                            CASE WHEN x.base_id IS NULL THEN a.mbid END AS mbid
                     FROM artist_plays_cache c
                     LEFT JOIN known k ON k.user_id = c.user_id AND k.base_id = c.artist_id
                     JOIN artists a ON a.id = c.artist_id
                     LEFT JOIN ambiguous_artists x ON x.base_id = a.id
                     WHERE c.user_id = $1 AND c.plays > coalesce(k.plays, 0)
                 ), raw AS (
                     SELECT user_id, min(artist_id) AS artist_id, mbid, sum(plays)::int AS plays
                     FROM (
                         SELECT user_id, mbid, artist_id, plays FROM exact
                         UNION ALL
                         SELECT user_id, mbid, artist_id, plays FROM named_rem
                     ) u
                     GROUP BY user_id, mbid, CASE WHEN mbid IS NULL THEN artist_id END
                 )
                 SELECT count(*) FROM (
                     (SELECT user_id, artist_id, mbid, plays FROM raw EXCEPT SELECT user_id, artist_id, mbid, plays FROM user_resolved_artists WHERE user_id = $1)
                     UNION ALL
                     (SELECT user_id, artist_id, mbid, plays FROM user_resolved_artists WHERE user_id = $1 EXCEPT SELECT user_id, artist_id, mbid, plays FROM raw)
                 ) d",
            ).bind(uid).fetch_one(&pool).await?;
            assert_eq!(resolved_diff, 0, "user_resolved_artists out of sync");
            Ok::<_, anyhow::Error>(())
        };
        assert_in_sync(db.0.clone()).await?;

        // 3. Ambiguous artist transition + 2-hop MBID alias update: insert second MBID -> ambiguous;
        //    update another base artist to share m1 -> merges in user_resolved_artists; delete second MBID -> unambiguous.
        let base_id: i32 = sqlx::query_scalar("SELECT id FROM artists WHERE base_id IS NULL AND lower(name) = 'cachemain'")
            .fetch_one(&db.0).await?;
        assert!(!db.ambiguous_name(Kind::Artist, base_id).await?);
        let alt_id: i32 = sqlx::query_scalar("INSERT INTO artists (base_id, mbid, name) VALUES ($1, $2::uuid, 'CacheMain') RETURNING id")
            .bind(base_id).bind(m2).fetch_one(&db.0).await?;
        assert!(db.ambiguous_name(Kind::Artist, base_id).await?);
        assert_in_sync(db.0.clone()).await?;

        let mut l3 = listen(1400, "CacheAlias", "AliasSong", None);
        l3.track_metadata.length_ms = Some(215_000);
        l3.track_metadata.recording_mbid = Some("00000000-0000-0000-0000-00000000c035".into());
        let e3 = db.intern(&[l3]).await?;
        let rec3_len: Option<i32> = sqlx::query_scalar("SELECT length_ms FROM tracks WHERE id = $1")
            .bind(e3[0].recording).fetch_one(&db.0).await?;
        assert_eq!(rec3_len, Some(215_000), "intern_track_identities should store length_ms on insert");
        db.append_listens(uid, e3.clone()).await?;
        assert_in_sync(db.0.clone()).await?;

        // Linking CacheAlias to m1 merges it with CacheMain's exact identity via trg_artists_ambig_upd.
        let alias_base: i32 = sqlx::query_scalar("SELECT id FROM artists WHERE base_id IS NULL AND lower(name) = 'cachealias'")
            .fetch_one(&db.0).await?;
        sqlx::query("UPDATE artists SET mbid = $2::uuid WHERE id = $1").bind(alias_base).bind(m1).execute(&db.0).await?;
        assert_in_sync(db.0.clone()).await?;
        // Clearing CacheAlias's MBID splits it back cleanly.
        sqlx::query("UPDATE artists SET mbid = NULL WHERE id = $1").bind(alias_base).execute(&db.0).await?;
        assert_in_sync(db.0.clone()).await?;

        sqlx::query("DELETE FROM artists WHERE id = $1").bind(alt_id).execute(&db.0).await?;
        assert!(!db.ambiguous_name(Kind::Artist, base_id).await?);
        assert_in_sync(db.0.clone()).await?;

        // 4. Deleting track_credits decrements and prunes credited cache entries cleanly.
        sqlx::query("DELETE FROM track_credits WHERE recording = $1::uuid").bind(rec).execute(&db.0).await?;
        assert_in_sync(db.0.clone()).await?;

        // 5. Full replace import (clear_listening_data + defer_resolved + refresh_user_resolved_artists_full) stays in sync.
        db.store(uid, e3, true).await?;
        assert_in_sync(db.0.clone()).await?;

        // 6. Deleting the user clears all cache rows cleanly via CASCADE + DELETE triggers.
        db.delete_user(uid).await?;
        assert_in_sync(db.0.clone()).await?;
        Ok(())
    }
}
