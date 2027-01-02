//! ListenBrainz API client. Pace requests at one per second and respect server quota headers.

use std::{
    collections::HashMap,
    sync::{Mutex as SyncMutex, atomic::{AtomicU64, AtomicUsize, Ordering}},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use reqwest::{Method, RequestBuilder, Response, StatusCode, Url};
use serde::Deserialize;
use serde_json::Value;
use tokio::{io::AsyncWriteExt, sync::{Mutex, Notify}, time::Instant};

use crate::names::{lookup_artist_matches, uuid};

const API: &str = "https://api.listenbrainz.org";
pub const PAGE: usize = 1000;

/// Exponential backoff for retries; tiny in tests so outage suites don't spend minutes sleeping.
fn retry_backoff(attempt: u32) -> Duration {
    if cfg!(test) { Duration::from_millis(15 << attempt) } else { Duration::from_secs(2u64 << attempt) }
}

/// Pause after an uncertain probe failure or bot-check HTML page.
fn cooldown(secs: u64) -> Duration {
    if cfg!(test) { Duration::from_millis(20) } else { Duration::from_secs(secs) }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ImageFetchError {
    #[error("{0}")]
    Missing(reqwest::Error),
    #[error("{0}")]
    Unavailable(anyhow::Error),
    #[error("{0}")]
    Invalid(anyhow::Error),
}

impl From<reqwest::Error> for ImageFetchError {
    fn from(error: reqwest::Error) -> Self {
        if matches!(error.status().map(|status| status.as_u16()), Some(404 | 410)) {
            Self::Missing(error)
        } else {
            Self::Unavailable(error.into())
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("temporary export download failure")]
pub(crate) struct RetryableDownload;

#[derive(Debug, thiserror::Error)]
#[error("feedback exceeds public pagination limit")]
pub(crate) struct FeedbackIncomplete;

#[derive(Default)]
pub(crate) struct TasteProfile {
    pub genres: HashMap<String, i64>,
    pub countries: HashMap<String, i64>,
}

#[derive(Default)]
struct QuotaStats {
    lb_waits: AtomicU64,
    lb_wait_ms_total: AtomicU64,
    lb_commands_waiting_peak: AtomicUsize,
    lb_rate_limited_429: AtomicU64,
    lb_retries: AtomicU64,
    lb_user_token_requests: AtomicU64,
    lb_user_token_401_fallbacks: AtomicU64,
    mb_waits: AtomicU64,
    mb_wait_ms_total: AtomicU64,
    mb_queue_full: AtomicU64,
}

pub struct Lb {
    pub(crate) profile_batches: std::sync::Arc<tokio::sync::Semaphore>,
    pub(crate) profiles: moka::future::Cache<String, std::sync::Arc<TasteProfile>>,
    /// MusicBrainz release JSON (`inc=media release-groups url-rels`), coalescing concurrent lookups and caching 404s.
    mb_releases: moka::future::Cache<String, Option<Value>>,
    profiles_hits: AtomicU64,
    profiles_misses: AtomicU64,
    http: reqwest::Client,
    base: Url,
    mb_base: Url,
    /// Requests left in the current window, and when the window ends.
    gate: SyncMutex<Quota>,
    playing: moka::future::Cache<String, Value>,
    recent: moka::future::Cache<(String, i64), Value>,
    metadata: moka::future::Cache<String, Value>,
    displayed_counts: crate::art::TtlCache<String, i64>,
    quota_changed: Notify,
    commands_waiting: AtomicUsize,
    quota_stats: QuotaStats,
    /// The operator's own LB token (`LB_TOKEN`), for metadata endpoints that require one. Users' tokens
    /// are only used for their own export.
    service_token: String,
    /// MusicBrainz asks for 1 request/s per IP: the earliest time for the next request.
    mb_next: Mutex<Instant>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Listen {
    #[serde(default)]
    pub listened_at: f64,
    #[serde(default)]
    pub recording_msid: Option<String>,
    pub track_metadata: TrackMetadata,
}

/// One ListenBrainz recording feedback entry (score: `1` = love, `-1` = hate).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackItem {
    pub recording_mbid: Option<String>,
    pub recording_msid: Option<String>,
    pub score: i8,
    pub created: i64,
    pub artist_name: Option<String>,
    pub track_name: Option<String>,
}

/// One ListenBrainz pinned recording (with optional personal blurb).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedRecording {
    pub recording_mbid: Option<String>,
    pub recording_msid: Option<String>,
    pub blurb: Option<String>,
    pub created: i64,
    pub pinned_until: i64,
    pub artist_name: Option<String>,
    pub track_name: Option<String>,
}

/// One personalized fresh release from `/1/user/{u}/fresh_releases`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreshRelease {
    pub artist_name: String,
    pub release_name: String,
    pub release_date: String,
    pub primary_type: Option<String>,
    pub release_group_mbid: Option<String>,
    pub cover: Option<String>,
}

/// One country row from `/1/stats/user/{u}/artist-map`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountryStat {
    pub country: String,
    pub artist_count: i64,
    pub listen_count: i64,
}

/// One row from `/1/stats/sitewide/{artists,release-groups,recordings}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SitewideItem {
    pub name: String,
    pub artist: Option<String>,
    pub mbid: Option<String>,
    pub listens: i64,
    pub cover: Option<String>,
}

/// Global top listeners of an artist or release group from `/1/stats/{entity}/{mbid}/listeners`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityListeners {
    pub name: String,
    pub artist: Option<String>,
    pub total_listens: i64,
    pub total_users: i64,
    pub cover: Option<String>,
    pub listeners: Vec<(String, i64)>,
}

/// One created-for JSPF playlist summary from `/1/user/{u}/playlists/createdfor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistSummary {
    pub title: String,
    pub url: Option<String>,
    pub date: Option<String>,
    pub annotation: Option<String>,
}

/// One album matching a hex color from `/1/explore/color/{hex}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorRelease {
    pub artist_name: String,
    pub release_name: String,
    pub release_mbid: Option<String>,
    pub cover: Option<String>,
    pub rgb: [u8; 3],
}

/// Generated LB Radio tracklist + Troi feedback from `/1/explore/lb-radio`.
#[derive(Debug, Clone, Default)]
pub struct RadioPlaylist {
    pub title: String,
    pub tracks: Vec<(String, String, Option<String>)>,
    pub feedback: Vec<String>,
}

/// Canonical names, so the same song gets the same key for every user (see `From<RawMetadata>`): the main
/// artist only, the MusicBrainz track title, no feat./remaster/deluxe suffixes. Raw names are not stored.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "crate::names::RawMetadata")]
pub struct TrackMetadata {
    pub artist_name: String,
    pub track_name: String,
    pub release_name: Option<String>,
    /// MusicBrainz ids: LB's mapping, else the ones the player sent.
    pub artist_mbid: Option<String>,
    /// True when `artist_mbid` came from LB's canonical `mbid_mapping` (rather than unverified client tags).
    pub artist_mbid_mapped: bool,
    /// The other credited artists, canonical names with their MusicBrainz id when the mapping gave one. The
    /// listen counts for them too (see migration 0016).
    pub credits: Vec<(String, Option<String>)>,
    pub recording_mbid: Option<String>,
    /// True when `recording_mbid` came from LB's canonical `mbid_mapping` (rather than unverified client tags).
    pub recording_mbid_mapped: bool,
    /// The release group the player sent (taggers like Picard write it into files). LB's mapping has one too, but
    /// it names the recording's usual album, not the one played: a single gets the album it later appeared on.
    pub release_group_mbid: Option<String>,
    /// The release the player sent, and Spotify's album id: hints for the album's digital release.
    pub release_mbid: Option<String>,
    pub spotify_album: Option<String>,
    /// Spotify's id of the track (`additional_info.spotify_id` or Spotify `origin_url`): cover fallback via oEmbed.
    pub spotify_track: Option<String>,
    /// Spotify's id of the main artist (Spotify listens): a fast photo for the artist card.
    pub spotify_artist: Option<String>,
    /// Public streaming/origin URL from the listen payload (`additional_info.origin_url`), used as a fallback link.
    pub origin_url: Option<String>,
    #[serde(skip)]
    pub service: Option<std::borrow::Cow<'static, str>>,
    /// Track length the player sent.
    pub length_ms: Option<i32>,
    /// How long it actually played, when the player says.
    pub played_ms: Option<i32>,
    /// `listened_at` is when it stopped, not when it started: Spotify's streaming history imported into LB, and
    /// Spotify plays copied by scotty.
    pub listened_at_is_end: bool,
    /// The artist and title the player sent, normalized and hashed: two copies of one play the mapping named
    /// differently still match (see `history::mark_repeats`). 0 for none.
    pub heard: u32,
}

impl TrackMetadata {
    /// Last.fm's scrobble rule: at least 30 s and at least half the track (or 4 minutes). Without a play time it counts.
    pub fn skipped(&self) -> bool {
        self.played_ms.is_some_and(|played| {
            played < 30_000 || self.length_ms.is_some_and(|length| played < (length / 2).min(240_000))
        })
    }

    /// Seconds from `listened_at` back to when the track started: the time played, else the whole track.
    pub fn start_offset(&self) -> i64 {
        if self.listened_at_is_end { i64::from(self.played_ms.or(self.length_ms).unwrap_or(0)) / 1000 } else { 0 }
    }
}


#[derive(Debug, Deserialize)]
pub struct Export {
    pub export_id: i64,
    pub status: String,
    /// Another app may have asked for a date-ranged export; both `None` = full history.
    pub start_time: Option<i64>,
    pub end_time: Option<i64>,
    pub created: Option<String>,
    pub available_until: Option<String>,
}

/// How `Lb::export` obtained an export job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    /// Newly queued via `POST /1/export/` (wait before first poll).
    Created,
    /// Already in progress, or recovered right after `POST /1/export/` (poll immediately).
    Existing,
    /// Pre-existing `completed` export reused from `/1/export/list` (may be behind current listens).
    Reused,
}

/// While a command request waits, background work (index, export) gives it the turn.
#[derive(Clone, Copy, PartialEq)]
pub enum Prio {
    Command,
    Background,
}

struct UserTokenScope {
    token: zeroize::Zeroizing<String>,
    rejected: std::sync::atomic::AtomicBool,
}

tokio::task_local! {
    static BACKGROUND: ();
    static USER_TOKEN: UserTokenScope;
}

/// Runs `f` with all its ListenBrainz requests at `Prio::Background`, also those of lookups commands share (art).
pub async fn in_background<T>(f: impl std::future::Future<Output = T>) -> T {
    BACKGROUND.scope((), f).await
}

/// A person is waiting for this request: shorter retries and a time limit.
fn interactive(prio: Prio) -> bool {
    prio == Prio::Command && BACKGROUND.try_with(|_| ()).is_err()
}

/// A command's ListenBrainz read ran out of time, waiting in the bot's queue or for ListenBrainz.
#[derive(Debug)]
pub struct Busy;

impl std::fmt::Display for Busy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ListenBrainz request timed out")
    }
}

impl std::error::Error for Busy {}

/// Commands share one in-flight read per key. Background work only fills the cache, so a command never waits
/// on a background request's lower priority and longer retries.
async fn cached<K, F>(cache: &moka::future::Cache<K, Value>, key: K, interactive: bool, fetch: F) -> Result<Value>
where
    K: std::hash::Hash + Eq + Clone + Send + Sync + 'static,
    F: std::future::Future<Output = Result<Value>>,
{
    if interactive {
        return cache.try_get_with(key, fetch).await.map_err(shared_error);
    }
    if let Some(body) = cache.get(&key).await {
        return Ok(body);
    }
    let body = fetch.await?;
    cache.insert(key, body.clone()).await;
    Ok(body)
}

/// Runs `f` authenticating ListenBrainz read/metadata requests with the caller's own token
/// (wiped from RAM on drop), falling back to `LB_TOKEN` if the user revoked their token.
/// Returns `(output, token_rejected)` so the caller can clear a revoked stored token.
pub async fn with_user_token<T>(token: zeroize::Zeroizing<String>, f: impl std::future::Future<Output = T>) -> (T, bool) {
    let scope = UserTokenScope { token, rejected: std::sync::atomic::AtomicBool::new(false) };
    USER_TOKEN
        .scope(scope, async {
            let out = f.await;
            let rejected = USER_TOKEN.with(|s| s.rejected.load(std::sync::atomic::Ordering::Relaxed));
            (out, rejected)
        })
        .await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RequestFailure {
    Http(StatusCode),
    Transport,
}

struct Quota {
    next: Instant,
    spacing: Duration,
    remaining: Option<u32>,
    reset: Instant,
    window: u64,
    probes: u8,
    extra_used: bool,
}

/// Requests of each LB window that background work leaves to commands, so a long import never makes one wait.
const COMMAND_RESERVE: u32 = 8;
/// Fallback window when headers are missing. Dispatch still enforces one request per second.
const WINDOW_REQUESTS: u64 = 30;
/// Longest rate-limit wait the bot accepts from a response header.
const MAX_RESET_SECS: u64 = 15 * 60;

impl Quota {
    fn new(now: Instant) -> Self {
        // Leave a little margin for connection setup and scheduling jitter at the receiver.
        Self { next: now, spacing: Duration::from_millis(1020), remaining: None, reset: now, window: 0, probes: 0, extra_used: false }
    }

    fn dispatch(&mut self, now: Instant, prio: Prio) -> Result<(u64, bool), Instant> {
        if now < self.next {
            return Err(self.next);
        }
        let slot = self.reserve(now, prio).ok_or(self.reset)?;
        self.next = now + self.spacing;
        Ok(slot)
    }

    fn reserve(&mut self, now: Instant, prio: Prio) -> Option<(u64, bool)> {
        if now >= self.reset {
            self.window += 1;
            self.remaining = None;
            self.probes = 1;
            self.extra_used = false;
            self.reset = now + Duration::from_secs(10);
            return Some((self.window, true));
        }
        // A second request can discover quota if the first is slow. Only commands get this slot.
        if self.remaining.is_none() && !self.extra_used && prio == Prio::Command {
            self.extra_used = true;
            self.probes += 1;
            return Some((self.window, true));
        }
        let remaining = self.remaining.as_mut()?;
        if prio == Prio::Background && *remaining <= COMMAND_RESERVE {
            return None;
        }
        *remaining = remaining.checked_sub(1)?;
        Some((self.window, false))
    }

    fn rate_limited(&mut self, reset: Instant) {
        self.reset = if self.remaining == Some(0) { self.reset.max(reset) } else { reset };
        self.remaining = Some(0);
        self.probes = 0;
    }

    fn bot_check_cooldown(&mut self, until: Instant) {
        if self.remaining == Some(0) {
            self.reset = self.reset.max(until);
        } else {
            self.window += 1;
            self.remaining = Some(0);
            self.probes = 0;
            self.reset = until;
        }
    }

    fn release_probe(&mut self, window: u64, retry_at: Instant) -> bool {
        if self.window != window || self.remaining.is_some() || self.probes == 0 {
            return false;
        }
        self.probes -= 1;
        if self.probes > 0 {
            return false;
        }
        // During cooldown neither the main nor the extra command probe may start.
        self.remaining = Some(0);
        self.reset = retry_at;
        true
    }

    fn observe(&mut self, window: u64, remaining: u32, reset: Instant, is_probe: bool) {
        if window == self.window {
            if is_probe {
                self.probes = self.probes.saturating_sub(1);
            }
            self.reset = if self.remaining.is_none() { reset } else { self.reset.max(reset) };
            // The first response may not account for the other probe yet.
            self.remaining = Some(match self.remaining {
                None => remaining.saturating_sub(u32::from(self.probes)),
                Some(reserved) => reserved.min(remaining),
            });
        }
    }
}

/// Releases an in-flight probe slot if the caller cancels before headers arrive.
struct ProbeGuard<'a> {
    gate: &'a SyncMutex<Quota>,
    changed: &'a Notify,
    window: u64,
    armed: bool,
}

impl<'a> ProbeGuard<'a> {
    fn new(gate: &'a SyncMutex<Quota>, changed: &'a Notify, window: u64, armed: bool) -> Self {
        Self { gate, changed, window, armed }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for ProbeGuard<'_> {
    fn drop(&mut self) {
        if self.armed
            && let Ok(mut gate) = self.gate.lock()
            && gate.release_probe(self.window, Instant::now() + cooldown(1))
        {
            self.changed.notify_waiters();
        }
    }
}

/// Counts waiting command requests; wakes background callers as soon as the last command takes its slot.
struct Waiting<'a>(&'a AtomicUsize, &'a Notify);
impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        if self.0.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.1.notify_waiters();
        }
    }
}

fn is_public_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            let oct = v4.octets();
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.is_multicast()
                || oct[0] == 0 // "this network": 0.x.x.x reaches the host itself on Linux
                || oct[0] >= 240 // reserved
                || (oct[0] == 198 && (oct[1] & 0xfe) == 18) // benchmarking
                || (oct[0] == 100 && (oct[1] & 0b1100_0000) == 64))
        }
        std::net::IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public_ip(std::net::IpAddr::V4(v4));
            }
            let s = v6.segments();
            // NAT64 well-known (64:ff9b::/96) and 6to4 (2002::/16) carry an IPv4 address a gateway may forward to.
            if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
                return is_public_ip(std::net::Ipv4Addr::from((u32::from(s[6]) << 16) | u32::from(s[7])).into());
            }
            if s[0] == 0x2002 {
                return is_public_ip(std::net::Ipv4Addr::from((u32::from(s[1]) << 16) | u32::from(s[2])).into());
            }
            let s0 = s[0];
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s0 & 0xfe00) == 0xfc00 // ULA (fc00::/7)
                || (s0 & 0xffc0) == 0xfe80 // link-local (fe80::/10)
                || (s0 & 0xffc0) == 0xfec0 // deprecated site-local (fec0::/10)
                || s[..6] == [0; 6] // deprecated IPv4-compatible (::/96)
                || s[..4] == [0x0100, 0, 0, 0] // discard-only (100::/64)
                || (s[0] == 0x0064 && s[1] == 0xff9b && s[2] == 0x0001) // NAT64 local-use (64:ff9b:1::/48)
                || (s[0] == 0x2001 && s[1] == 0x0000) // Teredo (2001::/32)
                || (s[0] == 0x2001 && s[1] == 0x0db8) // documentation (2001:db8::/32)
                || (s[0] == 0x2001 && s[1] == 0x0002 && s[2] == 0) // benchmarking (2001:2::/48)
                || (s[0] == 0x2001 && (s[1] & 0xfff0) == 0x0010) // ORCHID (2001:10::/28)
                || (s[0] == 0x2001 && (s[1] & 0xfff0) == 0x0020)) // ORCHIDv2 (2001:20::/28)
        }
    }
}

/// The system resolver without private addresses. `is_public_url` sees only the name, so without this a public
/// name pointing inside (a cover URL anyone can add to MusicBrainz, DNS rebinding) would reach local services.
struct PublicDns;

impl reqwest::dns::Resolve for PublicDns {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addrs: Vec<_> =
                tokio::net::lookup_host((host.as_str(), 0)).await?.filter(|a| cfg!(test) || is_public_ip(a.ip())).collect();
            if addrs.is_empty() {
                return Err("no public address".into());
            }
            Ok(Box::new(addrs.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

fn is_public_url(url: &Url) -> bool {
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    let Some(host) = url.host_str() else { return false };
    let bare = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    if let Ok(ip) = bare.parse::<std::net::IpAddr>() {
        return is_public_ip(ip);
    }
    let lower = host.to_ascii_lowercase();
    lower != "localhost" && !lower.ends_with(".localhost") && !lower.ends_with(".local") && !lower.ends_with(".internal")
}

fn route_for(url: &Url) -> String {
    // Image and page URLs differ per item; grouping them by host keeps their timings comparable.
    let host = url.host_str().unwrap_or_default();
    match host {
        "api.listenbrainz.org" | "musicbrainz.org" | "itunes.apple.com" | "open.spotify.com" => {
            format!("{host}{}", crate::telemetry::route(url.path()))
        }
        _ => host.to_owned(),
    }
}

/// Sends with an `http` span (host, route, status) so telemetry times every outside request.
/// The span ends with the response headers; body reads are timed separately in `http_body`.
async fn timed(req: RequestBuilder) -> reqwest::Result<Response> {
    use tracing::Instrument as _;
    let (client, req) = req.build_split();
    let req = req?;
    let route = route_for(req.url());
    let span = tracing::info_span!("http", route, status = tracing::field::Empty);
    async {
        // Without the URL: it can hold what a user typed (a search term) and ends up in the logs with the error.
        let resp = client.execute(req).await.map_err(reqwest::Error::without_url);
        // Warned inside the span so telemetry counts the failure against this request. The error's text
        // holds the URL, so only its kind is logged; 404 and 410 are expected answers for covers.
        match &resp {
            Ok(r) => {
                tracing::Span::current().record("status", r.status().as_u16());
                if r.status().is_server_error() {
                    tracing::warn!(status = r.status().as_u16(), "outside request failed");
                }
            }
            Err(e) => tracing::warn!(timeout = e.is_timeout(), connect = e.is_connect(), "outside request failed"),
        }
        resp
    }.instrument(span).await
}

async fn read_body(mut resp: Response, max_bytes: usize) -> Result<Vec<u8>> {
    use tracing::Instrument as _;
    let route = route_for(resp.url());
    let span = tracing::info_span!("http_body", route, bytes = tracing::field::Empty);
    async {
        anyhow::ensure!(resp.content_length().unwrap_or(0) <= max_bytes as u64, "response exceeds {max_bytes} bytes");
        let mut bytes = Vec::new();
        while let Some(chunk) = resp.chunk().await? {
            anyhow::ensure!(chunk.len() <= max_bytes - bytes.len(), "response exceeds {max_bytes} bytes");
            bytes.extend_from_slice(&chunk);
        }
        tracing::Span::current().record("bytes", bytes.len() as u64);
        Ok(bytes)
    }.instrument(span).await
}

impl Lb {
    pub fn new(service_token: String) -> Self {
        Self::with_base(API, service_token)
    }

    pub(crate) fn with_base(base: &str, service_token: String) -> Self {
        Self::with_timeout(base, service_token, Duration::from_secs(12))
    }

    pub(crate) fn with_timeout(base: &str, service_token: String, timeout: Duration) -> Self {
        let http = reqwest::Client::builder()
            // MusicBrainz asks for a contact address in the User-Agent.
            .user_agent(concat!("lbbot/", env!("CARGO_PKG_VERSION"), " ( https://github.com/zoltrons/lbbot )"))
            // Keep default request timeout under the 15s scheduled refresh budget so hung calls record a transport failure.
            .timeout(timeout)
            .dns_resolver(PublicDns)
            .retry(reqwest::retry::never())
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.url().host_str() == Some("api.listenbrainz.org") {
                    attempt.stop()
                } else if attempt.previous().len() >= 5 {
                    attempt.error("too many redirects")
                } else if !cfg!(test) && !is_public_url(attempt.url()) {
                    attempt.error("blocked redirect target")
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .expect("reqwest client");
        let base = Url::parse(base).expect("valid base url");
        let mb_base = Url::parse("https://musicbrainz.org/ws/2/").expect("static url");
        let profiles = moka::future::Cache::builder().max_capacity(4096).time_to_live(Duration::from_secs(6 * 3600)).build();
        let mb_releases = moka::future::Cache::builder().max_capacity(512).time_to_live(Duration::from_secs(6 * 3600)).build();
        let playing = moka::future::Cache::builder()
            .weigher(|user: &String, body: &Value| (256 + user.len() + crate::art::json_bytes(body)) as u32)
            .max_capacity(1 << 20)
            .time_to_live(Duration::from_secs(3))
            .build();
        let recent = moka::future::Cache::builder()
            .weigher(|key: &(String, i64), body: &Value| (256 + key.0.len() + crate::art::json_bytes(body)) as u32)
            .max_capacity(2 << 20)
            .time_to_live(Duration::from_secs(10))
            .build();
        let metadata = moka::future::Cache::builder()
            .weigher(|key: &String, body: &Value| (256 + key.len() + crate::art::json_bytes(body)) as u32)
            .max_capacity(3 << 20)
            .time_to_live(Duration::from_secs(6 * 3600))
            .build();
        let displayed_counts = crate::art::TtlCache::with_ttl(512, Duration::from_secs(30));
        let gate = SyncMutex::new(Quota::new(Instant::now()));
        #[cfg(test)]
        if base.host_str() == Some("127.0.0.1") {
            gate.lock().unwrap().spacing = Duration::from_millis(2);
        }
        Self { playing, recent, metadata, displayed_counts, profile_batches: std::sync::Arc::new(tokio::sync::Semaphore::new(2)), profiles, mb_releases, profiles_hits: AtomicU64::new(0), profiles_misses: AtomicU64::new(0), http, base, mb_base, gate, quota_changed: Notify::new(), commands_waiting: AtomicUsize::new(0), quota_stats: QuotaStats::default(), service_token, mb_next: Mutex::new(Instant::now()) }
    }

    #[cfg(test)]
    pub(crate) fn with_mb_base(mut self, base: &str) -> Self {
        self.mb_base = Url::parse(base).expect("valid mb base url");
        self
    }

    pub(crate) async fn profiles_cache_stats(&self) -> serde_json::Value {
        self.profiles.run_pending_tasks().await;
        let hits = self.profiles_hits.load(Ordering::Relaxed);
        let misses = self.profiles_misses.load(Ordering::Relaxed);
        serde_json::json!({
            "entries": self.profiles.entry_count(),
            "max_capacity": 4096,
            "hits": hits,
            "misses": misses,
            "hit_rate": crate::telemetry::hit_rate(hits, misses),
        })
    }

    pub(crate) async fn read_cache_stats(&self) -> Value {
        tokio::join!(self.playing.run_pending_tasks(), self.recent.run_pending_tasks(), self.metadata.run_pending_tasks());
        serde_json::json!({
            "playing_now": {"entries": self.playing.entry_count(), "weight": self.playing.weighted_size()},
            "recent": {"entries": self.recent.entry_count(), "weight": self.recent.weighted_size()},
            "metadata": {"entries": self.metadata.entry_count(), "weight": self.metadata.weighted_size()},
            "displayed_counts": self.displayed_counts.stats(),
        })
    }

    pub(crate) fn quota_stats(&self) -> serde_json::Value {
        let user_reqs = self.quota_stats.lb_user_token_requests.load(Ordering::Relaxed);
        let fallbacks = self.quota_stats.lb_user_token_401_fallbacks.load(Ordering::Relaxed);
        let fallback_rate = crate::telemetry::ratio(fallbacks, user_reqs);
        serde_json::json!({
            "listenbrainz": {
                "waits": self.quota_stats.lb_waits.load(Ordering::Relaxed),
                "wait_ms_total": self.quota_stats.lb_wait_ms_total.load(Ordering::Relaxed),
                "commands_waiting_now": self.commands_waiting.load(Ordering::Relaxed),
                "commands_waiting_peak": self.quota_stats.lb_commands_waiting_peak.load(Ordering::Relaxed),
                "rate_limited_429": self.quota_stats.lb_rate_limited_429.load(Ordering::Relaxed),
                "retries": self.quota_stats.lb_retries.load(Ordering::Relaxed),
                "user_token_requests": user_reqs,
                "user_token_401_fallbacks": fallbacks,
                "user_token_401_fallback_rate": fallback_rate,
            },
            "musicbrainz": {
                "waits": self.quota_stats.mb_waits.load(Ordering::Relaxed),
                "wait_ms_total": self.quota_stats.mb_wait_ms_total.load(Ordering::Relaxed),
                "queue_full": self.quota_stats.mb_queue_full.load(Ordering::Relaxed),
            },
        })
    }

    /// Path segments are encoded one by one: MusicBrainz usernames can contain `/`, `?` and `#`.
    fn url(&self, segments: &[&str], query: &[(&str, i64)]) -> Url {
        let mut url = self.base.clone();
        url.path_segments_mut().expect("base url has a path").extend(segments);
        for (k, v) in query {
            url.query_pairs_mut().append_pair(k, &v.to_string());
        }
        url
    }

    fn req(&self, method: Method, segments: &[&str], token: Option<&str>) -> RequestBuilder {
        self.req_query(method, segments, &[], token)
    }

    fn with_auth(&self, r: RequestBuilder, token: Option<&str>) -> RequestBuilder {
        if let Some(t) = token {
            return r.header("Authorization", format!("Token {t}"));
        }
        if let Ok(header) = USER_TOKEN.try_with(|s| {
            (!s.token.is_empty() && !s.rejected.load(std::sync::atomic::Ordering::Relaxed))
                .then(|| format!("Token {}", s.token.as_str()))
        }) && let Some(val) = header
        {
            self.quota_stats.lb_user_token_requests.fetch_add(1, Ordering::Relaxed);
            return r.header("Authorization", val);
        }
        if !self.service_token.is_empty() {
            r.header("Authorization", format!("Token {}", self.service_token))
        } else {
            r
        }
    }

    fn req_query(&self, method: Method, segments: &[&str], query: &[(&str, i64)], token: Option<&str>) -> RequestBuilder {
        self.with_auth(self.http.request(method, self.url(segments, query)), token)
    }

    /// Waits for quota and sends the request; retries on 429 and transient 5xx errors.
    async fn send(&self, req: RequestBuilder, prio: Prio, last_failure: &mut Option<RequestFailure>) -> Result<Response> {
        let attempts = if interactive(prio) { 2 } else { 5 };
        self.send_with_attempts(req, prio, last_failure, attempts).await
    }

    async fn send_with_attempts(
        &self, req: RequestBuilder, prio: Prio, last_failure: &mut Option<RequestFailure>, attempts: u32,
    ) -> Result<Response> {
        use tracing::Instrument as _;
        let prio = if BACKGROUND.try_with(|_| ()).is_ok() { Prio::Background } else { prio };
        for attempt in 0..attempts {
            let waiting = (prio == Prio::Command).then(|| {
                let prev = self.commands_waiting.fetch_add(1, Ordering::AcqRel);
                self.quota_stats.lb_commands_waiting_peak.fetch_max(prev + 1, Ordering::Relaxed);
                Waiting(&self.commands_waiting, &self.quota_changed)
            });
            let fast = if prio == Prio::Background && self.commands_waiting.load(Ordering::Acquire) > 0 {
                None
            } else {
                self.gate.lock().unwrap().dispatch(Instant::now(), prio).ok()
            };
            let (window, is_probe) = match fast {
                Some(slot) => slot,
                None => {
                    let started = Instant::now();
                    let prio_str = if prio == Prio::Command { "command" } else { "background" };
                    let span = tracing::info_span!("quota_wait", label = "listenbrainz", prio = prio_str);
                    let slot = async {
                        loop {
                            let changed = self.quota_changed.notified();
                            tokio::pin!(changed);
                            changed.as_mut().enable();
                            if prio == Prio::Background && self.commands_waiting.load(Ordering::Acquire) > 0 {
                                changed.await;
                                continue;
                            }
                            let step = {
                                let mut gate = self.gate.lock().unwrap();
                                gate.dispatch(Instant::now(), prio)
                            };
                            match step {
                                Ok(slot) => break slot,
                                Err(until) => tokio::select! {
                                    _ = &mut changed => {}
                                    _ = tokio::time::sleep_until(until) => {}
                                },
                            }
                        }
                    }.instrument(span).await;
                    self.quota_stats.lb_waits.fetch_add(1, Ordering::Relaxed);
                    self.quota_stats.lb_wait_ms_total.fetch_add(started.elapsed().as_millis() as u64, Ordering::Relaxed);
                    slot
                }
            };
            drop(waiting);
            let mut probe = ProbeGuard::new(&self.gate, &self.quota_changed, window, is_probe);
            let resp = timed(req.try_clone().context("request not cloneable")?).await;
            probe.disarm();
            let resp = match resp {
                Ok(r) => r,
                Err(e) => {
                    let connect_failed = e.is_connect();
                    *last_failure = Some(RequestFailure::Transport);
                    if is_probe {
                        let retry_at = Instant::now() + if connect_failed {
                            Duration::ZERO
                        } else {
                            // The server may have received the request even though no headers came back.
                            cooldown(1)
                        };
                        if self.gate.lock().unwrap().release_probe(window, retry_at) {
                            self.quota_changed.notify_waiters();
                        }
                    }
                    if attempt + 1 == attempts {
                        return Err(e.into());
                    }
                    self.quota_stats.lb_retries.fetch_add(1, Ordering::Relaxed);
                    tracing::warn!(timeout = e.is_timeout(), connect = e.is_connect(), "listenbrainz request failed, retrying");
                    tokio::time::sleep(retry_backoff(attempt)).await;
                    continue;
                }
            };
            let status = resp.status();
            // The caller's fetch deadline can interrupt a retry after an upstream failure.
            *last_failure = (status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS).then_some(RequestFailure::Http(status));
            let header = |name| resp.headers().get(name).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
            let reset_in = header("x-ratelimit-reset-in").or_else(|| {
                let epoch = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
                Some(header("x-ratelimit-reset")?.saturating_sub(epoch))
            }).or_else(|| header("retry-after")).unwrap_or(10);
            // A corrupt or huge interval must not block every command for hours; 15 minutes covers real waits.
            let reset = Instant::now() + Duration::from_secs(reset_in.clamp(1, MAX_RESET_SECS));
            if status == StatusCode::TOO_MANY_REQUESTS {
                self.quota_stats.lb_rate_limited_429.fetch_add(1, Ordering::Relaxed);
                self.gate.lock().unwrap().rate_limited(reset);
                self.quota_changed.notify_waiters();
                if attempt + 1 == attempts {
                    return Ok(resp);
                }
                self.quota_stats.lb_retries.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            let remaining = header("x-ratelimit-remaining")
                .unwrap_or(WINDOW_REQUESTS)
                .min(header("x-ratelimit-limit").unwrap_or(u64::MAX).saturating_sub(1))
                .min(u64::from(u32::MAX)) as u32;
            self.gate.lock().unwrap().observe(window, remaining, reset, is_probe);
            self.quota_changed.notify_waiters();
            // LB 500s are often deterministic per-input errors; retry once at most, reserving full retries for 502/503/504.
            let retry_5xx = match status {
                StatusCode::INTERNAL_SERVER_ERROR => attempt < 1 && attempt + 1 < attempts,
                s if s.is_server_error() => attempt + 1 < attempts,
                _ => false,
            };
            if retry_5xx {
                self.quota_stats.lb_retries.fetch_add(1, Ordering::Relaxed);
                let wait = if status == StatusCode::SERVICE_UNAVAILABLE {
                    header("retry-after").map(|s| Duration::from_secs(s.clamp(1, 10))).unwrap_or_else(|| retry_backoff(attempt))
                } else {
                    retry_backoff(attempt)
                };
                tokio::time::sleep(wait).await;
                continue;
            }
            return Ok(resp);
        }
        bail!("listenbrainz: retries exhausted")
    }

    async fn json(&self, req: RequestBuilder, prio: Prio) -> Result<Value> {
        let mut failure = None;
        let read = self.json_tracking_failure(req, prio, &mut failure);
        if interactive(prio) {
            tokio::time::timeout(Duration::from_secs(5), read).await.map_err(|_| Busy)?
        } else {
            read.await
        }
    }

    async fn json_tracking_failure(
        &self, req: RequestBuilder, prio: Prio, last_failure: &mut Option<RequestFailure>,
    ) -> Result<Value> {
        let mut req = req.header(reqwest::header::ACCEPT, "application/json");
        let interactive = interactive(prio);
        let mut fell_back = false;
        for attempt in 0..4u32 {
            let resp = self.send(req.try_clone().context("request not cloneable")?, prio, last_failure).await?;
            let status = resp.status();
            let content_type = resp.headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_owned();
            // If an opted-in user revoked their stored token on ListenBrainz, fall back once to `LB_TOKEN`
            // for non-personal endpoints so read/stats/metadata commands keep working seamlessly.
            if status == StatusCode::UNAUTHORIZED
                && !fell_back
                && !self.service_token.is_empty()
                && USER_TOKEN.try_with(|s| !s.token.is_empty()).unwrap_or(false)
                && let Some(cloned) = req.try_clone()
                && let Ok(mut built) = cloned.build()
                && !built.url().path().starts_with("/1/export")
                && !built.url().path().starts_with("/1/validate-token")
                && !built.url().path().starts_with("/1/feedback/recording-feedback")
                && let Ok(val) = reqwest::header::HeaderValue::from_str(&format!("Token {}", self.service_token))
            {
                fell_back = true;
                self.quota_stats.lb_user_token_401_fallbacks.fetch_add(1, Ordering::Relaxed);
                let _ = USER_TOKEN.try_with(|s| s.rejected.store(true, std::sync::atomic::Ordering::Relaxed));
                tracing::debug!("stored user token returned 401; falling back to service token for this request");
                built.headers_mut().insert(reqwest::header::AUTHORIZATION, val);
                req = RequestBuilder::from_parts(self.http.clone(), built);
                continue;
            }
            // LB answers 204 with an empty body when it has no stats for the user yet.
            if status == StatusCode::NO_CONTENT {
                return Ok(Value::Null);
            }
            if let Err(error) = resp.error_for_status_ref() {
                let detail = read_body(resp, 64 << 10).await.ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
                let detail = detail.as_ref().and_then(|body| body["error"].as_str()).unwrap_or("unknown error");
                return Err(error.without_url()).context(format!("listenbrainz {status}: {detail}"));
            }
            let bytes = read_body(resp, 16 << 20).await?;
            match serde_json::from_slice::<Value>(&bytes) {
                Ok(body) if status.is_success() => return Ok(body),
                Ok(body) => bail!("listenbrainz {status}: {}", body["error"].as_str().unwrap_or("unknown error")),
                // The bot protection in front of LB sometimes returns a "Verifying your browser" HTML page with 200; it is temporary.
                // HTML with an error status (502 etc.) was already retried in `send`, so it isn't retried here.
                Err(_) if status.is_success() && attempt < 3 => {
                    *last_failure = Some(RequestFailure::Transport);
                    self.gate.lock().unwrap().bot_check_cooldown(Instant::now() + cooldown(2));
                    self.quota_changed.notify_waiters();
                    tracing::warn!(%status, content_type, attempt, "listenbrainz returned non-json");
                    if interactive && attempt >= 1 {
                        bail!("listenbrainz {status} returned non-json");
                    }
                    self.quota_stats.lb_retries.fetch_add(1, Ordering::Relaxed);
                    tokio::time::sleep(retry_backoff(attempt)).await;
                }
                Err(e) => {
                    *last_failure = Some(RequestFailure::Transport);
                    return Err(e).context(format!("listenbrainz {status} returned non-json"));
                }
            }
        }
        unreachable!("last attempt returns")
    }

    /// Albums with a cover for the bot's avatar, best first.
    /// `range` is an LB stats range (week, month, all_time); `None` = the user's 50 newest listens.
    pub async fn featured_albums(&self, user: &str, range: Option<&str>) -> Result<Vec<FeaturedAlbum>> {
        let req = match range {
            None => self.req_query(Method::GET, &["1", "user", user, "listens"], &[("count", 50)], None),
            Some(r) => {
                let mut url = self.url(&["1", "stats", "user", user, "release-groups"], &[("count", 50)]);
                url.query_pairs_mut().append_pair("range", r);
                self.with_auth(self.http.get(url), None)
            }
        };
        Ok(featured_candidates(&self.json(req, Prio::Background).await?))
    }

    /// Downloads and validates a JPEG or PNG within the byte limit before returning a data URI.
    pub async fn image_data_uri(&self, url: &str, max_bytes: usize) -> Result<String> {
        let (kind, bytes) = self.image_bytes(url, max_bytes).await?;
        tokio::task::spawn_blocking(move || {
            use base64::Engine;
            crate::draw::decode_cover(&kind, &bytes)?;
            Ok(format!("data:{kind};base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes)))
        }).await?
    }

    /// Owns its client, so a chart can let a slow download finish after it stops waiting.
    pub(crate) fn image_bytes(
        &self, url: &str, max_bytes: usize,
    ) -> impl Future<Output = Result<(String, Vec<u8>), ImageFetchError>> + Send + 'static {
        let (http, url) = (self.http.clone(), url.to_owned());
        async move { image_bytes(http, &url, max_bytes).await }
    }

    /// Returns the owner's username when the token is valid.
    pub async fn validate_token(&self, token: &str) -> Result<Option<String>> {
        let body = self.json(self.req(Method::GET, &["1", "validate-token"], Some(token)), Prio::Command).await?;
        Ok(if body["valid"].as_bool() == Some(true) { body["user_name"].as_str().map(str::to_owned) } else { None })
    }

    /// The oldest `PAGE` listens after second `after` (order not guaranteed; the caller sorts).
    pub async fn listens_after(
        &self, user: &str, after: i64, prio: Prio, last_failure: &mut Option<RequestFailure>,
    ) -> Result<Vec<Listen>> {
        // min_ts=0 counts as "not given" on LB and returns the newest listens; 1 covers the whole history.
        self.listen_page(user, &[("count", PAGE as i64), ("min_ts", after.max(1))], prio, last_failure).await
    }

    pub(crate) async fn newest_listen_page(
        &self, user: &str, prio: Prio, last_failure: &mut Option<RequestFailure>,
    ) -> Result<Vec<Listen>> {
        self.listen_page(user, &[("count", PAGE as i64)], prio, last_failure).await
    }

    async fn listen_page(
        &self, user: &str, query: &[(&str, i64)], prio: Prio, last_failure: &mut Option<RequestFailure>,
    ) -> Result<Vec<Listen>> {
        let req = self.req_query(Method::GET, &["1", "user", user, "listens"], query, None);
        let mut body = self.json_tracking_failure(req, prio, last_failure).await?;
        let listens: Vec<Listen> = serde_json::from_value(body["payload"]["listens"].take())?;
        anyhow::ensure!(listens.len() <= PAGE && listens.iter().all(|listen| listen.listened_at >= 1.0),
            "invalid listen page");
        Ok(listens)
    }

    pub async fn listen_count(&self, user: &str, prio: Prio) -> Result<i64> {
        let body = self.json(self.req(Method::GET, &["1", "user", user, "listen-count"], None), prio).await?;
        body["payload"]["count"].as_i64().context("listen-count: missing count")
    }

    /// Only cards may reuse counts. Sync and import verification need two independent samples.
    pub async fn displayed_count(&self, user: &str) -> Result<i64> {
        if let Some(count) = self.displayed_counts.get(user) {
            return Ok(count);
        }
        let count = self.listen_count(user, Prio::Command).await?;
        self.displayed_counts.insert(user.to_owned(), count);
        Ok(count)
    }

    async fn recent_body(&self, user: &str, count: i64) -> Result<Value> {
        cached(&self.recent, (user.to_owned(), count), interactive(Prio::Command), async {
            let req = self.req_query(Method::GET, &["1", "user", user, "listens"], &[("count", count)], None);
            self.json(req, Prio::Command).await
        }).await
    }

    /// The track playing now (time `None`), or else the last listen with the time it was played.
    /// The third value is the listen's `mbid_mapping` (`Null` when missing; playing-now usually has none).
    pub async fn now_or_last(&self, user: &str) -> Result<Option<(TrackMetadata, Option<i64>, Value)>> {
        if let Some((t, m)) = self.playing_now(user, Prio::Command).await? {
            return Ok(Some((t, None, m)));
        }
        let body = self.recent_body(user, 1).await?;
        Ok(first_listen(&body).transpose()?.map(|(t, at, m)| (t, Some(at), m)))
    }

    /// The newest `count` listens with the time each was played, straight from ListenBrainz.
    pub async fn recent_listens(&self, user: &str, count: i64) -> Result<Vec<(TrackMetadata, i64)>> {
        let mut body = self.recent_body(user, count).await?;
        let listens: Vec<Listen> = serde_json::from_value(body["payload"]["listens"].take())?;
        Ok(listens.into_iter().map(|l| (l.track_metadata, l.listened_at as i64)).collect())
    }

    /// ListenBrainz's own top list (it computes these daily): (title, artist, plays), best first; empty when
    /// it has no stats yet. `kind` is `artists`, `release-groups` or `recordings`; `range` an LB stats range.
    pub async fn top_stats(&self, user: &str, kind: &str, range: &str, count: i64) -> Result<Vec<(String, String, i64)>> {
        self.top_stats_page(user, kind, range, count, 0).await
    }

    pub async fn top_stats_page(&self, user: &str, kind: &str, range: &str, count: i64, offset: i64) -> Result<Vec<(String, String, i64)>> {
        let mut query = vec![("count", count)];
        if offset > 0 { query.push(("offset", offset)); }
        let mut url = self.url(&["1", "stats", "user", user, kind], &query);
        url.query_pairs_mut().append_pair("range", range);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        let rows = body["payload"][kind.replace('-', "_")].as_array().cloned().unwrap_or_default();
        Ok(rows.iter().map(|r| {
            let title = r["release_group_name"].as_str().or(r["track_name"].as_str()).unwrap_or("");
            (title.to_owned(), r["artist_name"].as_str().unwrap_or("?").to_owned(), r["listen_count"].as_i64().unwrap_or(0))
        }).collect())
    }

    /// The track the user is playing now, with its MusicBrainz mapping.
    pub async fn playing_now(&self, user: &str, prio: Prio) -> Result<Option<(TrackMetadata, Value)>> {
        let fetch = cached(&self.playing, user.to_owned(), interactive(prio), async {
            self.json(self.req(Method::GET, &["1", "user", user, "playing-now"], None), prio).await
        });
        let body = if interactive(prio) {
            tokio::time::timeout(Duration::from_secs(4), fetch).await.map_err(|_| Busy)??
        } else {
            fetch.await?
        };
        Ok(first_listen(&body).transpose()?.map(|(t, _, m)| (t, m)))
    }

    /// MusicBrainz mapping from names (same fields as `mbid_mapping`); an empty or mismatched result becomes `Null`.
    pub async fn lookup(&self, artist: &str, recording: &str, release: Option<&str>) -> Result<Value> {
        let Some(release) = lookup_release(artist, recording, release) else { return Ok(Value::Null) };
        let mut url = self.url(&["1", "metadata", "lookup", ""], &[]);
        url.query_pairs_mut().append_pair("artist_name", artist).append_pair("recording_name", recording);
        if let Some(r) = release {
            url.query_pairs_mut().append_pair("release_name", r);
        }
        let req = self.with_auth(self.http.get(url), None);
        let mut result = self.json(req, Prio::Command).await?;
        anyhow::ensure!(result.is_object(), "lookup: expected a result object");
        if result["recording_mbid"].is_null() {
            return Ok(result);
        }
        if uuid(&result["recording_mbid"]).is_none() || !lookup_artist_matches(artist, &result) {
            return Ok(Value::Null);
        }
        if result["artist_mbids"].get(0).is_some_and(|v| uuid(v).is_none()) {
            result["artist_mbids"] = Value::Null;
        }
        Ok(result)
    }

    /// MusicBrainz ws/2 request; keeps to the 1 request/s per IP queue. Reading needs no credentials.
    async fn mb_get(&self, path: &[&str], query: &[(&str, &str)]) -> Result<Value> {
        // MusicBrainz returns 503 now and then when busy; one more try is usually enough.
        match self.mb_get_once(path, query).await {
            Err(e) if e.to_string().starts_with("musicbrainz 503") => self.mb_get_once(path, query).await,
            r => r,
        }
    }

    async fn wait_for_musicbrainz_slot(&self) -> Result<()> {
        use tracing::Instrument as _;
        // 100 ms margin over MusicBrainz's 1 req/s rule so jitter doesn't trigger 503s.
        const MB_SPACING: Duration = Duration::from_millis(1100);
        let now = Instant::now();
        if let Ok(mut next) = self.mb_next.try_lock()
            && *next <= now
        {
            *next = now + MB_SPACING;
            return Ok(());
        }
        let deadline = now + Duration::from_secs(4);
        let span = tracing::info_span!("quota_wait", label = "musicbrainz");
        let result = tokio::time::timeout_at(deadline, async {
            let mut next = self.mb_next.lock().await;
            if *next > deadline {
                bail!("musicbrainz queue full");
            }
            tokio::time::sleep_until(*next).await;
            // A caller canceled while waiting never reserves a slot.
            *next = Instant::now() + MB_SPACING;
            Ok(())
        }.instrument(span)).await;
        match result {
            Ok(Ok(())) => {
                self.quota_stats.mb_waits.fetch_add(1, Ordering::Relaxed);
                self.quota_stats.mb_wait_ms_total.fetch_add(now.elapsed().as_millis() as u64, Ordering::Relaxed);
                Ok(())
            }
            Ok(Err(e)) => {
                self.quota_stats.mb_queue_full.fetch_add(1, Ordering::Relaxed);
                Err(e)
            }
            Err(_) => {
                self.quota_stats.mb_queue_full.fetch_add(1, Ordering::Relaxed);
                bail!("musicbrainz queue full")
            }
        }
    }

    async fn mb_get_once(&self, path: &[&str], query: &[(&str, &str)]) -> Result<Value> {
        let mut url = self.mb_base.clone();
        url.path_segments_mut().expect("has path").pop_if_empty().extend(path);
        url.query_pairs_mut().extend_pairs(query).append_pair("fmt", "json");
        self.wait_for_musicbrainz_slot().await?;
        let resp = timed(self.http.get(url)).await.context("musicbrainz request failed")?;
        let status = resp.status();
        if status == StatusCode::SERVICE_UNAVAILABLE {
            let wait = resp.headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .map_or(2, |s| s.clamp(2, 10));
            let mut next = self.mb_next.lock().await;
            let until = Instant::now() + Duration::from_secs(wait);
            if until > *next {
                *next = until;
            }
        }
        // Only the status: MusicBrainz's error text can repeat the query, which holds what the user typed.
        anyhow::ensure!(status.is_success(), "musicbrainz {status}");
        let bytes = read_body(resp, 2 << 20).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    async fn mb_get_optional(&self, path: &[&str], query: &[(&str, &str)]) -> Result<Option<Value>> {
        match self.mb_get(path, query).await {
            Ok(v) => Ok(Some(v)),
            Err(e) if e.to_string().starts_with("musicbrainz 404") => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Community warnings apply to the exact release that supplied the image.
    pub async fn cover_flagged(&self, release: &str) -> Result<bool> {
        let Some(value) = self.mb_get_optional(&["release", release], &[("inc", "tags")]).await? else {
            return Ok(true);
        };
        let tags = value["tags"].as_array().context("missing MusicBrainz release tags")?;
        Ok(tags.iter().any(|tag| {
            tag["name"].as_str().is_some_and(|name| name.eq_ignore_ascii_case("nsfw cover art"))
                && tag["count"].as_i64().unwrap_or(1) > 0
        }))
    }

    /// The releases of a release group, with their formats, dates and whether the Cover Art Archive has a front.
    pub async fn mb_group_releases(&self, group: &str) -> Result<Value> {
        self.mb_get(&["release"], &[("release-group", group), ("inc", "media"), ("limit", "100")]).await
    }

    /// One release, with the same fields as `mb_group_releases`, its release group and URL relations; `None` on 404.
    /// Cached and coalesced in memory so concurrent cover + link lookups share one MusicBrainz request.
    pub async fn mb_release(&self, release: &str) -> Result<Option<Value>> {
        let key = release.to_ascii_lowercase();
        self.mb_releases
            .try_get_with(key, async {
                self.mb_get_optional(&["release", release], &[("inc", "media release-groups url-rels")]).await
            })
            .await
            .map_err(|e| anyhow::anyhow!("{e:#}"))
    }

    /// One recording with its URL relations and releases; `None` on 404.
    pub async fn mb_recording(&self, recording: &str) -> Result<Option<Value>> {
        self.mb_get_optional(&["recording", recording], &[("inc", "url-rels releases")]).await
    }

    /// The releases MusicBrainz links to a Spotify album; `None` when it has no such link.
    pub async fn mb_spotify_releases(&self, album: &str) -> Result<Option<Value>> {
        let resource = format!("https://open.spotify.com/album/{album}");
        self.mb_get_optional(&["url"], &[("resource", &resource), ("inc", "release-rels")]).await
    }

    /// ListenBrainz's copy of a MusicBrainz artist (like its site, without asking MusicBrainz): `rels` (link
    /// type → URL, Apple Music and Tidal pages among them) and `tag.artist`. `Null` when LB doesn't know the id.
    pub async fn artist_meta(&self, mbid: &str) -> Result<Value> {
        cached(&self.metadata, format!("artist:{mbid}"), interactive(Prio::Command), async {
            let body = self.json(self.metadata_req("artist", &[("artist_mbids", mbid), ("inc", "tag")]), Prio::Command).await?;
            anyhow::Ok(body.get(0).cloned().unwrap_or_default())
        }).await
    }

    /// A release group's cover (`release_group`'s `caa_*`) and `tag.release_group`; `Null` when LB doesn't know it.
    pub async fn release_group_meta(&self, mbid: &str) -> Result<Value> {
        let mut body = self.json(self.metadata_req("release_group", &[("release_group_mbids", mbid), ("inc", "tag")]), Prio::Command).await?;
        Ok(body[mbid].take())
    }

    fn metadata_req(&self, endpoint: &str, query: &[(&str, &str)]) -> RequestBuilder {
        let mut url = self.url(&["1", "metadata", endpoint, ""], &[]);
        url.query_pairs_mut().extend_pairs(query);
        self.with_auth(self.http.get(url), None)
    }

    /// Official album cover from Spotify's public oEmbed endpoint (no credentials needed).
    pub async fn spotify_album_cover(&self, spotify_album: &str) -> Result<Option<String>> {
        self.spotify_oembed("album", spotify_album).await
    }

    /// Official track cover from Spotify's public oEmbed endpoint (for listens with `spotify_id` but no `spotify_album_id`).
    pub async fn spotify_track_cover(&self, spotify_track: &str) -> Result<Option<String>> {
        self.spotify_oembed("track", spotify_track).await
    }

    /// An artist's Spotify photo at 640px (oEmbed gives 320px; the same image id comes in both sizes). Spotify's
    /// answer is under 1 KB, where an Apple Music page is about 600 KB.
    pub async fn spotify_artist_photo(&self, spotify_artist: &str) -> Result<Option<String>> {
        Ok(self.spotify_oembed("artist", spotify_artist).await?.map(|img| img.replace("/ab67616100005174", "/ab6761610000e5eb")))
    }

    async fn spotify_oembed(&self, kind: &str, id: &str) -> Result<Option<String>> {
        if id.is_empty() || id.len() > 32 || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Ok(None);
        }
        let mut url = Url::parse("https://open.spotify.com/oembed").expect("static url");
        url.query_pairs_mut().append_pair("url", &format!("https://open.spotify.com/{kind}/{id}"));
        let resp = timed(self.http.get(url)).await?;
        if matches!(resp.status(), StatusCode::NOT_FOUND | StatusCode::BAD_REQUEST) {
            return Ok(None);
        }
        if !resp.status().is_success() {
            bail!("spotify oembed {}", resp.status());
        }
        let body: Value = serde_json::from_slice(&read_body(resp, 64 << 10).await?)?;
        let Some(img) = body["thumbnail_url"].as_str() else { return Ok(None) };
        Ok(Url::parse(img).ok().filter(is_spotify_image_url).map(|_| img.to_owned()))
    }

    /// Album cover from the iTunes Search API when ListenBrainz/MusicBrainz and Spotify have none.
    /// Requires both the artist and album titles to match after normalization.
    pub async fn itunes_album_cover(&self, artist: &str, album: &str) -> Result<Option<String>> {
        let (artist, album) = (artist.trim(), album.trim());
        if artist.is_empty() || album.is_empty() {
            return Ok(None);
        }
        let mut url = Url::parse("https://itunes.apple.com/search").expect("static url");
        url.query_pairs_mut()
            .append_pair("term", &format!("{artist} {album}"))
            .append_pair("entity", "album")
            .append_pair("limit", "5");
        let resp = timed(self.http.get(url)).await?;
        if !resp.status().is_success() {
            bail!("itunes album search {}", resp.status());
        }
        let body: Value = serde_json::from_slice(&read_body(resp, 2 << 20).await?)?;
        Ok(pick_itunes_album_cover(&body, artist, album))
    }

    /// Apple Music photo from the name alone, used when the id is unknown. Ignored unless the name matches exactly.
    pub async fn itunes_artist_image(&self, artist: &str) -> Result<Option<String>> {
        let mut url = Url::parse("https://itunes.apple.com/search").expect("static url");
        url.query_pairs_mut().append_pair("term", artist).append_pair("entity", "musicArtist").append_pair("limit", "1");
        let resp = timed(self.http.get(url)).await?;
        if !resp.status().is_success() {
            bail!("itunes search {}", resp.status());
        }
        let body: Value = serde_json::from_slice(&read_body(resp, 2 << 20).await?)?;
        let hit = &body["results"][0];
        let (Some(name), Some(page)) = (hit["artistName"].as_str(), hit["artistLinkUrl"].as_str()) else { return Ok(None) };
        if name.to_lowercase() != artist.to_lowercase() {
            return Ok(None);
        }
        let Ok(page_url) = Url::parse(page) else { return Ok(None) };
        if page_url.scheme() != "https" || !matches!(page_url.host_str(), Some("music.apple.com" | "itunes.apple.com")) {
            return Ok(None);
        }
        self.page_photo(page).await
    }

    /// Photo of an Apple Music or Tidal artist page (`og:image`); their APIs don't return photos.
    pub async fn page_photo(&self, page: &str) -> Result<Option<String>> {
        let url = Url::parse(page)?;
        anyhow::ensure!(cfg!(test) || is_public_url(&url), "blocked artist page {page}");
        let resp = timed(self.http.get(url)).await?;
        if matches!(resp.status(), StatusCode::NOT_FOUND | StatusCode::GONE) {
            return Ok(None);
        }
        if !resp.status().is_success() {
            bail!("artist page {page}: {}", resp.status());
        }
        let bytes = read_body(resp, 2 << 20).await?;
        let html = String::from_utf8_lossy(&bytes);
        Ok(og_image(&html).and_then(|img| artist_photo(&img)))
    }

    /// The release the track's ListenBrainz page shows (including `caa_id` and `caa_release_mbid`). A lookup or the
    /// listen's mapping may pick another release (single, deluxe); taking it from here keeps the cover in line with the page.
    pub async fn recording_release(&self, recording_mbid: &str) -> Result<Value> {
        Ok(self.recording_releases(&[recording_mbid]).await?.remove(recording_mbid).unwrap_or_default())
    }

    /// ListenBrainz's `recording` metadata object for a single recording (including `url_rels` for streaming links).
    pub async fn recording_meta(&self, recording_mbid: &str) -> Result<Value> {
        cached(&self.metadata, format!("recording:{recording_mbid}"), interactive(Prio::Command), async {
            let mut rows = self.metadata_batch("recording", "recording_mbids", None, "recording", &[recording_mbid]).await?;
            anyhow::Ok(rows.remove(recording_mbid).unwrap_or_default())
        }).await
    }

    async fn metadata_batch(
        &self, endpoint: &str, param: &str, extra: Option<(&str, &str)>, field: &str, mbids: &[&str],
    ) -> Result<HashMap<String, Value>> {
        if mbids.is_empty() {
            return Ok(HashMap::new());
        }
        let ids = mbids.join(",");
        let req = self.metadata_req(endpoint, &[(param, ids.as_str())].into_iter().chain(extra).collect::<Vec<_>>());
        let body = self.json(req, Prio::Command).await?;
        Ok(body.as_object().context("metadata: expected an MBID-keyed object")?.iter().map(|(k, v)| (k.clone(), v[field].clone())).collect())
    }

    /// `recording_release` for up to 50 recordings in one request, by recording id. The release also carries
    /// `release_group_mbid` and `year`.
    pub async fn recording_releases(&self, mbids: &[&str]) -> Result<HashMap<String, Value>> {
        self.metadata_batch("recording", "recording_mbids", Some(("inc", "release")), "release", mbids).await
    }

    /// Release groups (`type` such as Album or Single, first release `date`, cover) for up to 50 ids, by id.
    pub async fn release_groups(&self, mbids: &[&str]) -> Result<HashMap<String, Value>> {
        self.metadata_batch("release_group", "release_group_mbids", None, "release_group", mbids).await
    }

    /// MusicBrainz mappings of up to 50 `(artist, track, album)` names in one request, in the same order. `Null` when
    /// unmatched, or when the match is credited to another artist (a wrong mapping).
    pub async fn lookup_many(&self, items: &[(&str, &str, Option<&str>)]) -> Result<Vec<Value>> {
        anyhow::ensure!(items.len() <= 50, "too many metadata lookups");
        let sent: Vec<(usize, Value)> = items.iter().enumerate().filter_map(|(i, &(artist, track, album))| {
            let release = lookup_release(artist, track, album)?;
            let mut v = serde_json::json!({"artist_name": artist, "recording_name": track});
            if let Some(release) = release {
                v["release_name"] = release.into();
            }
            Some((i, v))
        }).collect();
        let mut out = vec![Value::Null; items.len()];
        if sent.is_empty() {
            return Ok(out);
        }
        let recordings: Vec<&Value> = sent.iter().map(|(_, v)| v).collect();
        let req = self
            .with_auth(self.http.post(self.url(&["1", "metadata", "lookup", ""], &[])), None)
            .json(&serde_json::json!({ "recordings": recordings }));
        // Results carry the request's `index`.
        let body = self.json(req, Prio::Command).await?;
        let rows = body.as_array().context("lookup: expected a result array")?;
        let mut seen = vec![false; sent.len()];
        for r in rows {
            let index = r["index"].as_u64().and_then(|n| usize::try_from(n).ok())
                .filter(|&n| n < sent.len()).context("lookup: invalid result index")?;
            anyhow::ensure!(!std::mem::replace(&mut seen[index], true), "lookup: duplicate result index");
            let i = sent[index].0;
            if r["recording_mbid"].is_null() {
                out[i] = r.clone();
                continue;
            }
            if lookup_artist_matches(items[i].0, r) {
                out[i] = r.clone();
            }
        }
        anyhow::ensure!(seen.iter().all(|&present| present), "lookup: missing results");
        Ok(out)
    }

    /// Length and first release of up to 1000 recordings, by id. Recordings LB doesn't know are left out.
    pub async fn recording_facts(&self, mbids: &[&str]) -> Result<HashMap<String, RecordingFacts>> {
        if mbids.is_empty() {
            return Ok(HashMap::new());
        }
        let req = self
            .with_auth(self.http.post(self.url(&["1", "metadata", "recording", ""], &[])), None)
            .json(&serde_json::json!({ "recording_mbids": mbids, "inc": "release" }));
        let body = self.json(req, Prio::Command).await?;
        Ok(body.as_object().context("metadata: expected an MBID-keyed object")?.iter().map(|(k, v)| (k.to_ascii_lowercase(), RecordingFacts::from(v))).collect())
    }

    /// LB-wide `(listeners, listens)` of up to 1000 artists or recordings (`entity`: "artist", "recording"), by id.
    /// Ids LB has no stats for yet are left out.
    pub async fn popularity(&self, entity: &str, mbids: &[&str]) -> Result<HashMap<String, (i64, i64)>> {
        if mbids.is_empty() {
            return Ok(HashMap::new());
        }
        let key = format!("{entity}_mbid");
        let req = self.with_auth(self.http.post(self.url(&["1", "popularity", entity], &[])), None)
            .json(&serde_json::json!({ format!("{key}s"): mbids }));
        let body = self.json(req, Prio::Command).await?;
        let rows = body.as_array().context("popularity: expected a result array")?;
        let requested: HashMap<String, &str> = mbids.iter().map(|&id| (id.to_ascii_lowercase(), id)).collect();
        let mut counts = HashMap::new();
        for row in rows {
            let id = row[&key].as_str().context("popularity: missing MBID")?.to_ascii_lowercase();
            let &caller_id = requested.get(&id).context("popularity: unexpected MBID")?;
            match (row.get("total_user_count"), row.get("total_listen_count")) {
                (Some(Value::Null), Some(Value::Null)) => {}
                (Some(users), Some(listens)) => {
                    let users = users.as_i64().filter(|n| *n >= 0).context("popularity: invalid user count")?;
                    let listens = listens.as_i64().filter(|n| *n >= 0).context("popularity: invalid listen count")?;
                    counts.insert(caller_id.to_owned(), (users, listens));
                }
                _ => bail!("popularity: missing counts"),
            }
        }
        Ok(counts)
    }

    /// Cover of the artist's most popular album; LB/MB have no artist photos.
    pub async fn artist_cover(&self, artist_mbid: &str) -> Result<Option<String>> {
        let req = self.req(Method::GET, &["1", "popularity", "top-release-groups-for-artist", artist_mbid], None);
        let body = self.json(req, Prio::Command).await?;
        Ok(body.as_array().into_iter().flatten().find_map(|rg| cover_url(&rg["release_group"])))
    }

    /// Public ListenBrainz love (`score = Some(1)`) or hate (`score = Some(-1)`) feedback for a user.
    pub async fn user_feedback(&self, user: &str, score: Option<i8>, count: i64, offset: i64) -> Result<Vec<FeedbackItem>> {
        let mut url = self.url(&["1", "feedback", "user", user, "get-feedback"], &[("count", count), ("offset", offset)]);
        url.query_pairs_mut().append_pair("metadata", "true");
        if let Some(s) = score {
            url.query_pairs_mut().append_pair("score", &s.to_string());
        }
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        Ok(body["feedback"].as_array().into_iter().flatten().map(parse_feedback_item).collect())
    }

    /// Submits ListenBrainz recording feedback (`1` = love, `-1` = hate, `0` = remove) using the user's token.
    /// Returns `Ok(false)` if ListenBrainz rejected the token with `401 Unauthorized`.
    pub async fn submit_feedback(&self, token: &str, recording_mbid: &str, score: i8) -> Result<bool> {
        let req = self
            .req(Method::POST, &["1", "feedback", "recording-feedback"], Some(token))
            .json(&serde_json::json!({ "recording_mbid": recording_mbid, "score": score }));
        match self.json(req, Prio::Command).await {
            Ok(_) => Ok(true),
            Err(e) if e.downcast_ref::<reqwest::Error>().is_some_and(|r| r.status() == Some(StatusCode::UNAUTHORIZED)) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// All public love/hate feedback `(recording_mbid, score, created)` for a user, paginated without track metadata.
    /// Returns an error carrying [`FeedbackIncomplete`] if the user has more records than the pagination cap.
    pub async fn all_feedback(&self, user: &str, prio: Prio) -> Result<Vec<(String, i16, i64)>> {
        const FEEDBACK_PAGE: i64 = 100;
        const MAX_FEEDBACK_PAGES: i64 = 50;
        let mut out = Vec::new();
        let mut complete = false;
        for page in 0..MAX_FEEDBACK_PAGES {
            let offset = page * FEEDBACK_PAGE;
            let req = self.req_query(
                Method::GET,
                &["1", "feedback", "user", user, "get-feedback"],
                &[("count", FEEDBACK_PAGE), ("offset", offset)],
                None,
            );
            let body = self.json(req, prio).await?;
            let items = body["feedback"].as_array().map(Vec::as_slice).unwrap_or_default();
            for item in items {
                let score = item["score"].as_i64().unwrap_or(0);
                if matches!(score, 1 | -1)
                    && let Some(mbid) = uuid(&item["recording_mbid"])
                {
                    out.push((mbid, score as i16, item["created"].as_i64().unwrap_or(0)));
                }
            }
            let total = body["total_count"].as_i64();
            if (items.len() as i64) < FEEDBACK_PAGE || total.is_some_and(|t| offset + items.len() as i64 >= t) {
                complete = true;
                break;
            }
        }
        if !complete {
            return Err(anyhow::anyhow!(
                "feedback exceeds {} records",
                FEEDBACK_PAGE * MAX_FEEDBACK_PAGES
            ).context(FeedbackIncomplete));
        }
        Ok(out)
    }

    /// Currently active pinned recording for a user (`None` when nothing is pinned).
    pub async fn current_pin(&self, user: &str) -> Result<Option<PinnedRecording>> {
        let req = self.req(Method::GET, &["1", user, "pins", "current"], None);
        let body = self.json(req, Prio::Command).await?;
        let pin = &body["pinned_recording"];
        Ok((!pin.is_null() && pin.is_object()).then(|| parse_pin(pin)))
    }

    /// Pin history (active and past) for a user, newest first.
    pub async fn user_pins(&self, user: &str, count: i64) -> Result<Vec<PinnedRecording>> {
        let req = self.req_query(Method::GET, &["1", user, "pins"], &[("count", count)], None);
        let body = self.json(req, Prio::Command).await?;
        Ok(body["pinned_recordings"].as_array().into_iter().flatten().map(parse_pin).collect())
    }

    /// Personalized upcoming & recent releases for a user's artists (`days` clamped to 1..=90).
    pub async fn fresh_releases(&self, user: &str, days: i64) -> Result<Vec<FreshRelease>> {
        let mut url = self.url(&["1", "user", user, "fresh_releases"], &[("days", days.clamp(1, 90))]);
        url.query_pairs_mut().extend_pairs([("past", "true"), ("future", "true"), ("sort", "release_date")]);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        Ok(body["payload"]["releases"].as_array().into_iter().flatten().filter_map(|r| {
            let release_name = r["release_name"].as_str()?.trim().to_owned();
            let artist_name = r["artist_credit_name"].as_str().unwrap_or("?").trim().to_owned();
            if release_name.is_empty() { return None; }
            Some(FreshRelease {
                artist_name,
                release_name,
                release_date: r["release_date"].as_str().unwrap_or("").to_owned(),
                primary_type: r["release_group_primary_type"].as_str().map(str::to_owned),
                release_group_mbid: uuid(&r["release_group_mbid"]),
                cover: cover_url(r),
            })
        }).collect())
    }

    /// Reuse public aggregates across servers. Missing dimensions never count as zero similarity.
    pub(crate) async fn taste_profile(&self, user: &str) -> Option<std::sync::Arc<TasteProfile>> {
        let mut missed = false;
        let out = self.profiles.optionally_get_with(user.to_owned(), async {
            missed = true;
            let (genres, countries) = tokio::join!(self.genre_activity(user, "all_time"), self.artist_map(user, "all_time"));
            if genres.as_ref().is_err_and(|e| !not_found(e)) || countries.as_ref().is_err_and(|e| !not_found(e)) {
                tracing::debug!("ListenBrainz taste statistics unavailable");
                return None;
            }
            Some(std::sync::Arc::new(TasteProfile {
                genres: genres.unwrap_or_default().into_iter().take(500).collect(),
                countries: countries.unwrap_or_default().into_iter()
                    .map(|r| (r.country, r.artist_count)).collect(),
            }))
        }).await;
        let counter = if missed || out.is_none() { &self.profiles_misses } else { &self.profiles_hits };
        counter.fetch_add(1, Ordering::Relaxed);
        out
    }

    /// Countries of artists listened to by a user (`/1/stats/user/{u}/artist-map`).
    pub async fn artist_map(&self, user: &str, range: &str) -> Result<Vec<CountryStat>> {
        let mut url = self.url(&["1", "stats", "user", user, "artist-map"], &[]);
        url.query_pairs_mut().append_pair("range", range);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        let mut rows: Vec<CountryStat> = body["payload"]["artist_map"].as_array().into_iter().flatten().filter_map(|r| {
            let country = r["country"].as_str()?.trim().to_ascii_uppercase();
            if country == "ZZZ" || country.len() != 3 || !country.bytes().all(|c| c.is_ascii_uppercase()) {
                return None;
            }
            let artist_count = r["artist_count"].as_i64().unwrap_or(0);
            let listen_count = r["listen_count"].as_i64().unwrap_or(0);
            (artist_count > 0).then_some(CountryStat { country, artist_count, listen_count })
        }).collect();
        rows.sort_by(|a, b| b.artist_count.cmp(&a.artist_count).then(b.listen_count.cmp(&a.listen_count)).then(a.country.cmp(&b.country)));
        Ok(rows)
    }

    /// Sitewide ListenBrainz top `artists`, `release-groups`, or `recordings` for `range`.
    pub async fn sitewide_stats(&self, kind: &str, range: &str, count: i64) -> Result<Vec<SitewideItem>> {
        let mut url = self.url(&["1", "stats", "sitewide", kind], &[("count", count.clamp(1, 100))]);
        url.query_pairs_mut().append_pair("range", range);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        let key = kind.replace('-', "_");
        Ok(body["payload"][&key].as_array().into_iter().flatten().filter_map(|r| {
            let (name, artist, mbid) = match kind {
                "artists" => (
                    r["artist_name"].as_str()?.trim().to_owned(),
                    None,
                    uuid(&r["artist_mbid"]),
                ),
                "release-groups" => (
                    r["release_group_name"].as_str()?.trim().to_owned(),
                    r["artist_name"].as_str().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
                    uuid(&r["release_group_mbid"]),
                ),
                _ => (
                    r["track_name"].as_str()?.trim().to_owned(),
                    r["artist_name"].as_str().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
                    uuid(&r["recording_mbid"]),
                ),
            };
            if name.is_empty() { return None; }
            Some(SitewideItem {
                name,
                artist,
                mbid,
                listens: r["listen_count"].as_i64().unwrap_or(0),
                cover: cover_url(r),
            })
        }).collect())
    }

    /// Top ListenBrainz listeners for an `artist` or `release-group` MBID (`/1/stats/{entity}/{mbid}/listeners`).
    pub async fn entity_listeners(&self, entity: &str, mbid: &str, range: &str) -> Result<Option<EntityListeners>> {
        let mut url = self.url(&["1", "stats", entity, mbid, "listeners"], &[]);
        url.query_pairs_mut().append_pair("range", range);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        let p = &body["payload"];
        if !p.is_object() {
            return Ok(None);
        }
        let listeners: Vec<(String, i64)> = p["listeners"].as_array().into_iter().flatten().filter_map(|r| {
            let user = r["user_name"].as_str()?.trim().to_owned();
            let plays = r["listen_count"].as_i64().unwrap_or(0);
            (!user.is_empty() && plays > 0).then_some((user, plays))
        }).collect();
        if listeners.is_empty() {
            return Ok(None);
        }
        let (name, artist) = if entity == "release-group" {
            (
                p["release_group_name"].as_str().unwrap_or("").trim().to_owned(),
                p["artist_name"].as_str().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
            )
        } else {
            (p["artist_name"].as_str().unwrap_or("").trim().to_owned(), None)
        };
        Ok(Some(EntityListeners {
            name,
            artist,
            total_listens: p["total_listen_count"].as_i64().unwrap_or(0),
            total_users: p["total_user_count"].as_i64().unwrap_or(0),
            cover: cover_url(p),
            listeners,
        }))
    }

    /// User's ListenBrainz genre totals aggregated across hours (`/1/stats/user/{u}/genre-activity`).
    pub async fn genre_activity(&self, user: &str, range: &str) -> Result<Vec<(String, i64)>> {
        let mut url = self.url(&["1", "stats", "user", user, "genre-activity"], &[]);
        url.query_pairs_mut().append_pair("range", range);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        let mut totals: HashMap<String, i64> = HashMap::new();
        for row in body["payload"]["genre_activity"].as_array().into_iter().flatten() {
            let Some(genre) = row["genre"].as_str().map(str::trim).filter(|s| !s.is_empty()) else { continue };
            let plays = row["listen_count"].as_i64().unwrap_or(0);
            if plays > 0 {
                *totals.entry(genre.to_owned()).or_default() += plays;
            }
        }
        let mut rows: Vec<(String, i64)> = totals.into_iter().collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Ok(rows)
    }

    /// User's ListenBrainz release-year totals (`/1/stats/user/{u}/era-activity`), sorted by year.
    pub async fn era_activity(&self, user: &str, range: &str) -> Result<Vec<(i32, i64)>> {
        let mut url = self.url(&["1", "stats", "user", user, "era-activity"], &[]);
        url.query_pairs_mut().append_pair("range", range);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        let mut totals: std::collections::BTreeMap<i32, i64> = std::collections::BTreeMap::new();
        for row in body["payload"]["era_activity"].as_array().into_iter().flatten() {
            let Some(year) = row["year"].as_i64().and_then(|y| i32::try_from(y).ok()).filter(|&y| (1000..=2100).contains(&y)) else { continue };
            let plays = row["listen_count"].as_i64().unwrap_or(0);
            if plays > 0 {
                *totals.entry(year).or_default() += plays;
            }
        }
        Ok(totals.into_iter().collect())
    }

    /// Collaborative filtering recording recommendations (`/1/cf/recommendation/user/{u}/recording`).
    pub async fn cf_recommendations(&self, user: &str, count: i64) -> Result<Vec<(String, f64)>> {
        let req = self.req_query(Method::GET, &["1", "cf", "recommendation", "user", user, "recording"], &[("count", count)], None);
        let body = self.json(req, Prio::Command).await?;
        Ok(body["payload"]["mbids"].as_array().into_iter().flatten().filter_map(|r| {
            Some((uuid(&r["recording_mbid"])?, r["score"].as_f64().unwrap_or(0.0)))
        }).collect())
    }

    /// Resolve recording titles & primary artist names in one bulk POST for up to 1000 recording MBIDs.
    pub async fn recording_titles(&self, mbids: &[&str]) -> Result<HashMap<String, (String, String)>> {
        if mbids.is_empty() { return Ok(HashMap::new()); }
        let req = self.with_auth(self.http.post(self.url(&["1", "metadata", "recording", ""], &[])), None)
            .json(&serde_json::json!({ "recording_mbids": mbids, "inc": "artist" }));
        let body = self.json(req, Prio::Command).await?;
        Ok(body.as_object().into_iter().flatten().filter_map(|(k, v)| {
            let title = v["recording"]["name"].as_str()?.trim().to_owned();
            if title.is_empty() { return None; }
            let artist = v["artist"]["name"].as_str().unwrap_or("?").trim().to_owned();
            Some((k.to_ascii_lowercase(), (title, artist)))
        }).collect())
    }

    /// Public ListenBrainz-generated playlists (`Weekly Jams`, `Weekly Exploration`, `Daily Jams`).
    pub async fn playlists_createdfor(&self, user: &str, count: i64) -> Result<Vec<PlaylistSummary>> {
        let req = self.req_query(Method::GET, &["1", "user", user, "playlists", "createdfor"], &[("count", count)], None);
        let body = self.json(req, Prio::Command).await?;
        Ok(body["playlists"].as_array().into_iter().flatten().filter_map(|item| {
            let p = &item["playlist"];
            let title = p["title"].as_str()?.trim().to_owned();
            if title.is_empty() { return None; }
            Some(PlaylistSummary {
                title,
                url: p["identifier"].as_str().and_then(safe_https_url),
                date: p["date"].as_str().map(|d| d.chars().take(10).collect()),
                annotation: p["annotation"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
            })
        }).collect())
    }

    /// Dynamic playlist generated by ListenBrainz Radio / Troi (`/1/explore/lb-radio`).
    pub async fn lb_radio(&self, prompt: &str, mode: &str) -> Result<RadioPlaylist> {
        let mut url = self.url(&["1", "explore", "lb-radio"], &[]);
        url.query_pairs_mut().extend_pairs([("prompt", prompt), ("mode", mode)]);
        let body = self.json(self.with_auth(self.http.get(url), None), Prio::Command).await?;
        let playlist = &body["payload"]["jspf"]["playlist"];
        let title = playlist["title"].as_str().unwrap_or("LB Radio").trim().to_owned();
        let tracks = playlist["track"].as_array().into_iter().flatten().filter_map(|t| {
            let name = t["title"].as_str()?.trim().to_owned();
            let artist = t["creator"].as_str().unwrap_or("?").trim().to_owned();
            let mbid = t["identifier"].as_array().into_iter().flatten()
                .filter_map(|v| v.as_str()?.rsplit('/').next())
                .find_map(|s| crate::names::uuid(&Value::String(s.to_owned())));
            Some((name, artist, mbid))
        }).collect();
        let feedback = body["payload"]["feedback"].as_array().into_iter().flatten()
            .filter_map(|v| v.as_str().map(str::to_owned)).collect();
        Ok(RadioPlaylist { title, tracks, feedback })
    }

    /// Releases whose cover art predominantly matches a 6-digit hex color (`/1/explore/color/{hex}`).
    pub async fn explore_color(&self, hex: &str) -> Result<Vec<ColorRelease>> {
        let req = self.req(Method::GET, &["1", "explore", "color", hex], None);
        let body = self.json(req, Prio::Command).await?;
        Ok(body["payload"]["releases"].as_array().into_iter().flatten().filter_map(|r| {
            let release_name = r["release_name"].as_str()?.trim().to_owned();
            let artist_name = r["artist_name"].as_str().unwrap_or("?").trim().to_owned();
            if release_name.is_empty() { return None; }
            let release_mbid = uuid(&r["release_mbid"]);
            let cover = match (release_mbid.as_deref(), r["caa_id"].as_u64()) {
                (Some(mbid), Some(id)) => Some(format!("https://coverartarchive.org/release/{mbid}/{id}-1200.jpg")),
                _ => None,
            };
            let rgb = [
                r["color"][0].as_u64().unwrap_or(0).min(255) as u8,
                r["color"][1].as_u64().unwrap_or(0).min(255) as u8,
                r["color"][2].as_u64().unwrap_or(0).min(255) as u8,
            ];
            Some(ColorRelease { artist_name, release_name, release_mbid, cover, rgb })
        }).collect())
    }

    /// Official ListenBrainz Year in Music stats payload (`/1/stats/user/{u}/year-in-music[/year]`).
    pub async fn year_in_music(&self, user: &str, year: Option<i32>) -> Result<Value> {
        let year_str = year.map(|y| y.to_string());
        let req = match year_str.as_deref() {
            Some(y) => self.req(Method::GET, &["1", "stats", "user", user, "year-in-music", y], None),
            None => self.req(Method::GET, &["1", "stats", "user", user, "year-in-music"], None),
        };
        self.json(req, Prio::Command).await
    }

    async fn exports(&self, token: &str, prio: Prio) -> Result<Vec<Export>> {
        let list = self.json(self.req(Method::GET, &["1", "export", "list"], Some(token)), prio).await?;
        Ok(serde_json::from_value(list)?)
    }

    fn pick_reusable_export(list: &[Export], reuse_since: Option<i64>) -> Option<(i64, ExportKind)> {
        let full = |e: &Export| e.start_time.is_none() && e.end_time.is_none();
        let pending = |e: &Export| matches!(e.status.as_str(), "waiting" | "in_progress");
        if let Some(e) = list.iter().find(|e| full(e) && pending(e)) {
            return Some((e.export_id, ExportKind::Existing));
        }
        let since = reuse_since?;
        list.iter()
            .filter(|e| full(e) && e.status == "completed"
                && e.available_until.as_deref().and_then(|s| s.parse::<jiff::Timestamp>().ok()).is_some_and(|t| t > jiff::Timestamp::now()))
            .filter_map(|e| {
                let created = e.created.as_deref()?.parse::<jiff::Timestamp>().ok()?.as_second();
                (created >= since).then_some((created, e))
            })
            .max_by_key(|(created, e)| (*created, e.export_id))
            .map(|(_, e)| (e.export_id, ExportKind::Reused))
    }

    /// Whether ListenBrainz already has a pending or unexpired completed full export that can be reused without
    /// requesting a new one.
    pub async fn has_reusable_export(&self, token: &str, prio: Prio) -> Result<bool> {
        let list = self.exports(token, prio).await?;
        Ok(Self::pick_reusable_export(&list, Some(0)).is_some())
    }

    /// Reuse a pending or unexpired completed full export created at or after `reuse_since`, or create a new one.
    pub async fn export(&self, token: &str, reuse_since: Option<i64>) -> Result<(i64, ExportKind)> {
        let full = |e: &Export| e.start_time.is_none() && e.end_time.is_none();
        let pending = |e: &Export| matches!(e.status.as_str(), "waiting" | "in_progress");
        let list = self.exports(token, Prio::Background).await?;
        if let Some(found) = Self::pick_reusable_export(&list, reuse_since) {
            return Ok(found);
        }
        anyhow::ensure!(!list.iter().any(pending), "a date-ranged ListenBrainz export is already pending");
        let req = self.req(Method::POST, &["1", "export", ""], Some(token))
            .header(reqwest::header::ACCEPT, "application/json");
        // A lost response can hide a successfully queued job. Check the list before sending another POST.
        for attempt in 0..3 {
            let mut failure = None;
            let result = async {
                let response = self.send_with_attempts(req.try_clone().context("export request not cloneable")?, Prio::Background, &mut failure, 1).await?;
                let status = response.status();
                if !status.is_success() {
                    failure = Some(RequestFailure::Http(status));
                }
                let bytes = read_body(response.error_for_status().map_err(reqwest::Error::without_url)?, 1 << 20).await?;
                Ok::<Export, anyhow::Error>(serde_json::from_slice(&bytes)?)
            }.await;
            match result {
                Ok(created) => return Ok((created.export_id, ExportKind::Created)),
                Err(error) => {
                    let retry = match failure {
                        Some(RequestFailure::Http(status)) => status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS,
                        _ => true,
                    };
                    if attempt < 2 && retry {
                        tokio::time::sleep(retry_backoff(attempt)).await;
                    }
                    if let Some(e) = self.exports(token, Prio::Background).await?.into_iter().find(|e| {
                        full(e) && (pending(e) || (e.status == "completed" && !list.iter().any(|old| old.export_id == e.export_id)))
                    }) {
                        return Ok((e.export_id, if pending(&e) { ExportKind::Created } else { ExportKind::Existing }));
                    }
                    if attempt == 2 || !retry {
                        return Err(error);
                    }
                }
            }
        }
        unreachable!("last attempt returns")
    }

    pub async fn export_status(&self, token: &str, id: i64) -> Result<Export> {
        let id = id.to_string();
        let req = self.req(Method::GET, &["1", "export", &id], Some(token));
        Ok(serde_json::from_value(self.json(req, Prio::Background).await?)?)
    }

    /// Streams the archive to a file without holding it in memory.
    pub async fn download_export(&self, token: &str, id: i64, file: &mut tokio::fs::File) -> Result<()> {
        let id = id.to_string();
        let req = self.req(Method::GET, &["1", "export", &id, "download"], Some(token))
            .header(reqwest::header::ACCEPT, "application/zip")
            .timeout(Duration::from_secs(1800));
        let mut resp = self.send_with_attempts(req, Prio::Background, &mut None, 1).await?.error_for_status().map_err(reqwest::Error::without_url)?;
        let kind = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("")
            .split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        if !resp.status().is_success() || !kind.starts_with("application/zip") {
            let err = anyhow::anyhow!("export download failed: {} ({kind})", resp.status());
            return Err(if kind == "text/html" { err.context(RetryableDownload) } else { err });
        }
        const MAX_EXPORT_BYTES: u64 = 512 << 20;
        anyhow::ensure!(resp.content_length().unwrap_or(0) <= MAX_EXPORT_BYTES, "export exceeds 512 MiB");
        use tracing::Instrument as _;
        let span = tracing::info_span!("http_body", route = route_for(resp.url()), bytes = tracing::field::Empty);
        async {
            let mut bytes = 0;
            while let Some(chunk) = resp.chunk().await? {
                bytes += chunk.len() as u64;
                anyhow::ensure!(bytes <= MAX_EXPORT_BYTES, "export exceeds 512 MiB");
                file.write_all(&chunk).await?;
            }
            file.flush().await?;
            tracing::Span::current().record("bytes", bytes);
            Ok(())
        }.instrument(span).await
    }
}

pub(crate) const MAX_LOOKUP_CHARS: i32 = 250;

pub(crate) fn lookup_release<'a>(artist: &str, track: &str, release: Option<&'a str>) -> Option<Option<&'a str>> {
    let base = artist.chars().count() + track.chars().count();
    if artist.trim().is_empty() || track.trim().is_empty() || base > MAX_LOOKUP_CHARS as usize {
        return None;
    }
    Some(release.filter(|r| !r.trim().is_empty() && base + r.chars().count() <= MAX_LOOKUP_CHARS as usize))
}

/// The `og:image` URL in an HTML page.
fn og_image(html: &str) -> Option<String> {
    let mut rest = html;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        let Some(end) = rest.find('>') else { break };
        let tag = &rest[..end];
        rest = &rest[end + 1..];
        if !tag.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("meta"))
            || !tag.as_bytes().get(4).is_some_and(|b| b.is_ascii_whitespace())
        {
            continue;
        }
        if !tag.contains(r#"property="og:image""#) && !tag.contains("property='og:image'") {
            continue;
        }
        let img = ["content=\"", "content='"].into_iter().find_map(|pat| {
            let start = tag.find(pat)? + pat.len();
            let quote = pat.as_bytes()[pat.len() - 1] as char;
            Some(&tag[start..start + tag[start..].find(quote)?])
        });
        if let Some(img) = img.filter(|img| img.starts_with("https://")) {
            return Some(img.to_owned());
        }
    }
    None
}

fn is_mzstatic_url(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some_and(|h| h == "mzstatic.com" || h.ends_with(".mzstatic.com"))
}

/// Which upstream service failed transiently, so commands can tell users the bot itself is fine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outage {
    ListenBrainz,
    MusicBrainz,
}

/// ListenBrainz or MusicBrainz is down, slow, rate limiting or behind its bot check:
/// trying again later helps, unlike a bug.
pub fn outage(error: &anyhow::Error) -> Option<Outage> {
    let mut lb_transient = false;
    for c in error.chain() {
        if c.is::<Busy>() {
            lb_transient = true;
            continue;
        }
        if let Some(e) = c.downcast_ref::<reqwest::Error>()
            && (e.is_timeout() || e.is_connect() || e.status().is_some_and(|s| s.is_server_error() || s == StatusCode::TOO_MANY_REQUESTS))
        {
            lb_transient = true;
        }
        let msg = c.to_string();
        if let Some(rest) = msg.strip_prefix("musicbrainz ")
            && (rest == "queue full" || rest == "request failed" || rest.starts_with('5') || rest.starts_with("429"))
        {
            return Some(Outage::MusicBrainz);
        }
        if msg.contains("returned non-json") || msg.starts_with("listenbrainz 5") || msg.starts_with("listenbrainz 429") {
            lb_transient = true;
        }
    }
    lb_transient.then_some(Outage::ListenBrainz)
}

pub fn unavailable(error: &anyhow::Error) -> bool {
    outage(error).is_some()
}

// Keep the HTTP status available to every waiter on a coalesced request.
#[derive(Debug)]
struct SharedFailure(std::sync::Arc<anyhow::Error>);

impl std::fmt::Display for SharedFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}

impl std::error::Error for SharedFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.0.as_ref().as_ref())
    }
}

fn shared_error(error: std::sync::Arc<anyhow::Error>) -> anyhow::Error {
    SharedFailure(error).into()
}

fn first_listen(body: &Value) -> Option<Result<(TrackMetadata, i64, Value)>> {
    body["payload"]["listens"].get(0).map(|l| {
        serde_json::from_value::<Listen>(l.clone())
            .map(|x| (x.track_metadata, x.listened_at as i64, l["track_metadata"]["mbid_mapping"].clone()))
            .map_err(Into::into)
    })
}

fn is_spotify_image_url(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some_and(|h| h == "i.scdn.co" || h == "spotifycdn.com" || h.ends_with(".spotifycdn.com"))
}

pub(crate) fn pick_itunes_album_cover(body: &Value, artist: &str, album: &str) -> Option<String> {
    use crate::names::album_match_key;
    let want_album = album_match_key(album);
    let want_artist = album_match_key(artist);
    let want_main = album_match_key(crate::names::main_artist(artist));
    for hit in body["results"].as_array()? {
        let (Some(hit_artist), Some(hit_album), Some(art)) = (
            hit["artistName"].as_str(),
            hit["collectionName"].as_str(),
            hit["artworkUrl100"].as_str(),
        ) else {
            continue;
        };
        if album_match_key(hit_album) != want_album {
            continue;
        }
        let ha = album_match_key(hit_artist);
        let ha_main = album_match_key(crate::names::main_artist(hit_artist));
        if ha != want_artist && ha != want_main && ha_main != want_main {
            continue;
        }
        let Ok(parsed) = Url::parse(art) else { continue };
        if !(is_mzstatic_url(&parsed) && parsed.path().contains("/image/thumb/")) {
            continue;
        }
        let (base, _) = art.rsplit_once('/')?;
        return Some(format!("{base}/600x600bb.jpg"));
    }
    None
}

/// The Spotify id among an artist's links (`Lb::artist_meta`), when LB kept that link.
pub fn spotify_artist_link(artist: &Value) -> Option<String> {
    artist["rels"].as_object()?.values().find_map(|url| crate::names::spotify_id(url.as_str()?, "artist"))
}

/// Pages with photos in an artist's links (`Lb::artist_meta`), in order of preference: Apple Music (1200px), Tidal (750px).
pub fn photo_pages(artist: &Value) -> Vec<String> {
    let urls: Vec<&str> = artist["rels"].as_object().into_iter().flatten().filter_map(|(_, url)| url.as_str()).collect();
    let pick = |prefix: &str| urls.iter().find(|u| u.starts_with(prefix) && u.contains("/artist/")).map(|u| u.to_string());
    pick("https://music.apple.com/").into_iter().chain(pick("https://tidal.com/")).collect()
}

/// Artist photo from a page's `og:image`. The Apple thumbnail is turned into a 1200x1200 square; Tidal's is
/// already square (nothing above 750px). Any other URL (e.g. a generic logo) gives `None`, falling back to the album cover.
fn artist_photo(img: &str) -> Option<String> {
    let url = Url::parse(img).ok()?;
    if url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str() == Some("resources.tidal.com")
        && url.path().starts_with("/images/")
    {
        return Some(img.to_owned());
    }
    if !(is_mzstatic_url(&url) && url.path().contains("/image/thumb/")) {
        return None;
    }
    let (base, _) = img.rsplit_once('/')?;
    Some(format!("{base}/1200x1200cc.jpg"))
}

/// Title link when no id is found: a ListenBrainz search (`search_type`: artist, album, track).
pub fn search_url(search_type: &str, term: &str) -> String {
    let mut url = Url::parse("https://listenbrainz.org/search/").expect("static url");
    let term: String = term.chars().take(120).collect();
    url.query_pairs_mut().append_pair("search_term", &term).append_pair("search_type", search_type);
    url.into()
}

/// The 4 most voted of ListenBrainz's tags (`tag.artist` or `tag.release_group`), joined with ` · ` like the bot's
/// other lists.
pub fn tags(list: &Value) -> Option<String> {
    let mut tags: Vec<(i64, &str)> =
        list.as_array()?.iter().filter_map(|t| Some((t["count"].as_i64()?, t["tag"].as_str()?))).collect();
    tags.sort_by_key(|t| std::cmp::Reverse(t.0));
    let names: Vec<&str> = tags.iter().take(4).map(|t| t.1).collect();
    (!names.is_empty()).then(|| names.join(" · "))
}

async fn image_bytes(http: reqwest::Client, url: &str, max_bytes: usize) -> Result<(String, Vec<u8>), ImageFetchError> {
    let parsed = Url::parse(url).map_err(|e| ImageFetchError::Invalid(e.into()))?;
    if !cfg!(test) && !is_public_url(&parsed) {
        return Err(ImageFetchError::Invalid(anyhow::anyhow!("blocked cover url")));
    }
    let mut resp = timed(http.get(parsed)).await?.error_for_status().map_err(reqwest::Error::without_url)?;
    let kind = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default()
        .split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    if kind == "text/html" {
        return Err(ImageFetchError::Unavailable(anyhow::anyhow!("cover returned HTML")));
    }
    if !matches!(kind.as_str(), "image/jpeg" | "image/png") {
        return Err(ImageFetchError::Invalid(anyhow::anyhow!("cover has content-type {kind:?}")));
    }
    let too_large = || ImageFetchError::Invalid(anyhow::anyhow!("cover exceeds {max_bytes} bytes"));
    if resp.content_length().is_some_and(|n| n > max_bytes as u64) {
        return Err(too_large());
    }
    use tracing::Instrument as _;
    let span = tracing::info_span!("http_body", route = route_for(resp.url()), bytes = tracing::field::Empty);
    let bytes = async {
        let mut bytes = Vec::new();
        while let Some(chunk) = resp.chunk().await? {
            if chunk.len() > max_bytes - bytes.len() {
                return Err(too_large());
            }
            bytes.extend_from_slice(&chunk);
        }
        tracing::Span::current().record("bytes", bytes.len() as u64);
        Ok(bytes)
    }.instrument(span).await?;
    Ok((kind, bytes))
}

/// Card covers (`art::with_art`) are embedded, not downloaded, so they ask for the largest each source has: the Cover
/// Art Archive's 1200px (originals can be huge PNGs or PDFs), Apple up to 3000px, Spotify's original (up to 2000px).
pub const CARD_COVER_PX: u32 = 3000;

/// Spotify's image size codes, smallest first, with the largest px each serves: album 300, 640 and the original
/// (up to 2000px); artist 320 and 640. `thumb` only moves up this list.
const SPOTIFY_SIZES: [&[(&str, u32)]; 2] = [
    &[("ab67616d00001e02", 300), ("ab67616d0000b273", 640), ("ab67616d000082c1", u32::MAX)],
    &[("ab67616100005174", 320), ("ab6761610000e5eb", u32::MAX)],
];

/// A copy of a cover or photo URL made in this file at about `px`: the Cover Art Archive has 250, 500 and 1200px
/// thumbnails, Apple any size, Spotify a few (`SPOTIFY_SIZES`). Other URLs (Tidal's 750px photos) stay as they are.
pub fn thumb(url: &str, px: u32) -> String {
    let size = match px { 0..=250 => 250, 251..=500 => 500, _ => 1200 };
    // A known image skips coverartarchive.org's redirect, as ListenBrainz's own cover grids do.
    if let Some((release, id)) = url.strip_prefix("https://coverartarchive.org/release/")
        .and_then(|rest| rest.strip_suffix("-1200.jpg")?.split_once('/'))
        && let Some(release) = uuid(&Value::String(release.to_owned()))
        && id.parse::<u64>().is_ok()
    {
        return format!("https://archive.org/download/mbid-{release}/mbid-{release}-{id}_thumb{size}.jpg");
    }
    if url.starts_with("https://coverartarchive.org/")
        && let Some((head, tail)) = url.rsplit_once("-1200")
    {
        return format!("{head}-{size}{tail}");
    }
    for (suffix, mode) in [("/1200x1200cc.jpg", "cc"), ("/600x600bb.jpg", "bb")] {
        if let Some(base) = url.strip_suffix(suffix)
            && Url::parse(url).ok().is_some_and(|u| is_mzstatic_url(&u))
        {
            return format!("{base}/{px}x{px}{mode}.jpg");
        }
    }
    if Url::parse(url).ok().is_some_and(|u| is_spotify_image_url(&u)) {
        for sizes in SPOTIFY_SIZES {
            if let Some(i) = sizes.iter().position(|(code, _)| url.contains(&format!("/image/{code}"))) {
                // Only up: charts keep the URL they were given, which is the key card accents look up (`cached_accent`).
                let to = (i..sizes.len()).find(|&j| px <= sizes[j].1).unwrap_or(sizes.len() - 1);
                return url.replacen(sizes[i].0, sizes[to].0, 1);
            }
        }
    }
    url.to_owned()
}

/// The listen's own cover when LB's mapping took it from the release the player said it played (`played_release`,
/// see `Bot::with_spotify`). Otherwise the mapping's cover is the recording's canonical release, maybe another edition.
pub fn played_release_cover(mapping: &Value) -> Option<String> {
    let played = uuid(&mapping["played_release"])?;
    cover_url(mapping).filter(|_| uuid(&mapping["caa_release_mbid"]).is_some_and(|c| c == played))
}

/// 1200px cover URL from an object with `caa_id` + `caa_release_mbid`: an image LB knows exists. Without them the
/// release group has no front cover, so `release_mbid`'s front would be a 404 (charts try it, they download first).
pub fn cover_url(v: &Value) -> Option<String> {
    let (mbid, id) = (uuid(&v["caa_release_mbid"])?, v["caa_id"].as_i64().filter(|&id| id >= 0)?);
    Some(format!("https://coverartarchive.org/release/{mbid}/{id}-1200.jpg"))
}

/// The front cover of a release by id, which may not exist: only for covers that are downloaded and checked (charts).
pub fn release_front(mbid: &Value) -> Option<String> {
    uuid(mbid).map(|id| format!("https://coverartarchive.org/release/{id}/front-1200"))
}

/// What the stats commands read about a recording. 0 = unknown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RecordingFacts {
    pub length_ms: i32,
    /// First release as yyyymmdd, yyyy0000 when only the year is known.
    pub released: i32,
}

impl From<&Value> for RecordingFacts {
    fn from(v: &Value) -> Self {
        let rec = &v["recording"];
        let length_ms = rec["length"].as_i64().filter(|l| (1..=86_400_000).contains(l)).unwrap_or(0) as i32;
        Self { length_ms, released: rec["first_release_date"].as_str().and_then(date_number).unwrap_or(0) }
    }
}

/// "1994-08-22" → 19940822, "1994-08" → 19940800, "1994" → 19940000.
fn date_number(s: &str) -> Option<i32> {
    let mut parts = s.split('-').map(|p| p.parse::<i32>().ok());
    let y = parts.next()??;
    let m = parts.next().unwrap_or(Some(0))?;
    let d = parts.next().unwrap_or(Some(0))?;
    ((1000..=9999).contains(&y) && (0..=12).contains(&m) && (0..=31).contains(&d)).then_some(y * 10_000 + m * 100 + d)
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeaturedAlbum {
    /// One album has many releases, each with its own cover URL; repeats are checked by release group.
    pub release_group: String,
    pub cover_release: String,
    pub cover: String,
    pub album: String,
    pub artist: String,
    pub artist_mbid: Option<String>,
    /// "Album - Artist", for the log.
    pub label: String,
}

/// Candidates from a listens page or a release-group stats page; entries without a cover or release group are skipped.
fn featured_candidates(body: &Value) -> Vec<FeaturedAlbum> {
    // Only the cover LB itself picked (caa_id); `release_mbid` alone may have no front image.
    let album = |v: &Value, album: &Value, artist: &Value| {
        v["caa_id"].as_i64()?;
        let album_name = album.as_str()?.trim();
        let artist_name = artist.as_str()?.trim();
        if album_name.is_empty() || artist_name.is_empty() {
            return None;
        }
        Some(FeaturedAlbum {
            release_group: v["release_group_mbid"].as_str()?.to_owned(),
            cover_release: uuid(&v["caa_release_mbid"])?,
            cover: cover_url(v)?,
            album: album_name.to_owned(),
            artist: artist_name.to_owned(),
            artist_mbid: v["artist_mbids"].as_array().and_then(|a| a.first()).and_then(uuid),
            label: format!("{album_name} - {artist_name}"),
        })
    };
    let listens = body["payload"]["listens"].as_array().into_iter().flatten().filter_map(|l| {
        let m = &l["track_metadata"];
        album(&m["mbid_mapping"], &m["release_name"], &m["artist_name"])
    });
    let stats = body["payload"]["release_groups"].as_array().into_iter().flatten()
        .filter_map(|g| album(g, &g["release_group_name"], &g["artist_name"]));
    listens.chain(stats).collect()
}

/// ListenBrainz entity page: `artist`/mbid, `album`/release-group mbid, `track`/recording mbid.
pub fn page_url(kind: &str, mbid: &str) -> String {
    let mut url = Url::parse("https://listenbrainz.org").expect("static url");
    url.path_segments_mut().expect("has path").extend([kind, mbid, ""]);
    url.into()
}

/// The user's ListenBrainz profile URL.
/// Whether a ListenBrainz call failed because the user (or thing) doesn't exist: LB answers 404 "Cannot find user".
pub fn not_found(e: &anyhow::Error) -> bool {
    status_is(e, StatusCode::NOT_FOUND)
}

pub fn unauthorized(e: &anyhow::Error) -> bool {
    status_is(e, StatusCode::UNAUTHORIZED)
}

pub fn bad_request(e: &anyhow::Error) -> bool {
    status_is(e, StatusCode::BAD_REQUEST)
}

fn status_is(e: &anyhow::Error, code: StatusCode) -> bool {
    e.chain().any(|c| c.downcast_ref::<reqwest::Error>().and_then(reqwest::Error::status) == Some(code))
}

pub fn profile_url(user: &str) -> String {
    let mut url = Url::parse("https://listenbrainz.org").expect("static url");
    url.path_segments_mut().expect("has path").extend(["user", user, ""]);
    url.into()
}

/// Validates an external HTTPS URL before embedding it inside Discord Markdown `[title](url)` links.
pub fn safe_https_url(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 300 || s.chars().any(|c| c.is_control() || matches!(c, ' ' | '(' | ')' | '<' | '>')) {
        return None;
    }
    let parsed = Url::parse(s).ok()?;
    (parsed.scheme() == "https" && parsed.host().is_some()).then(|| parsed.to_string())
}

fn parse_feedback_item(v: &Value) -> FeedbackItem {
    let meta = &v["track_metadata"];
    FeedbackItem {
        recording_mbid: uuid(&v["recording_mbid"]),
        recording_msid: uuid(&v["recording_msid"]),
        score: v["score"].as_i64().unwrap_or(0).clamp(-1, 1) as i8,
        created: v["created"].as_i64().unwrap_or(0),
        artist_name: meta["artist_name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
        track_name: meta["track_name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
    }
}

fn parse_pin(v: &Value) -> PinnedRecording {
    let meta = &v["track_metadata"];
    PinnedRecording {
        recording_mbid: uuid(&v["recording_mbid"]),
        recording_msid: uuid(&v["recording_msid"]),
        blurb: v["blurb_content"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
        created: v["created"].as_i64().unwrap_or(0),
        pinned_until: v["pinned_until"].as_i64().unwrap_or(0),
        artist_name: meta["artist_name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
        track_name: meta["track_name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    #[test]
    fn cover_urls() {
        let (r1, r2) = ("00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002");
        let caa = serde_json::json!({"caa_release_mbid": r1, "caa_id": 5, "release_mbid": r2});
        assert_eq!(super::cover_url(&caa).unwrap(), format!("https://coverartarchive.org/release/{r1}/5-1200.jpg"));
        let rel = serde_json::json!({"release_mbid": r2});
        assert!(super::cover_url(&rel).is_none(), "a release without caa_id has no known front cover");
        assert_eq!(super::release_front(&rel["release_mbid"]).unwrap(), format!("https://coverartarchive.org/release/{r2}/front-1200"));
        assert!(super::cover_url(&serde_json::json!({"caa_release_mbid": "bad", "caa_id": 5, "release_mbid": "../etc"})).is_none());
        assert!(super::cover_url(&serde_json::json!({"caa_release_mbid": r1, "caa_id": -1})).is_none());
        assert!(super::cover_url(&serde_json::json!({})).is_none());
        assert_eq!(super::thumb("https://coverartarchive.org/release/a-1200b/5-1200.jpg", 300), "https://coverartarchive.org/release/a-1200b/5-500.jpg");
        assert_eq!(super::thumb(&format!("https://coverartarchive.org/release/{r1}/5-1200.jpg"), 300),
            format!("https://archive.org/download/mbid-{r1}/mbid-{r1}-5_thumb500.jpg"));
        assert_eq!(super::thumb("https://coverartarchive.org/release-group/r/front-1200", 200), "https://coverartarchive.org/release-group/r/front-250");
        assert_eq!(super::thumb("https://is1.mzstatic.com/image/thumb/x/1200x1200cc.jpg", 300), "https://is1.mzstatic.com/image/thumb/x/300x300cc.jpg");
        assert_eq!(super::thumb("https://is1.mzstatic.com/image/thumb/x/600x600bb.jpg", 300), "https://is1.mzstatic.com/image/thumb/x/300x300bb.jpg");
        assert_eq!(super::thumb("https://evil.example/.mzstatic.com/1200x1200cc.jpg", 300), "https://evil.example/.mzstatic.com/1200x1200cc.jpg");
        let sp = "https://i.scdn.co/image/ab67616d00001e02abc";
        assert_eq!(super::thumb(sp, super::CARD_COVER_PX), "https://i.scdn.co/image/ab67616d000082c1abc");
        assert_eq!(super::thumb(sp, 500), "https://i.scdn.co/image/ab67616d0000b273abc");
        assert_eq!(super::thumb(sp, 154), sp);
        assert_eq!(super::thumb("https://i.scdn.co/image/ab6761610000e5ebabc", 154), "https://i.scdn.co/image/ab6761610000e5ebabc", "a chart's copy is the URL card accents look up");
        assert_eq!(super::thumb("https://i.scdn.co/image/ab6761610000e5ebabc", super::CARD_COVER_PX), "https://i.scdn.co/image/ab6761610000e5ebabc");
        // Cards: the largest of each source.
        assert_eq!(super::thumb(&format!("https://coverartarchive.org/release/{r1}/5-1200.jpg"), super::CARD_COVER_PX),
            format!("https://archive.org/download/mbid-{r1}/mbid-{r1}-5_thumb1200.jpg"));
        assert_eq!(super::thumb("https://coverartarchive.org/release-group/r/front-1200", super::CARD_COVER_PX), "https://coverartarchive.org/release-group/r/front-1200");
        assert_eq!(super::thumb("https://is1.mzstatic.com/image/thumb/x/600x600bb.jpg", super::CARD_COVER_PX), "https://is1.mzstatic.com/image/thumb/x/3000x3000bb.jpg");
        assert_eq!(super::thumb("https://evil.example/image/ab67616d00001e02abc", 500), "https://evil.example/image/ab67616d00001e02abc");
        // The played release's cover only when the mapping's cover is that release's.
        let played = serde_json::json!({"played_release": r1.to_uppercase(), "caa_release_mbid": r1, "caa_id": 5, "release_mbid": r2});
        assert_eq!(super::played_release_cover(&played).unwrap(), format!("https://coverartarchive.org/release/{r1}/5-1200.jpg"));
        assert!(super::played_release_cover(&serde_json::json!({"played_release": r2, "caa_release_mbid": r1, "caa_id": 5})).is_none());
        assert!(super::played_release_cover(&serde_json::json!({"played_release": r1, "release_mbid": r1})).is_none());
        assert!(super::played_release_cover(&caa).is_none());
        assert!(super::is_spotify_image_url(&super::Url::parse("https://image-cdn-fa.spotifycdn.com/image/abc").unwrap()));
        assert!(super::is_spotify_image_url(&super::Url::parse("https://i.scdn.co/image/abc").unwrap()));
        assert!(!super::is_spotify_image_url(&super::Url::parse("https://evil.example/spotifycdn.com/abc").unwrap()));
        let itunes = serde_json::json!({
            "results": [
                {"artistName": "Other Artist", "collectionName": "Emotion", "artworkUrl100": "https://is1-ssl.mzstatic.com/image/thumb/a/100x100bb.jpg"},
                {"artistName": "Carly Rae Jepsen", "collectionName": "E•MO•TION (Deluxe)", "artworkUrl100": "https://is1-ssl.mzstatic.com/image/thumb/b/100x100bb.jpg"},
            ]
        });
        assert_eq!(
            super::pick_itunes_album_cover(&itunes, "Carly Rae Jepsen", "Emotion").as_deref(),
            Some("https://is1-ssl.mzstatic.com/image/thumb/b/600x600bb.jpg"),
        );
        assert!(super::pick_itunes_album_cover(&itunes, "Unknown", "Emotion").is_none());
        assert_eq!(super::thumb("https://resources.tidal.com/images/a/750x750.jpg", 300), "https://resources.tidal.com/images/a/750x750.jpg");
        let html = r#"<meta property="og:image" content="https://is1.mzstatic.com/x/a.png/1200x630cw.png">"#;
        assert_eq!(super::og_image(html).unwrap(), "https://is1.mzstatic.com/x/a.png/1200x630cw.png");
        let reversed = r#"<meta content="https://is1.mzstatic.com/x/b.png" property="og:image">"#;
        assert_eq!(super::og_image(reversed).unwrap(), "https://is1.mzstatic.com/x/b.png");
        let cross_tag = r#"<meta property="og:image"><meta content="https://is1.mzstatic.com/wrong.png">"#;
        assert!(super::og_image(cross_tag).is_none());
        assert!(super::og_image("<meta>").is_none());
        assert_eq!(super::artist_photo("https://is1.mzstatic.com/image/thumb/x/a.png/1200x630cw.png").unwrap(), "https://is1.mzstatic.com/image/thumb/x/a.png/1200x1200cc.jpg");
        assert!(super::artist_photo("https://169.254.169.254/.mzstatic.com/image/thumb/a/b").is_none());
        assert!(super::artist_photo("https://music.apple.com/assets/meta/apple-music.png").is_none());
        let tidal = "https://resources.tidal.com/images/7b/93/750x750.jpg";
        assert_eq!(super::artist_photo(tidal).unwrap(), tidal);
        assert!(super::is_public_url(&super::Url::parse("https://coverartarchive.org/release/x").unwrap()));
        for open in ["https://1.1.1.1/x", "https://[2606:4700::1111]/x", "https://[64:ff9b::101:101]/x"] {
            assert!(super::is_public_url(&super::Url::parse(open).unwrap()), "{open}");
        }
        for blocked in ["http://coverartarchive.org/x", "https://127.0.0.1/x", "https://169.254.169.254/latest", "https://[::1]/x", "https://localhost/x", "https://db.local/x",
            "https://0.0.0.0/x", "https://0.1.2.3/x", "https://240.0.0.1/x", "https://198.18.0.1/x", "https://[::ffff:10.0.0.1]/x",
            "https://[64:ff9b::7f00:1]/x", "https://[2002:a00:1::]/x", "https://[fe80::1]/x", "https://[fd00::1]/x"] {
            assert!(!super::is_public_url(&super::Url::parse(blocked).unwrap()), "{blocked}");
        }
        let meta = serde_json::json!({"rels": {
            "streaming": "https://tidal.com/artist/2",
            "official homepage": "https://itunes.apple.com/us/artist/id1",
            "purchase for download": "https://music.apple.com/us/artist/1"}});
        assert_eq!(super::photo_pages(&meta), ["https://music.apple.com/us/artist/1", "https://tidal.com/artist/2"]);
        assert_eq!(super::spotify_artist_link(&meta), None);
        let spotify = serde_json::json!({"rels": {"free streaming": "https://open.spotify.com/artist/3YQKmKGau1PzlVlkL1iodx"}});
        assert_eq!(super::spotify_artist_link(&spotify).as_deref(), Some("3YQKmKGau1PzlVlkL1iodx"));
        assert_eq!(super::search_url("artist", "a b"), "https://listenbrainz.org/search/?search_term=a+b&search_type=artist");
        assert!(super::search_url("track", &"ä".repeat(500)).len() <= 1200);
        assert_eq!(super::page_url("track", "r1"), "https://listenbrainz.org/track/r1/");
        let t = serde_json::json!([{"count": 1, "tag": "x"}, {"count": 5, "tag": "rock"}]);
        assert_eq!(super::tags(&t).unwrap(), "rock · x");
    }

    /// Hits the real MusicBrainz/Apple: `cargo test -- --ignored live_art --nocapture`
    #[tokio::test]
    async fn request_errors_leave_out_the_url() {
        // Nothing listens on port 1: the connection fails, and the error is what callers log.
        let error = super::timed(reqwest::Client::new().get("http://127.0.0.1:1/ws?term=SENTINEL-QUERY")).await.unwrap_err();
        assert!(!format!("{error} {error:?}").contains("SENTINEL"), "{error:?}");

        // Nor does a status error, made after the response came back.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/cover.jpg?term=SENTINEL-QUERY", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 1024];
            let _ = socket.read(&mut request).await;
            socket.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await.unwrap();
        });
        let error = super::image_bytes(reqwest::Client::new(), &url, 1 << 20).await.unwrap_err();
        assert!(!format!("{error} {error:?}").contains("SENTINEL"), "{error:?}");
        server.await.unwrap();

        // Nor does a cover that answers with a page instead of an image.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/cover.jpg?term=SENTINEL-QUERY", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 1024];
            let _ = socket.read(&mut request).await;
            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi").await.unwrap();
        });
        let error = super::image_bytes(reqwest::Client::new(), &url, 1 << 20).await.unwrap_err();
        assert!(!format!("{error} {error:?}").contains("SENTINEL"), "{error:?}");
        server.await.unwrap();
    }

    #[tokio::test]
    async fn image_data_uri_validates_and_encodes_cover() {
        use base64::Engine;
        let png = crate::draw::encode_opaque_png(resvg::tiny_skia::Pixmap::new(2, 2).unwrap()).unwrap();
        let responses: Vec<(&'static str, Vec<u8>)> = vec![
            ("image/png", png.clone()),
            ("image/jpeg", b"not-a-jpeg".to_vec()),
        ];
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            for (kind, body) in responses {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut req = [0; 1024];
                let _ = socket.read(&mut req).await;
                let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                socket.write_all(head.as_bytes()).await.unwrap();
                socket.write_all(&body).await.unwrap();
            }
        });
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let uri = lb.image_data_uri(&format!("http://{addr}/ok.png"), 1 << 20).await.unwrap();
        let b64 = uri.strip_prefix("data:image/png;base64,").expect("png data uri");
        assert_eq!(base64::engine::general_purpose::STANDARD.decode(b64).unwrap(), png);
        assert!(lb.image_data_uri(&format!("http://{addr}/bad.jpg"), 1 << 20).await.is_err());
        server.await.unwrap();
    }

    #[tokio::test]
    #[ignore]
    async fn live_art() {
        let lb = super::Lb::new(std::env::var("LB_TOKEN").unwrap_or_default());
        let mbid = "a6c6897a-7415-4f8d-b5a5-3a5e05f3be67"; // Twenty One Pilots
        let info = lb.artist_meta(mbid).await.unwrap();
        let pages = super::photo_pages(&info);
        let page = &pages[0];
        let spotify = lb.spotify_artist_photo("3YQKmKGau1PzlVlkL1iodx").await.unwrap().expect("spotify photo");
        assert!(spotify.contains("/ab6761610000e5eb"), "{spotify}");
        assert_eq!(reqwest::get(&spotify).await.unwrap().status(), 200, "the 640px photo exists");
        // LB keeps one link per type, so the Apple page can give way to another shop's: Tidal is left here.
        let photo = lb.page_photo(page).await.unwrap().expect("photo");
        let by_name = lb.itunes_artist_image("Twenty One Pilots").await.unwrap().expect("itunes photo");
        println!("mbid={mbid} tags={:?} page={page}\nphoto={photo}\nby_name={by_name}", super::tags(&info["tag"]["artist"]));
    }

    /// Hits the real API: `cargo test -- --ignored live_api`
    #[tokio::test]
    #[ignore]
    async fn live_featured() {
        let lb = super::Lb::new(std::env::var("LB_TOKEN").unwrap_or_default());
        for range in [None, Some("week"), Some("all_time")] {
            let albums = lb.featured_albums("rob", range).await.unwrap();
            println!("{range:?}: {} albums, first {:?}", albums.len(), albums.first());
        }
        let albums = lb.featured_albums("rob", Some("all_time")).await.unwrap();
        let uri = lb.image_data_uri(&albums[0].cover, 8 << 20).await.unwrap();
        assert!(uri.starts_with("data:image/"), "{}", &uri[..40]);
        println!("data uri {} KB", uri.len() / 1024);
    }

    #[tokio::test]
    #[ignore]
    async fn live_api() {
        let lb = super::Lb::new(std::env::var("LB_TOKEN").unwrap_or_default());
        let count = lb.listen_count("rob", super::Prio::Command).await.unwrap();
        let first = lb.listens_after("rob", 0, super::Prio::Command, &mut None).await.unwrap();
        assert_eq!(first.len(), super::PAGE);
        let oldest = first.iter().map(|l| l.listened_at as i64).min().unwrap();
        let newest = first.iter().map(|l| l.listened_at as i64).max().unwrap();
        let next = lb.listens_after("rob", newest, super::Prio::Command, &mut None).await.unwrap();
        assert!(next.iter().all(|l| l.listened_at as i64 > newest), "cursor must move forward");
        assert!(lb.now_or_last("rob").await.unwrap().is_some());
        println!("count={count} first_page={oldest}..{newest} next={}", next.len());
    }

    /// Local fake LB: answers each connection with the next `remaining`; returns the request paths and times.
    pub(crate) async fn fake_lb(
        responses: &'static [(u16, u32, &'static str)],
    ) -> (std::net::SocketAddr, tokio::task::JoinHandle<Vec<(tokio::time::Instant, String)>>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let mut seen = Vec::new();
            for (status, remaining, body) in responses {
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut buf = vec![0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap();
                let path = String::from_utf8_lossy(&buf[..n]).split_whitespace().nth(1).unwrap().to_owned();
                seen.push((tokio::time::Instant::now(), path));
                let resp = format!(
                    "HTTP/1.1 {status} X\r\nx-ratelimit-remaining: {remaining}\r\nx-ratelimit-reset-in: 1\r\n\
                     content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                sock.write_all(resp.as_bytes()).await.unwrap();
            }
            seen
        });
        (addr, server)
    }

    const COUNT: &str = r#"{"payload":{"count":5}}"#;

    #[tokio::test]
    async fn missing_user_is_told_apart_from_other_failures() -> anyhow::Result<()> {
        let (addr, server) = fake_lb(&[
            (404, 20, r#"{"code":404,"error":"Cannot find user: nobody"}"#),
            (200, 20, r#"{"payload":{"count":7}}"#),
        ]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let missing = lb.listen_count("nobody", super::Prio::Command).await.unwrap_err();
        assert!(super::not_found(&missing));
        assert_eq!(lb.listen_count("rob", super::Prio::Command).await?, 7);
        assert!(!super::not_found(&anyhow::anyhow!("listenbrainz 502")));
        server.await?;
        Ok(())
    }

    #[tokio::test]
    async fn top_stats_reads_listenbrainz_stats_and_their_absence() -> anyhow::Result<()> {
        // Trimmed from the examples in ListenBrainz's stats_api.py.
        let (addr, server) = fake_lb(&[
            (200, 20, r#"{"payload":{"release_groups":[{"artist_name":"The Weeknd","listen_count":381,"release_group_name":"After Hours"}],"count":1,"range":"month"}}"#),
            (200, 20, r#"{"payload":{"recordings":[{"artist_name":"The Fray","listen_count":23,"track_name":"How to Save a Life"}]}}"#),
            (204, 20, ""),
        ]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.top_stats("u", "release-groups", "month", 15).await?, [("After Hours".into(), "The Weeknd".into(), 381)]);
        assert_eq!(lb.top_stats("u", "recordings", "week", 15).await?, [("How to Save a Life".into(), "The Fray".into(), 23)]);
        assert!(lb.top_stats("u", "artists", "all_time", 15).await?.is_empty());
        let paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert_eq!(paths[0], "/1/stats/user/u/release-groups?count=15&range=month");
        Ok(())
    }

    #[tokio::test]
    async fn canceled_musicbrainz_wait_does_not_reserve_a_slot() -> anyhow::Result<()> {
        use std::time::Duration;
        use tokio::time::{Instant, timeout};

        let lb = super::Lb::new(String::new());
        let next = Instant::now() + Duration::from_secs(1);
        *lb.mb_next.lock().await = next;
        assert!(timeout(Duration::ZERO, lb.wait_for_musicbrainz_slot()).await.is_err());
        assert_eq!(*lb.mb_next.lock().await, next);
        lb.wait_for_musicbrainz_slot().await?;
        assert!(*lb.mb_next.lock().await >= next + Duration::from_secs(1));
        Ok(())
    }

    /// A completed export can predate an import, so `/login` must ask for a new one when `reuse_since` is `None`;
    /// a pending one is reused.
    #[tokio::test]
    async fn export_reuses_only_pending_exports() {
        const COMPLETED: &str = r#"[{"export_id": 1, "status": "completed", "start_time": null, "end_time": null}]"#;
        const CREATED: &str = r#"{"export_id": 2, "status": "waiting", "start_time": null, "end_time": null}"#;
        const PENDING: &str = r#"[{"export_id": 3, "status": "in_progress", "start_time": null, "end_time": null}]"#;
        let (addr, server) = fake_lb(&[(200, 10, COMPLETED), (200, 10, CREATED), (200, 10, PENDING)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.export("t", None).await.unwrap(), (2, super::ExportKind::Created));
        assert_eq!(lb.export("t", None).await.unwrap(), (3, super::ExportKind::Existing));
        let paths: Vec<String> = server.await.unwrap().into_iter().map(|(_, p)| p).collect();
        assert_eq!(paths, ["/1/export/list", "/1/export/", "/1/export/list"]);
    }

    #[tokio::test]
    async fn export_reuses_newest_completed_unexpired_full_export() {
        let now = jiff::Timestamp::now();
        let older_created = (now - jiff::SignedDuration::from_hours(24 * 15)).to_string();
        let newer_created = (now - jiff::SignedDuration::from_hours(24 * 5)).to_string();
        let future_expiry = (now + jiff::SignedDuration::from_hours(24)).to_string();
        let past_expiry = (now - jiff::SignedDuration::from_hours(1)).to_string();
        let body: &'static str = Box::leak(serde_json::json!([
            {"export_id": 10, "status": "completed", "start_time": null, "end_time": null, "created": older_created, "available_until": future_expiry},
            {"export_id": 11, "status": "completed", "start_time": 100, "end_time": 200, "created": now.to_string(), "available_until": future_expiry},
            {"export_id": 12, "status": "completed", "start_time": null, "end_time": null, "created": newer_created, "available_until": future_expiry},
            {"export_id": 13, "status": "completed", "start_time": null, "end_time": null, "created": now.to_string(), "available_until": past_expiry},
        ]).to_string().into_boxed_str());
        let (addr, server) = fake_lb(Box::leak(Box::new([(200, 10, body)]))).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.export("t", Some(0)).await.unwrap(), (12, super::ExportKind::Reused));
        assert_eq!(server.await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn now_or_last_gives_the_time_only_for_a_past_listen() {
        const PLAYING: &str = r#"{"payload":{"listens":[{"track_metadata":{"artist_name":"A","track_name":"Now"}}]}}"#;
        const NONE: &str = r#"{"payload":{"listens":[]}}"#;
        const LAST: &str = r#"{"payload":{"listens":[{"listened_at":1764288000,"track_metadata":{"artist_name":"A","track_name":"Last"}}]}}"#;
        let (addr, server) = fake_lb(&[(200, 10, PLAYING), (200, 10, NONE), (200, 10, LAST)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let (t, at, _) = lb.now_or_last("x").await.unwrap().unwrap();
        assert_eq!((t.track_name.as_str(), at), ("Now", None));
        lb.playing.invalidate("x").await;
        let (t, at, _) = lb.now_or_last("x").await.unwrap().unwrap();
        assert_eq!((t.track_name.as_str(), at), ("Last", Some(1764288000)));
        assert_eq!(server.await.unwrap().len(), 3);
    }

    #[tokio::test]
    async fn simultaneous_playing_now_reads() {
        const NOW: &str = r#"{"payload":{"listens":[{"track_metadata":{"artist_name":"A","track_name":"Now"}}]}}"#;
        let (addr, server) = fake_lb(&[(200, 30, NOW)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let results = futures_util::future::join_all((0..10).map(|_| lb.playing_now("same", super::Prio::Command))).await;
        for result in results {
            assert_eq!(result.unwrap().unwrap().0.track_name, "Now");
        }
        let seen = server.await.unwrap();
        assert_eq!(seen.len(), 1);
    }

    #[test]
    fn spacing_applies_to_extra_probes_and_survives_a_window_reset() {
        use super::Prio::{Background, Command};
        use std::time::Duration;
        let now = tokio::time::Instant::now();
        let mut gate = super::Quota::new(now);
        gate.dispatch(now, Background).unwrap();
        assert!(gate.spacing >= Duration::from_secs(1));
        let next = now + gate.spacing;
        assert_eq!(gate.dispatch(next - Duration::from_nanos(1), Command), Err(next));
        gate.dispatch(next, Command).unwrap();
        let reset = now + Duration::from_secs(120);
        gate.rate_limited(reset);
        assert_eq!(gate.dispatch(next + Duration::from_secs(60), Command), Err(reset));
        gate.dispatch(reset, Command).unwrap();
        assert!(gate.dispatch(reset, Background).is_err());
    }

    #[tokio::test]
    async fn public_metadata_is_coalesced_and_separated_by_kind() {
        let (addr, server) = fake_lb(&[
            (200, 30, r#"[{"name":"Artist"}]"#),
            (200, 29, r#"{"id":{"recording":{"name":"Recording"}}}"#),
        ]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let (a, b) = tokio::join!(lb.artist_meta("id"), lb.artist_meta("id"));
        assert_eq!(a.unwrap()["name"], "Artist");
        assert_eq!(b.unwrap()["name"], "Artist");
        assert_eq!(lb.recording_meta("id").await.unwrap()["name"], "Recording");
        assert_eq!(lb.recording_meta("id").await.unwrap()["name"], "Recording");
        assert_eq!(server.await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn display_cache_never_masks_a_count_change_during_import() {
        let (addr, server) = fake_lb(&[(200, 30, COUNT), (200, 30, r#"{"payload":{"count":6}}"#)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.displayed_count("x").await.unwrap(), 5);
        assert_eq!(lb.displayed_count("x").await.unwrap(), 5);
        assert_eq!(lb.listen_count("x", super::Prio::Background).await.unwrap(), 6);
        assert_eq!(server.await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn distinct_users_share_one_request_per_second() {
        let (addr, server) = fake_lb(&[(200, 30, COUNT); 3]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        *lb.gate.lock().unwrap() = super::Quota::new(tokio::time::Instant::now());
        let results = futures_util::future::join_all((0..3).map(|i| {
            let lb = &lb;
            async move { lb.listen_count(&i.to_string(), super::Prio::Background).await }
        })).await;
        assert!(results.into_iter().all(|r| matches!(r, Ok(5))));
        let seen = server.await.unwrap();
        let min_gap = seen.windows(2).map(|w| w[1].0 - w[0].0).min().unwrap();
        // The socket timestamps include local scheduling and connection setup jitter.
        assert!(min_gap >= std::time::Duration::from_secs(1));
    }

    #[tokio::test]
    async fn command_does_not_wait_on_a_background_playing_now() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        const NOW: &str = r#"{"payload":{"listens":[{"track_metadata":{"artist_name":"A","track_name":"Now"}}]}}"#;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr().unwrap()), String::new());
        let (seen_first, first_arrived) = tokio::sync::oneshot::channel();
        let (release, released) = tokio::sync::oneshot::channel::<()>();
        let server = tokio::spawn(async move {
            let reply = format!("HTTP/1.1 200 X\r\nx-ratelimit-remaining: 30\r\nx-ratelimit-reset-in: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{NOW}", NOW.len());
            let (mut background, _) = listener.accept().await.unwrap();
            assert!(background.read(&mut [0u8; 4096]).await.unwrap() > 0);
            seen_first.send(()).unwrap();
            let (mut command, _) = listener.accept().await.unwrap();
            let _ = command.read(&mut [0u8; 4096]).await.unwrap();
            command.write_all(reply.as_bytes()).await.unwrap();
            released.await.unwrap();
            background.write_all(reply.as_bytes()).await.unwrap();
        });
        let background = super::in_background(lb.playing_now("same", super::Prio::Background));
        let command = async {
            first_arrived.await.unwrap();
            let result = lb.playing_now("same", super::Prio::Command).await;
            release.send(()).unwrap();
            result
        };
        let (background, command) = tokio::join!(background, command);
        assert_eq!(command.unwrap().unwrap().0.track_name, "Now");
        assert_eq!(background.unwrap().unwrap().0.track_name, "Now");
        server.await.unwrap();
    }

    #[tokio::test]
    async fn retry_after_429_waits_for_the_reset_header() {
        let (addr, server) = fake_lb(&[(429, 0, "{}"), (200, 30, COUNT)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.listen_count("x", super::Prio::Command).await.unwrap(), 5);
        let seen = server.await.unwrap();
        assert!(seen[1].0 - seen[0].0 >= std::time::Duration::from_secs(1));
    }

    #[test]
    fn outage_distinguishes_listenbrainz_and_musicbrainz() {
        assert_eq!(super::outage(&anyhow::Error::new(super::Busy)), Some(super::Outage::ListenBrainz));
        assert_eq!(super::outage(&anyhow::anyhow!("listenbrainz 502 Bad Gateway: bad")), Some(super::Outage::ListenBrainz));
        assert_eq!(super::outage(&anyhow::anyhow!("listenbrainz 200 OK returned non-json")), Some(super::Outage::ListenBrainz));
        assert_eq!(super::outage(&anyhow::anyhow!("musicbrainz 503 Service Unavailable")), Some(super::Outage::MusicBrainz));
        assert_eq!(super::outage(&anyhow::anyhow!("musicbrainz queue full")), Some(super::Outage::MusicBrainz));
        assert_eq!(super::outage(&anyhow::anyhow!("musicbrainz request failed")), Some(super::Outage::MusicBrainz));
        assert_eq!(super::outage(&anyhow::anyhow!("musicbrainz 404 Not Found")), None);
        assert_eq!(super::outage(&anyhow::anyhow!("listenbrainz 400 Bad Request: bad prompt")), None);
    }

    #[tokio::test]
    async fn background_500_retries_at_most_once() {
        let (addr, server) = fake_lb(&[(500, 30, r#"{"error":"boom"}"#); 2]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let err = lb.listen_count("x", super::Prio::Background).await.unwrap_err();
        assert!(err.to_string().contains("500"), "{err:#}");
        assert_eq!(server.await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn repeated_html_stops_after_one_command_retry() {
        let (addr, server) = fake_lb(&[(200, 30, "<html>"); 2]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let error = lb.listen_count("x", super::Prio::Command).await.unwrap_err();
        assert!(super::unavailable(&error));
        assert_eq!(server.await.unwrap().len(), 2);
        assert_eq!(lb.quota_stats()["listenbrainz"]["retries"], 1);
    }

    /// LB's bot-check page isn't JSON; the request must be retried.
    #[tokio::test]
    async fn retries_bot_check_page() {
        const PAGE_HTML: &str = "<!DOCTYPE html><html><head><title>Verifying your browser</title></head></html>";
        let (addr, server) = fake_lb(&[(200, 10, PAGE_HTML), (200, 10, COUNT)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.listen_count("x", super::Prio::Command).await.unwrap(), 5);
        assert_eq!(server.await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn export_rechecks_the_list_after_an_uncertain_creation() {
        const COMPLETE: &str = r#"[{"export_id":3,"status":"completed","start_time":null,"end_time":null}]"#;
        let (addr, server) = fake_lb(&[(200, 20, "[]"), (503, 19, "{}"), (200, 18, COMPLETE)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.export("t", None).await.unwrap(), (3, super::ExportKind::Existing));
        let requests = server.await.unwrap();
        assert_eq!(requests.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(), ["/1/export/list", "/1/export/", "/1/export/list"]);
    }

    /// An HTML page with an error status (e.g. 404) must fail on the first try, not be retried like the bot check.
    #[tokio::test]
    async fn error_html_is_not_retried() {
        const ERROR_HTML: &str = "<html><body>Not Found</body></html>";
        let (addr, server) = fake_lb(&[(404, 10, ERROR_HTML)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let started = std::time::Instant::now();
        assert!(lb.listen_count("x", super::Prio::Command).await.is_err());
        assert!(started.elapsed() < std::time::Duration::from_secs(1), "error page was retried");
        assert_eq!(server.await.unwrap().len(), 1);
    }

    #[test]
    fn a_failed_probe_cools_down_commands_and_background_requests() {
        use super::Prio::{Background, Command};

        let now = tokio::time::Instant::now();
        let retry_at = now + std::time::Duration::from_secs(1);
        let mut quota = super::Quota::new(now);
        let (window, is_probe) = quota.reserve(now, Background).unwrap();
        assert!(is_probe);
        assert!(quota.release_probe(window, retry_at));
        assert_eq!(quota.reserve(now, Command), None);
        assert_eq!(quota.reserve(now, Background), None);
        assert_eq!(quota.reserve(retry_at, Background), Some((window + 1, true)));
    }

    #[test]
    fn double_probe_failure_cools_down_without_a_ten_second_blackout() {
        use super::Prio::{Background, Command};

        let now = tokio::time::Instant::now();
        let retry_at = now + std::time::Duration::from_secs(1);
        let mut quota = super::Quota::new(now);
        let (w1, p1) = quota.reserve(now, Background).unwrap();
        let (w2, p2) = quota.reserve(now, Command).unwrap();
        assert!((p1 && p2) && w1 == w2);
        assert!(!quota.release_probe(w1, now), "second probe still in flight");
        assert!(quota.release_probe(w2, retry_at), "last failed probe opens cooldown");
        assert!(quota.reserve(now, Command).is_none());
        assert_eq!(quota.reserve(retry_at, Command), Some((w1 + 1, true)));
    }

    #[test]
    fn quota_reserves_parallel_slots_and_ignores_old_responses() {
        let now = tokio::time::Instant::now();
        let limit = now + std::time::Duration::from_secs(1);
        let mut quota = super::Quota::new(now);
        let (window, p1) = quota.reserve(now, super::Prio::Command).unwrap();
        assert_eq!(quota.reserve(now, super::Prio::Command), Some((window, true)));
        assert!(quota.reserve(now, super::Prio::Command).is_none());
        quota.observe(window, 3, limit, p1);
        assert_eq!(quota.reserve(now, super::Prio::Command), Some((window, false)));
        assert_eq!(quota.reserve(now, super::Prio::Command), Some((window, false)));
        assert!(quota.reserve(now, super::Prio::Command).is_none());
        quota.observe(window, 2, limit, true);
        assert!(quota.reserve(now, super::Prio::Command).is_none());
        let (next, p3) = quota.reserve(limit, super::Prio::Command).unwrap();
        quota.observe(window, 10, limit, false);
        assert!(quota.reserve(limit, super::Prio::Background).is_none());
        quota.observe(next, 1, limit + std::time::Duration::from_secs(1), p3);
        assert_eq!(quota.reserve(limit, super::Prio::Command), Some((next, false)));
    }

    #[test]
    fn background_work_leaves_part_of_each_window_to_commands() {
        use super::Prio::{Background, Command};
        let now = tokio::time::Instant::now();
        let mut quota = super::Quota::new(now);
        let (window, probe) = quota.reserve(now, Background).unwrap();
        quota.observe(window, super::COMMAND_RESERVE + 1, now + std::time::Duration::from_secs(10), probe);
        assert_eq!(quota.reserve(now, Background), Some((window, false)));
        assert!(quota.reserve(now, Background).is_none());
        for _ in 0..super::COMMAND_RESERVE {
            assert_eq!(quota.reserve(now, Command), Some((window, false)));
        }
        assert!(quota.reserve(now, Command).is_none());
    }

    #[test]
    fn late_rate_limit_blocks_the_current_window() {
        use std::time::Duration;
        use super::Prio::Command;

        let now = tokio::time::Instant::now();
        let mut quota = super::Quota::new(now);
        let (old, _) = quota.reserve(now, Command).unwrap();
        let next = now + Duration::from_secs(10);
        let (current, p) = quota.reserve(next, Command).unwrap();
        assert_ne!(old, current);
        quota.observe(current, 20, next + Duration::from_secs(1), p);
        let retry_at = next + Duration::from_secs(5);
        quota.rate_limited(retry_at);
        quota.observe(current, 25, next + Duration::from_secs(1), false);
        assert!(quota.reserve(next + Duration::from_secs(1), Command).is_none());
        assert!(quota.reserve(retry_at, Command).is_some());
    }

    #[tokio::test]
    async fn canceled_probe_releases_the_window_immediately() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let (seen_first, first_arrived) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (mut first, _) = listener.accept().await?;
            let mut req = [0; 1024];
            assert!(first.read(&mut req).await? > 0);
            let _ = seen_first.send(());
            // Hold the first probe open until the caller times out, then answer the replacement probe.
            let (mut second, _) = listener.accept().await?;
            assert!(second.read(&mut req).await? > 0);
            let resp = format!("HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 10\r\nx-ratelimit-reset-in: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{COUNT}", COUNT.len());
            second.write_all(resp.as_bytes()).await?;
            anyhow::Ok(())
        });
        let lb = std::sync::Arc::new(super::Lb::with_base(&format!("http://{addr}"), String::new()));
        let first = tokio::spawn({
            let lb = lb.clone();
            async move { tokio::time::timeout(std::time::Duration::from_millis(80), lb.listen_count("slow", super::Prio::Background)).await }
        });
        first_arrived.await?;
        assert!(first.await?.is_err());
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert_eq!(tokio::time::timeout(std::time::Duration::from_secs(2), lb.listen_count("after", super::Prio::Command)).await??, 5);
        server.await??;
        Ok(())
    }

    #[tokio::test]
    async fn extreme_reset_header_is_clamped() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await?;
            let mut req = [0; 1024];
            assert!(sock.read(&mut req).await? > 0);
            let resp = format!("HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 0\r\nx-ratelimit-reset-in: 999999\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{COUNT}", COUNT.len());
            sock.write_all(resp.as_bytes()).await?;
            anyhow::Ok(())
        });
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.listen_count("x", super::Prio::Command).await?, 5);
        let reset = lb.gate.lock().unwrap().reset;
        assert!(reset - tokio::time::Instant::now() <= std::time::Duration::from_secs(super::MAX_RESET_SECS + 1));
        server.await??;
        Ok(())
    }

    #[tokio::test]
    async fn single_lookup_rejects_mismatched_artist_credit() -> anyhow::Result<()> {
        const WRONG: &str = r#"{"artist_credit_name":"Edenbridge","artist_mbids":["8f6bd1e4-fbe1-4f50-aa9b-94c450ec0f11"],"recording_mbid":"e97f805a-ab48-4c52-855e-07049142113d"}"#;
        let (addr, server) = fake_lb(&[(200, 10, WRONG)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.lookup("Eden", "Wake Up", None).await?, serde_json::Value::Null);
        server.await?;
        Ok(())
    }

    #[tokio::test]
    async fn command_can_pass_a_probe_with_slow_headers() -> anyhow::Result<()> {
        command_can_pass_probe(super::Prio::Background).await?;
        command_can_pass_probe(super::Prio::Command).await
    }

    async fn command_can_pass_probe(prio: super::Prio) -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let (background_arrived, arrived) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (mut background, _) = listener.accept().await?;
            let mut request = [0; 1024];
            let _ = background.read(&mut request).await?;
            let _ = background_arrived.send(());
            let (mut command, _) = listener.accept().await?;
            let _ = command.read(&mut request).await?;
            let response = format!("HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 27\r\nx-ratelimit-reset-in: 10\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{COUNT}", COUNT.len());
            command.write_all(response.as_bytes()).await?;
            background.write_all(response.as_bytes()).await?;
            anyhow::Ok(())
        });
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let foreground = async {
            arrived.await?;
            lb.listen_count("command", super::Prio::Command).await
        };
        let (background, command) = tokio::time::timeout(
            std::time::Duration::from_secs(2),
            async { tokio::join!(lb.listen_count("background", prio), foreground) },
        ).await?;
        assert_eq!((background?, command?), (5, 5));
        server.await??;
        Ok(())
    }

    /// The first answer uses up the quota; the second request must wait until the window ends.
    #[tokio::test]
    async fn gate_waits_for_window_and_encodes_usernames() {
        let (addr, server) = fake_lb(&[(200, 0, COUNT), (200, 10, COUNT)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        assert_eq!(lb.listen_count("a?b/c#d", super::Prio::Command).await.unwrap(), 5);
        assert_eq!(lb.listen_count("x", super::Prio::Background).await.unwrap(), 5);
        let seen = server.await.unwrap();
        assert_eq!(seen[0].1, "/1/user/a%3Fb%2Fc%23d/listen-count");
        assert!(seen[1].0 - seen[0].0 >= std::time::Duration::from_millis(900), "second request did not wait");
        assert_eq!(super::profile_url("a b/c"), "https://listenbrainz.org/user/a%20b%2Fc/");
    }

    /// When the quota is used up, a background request that queued first must not go before a later command.
    #[tokio::test]
    async fn commands_go_before_background_work() {
        let (addr, server) = fake_lb(&[(200, 0, COUNT), (200, 10, COUNT), (200, 10, COUNT)]).await;
        let lb = std::sync::Arc::new(super::Lb::with_base(&format!("http://{addr}"), String::new()));
        lb.listen_count("first", super::Prio::Command).await.unwrap();
        let bg = tokio::spawn({
            let lb = lb.clone();
            async move { lb.listen_count("bg", super::Prio::Background).await.unwrap() }
        });
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        lb.listen_count("cmd", super::Prio::Command).await.unwrap();
        bg.await.unwrap();
        let order: Vec<String> = server.await.unwrap().into_iter().map(|(_, p)| p).collect();
        assert_eq!(order, ["/1/user/first/listen-count", "/1/user/cmd/listen-count", "/1/user/bg/listen-count"]);
    }

    #[test]
    fn mapping_ids_lengths_and_facts() {
        let meta = |v: serde_json::Value| serde_json::from_value::<super::TrackMetadata>(v).unwrap();
        let (a, r) = ("8F6BD1E4-fbe1-4f50-aa9b-94c450ec0f11", "e97f805a-ab48-4c52-855e-07049142113d");
        let m = meta(serde_json::json!({"artist_name": "Portishead", "track_name": "Roads",
            "mbid_mapping": {"artists": [{"artist_credit_name": "Portishead", "artist_mbid": a}], "recording_name": "Roads", "recording_mbid": r},
            "additional_info": {"duration_ms": 305_000}}));
        assert_eq!((m.artist_mbid.as_deref(), m.recording_mbid.as_deref(), m.length_ms), (Some(a.to_lowercase().as_str()), Some(r), Some(305_000)));
        // A recording MBID is usable even when its mapped title is missing.
        let m = meta(serde_json::json!({"artist_name": "X", "track_name": "Y", "mbid_mapping": {"recording_mbid": r, "artists": [{"artist_mbid": a}]},
            "additional_info": {"duration": 200}}));
        assert_eq!((m.artist_mbid, m.recording_mbid, m.length_ms), (None, Some(r.to_owned()), Some(200_000)));
        let m = meta(serde_json::json!({"artist_name": "X", "track_name": "Y", "mbid_mapping": {"recording_name": "Y", "recording_mbid": "'; DROP"},
            "additional_info": {"duration_ms": -5}}));
        assert_eq!((m.recording_mbid, m.length_ms), (None, None));
        assert_eq!(crate::names::uuid(&serde_json::json!("e97f805a-ab48-4c52-855e-07049142113")), None, "too short");
        let canonical = Some("e97f805a-ab48-4c52-855e-07049142113f".to_owned());
        assert_eq!(crate::names::uuid(&serde_json::json!("E97F805A-AB48-4C52-855E-07049142113F")), canonical, "lowercased");
        assert_eq!(crate::names::uuid(&serde_json::json!("e97f805aab484c52855e07049142113f")), canonical, "hyphens added");
        assert_eq!(crate::names::uuid(&serde_json::json!("e97f805a-ab48-4c52-855e-07049142113g")), None, "not hex");
        assert_eq!(crate::names::uuid(&serde_json::json!(42)), None, "not a string");

        assert_eq!(super::date_number("1994-08-22"), Some(19_940_822));
        assert_eq!(super::date_number("1994-08"), Some(19_940_800));
        assert_eq!(super::date_number("1994"), Some(19_940_000));
        assert_eq!(super::date_number("199x"), None);
        assert_eq!(super::date_number("1994-13-01"), None);
        let f = super::RecordingFacts::from(&serde_json::json!({"recording": {"length": 373_133, "first_release_date": "1994-08-22"}, "release": {"year": 1997}}));
        assert_eq!(f, super::RecordingFacts { length_ms: 373_133, released: 19_940_822 });
        let f = super::RecordingFacts::from(&serde_json::json!({"recording": {}, "release": {"year": 1997}}));
        assert_eq!(f, super::RecordingFacts { length_ms: 0, released: 0 });
    }

    /// A lookup result is only kept when it is credited to our artist: the whole name, or the first of several
    /// credited artists. "Eden" must not take the ids of "Edenbridge" or "Eden Project", which would be stored for good.
    #[tokio::test]
    async fn lookup_needs_the_whole_artist_name() {
        const FOUND: &str = r#"[{"index": 0, "artist_credit_name": "Edenbridge", "artist_mbids": ["x"], "recording_mbid": "r0"},
            {"index": 1, "artist_credit_name": "Eden & Someone", "artist_mbids": ["y", "y2"], "recording_mbid": "r1"},
            {"index": 2, "artist_credit_name": "eden", "artist_mbids": ["z"], "recording_mbid": "r2"},
            {"index": 3, "artist_credit_name": "Eden Project", "artist_mbids": ["p"], "recording_mbid": "r3"},
            {"index": 4, "artist_credit_name": "Florence and the Machine", "artist_mbids": ["f"], "recording_mbid": "r4"},
            {"index": 5, "artist_credit_name": "Simon & Garfunkel", "artist_mbids": ["s"], "recording_mbid": "r5"},
            {"index": 6, "artist_credit_name": "Earth, Wind & Fire with The Emotions", "artist_mbids": ["e", "e2"], "recording_mbid": "r6"},
            {"index": 7, "artist_credit_name": "Eden Project & Someone", "artist_mbids": ["q", "q2"], "recording_mbid": "r7"},
            {"index": 8, "artist_credit_name": "Eden × Someone", "artist_mbids": ["m", "m2"], "recording_mbid": "r8"},
            {"index": 9, "artist_credit_name": "Eden / Someone", "artist_mbids": ["n", "n2"], "recording_mbid": "r9"},
            {"index": 10, "artist_credit_name": "Eden's Crew & Someone", "artist_mbids": ["c", "c2"], "recording_mbid": "r10"}]"#;
        let (addr, server) = fake_lb(&[(200, 10, FOUND)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let items = [
            ("Eden", "Wake Up", None),
            ("Eden", "Duet", None),
            ("Eden", "Solo", None),
            ("Eden", "Gravity", None),
            ("Florence", "Dog Days", None),
            ("Simon & Garfunkel", "The Boxer", None),
            ("Earth, Wind & Fire", "Boogie Wonderland", None),
            ("Eden", "Together", None),
            ("Eden", "Collab", None),
            ("Eden", "Split", None),
            ("Eden", "Crew", None),
        ];
        let found = lb.lookup_many(&items).await.unwrap();
        assert_eq!(found.iter().map(|r| r["recording_mbid"].as_str()).collect::<Vec<_>>(), [None, Some("r1"), Some("r2"), None, None, Some("r5"), Some("r6"), None, Some("r8"), Some("r9"), None]);
        server.await.unwrap();
    }

    /// Popularity and facts come back keyed by id; ids LB has no data for are left out.
    #[tokio::test]
    async fn popularity_and_facts_by_id() {
        const POP: &str = r#"[{"recording_mbid": "AA", "total_listen_count": 1000, "total_user_count": 10},
            {"recording_mbid": "bb", "total_listen_count": null, "total_user_count": null}]"#;
        const FACTS: &str = r#"{"aa": {"recording": {"length": 1000}, "release": {"year": 2001}}}"#;
        let (addr, server) = fake_lb(&[(200, 10, POP), (200, 10, FACTS)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        let pop = lb.popularity("recording", &["aa", "bb"]).await.unwrap();
        assert_eq!(pop, std::collections::HashMap::from([("aa".to_owned(), (10, 1000))]));
        let facts = lb.recording_facts(&["aa", "bb"]).await.unwrap();
        assert_eq!(facts.len(), 1);
        assert_eq!(facts["aa"], super::RecordingFacts { length_ms: 1000, released: 0 });
        let paths: Vec<String> = server.await.unwrap().into_iter().map(|(_, p)| p).collect();
        assert_eq!(paths, ["/1/popularity/recording", "/1/metadata/recording/"]);
    }

    #[tokio::test]
    async fn artwork_warnings_are_distinct_from_explicit_audio() {
        let (addr, server) = fake_lb(&[
            (200, 10, r#"{"tags":[{"name":"nsfw cover art","count":1}]}"#),
            (200, 10, r#"{"tags":[{"name":"explicit","count":1}]}"#),
            (200, 10, r#"{"tags":[]}"#),
        ]).await;
        let lb = super::Lb::new(String::new()).with_mb_base(&format!("http://{addr}/"));
        assert!(lb.cover_flagged("cover").await.unwrap());
        assert!(!lb.cover_flagged("audio").await.unwrap());
        assert!(!lb.cover_flagged("untagged").await.unwrap());
        assert!(server.await.unwrap()[0].1.contains("release/cover?inc=tags"));
    }

    #[test]
    fn featured_candidates_need_a_cover() {
        let (r1, r2, r3) = ("00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002", "00000000-0000-0000-0000-000000000003");
        let a1 = "00000000-0000-0000-0000-000000000010";
        let listens = serde_json::json!({"payload": {"listens": [
            {"track_metadata": {"artist_name": "A", "release_name": "X", "mbid_mapping": {"caa_id": 7, "caa_release_mbid": r1, "release_group_mbid": "g1", "artist_mbids": [a1]}}},
            {"track_metadata": {"artist_name": "A", "release_name": "X", "mbid_mapping": {"caa_id": 7, "caa_release_mbid": r1}}},
            {"track_metadata": {"artist_name": "B", "release_name": "Y", "mbid_mapping": {"release_mbid": r2}}},
            {"track_metadata": {"artist_name": "C", "track_name": "Z"}},
        ]}});
        let album = |g: &str, r: &str, id: i64, album: &str, artist: &str, artist_mbid: Option<&str>| super::FeaturedAlbum {
            release_group: g.into(),
            cover_release: r.into(),
            cover: format!("https://coverartarchive.org/release/{r}/{id}-1200.jpg"),
            album: album.into(),
            artist: artist.into(),
            artist_mbid: artist_mbid.map(str::to_owned),
            label: format!("{album} - {artist}"),
        };
        assert_eq!(super::featured_candidates(&listens), [album("g1", r1, 7, "X", "A", Some(a1))]);
        let stats = serde_json::json!({"payload": {"release_groups": [
            {"artist_name": "P", "release_group_name": "Q", "caa_id": 9, "caa_release_mbid": r3, "release_group_mbid": "g3"},
        ]}});
        assert_eq!(super::featured_candidates(&stats), [album("g3", r3, 9, "Q", "P", None)]);
        assert!(super::featured_candidates(&serde_json::Value::Null).is_empty());
    }

    proptest::proptest! {
        #[test]
        fn prop_is_public_ip_blocks_rfc6890_private_ipv4_and_ipv6(
            a in proptest::prelude::any::<u8>(),
            b in proptest::prelude::any::<u8>(),
            c in proptest::prelude::any::<u8>(),
            d in proptest::prelude::any::<u8>(),
        ) {
            use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
            let private_v4 = [
                Ipv4Addr::new(0, b, c, d),
                Ipv4Addr::new(10, b, c, d),
                Ipv4Addr::new(100, 64 | (b & 0x3f), c, d),
                Ipv4Addr::new(127, b, c, d),
                Ipv4Addr::new(169, 254, c, d),
                Ipv4Addr::new(172, 16 | (b & 0x0f), c, d),
                Ipv4Addr::new(192, 168, c, d),
                Ipv4Addr::new(198, 18 | (b & 1), c, d),
                Ipv4Addr::new(224 | (a & 0x1f), b, c, d),
            ];
            for v4 in private_v4 {
                proptest::prop_assert!(!super::is_public_ip(IpAddr::V4(v4)));
                proptest::prop_assert!(!super::is_public_ip(IpAddr::V6(v4.to_ipv6_mapped())));
                let [o0, o1, o2, o3] = v4.octets();
                let hi = u16::from_be_bytes([o0, o1]);
                let lo = u16::from_be_bytes([o2, o3]);
                // NAT64 well-known, NAT64 local-use, 6to4, deprecated IPv4-compatible
                proptest::prop_assert!(!super::is_public_ip(IpAddr::V6(Ipv6Addr::new(0x0064, 0xff9b, 0, 0, 0, 0, hi, lo))));
                proptest::prop_assert!(!super::is_public_ip(IpAddr::V6(Ipv6Addr::new(0x0064, 0xff9b, 1, 0, 0, 0, hi, lo))));
                proptest::prop_assert!(!super::is_public_ip(IpAddr::V6(Ipv6Addr::new(0x2002, hi, lo, 0, 0, 0, 0, 1))));
                proptest::prop_assert!(!super::is_public_ip(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, hi, lo))));
            }
            // RFC 6890 non-global IPv6 prefixes: Teredo, documentation, discard, benchmarking, ULA, link-local, site-local
            let hi = u16::from_be_bytes([a, b]);
            let lo = u16::from_be_bytes([c, d]);
            for v6 in [
                Ipv6Addr::new(0x2001, 0x0000, hi, lo, 0, 0, 0, 1),
                Ipv6Addr::new(0x2001, 0x0db8, hi, lo, 0, 0, 0, 1),
                Ipv6Addr::new(0x2001, 0x0002, 0, hi, lo, 0, 0, 1),
                Ipv6Addr::new(0x0100, 0, 0, 0, hi, lo, 0, 1),
                Ipv6Addr::new(0xfc00 | (hi & 0x01ff), lo, 0, 0, 0, 0, 0, 1),
                Ipv6Addr::new(0xfe80 | (hi & 0x003f), lo, 0, 0, 0, 0, 0, 1),
                Ipv6Addr::new(0xfec0 | (hi & 0x003f), lo, 0, 0, 0, 0, 0, 1),
            ] {
                proptest::prop_assert!(!super::is_public_ip(IpAddr::V6(v6)));
            }
        }

        #[test]
        fn prop_lookup_release_enforces_max_chars(
            artist in ".{0,300}",
            track in ".{0,300}",
            release in proptest::option::of(".{0,300}"),
        ) {
            if let Some(kept) = super::lookup_release(&artist, &track, release.as_deref()) {
                let total = artist.chars().count() + track.chars().count() + kept.map_or(0, |r| r.chars().count());
                proptest::prop_assert!(total <= 250);
            }
        }
    }

    #[tokio::test]
    async fn user_token_routes_requests_and_falls_back_on_401() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), "svc-tok".into());
        let server = tokio::spawn(async move {
            let mut auths = Vec::new();
            let replies = [
                (200u16, r#"{"payload":{"count":42}}"#),
                (401u16, r#"{"error":"invalid token"}"#),
                (200u16, r#"{"payload":{"count":99}}"#),
                (401u16, r#"{"error":"invalid token"}"#),
            ];
            for (status, body) in replies {
                let (mut sock, _) = listener.accept().await?;
                let mut buf = [0u8; 2048];
                let n = sock.read(&mut buf).await?;
                let req = String::from_utf8_lossy(&buf[..n]);
                let auth = req.lines().find(|l| l.to_ascii_lowercase().starts_with("authorization:")).unwrap_or("").to_owned();
                auths.push(auth);
                sock.write_all(format!(
                    "HTTP/1.1 {status} X\r\nx-ratelimit-remaining: 20\r\nx-ratelimit-reset-in: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len(),
                ).as_bytes()).await?;
            }
            anyhow::Ok(auths)
        });
        let user_tok = zeroize::Zeroizing::new("user-secret-tok".to_owned());
        let (res, rejected) = super::with_user_token(user_tok, async {
            let a = lb.listen_count("alice", super::Prio::Command).await?;
            let b = lb.listen_count("alice", super::Prio::Command).await?;
            let c = lb.export_status("user-secret-tok", 7).await;
            anyhow::Ok((a, b, c))
        }).await;
        let (ok_count, fallback_count, export_err) = res?;
        assert!(rejected, "401 fallback must flag the stored user token as rejected");
        assert_eq!(ok_count, 42);
        assert_eq!(fallback_count, 99);
        assert!(export_err.is_err(), "personal export endpoint must never silently fall back to LB_TOKEN");
        let auths = server.await??;
        assert!(auths[0].ends_with("Token user-secret-tok"));
        assert!(auths[1].ends_with("Token user-secret-tok"));
        assert!(auths[2].ends_with("Token svc-tok"), "401 on read retried with service token");
        assert!(auths[3].ends_with("Token user-secret-tok"));
        Ok(())
    }

    #[test]
    fn safe_https_url_blocks_markdown_injection_and_non_https() {
        assert_eq!(super::safe_https_url("https://open.spotify.com/track/abc").as_deref(), Some("https://open.spotify.com/track/abc"));
        assert_eq!(super::safe_https_url("http://example.com/a"), None);
        assert_eq!(super::safe_https_url("javascript:alert(1)"), None);
        assert_eq!(super::safe_https_url("https://example.com/a) [evil](https://phish.test"), None);
        assert_eq!(super::safe_https_url("https://example.com/a\nnewline"), None);
    }

    #[tokio::test]
    async fn json_requests_send_accept_json_and_page_photo_ignores_404() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let lb = super::Lb::with_base(&format!("http://{addr}"), "svc-tok".into());
        let server = tokio::spawn(async move {
            let mut accepts = Vec::new();
            for (status, body) in [(200u16, r#"{"payload":{"count":1}}"#), (404u16, "not found"), (410u16, "gone")] {
                let (mut sock, _) = listener.accept().await?;
                let mut buf = [0u8; 2048];
                let n = sock.read(&mut buf).await?;
                let req = String::from_utf8_lossy(&buf[..n]);
                let accept = req.lines().find(|l| l.to_ascii_lowercase().starts_with("accept:")).unwrap_or("").to_owned();
                accepts.push(accept);
                sock.write_all(format!(
                    "HTTP/1.1 {status} X\r\nx-ratelimit-remaining: 20\r\nx-ratelimit-reset-in: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len(),
                ).as_bytes()).await?;
            }
            anyhow::Ok(accepts)
        });
        assert_eq!(lb.listen_count("alice", super::Prio::Command).await?, 1);
        assert_eq!(lb.page_photo(&format!("http://{addr}/artist/1")).await?, None);
        assert_eq!(lb.page_photo(&format!("http://{addr}/artist/2")).await?, None);
        let accepts = server.await??;
        assert!(accepts[0].to_ascii_lowercase().contains("application/json"), "got: {:?}", accepts[0]);
        assert!(!accepts[1].to_ascii_lowercase().contains("application/json"), "page_photo must not send Accept: application/json: {:?}", accepts[1]);
        Ok(())
    }

    #[test]
    fn bot_check_cooldown_pauses_requests_without_shortening_429() {
        let now = tokio::time::Instant::now();
        let mut q = super::Quota::new(now);
        let (w, probe) = q.reserve(now, super::Prio::Command).expect("probe");
        q.observe(w, 25, now + std::time::Duration::from_secs(10), probe);
        let short = now + std::time::Duration::from_secs(2);
        q.bot_check_cooldown(short);
        // A late response from the previous window must not extend the short cooldown to 10s.
        q.observe(w, 25, now + std::time::Duration::from_secs(10), false);
        assert!(q.reserve(now + std::time::Duration::from_secs(1), super::Prio::Command).is_none());
        assert!(q.reserve(short, super::Prio::Command).is_some(), "probe resumes after short cooldown");
        // An active 429 window must never be shortened by a bot-check cooldown.
        let long = now + std::time::Duration::from_secs(30);
        q.rate_limited(long);
        q.bot_check_cooldown(now + std::time::Duration::from_secs(5));
        assert!(q.reserve(now + std::time::Duration::from_secs(10), super::Prio::Command).is_none());
        assert!(q.reserve(long, super::Prio::Command).is_some());
    }

    #[tokio::test]
    async fn popularity_and_facts_guard_empty_and_tolerate_partial_or_reordered_rows() -> anyhow::Result<()> {
        const POP: &str = r#"[{"recording_mbid":"bb","total_listen_count":50,"total_user_count":5}]"#;
        let (addr, server) = fake_lb(&[(200, 10, POP)]).await;
        let lb = super::Lb::with_base(&format!("http://{addr}"), String::new());
        // Empty slices return immediately with zero HTTP requests.
        assert!(lb.popularity("recording", &[]).await?.is_empty());
        assert!(lb.recording_facts(&[]).await?.is_empty());
        // Missing "aa" and out-of-order uppercase "BB" still parse and keep caller casing.
        let pop = lb.popularity("recording", &["aa", "BB"]).await?;
        assert_eq!(pop, std::collections::HashMap::from([("BB".to_owned(), (5, 50))]));
        assert_eq!(server.await?.len(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn export_create_and_download_send_expected_accept_headers() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let lb = super::Lb::with_base(&format!("http://{addr}"), "svc".into());
        let server = tokio::spawn(async move {
            let mut headers = Vec::new();
            let responses = [
                ("application/json", b"[]".as_slice()),
                ("application/json", br#"{"export_id":9,"status":"waiting"}"#.as_slice()),
                ("application/zip", b"PK\x05\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".as_slice()),
            ];
            for (ct, body) in responses {
                let (mut sock, _) = listener.accept().await?;
                let mut buf = [0u8; 2048];
                let n = sock.read(&mut buf).await?;
                let req = String::from_utf8_lossy(&buf[..n]);
                let accept = req.lines().find(|l| l.to_ascii_lowercase().starts_with("accept:")).unwrap_or("").to_owned();
                headers.push(accept.to_ascii_lowercase());
                sock.write_all(format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: {ct}\r\nx-ratelimit-remaining: 20\r\nx-ratelimit-reset-in: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len(),
                ).as_bytes()).await?;
                sock.write_all(body).await?;
            }
            anyhow::Ok(headers)
        });
        assert_eq!(lb.export("tok", None).await?, (9, super::ExportKind::Created));
        let path = std::env::temp_dir().join(format!("lbbot-export-test-{}.zip", std::process::id()));
        let mut tmp = tokio::fs::File::create(&path).await?;
        let download = lb.download_export("tok", 9, &mut tmp).await;
        drop(tmp);
        let _ = tokio::fs::remove_file(&path).await;
        download?;
        let headers = server.await??;
        assert!(headers[1].contains("application/json"), "POST /1/export/ accept: {:?}", headers[1]);
        assert!(headers[2].contains("application/zip"), "download accept: {:?}", headers[2]);
        Ok(())
    }

    #[tokio::test]
    async fn submit_feedback_posts_with_user_token_and_never_falls_back_on_401() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), "svc-tok".into());
        let server = tokio::spawn(async move {
            let mut seen = Vec::new();
            for (status, body) in [(200u16, r#"{"status":"ok"}"#), (401u16, r#"{"error":"invalid token"}"#)] {
                let (mut sock, _) = listener.accept().await?;
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await?;
                seen.push(String::from_utf8_lossy(&buf[..n]).into_owned());
                sock.write_all(format!(
                    "HTTP/1.1 {status} X\r\nx-ratelimit-remaining: 20\r\nx-ratelimit-reset-in: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len(),
                ).as_bytes()).await?;
            }
            anyhow::Ok(seen)
        });
        let rec = "9f24c0f7-a644-4074-8fbd-a1dba03de129";
        let user_tok = zeroize::Zeroizing::new("user-fb-tok".to_owned());
        let (res, rejected) = super::with_user_token(user_tok, async {
            let a = lb.submit_feedback("user-fb-tok", rec, 1).await?;
            let b = lb.submit_feedback("user-fb-tok", rec, -1).await?;
            anyhow::Ok((a, b))
        }).await;
        let (ok, unauth) = res?;
        assert!(ok);
        assert!(!unauth, "401 must return Ok(false) instead of falling back to service token");
        assert!(!rejected, "explicit user-token feedback must not trigger service-token fallback");
        let seen = server.await??;
        assert_eq!(seen.len(), 2);
        assert!(seen[0].starts_with("POST /1/feedback/recording-feedback "));
        assert!(seen[0].contains("authorization: Token user-fb-tok") || seen[0].contains("Authorization: Token user-fb-tok"));
        assert!(seen[0].contains(rec) && seen[0].contains("\"score\":1"));
        assert!(seen[1].contains("\"score\":-1"));
        Ok(())
    }

    #[tokio::test]
    async fn all_feedback_errors_when_truncated_at_page_cap() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = super::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let item = r#"{"recording_mbid":"5da64f24-f9a1-4800-aaee-000000000901","score":1,"created":1700000000}"#;
        let items = vec![item; 100].join(",");
        let body = format!(r#"{{"feedback":[{items}],"total_count":5001}}"#);
        let server = tokio::spawn(async move {
            for _ in 0..50 {
                let (mut sock, _) = listener.accept().await?;
                let mut buf = [0u8; 2048];
                let _ = sock.read(&mut buf).await?;
                sock.write_all(format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nx-ratelimit-remaining: 100\r\nx-ratelimit-reset-in: 1\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len(),
                ).as_bytes()).await?;
            }
            anyhow::Ok(())
        });
        let err = lb.all_feedback("big-feedback-user", super::Prio::Background).await.unwrap_err();
        assert!(err.is::<super::FeedbackIncomplete>(), "expected FeedbackIncomplete, got: {err:#}");
        server.await??;
        Ok(())
    }
}
