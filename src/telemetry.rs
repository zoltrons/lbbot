//! In-memory telemetry: a `tracing` layer keeps the latest log lines and the duration of every span
//! (commands, Discord and outside HTTP requests, database queries) for the MCP server to read.
//!
//! The buffers keep [`RETENTION`] and survive restarts through a zstd snapshot ([`save`], [`load`]).

use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fmt::Write as _,
    sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, AtomicU64, Ordering}},
    time::{Duration, Instant},
};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tracing::{Event, Level, Subscriber, field::{Field, Visit}, span};
use tracing_subscriber::{Layer, layer::Context, registry::LookupSpan};

/// How long logs and spans are kept, across restarts (30 days).
pub const RETENTION: Duration = Duration::from_secs(30 * 24 * 3600);
// Memory guards across the 30-day retention window: a span takes ~250 bytes, so at most ~30 MB on small hosts.
const MAX_LOGS: usize = 30_000;
const MAX_SPANS: usize = 120_000;
/// What the recorder keeps, independent of RUST_LOG: sqlx logs every query and pool acquire at debug.
pub const FILTER: &str = "info,sqlx::query=debug,sqlx::pool::acquire=debug,rmcp=warn";

#[derive(Clone, Serialize, Deserialize)]
pub struct Log {
    pub at: Timestamp,
    pub level: String,
    pub target: String,
    pub message: String,
    /// The trace (root span id) the line was written in, for `trace`.
    pub trace: Option<u64>,
    /// The innermost span, as "name label".
    pub span: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SpanRecord {
    pub id: u64,
    pub parent: Option<u64>,
    pub trace: u64,
    pub name: String,
    /// What a span is about: the command, request route or query summary.
    pub label: String,
    pub fields: String,
    pub at: Timestamp,
    pub ms: f64,
    /// A warning or error was logged inside it.
    pub error: bool,
}

#[derive(Clone, Serialize)]
pub struct ShardInfo {
    pub state: String,
    pub latency_ms: Option<u128>,
    pub recent_ms: Vec<u128>,
    pub updated: Timestamp,
}

#[derive(Default)]
struct State {
    logs: VecDeque<Arc<Log>>,
    spans: VecDeque<Arc<SpanRecord>>,
    shards: BTreeMap<u32, ShardInfo>,
    gateway: HashMap<&'static str, u64>,
}

/// 4-decimal ratio (`num / den`), or `None` when `den == 0`.
pub fn ratio(num: u64, den: u64) -> Option<f64> {
    (den > 0).then(|| ((num as f64 / den as f64) * 10_000.0).round() / 10_000.0)
}

/// Cache hit rate (`hits / (hits + misses)`), rounded to 4 decimals.
pub fn hit_rate(hits: u64, misses: u64) -> Option<f64> {
    ratio(hits, hits.saturating_add(misses))
}

#[derive(Default)]
struct PoolAcquireCounters {
    count: AtomicU64,
    total_us: AtomicU64,
    max_us: AtomicU64,
    over_5ms: AtomicU64,
    slow_warns: AtomicU64,
}

#[derive(Clone, Copy, Serialize)]
pub struct PoolAcquireStats {
    pub count: u64,
    pub avg_ms: f64,
    pub max_ms: f64,
    pub over_5ms: u64,
    pub slow_warns: u64,
}

#[derive(Default)]
pub struct WaitCounter {
    acquires: AtomicU64,
    waits: AtomicU64,
    total_wait_us: AtomicU64,
    max_wait_us: AtomicU64,
}

impl WaitCounter {
    fn record_wait(&self, waited: Duration) {
        let us = u64::try_from(waited.as_micros()).unwrap_or(u64::MAX);
        self.waits.fetch_add(1, Ordering::Relaxed);
        self.total_wait_us.fetch_add(us, Ordering::Relaxed);
        self.max_wait_us.fetch_max(us, Ordering::Relaxed);
    }

    pub async fn acquire<'a>(&self, sem: &'a tokio::sync::Semaphore) -> Result<tokio::sync::SemaphorePermit<'a>, tokio::sync::AcquireError> {
        self.acquires.fetch_add(1, Ordering::Relaxed);
        if let Ok(permit) = sem.try_acquire() {
            return Ok(permit);
        }
        let start = Instant::now();
        let permit = sem.acquire().await?;
        self.record_wait(start.elapsed());
        Ok(permit)
    }

    pub async fn acquire_owned(&self, sem: std::sync::Arc<tokio::sync::Semaphore>) -> Result<tokio::sync::OwnedSemaphorePermit, tokio::sync::AcquireError> {
        self.acquires.fetch_add(1, Ordering::Relaxed);
        if let Ok(permit) = sem.clone().try_acquire_owned() {
            return Ok(permit);
        }
        let start = Instant::now();
        let permit = sem.acquire_owned().await?;
        self.record_wait(start.elapsed());
        Ok(permit)
    }

    pub fn stats(&self, available: usize) -> serde_json::Value {
        let acquires = self.acquires.load(Ordering::Relaxed);
        let waits = self.waits.load(Ordering::Relaxed);
        let total_us = self.total_wait_us.load(Ordering::Relaxed);
        let max_us = self.max_wait_us.load(Ordering::Relaxed);
        let avg_wait_ms = if waits == 0 { 0.0 } else { ((total_us as f64 / waits as f64) / 100.0).round() / 10.0 };
        serde_json::json!({
            "available": available,
            "acquires": acquires,
            "waits": waits,
            "avg_wait_ms": avg_wait_ms,
            "max_wait_ms": (max_us as f64 / 100.0).round() / 10.0,
        })
    }
}

pub struct Recorder {
    state: Mutex<State>,
    started: Instant,
    next_id: AtomicU64,
    pool_acquire: PoolAcquireCounters,
    dropped_logs: AtomicU64,
    dropped_spans: AtomicU64,
    saves: AtomicU64,
    last_save_us: AtomicU64,
    last_save_bytes: AtomicU64,
    dirty: AtomicBool,
}

impl Recorder {
    fn new() -> Self {
        Self {
            state: Mutex::default(),
            started: Instant::now(),
            next_id: 1.into(),
            pool_acquire: PoolAcquireCounters::default(),
            dropped_logs: AtomicU64::new(0),
            dropped_spans: AtomicU64::new(0),
            saves: AtomicU64::new(0),
            last_save_us: AtomicU64::new(0),
            last_save_bytes: AtomicU64::new(0),
            dirty: AtomicBool::new(false),
        }
    }
}

static RECORDER: OnceLock<Recorder> = OnceLock::new();

pub fn recorder() -> &'static Recorder {
    RECORDER.get_or_init(Recorder::new)
}

/// The layer to add to the subscriber; filter it with [`FILTER`].
pub fn layer() -> Capture {
    recorder();
    Capture
}

pub struct Capture;

/// Kept in each open span's extensions.
struct Open {
    id: u64,
    parent: Option<u64>,
    trace: u64,
    start: Instant,
    /// When the span was last left: its work's end, even while a spawned child keeps it open.
    left: Option<Instant>,
    at: Timestamp,
    fields: Fields,
    error: bool,
}

#[derive(Default)]
struct Fields {
    label: Option<String>,
    text: String,
    message: String,
    elapsed_secs: Option<f64>,
    acquired_after_secs: Option<f64>,
    summary: Option<String>,
}

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.put(field.name(), format!("{value:?}"));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.put(field.name(), value.to_owned());
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        match field.name() {
            "elapsed_secs" => self.elapsed_secs = Some(value),
            "acquired_after_secs" => self.acquired_after_secs = Some(value),
            _ => {}
        }
        self.put(field.name(), value.to_string());
    }
}

impl Fields {
    fn put(&mut self, name: &str, value: String) {
        match name {
            "message" => self.message = value,
            // The full SQL; the four-word summary is enough to group queries.
            "db.statement" | "elapsed" | "elapsed_secs" | "slow_threshold"
            | "acquired_after_secs" | "slow_acquire_threshold_secs" => {}
            "summary" => self.summary = Some(value),
            "label" => self.label = Some(value),
            // Discord paths carry interaction tokens and channel ids: keep only the route.
            "path" | "route" => {
                let route = route(&value);
                self.label.get_or_insert_with(|| route.clone());
                self.push(name, &route);
            }
            "cmd" => {
                self.label = Some(value.clone());
                self.push(name, &value);
            }
            _ => self.push(name, &value),
        }
    }

    fn push(&mut self, name: &str, value: &str) {
        if !self.text.is_empty() {
            self.text.push(' ');
        }
        let _ = write!(self.text, "{name}={value}");
    }
}

/// A URL path with ids, tokens and usernames replaced, e.g. `/1/user/{user}/listens` and `/1/{user}/pins`. One digit
/// is an API version, not an id.
pub fn route(path: &str) -> String {
    let path = path.split(['?', '#']).next().unwrap_or("");
    let mut after_user = false;
    let mut rest = path.split('/').peekable();
    let segments: Vec<&str> = std::iter::from_fn(|| {
        let segment = rest.next()?;
        let template = if (after_user || rest.peek() == Some(&"pins")) && !segment.is_empty() {
            "{user}"
        } else if segment.len() > 1 && segment.bytes().all(|b| b.is_ascii_digit()) {
            "{id}"
        } else if uuid::Uuid::try_parse(segment).is_ok() {
            "{mbid}"
        } else if segment.len() >= 40 {
            "{token}"
        } else {
            segment
        };
        after_user = segment == "user";
        Some(template)
    }).collect();
    segments.join("/")
}

fn push<T>(queue: &mut VecDeque<T>, item: T, max: usize) -> bool {
    let dropped = if queue.len() == max {
        queue.pop_front();
        true
    } else {
        false
    };
    queue.push_back(item);
    dropped
}

fn push_log(recorder: &Recorder, state: &mut State, log: Log) {
    if push(&mut state.logs, Arc::new(log), MAX_LOGS) {
        recorder.dropped_logs.fetch_add(1, Ordering::Relaxed);
    }
    recorder.dirty.store(true, Ordering::Release);
}

fn push_span(recorder: &Recorder, state: &mut State, span: SpanRecord) {
    if push(&mut state.spans, Arc::new(span), MAX_SPANS) {
        recorder.dropped_spans.fetch_add(1, Ordering::Relaxed);
    }
    recorder.dirty.store(true, Ordering::Release);
}

/// Drops everything older than [`RETENTION`]. Every record is checked: a span is added when it ends, so the
/// queue isn't ordered by start time. Run every few minutes (`main`), so nothing outlives it by much.
pub fn prune() {
    recorder().prune();
}

#[derive(Deserialize)]
struct Snapshot {
    logs: VecDeque<Log>,
    spans: VecDeque<SpanRecord>,
}

struct ArcSlice<'a, T>(&'a [Arc<T>]);

impl<T: Serialize> Serialize for ArcSlice<'_, T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(|item| &**item))
    }
}

#[derive(Serialize)]
struct SnapshotRef<'a> {
    logs: ArcSlice<'a, Log>,
    spans: ArcSlice<'a, SpanRecord>,
}

/// Writes the buffers to `path` (zstd JSON), through a temporary file so a crash never leaves half a snapshot.
pub fn save(path: &std::path::Path) -> anyhow::Result<()> {
    recorder().save(path)
}

/// Writes the buffers to `path` only if records changed since the last save.
pub fn save_if_dirty(path: &std::path::Path) -> anyhow::Result<()> {
    let rec = recorder();
    if !rec.dirty.load(Ordering::Acquire) {
        return Ok(());
    }
    rec.save(path)
}

/// Puts a saved snapshot's last [`RETENTION`] in front of what this run recorded. Call it before the subscriber
/// starts, so ids given out in this run come after the saved ones.
pub fn load(path: &std::path::Path) -> anyhow::Result<()> {
    recorder().load(path)
}

/// One save at a time: the periodic and the shutdown save share the temporary file, and the newest must land last.
static SAVING: Mutex<()> = Mutex::new(());

impl Recorder {
    fn prune(&self) {
        let oldest = Timestamp::now() - RETENTION;
        let mut state = self.state.lock().unwrap();
        let before = (state.logs.len(), state.spans.len());
        state.logs.retain(|l| l.at >= oldest);
        state.spans.retain(|s| s.at >= oldest);
        if (state.logs.len(), state.spans.len()) != before {
            self.dirty.store(true, Ordering::Release);
        }
    }

    fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let _saving = SAVING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let started = Instant::now();
        self.dirty.store(false, Ordering::Release);
        // Only Arc refcounts are copied under the lock — zero string allocations and no peak RAM spike.
        let (logs, spans) = {
            let state = self.state.lock().unwrap();
            let logs: Vec<Arc<Log>> = state.logs.iter().cloned().collect();
            let spans: Vec<Arc<SpanRecord>> = state.spans.iter().cloned().collect();
            (logs, spans)
        };
        let write = (|| -> anyhow::Result<u64> {
            // Appended, not replacing the extension: a TELEMETRY_FILE ending in .tmp must not be its own temporary file.
            let mut tmp = path.as_os_str().to_owned();
            tmp.push(".tmp");
            let tmp = std::path::PathBuf::from(tmp);
            // Owner-only: the logs name ListenBrainz users. A fresh file, since an existing one keeps its old mode.
            let _ = std::fs::remove_file(&tmp);
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            // Streamed: the JSON is never held whole next to the records.
            let mut encoder = zstd::Encoder::new(options.open(&tmp)?, 3)?;
            let snapshot = SnapshotRef { logs: ArcSlice(&logs), spans: ArcSlice(&spans) };
            serde_json::to_writer(&mut encoder, &snapshot)?;
            let file = encoder.finish()?;
            let bytes = file.metadata().map(|m| m.len()).unwrap_or(0);
            drop(file);
            std::fs::rename(&tmp, path)?;
            Ok(bytes)
        })();
        match write {
            Ok(bytes) => {
                let us = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
                self.saves.fetch_add(1, Ordering::Relaxed);
                self.last_save_us.store(us, Ordering::Relaxed);
                self.last_save_bytes.store(bytes, Ordering::Relaxed);
                Ok(())
            }
            Err(e) => {
                self.dirty.store(true, Ordering::Release);
                Err(e)
            }
        }
    }

    fn load(&self, path: &std::path::Path) -> anyhow::Result<()> {
        // A snapshot within the record caps decodes to well under this; a bigger one fails to load (and is
        // replaced by the next save) instead of filling memory at every start.
        self.load_within(path, 512 << 20)
    }

    fn load_within(&self, path: &std::path::Path, max_decoded: u64) -> anyhow::Result<()> {
        let file = match std::fs::File::open(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            file => file?,
        };
        // One byte over the cap: a snapshot that reaches it is too big, not cut short to look complete.
        let mut json = std::io::BufReader::new(std::io::Read::take(zstd::Decoder::new(file)?, max_decoded + 1));
        let parsed: Result<Snapshot, _> = serde_json::from_reader(&mut json);
        anyhow::ensure!(json.get_ref().limit() > 0, "telemetry snapshot is over {max_decoded} bytes");
        let mut saved = anyhow::Context::context(parsed, "telemetry snapshot unreadable")?;
        let oldest = Timestamp::now() - RETENTION;
        saved.logs.retain(|l| l.at >= oldest);
        saved.spans.retain(|s| s.at >= oldest);
        // A log can name a trace whose root span was still open when the snapshot was taken.
        let last_id = saved.spans.iter().map(|s| s.id.max(s.trace)).chain(saved.logs.iter().filter_map(|l| l.trace)).max().unwrap_or(0);
        self.next_id.fetch_max(last_id + 1, std::sync::atomic::Ordering::Relaxed);
        let mut state = self.state.lock().unwrap();
        let mut merged_logs: VecDeque<Arc<Log>> = saved.logs.into_iter().map(Arc::new).collect();
        let mut merged_spans: VecDeque<Arc<SpanRecord>> = saved.spans.into_iter().map(Arc::new).collect();
        for log in std::mem::take(&mut state.logs) {
            merged_logs.push_back(log);
        }
        for span in std::mem::take(&mut state.spans) {
            merged_spans.push_back(span);
        }
        while merged_logs.len() > MAX_LOGS {
            merged_logs.pop_front();
            self.dropped_logs.fetch_add(1, Ordering::Relaxed);
        }
        while merged_spans.len() > MAX_SPANS {
            merged_spans.pop_front();
            self.dropped_spans.fetch_add(1, Ordering::Relaxed);
        }
        (state.logs, state.spans) = (merged_logs, merged_spans);
        Ok(())
    }
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Capture {
    fn on_new_span(&self, attrs: &span::Attributes<'_>, id: &span::Id, ctx: Context<'_, S>) {
        let Some(span) = ctx.span(id) else { return };
        let mut fields = Fields::default();
        attrs.record(&mut fields);
        let parent = span.parent().and_then(|p| p.extensions().get::<Open>().map(|o| (o.id, o.trace)));
        let own = recorder().next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        span.extensions_mut().insert(Open {
            id: own,
            parent: parent.map(|p| p.0),
            trace: parent.map_or(own, |p| p.1),
            start: Instant::now(),
            left: None,
            at: Timestamp::now(),
            fields,
            error: false,
        });
    }

    fn on_record(&self, id: &span::Id, values: &span::Record<'_>, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(id)
            && let Some(open) = span.extensions_mut().get_mut::<Open>()
        {
            values.record(&mut open.fields);
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let mut fields = Fields::default();
        event.record(&mut fields);
        let meta = event.metadata();
        let warn = *meta.level() <= Level::WARN;
        // Fast uncontended pool acquires only update atomics so they don't take the recorder lock or bloat spans.
        if meta.target() == "sqlx::pool::acquire"
            && let Some(secs) = fields.acquired_after_secs
        {
            let us = (secs * 1_000_000.0).max(0.0).round() as u64;
            recorder().record_pool_acquire(us, warn);
            if !warn && secs < 0.002 {
                return;
            }
        }
        let mut trace = None;
        let mut current = None;
        let mut parent = None;
        if let Some(scope) = ctx.event_scope(event) {
            for (depth, span) in scope.enumerate() {
                let mut ext = span.extensions_mut();
                let Some(open) = ext.get_mut::<Open>() else { continue };
                if depth == 0 {
                    current = Some(format!("{} {}", span.name(), open.fields.label.as_deref().unwrap_or_default()).trim_end().to_owned());
                    parent = Some(open.id);
                }
                trace = Some(open.trace);
                open.error |= warn;
            }
        }
        let rec = recorder();
        let now = Timestamp::now();
        let mut state = rec.state.lock().unwrap();
        if meta.target() == "sqlx::pool::acquire"
            && let Some(secs) = fields.acquired_after_secs
        {
            let id = rec.next_id.fetch_add(1, Ordering::Relaxed);
            let record = SpanRecord {
                id,
                parent,
                trace: trace.unwrap_or(id),
                name: "db_pool".into(),
                label: "acquire".into(),
                fields: fields.text.clone(),
                at: now.checked_sub(Duration::from_secs_f64(secs)).unwrap_or(now),
                ms: secs * 1000.0,
                error: warn,
            };
            push_span(rec, &mut state, record);
            if !warn {
                return;
            }
        }
        // A query's time becomes a span of its own, so it shows under the command that ran it.
        if meta.target() == "sqlx::query"
            && let Some(secs) = fields.elapsed_secs
        {
            let id = rec.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let ms = secs * 1000.0;
            let record = SpanRecord {
                id,
                parent,
                trace: trace.unwrap_or(id),
                name: "db".into(),
                label: fields.summary.clone().unwrap_or_default(),
                fields: fields.text.clone(),
                at: now.checked_sub(Duration::from_secs_f64(secs)).unwrap_or(now),
                ms,
                error: warn,
            };
            push_span(rec, &mut state, record);
            if !warn {
                return;
            }
        }
        let mut message = fields.message;
        if let Some(summary) = fields.summary {
            let _ = write!(message, " summary={summary}");
        }
        if !fields.text.is_empty() {
            let _ = write!(message, " {}", fields.text);
        }
        let log = Log { at: now, level: meta.level().to_string(), target: meta.target().to_owned(), message, trace, span: current };
        push_log(rec, &mut state, log);
    }

    fn on_exit(&self, id: &span::Id, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(id)
            && let Some(open) = span.extensions_mut().get_mut::<Open>()
        {
            open.left = Some(Instant::now());
        }
    }

    fn on_close(&self, id: span::Id, ctx: Context<'_, S>) {
        let Some(span) = ctx.span(&id) else { return };
        let Some(open) = span.extensions_mut().remove::<Open>() else { return };
        let record = SpanRecord {
            id: open.id,
            parent: open.parent,
            trace: open.trace,
            name: span.name().to_owned(),
            label: open.fields.label.unwrap_or_default(),
            fields: open.fields.text,
            at: open.at,
            ms: (open.left.unwrap_or_else(Instant::now) - open.start).as_secs_f64() * 1000.0,
            error: open.error,
        };
        let rec = recorder();
        push_span(rec, &mut rec.state.lock().unwrap(), record);
    }
}

/// The trace id telemetry gives `span`, for pointing at it from outside.
pub fn trace_id(span: &tracing::Span) -> Option<u64> {
    span.with_subscriber(|(id, dispatch)| {
        let registry = dispatch.downcast_ref::<tracing_subscriber::Registry>()?;
        registry.span(id)?.extensions().get::<Open>().map(|o| o.trace)
    }).flatten()
}

/// Count a gateway event by type.
pub fn gateway_event(kind: &'static str) {
    *recorder().state.lock().unwrap().gateway.entry(kind).or_default() += 1;
}

pub fn shard(shard: &twilight_gateway::Shard) {
    let latency = shard.latency();
    let info = ShardInfo {
        state: format!("{:?}", shard.state()),
        latency_ms: latency.average().map(|d| d.as_millis()),
        recent_ms: latency.recent().iter().filter(|d| **d != Duration::MAX).map(Duration::as_millis).collect(),
        updated: Timestamp::now(),
    };
    recorder().state.lock().unwrap().shards.insert(shard.id().number(), info);
}

#[derive(Serialize)]
pub struct Timing {
    pub name: String,
    pub label: String,
    pub count: usize,
    pub errors: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub total_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queued_p50_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queued_p95_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queued_max_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_rows: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rows: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<u64>,
}

fn field_u64(fields: &str, key: &str) -> Option<u64> {
    fields.split_whitespace().find_map(|tok| tok.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
}

fn span_rows(fields: &str) -> Option<u64> {
    let returned = field_u64(fields, "rows_returned");
    let affected = field_u64(fields, "rows_affected");
    if returned.is_some() || affected.is_some() {
        Some(returned.unwrap_or(0).saturating_add(affected.unwrap_or(0)))
    } else {
        field_u64(fields, "entries")
    }
}

fn span_bytes(fields: &str) -> Option<u64> {
    field_u64(fields, "bytes")
        .or_else(|| field_u64(fields, "compressed_bytes"))
        .or_else(|| field_u64(fields, "input_bytes"))
}

#[derive(Default)]
struct TimingAcc {
    ms: Vec<f64>,
    errors: usize,
    queued_ms: Vec<f64>,
    has_rows: bool,
    total_rows: u64,
    max_rows: u64,
    has_bytes: bool,
    total_bytes: u64,
    max_bytes: u64,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let rank = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    (sorted[rank] * 10.0).round() / 10.0
}

impl Recorder {
    pub fn uptime(&self) -> Duration {
        self.started.elapsed()
    }

    pub fn logs(&self, keep: impl Fn(&Log) -> bool, limit: usize) -> Vec<Log> {
        let state = self.state.lock().unwrap();
        let mut out: Vec<Log> = state.logs.iter().rev().filter(|l| keep(l)).take(limit).map(|l| (**l).clone()).collect();
        out.reverse();
        out
    }

    pub fn spans(&self, keep: impl Fn(&SpanRecord) -> bool) -> Vec<SpanRecord> {
        self.state.lock().unwrap().spans.iter().filter(|s| keep(s)).map(|s| (**s).clone()).collect()
    }

    /// The first `limit` matching spans, slowest or newest first. Only those are copied: the buffer can hold 400,000.
    pub fn top_spans(&self, keep: impl Fn(&SpanRecord) -> bool, slowest: bool, limit: usize) -> Vec<SpanRecord> {
        let state = self.state.lock().unwrap();
        if limit == 0 {
            return Vec::new();
        }
        if !slowest {
            return state.spans.iter().rev().filter(|s| keep(s)).take(limit).map(|s| (**s).clone()).collect();
        }
        // Keep original index to break equal-ms ties oldest-first while using O(N) partial selection.
        let mut found: Vec<(usize, &SpanRecord)> = state.spans.iter().enumerate().filter(|(_, s)| keep(s)).map(|(i, s)| (i, s.as_ref())).collect();
        let cmp = |x: &(usize, &SpanRecord), y: &(usize, &SpanRecord)| y.1.ms.total_cmp(&x.1.ms).then(x.0.cmp(&y.0));
        if found.len() > limit {
            found.select_nth_unstable_by(limit, cmp);
            found.truncate(limit);
        }
        found.sort_unstable_by(cmp);
        found.into_iter().map(|(_, s)| s.clone()).collect()
    }

    /// Percentiles per (span name, label), the most total time first.
    pub fn timings(&self, keep: impl Fn(&SpanRecord) -> bool) -> Vec<Timing> {
        let mut groups: foldhash::HashMap<(String, String), TimingAcc> = foldhash::HashMap::default();
        {
            let state = self.state.lock().unwrap();
            for span in state.spans.iter().filter(|s| keep(s)) {
                let group = groups.entry((span.name.clone(), span.label.clone())).or_default();
                group.ms.push(span.ms);
                group.errors += usize::from(span.error);
                if let Some(q) = field_u64(&span.fields, "queued_ms") {
                    group.queued_ms.push(q as f64);
                }
                if let Some(rows) = span_rows(&span.fields) {
                    group.has_rows = true;
                    group.total_rows = group.total_rows.saturating_add(rows);
                    group.max_rows = group.max_rows.max(rows);
                }
                if let Some(bytes) = span_bytes(&span.fields) {
                    group.has_bytes = true;
                    group.total_bytes = group.total_bytes.saturating_add(bytes);
                    group.max_bytes = group.max_bytes.max(bytes);
                }
            }
        }
        let mut out: Vec<Timing> = groups.into_iter().map(|((name, label), mut acc)| {
            acc.ms.sort_unstable_by(f64::total_cmp);
            let (queued_p50_ms, queued_p95_ms, queued_max_ms) = if acc.queued_ms.is_empty() {
                (None, None, None)
            } else {
                acc.queued_ms.sort_unstable_by(f64::total_cmp);
                (Some(percentile(&acc.queued_ms, 0.5)), Some(percentile(&acc.queued_ms, 0.95)), Some(percentile(&acc.queued_ms, 1.0)))
            };
            Timing {
                name,
                label,
                count: acc.ms.len(),
                errors: acc.errors,
                p50_ms: percentile(&acc.ms, 0.5),
                p95_ms: percentile(&acc.ms, 0.95),
                p99_ms: percentile(&acc.ms, 0.99),
                max_ms: percentile(&acc.ms, 1.0),
                total_ms: acc.ms.iter().sum::<f64>().round(),
                queued_p50_ms,
                queued_p95_ms,
                queued_max_ms,
                total_rows: acc.has_rows.then_some(acc.total_rows),
                max_rows: acc.has_rows.then_some(acc.max_rows),
                total_bytes: acc.has_bytes.then_some(acc.total_bytes),
                max_bytes: acc.has_bytes.then_some(acc.max_bytes),
            }
        }).collect();
        out.sort_unstable_by(|a, b| b.total_ms.total_cmp(&a.total_ms));
        out
    }

    pub fn shards(&self) -> BTreeMap<u32, ShardInfo> {
        self.state.lock().unwrap().shards.clone()
    }

    pub fn gateway_events(&self) -> BTreeMap<&'static str, u64> {
        self.state.lock().unwrap().gateway.iter().map(|(k, v)| (*k, *v)).collect()
    }

    pub fn buffer_stats(&self) -> serde_json::Value {
        let now = Timestamp::now();
        let (logs, spans, oldest_log_age_secs, oldest_span_age_secs) = {
            let state = self.state.lock().unwrap();
            let age = |ts: Timestamp| (now - ts).as_secs().max(0) as u64;
            let oldest_log = state.logs.front().map(|l| age(l.at));
            let oldest_span = state.spans.iter().map(|s| s.at).min().map(age);
            (state.logs.len(), state.spans.len(), oldest_log, oldest_span)
        };
        let saves = self.saves.load(Ordering::Relaxed);
        let last_save_ms = (saves > 0).then(|| (self.last_save_us.load(Ordering::Relaxed) as f64 / 100.0).round() / 10.0);
        let last_save_bytes = (saves > 0).then(|| self.last_save_bytes.load(Ordering::Relaxed));
        serde_json::json!({
            "logs": logs,
            "max_logs": MAX_LOGS,
            "dropped_logs": self.dropped_logs.load(Ordering::Relaxed),
            "oldest_log_age_secs": oldest_log_age_secs,
            "spans": spans,
            "max_spans": MAX_SPANS,
            "dropped_spans": self.dropped_spans.load(Ordering::Relaxed),
            "oldest_span_age_secs": oldest_span_age_secs,
            "retention_days": RETENTION.as_secs() / 86_400,
            "saves": saves,
            "last_save_ms": last_save_ms,
            "last_save_bytes": last_save_bytes,
        })
    }

    fn record_pool_acquire(&self, us: u64, slow_warn: bool) {
        self.pool_acquire.count.fetch_add(1, Ordering::Relaxed);
        self.pool_acquire.total_us.fetch_add(us, Ordering::Relaxed);
        self.pool_acquire.max_us.fetch_max(us, Ordering::Relaxed);
        if us >= 5_000 {
            self.pool_acquire.over_5ms.fetch_add(1, Ordering::Relaxed);
        }
        if slow_warn {
            self.pool_acquire.slow_warns.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn pool_acquire_stats(&self) -> PoolAcquireStats {
        let count = self.pool_acquire.count.load(Ordering::Relaxed);
        let total_us = self.pool_acquire.total_us.load(Ordering::Relaxed);
        let max_us = self.pool_acquire.max_us.load(Ordering::Relaxed);
        let avg_ms = if count == 0 { 0.0 } else { ((total_us as f64 / count as f64) / 100.0).round() / 10.0 };
        PoolAcquireStats {
            count,
            avg_ms,
            max_ms: (max_us as f64 / 100.0).round() / 10.0,
            over_5ms: self.pool_acquire.over_5ms.load(Ordering::Relaxed),
            slow_warns: self.pool_acquire.slow_warns.load(Ordering::Relaxed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_subscriber::layer::SubscriberExt as _;

    #[test]
    fn routes_hide_ids_tokens_and_users() {
        assert_eq!(route("/api/v10/interactions/1234567890/aW50ZXJhY3Rpb246MTIzNDU2Nzg5MDpBQkNERUZHSElKS0xNTk9Q/callback"), "/api/v10/interactions/{id}/{token}/callback");
        assert_eq!(route("channels/987/messages"), "channels/{id}/messages");
        assert_eq!(route("/1/user/some user/listens"), "/1/user/{user}/listens");
        assert_eq!(route("/1/rob/pins/current"), "/1/{user}/pins/current");
        assert_eq!(route("/1/rob/pins"), "/1/{user}/pins");
        assert_eq!(route("/ws/2/release-group/0383dadf-2a4e-4d10-a46a-e9e041da8eb3"), "/ws/2/release-group/{mbid}");
        assert_eq!(route("/"), "/");
    }

    #[test]
    fn a_snapshot_keeps_retention_across_a_restart() -> anyhow::Result<()> {
        let fresh = Recorder::new;
        let span = |id, at| Arc::new(SpanRecord {
            id, parent: None, trace: id, name: "command".into(), label: "np".into(), fields: String::new(), at, ms: 1.0, error: false,
        });
        let path = std::env::temp_dir().join(format!("lbbot-telemetry-test-{}.zst", std::process::id()));
        let before = fresh();
        {
            let mut state = before.state.lock().unwrap();
            state.spans.push_back(span(7, Timestamp::now() - RETENTION - Duration::from_secs(60)));
            state.spans.push_back(span(41, Timestamp::now()));
            // Root span 99 was still open: only its log made it into the snapshot.
            state.logs.push_back(Arc::new(Log { at: Timestamp::now(), level: "WARN".into(), target: "t".into(), message: "m".into(), trace: Some(99), span: None }));
        }
        before.save(&path)?;
        let buf_stats = before.buffer_stats();
        assert_eq!(buf_stats["saves"], 1);
        assert!(buf_stats["last_save_bytes"].as_u64().unwrap_or(0) > 0);
        assert_eq!(buf_stats["retention_days"], 30);
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&path)?.permissions()) & 0o777, 0o600);
        let after = fresh();
        after.state.lock().unwrap().spans.push_back(span(1, Timestamp::now()));
        after.load(&path)?;
        std::fs::remove_file(&path)?;
        let ids: Vec<u64> = after.state.lock().unwrap().spans.iter().map(|s| s.id).collect();
        assert_eq!(ids, [41, 1], "older than retention dropped, saved before this run's");
        assert_eq!(after.state.lock().unwrap().logs.len(), 1);
        assert!(after.next_id.load(std::sync::atomic::Ordering::Relaxed) > 99, "new ids don't collide with saved spans or traces");
        // One that decodes past the cap is refused whole, even if what fits is a valid snapshot plus padding.
        let mut padded = Vec::new();
        let mut encoder = zstd::Encoder::new(&mut padded, 3)?;
        std::io::Write::write_all(&mut encoder, b"{\"logs\":[],\"spans\":[]}")?;
        std::io::Write::write_all(&mut encoder, &[b' '; 100])?;
        std::io::Write::write_all(&mut encoder, b"junk")?;
        encoder.finish()?;
        std::fs::write(&path, padded)?;
        assert!(fresh().load_within(&path, 110).is_err(), "junk past the cap must not pass as the end");
        std::fs::remove_file(&path)?;
        // A first start has nothing to load.
        fresh().load(&path)?;
        Ok(())
    }

    #[test]
    fn top_spans_copies_only_the_requested_ones_in_order() {
        let recorder = Recorder::new();
        for (id, ms) in [(1, 1.0), (2, 5.0), (3, 3.0)] {
            recorder.state.lock().unwrap().spans.push_back(Arc::new(SpanRecord {
                id, parent: None, trace: id, name: "command".into(), label: "np".into(), fields: String::new(), at: Timestamp::now(), ms, error: false,
            }));
        }
        let ids = |spans: Vec<SpanRecord>| spans.iter().map(|s| s.id).collect::<Vec<_>>();
        assert_eq!(ids(recorder.top_spans(|_| true, true, 2)), [2, 3], "slowest first");
        assert_eq!(ids(recorder.top_spans(|_| true, false, 2)), [3, 2], "newest first");
    }

    #[test]
    fn pruning_drops_expired_records_behind_newer_ones() {
        let recorder = Recorder::new();
        let span = |id, at| Arc::new(SpanRecord {
            id, parent: None, trace: id, name: "command".into(), label: "np".into(), fields: String::new(), at, ms: 1.0, error: false,
        });
        {
            // Spans are added when they end: a long one that started 49 h ago lands behind a newer one.
            let mut state = recorder.state.lock().unwrap();
            state.spans.push_back(span(2, Timestamp::now()));
            state.spans.push_back(span(1, Timestamp::now() - RETENTION - Duration::from_secs(3600)));
        }
        recorder.prune();
        let ids: Vec<u64> = recorder.state.lock().unwrap().spans.iter().map(|s| s.id).collect();
        assert_eq!(ids, [2]);
    }

    #[tokio::test]
    async fn a_span_ends_when_its_work_ends_not_when_a_spawned_child_does() {
        use tracing::Instrument as _;
        let _ = tracing::subscriber::set_global_default(tracing_subscriber::registry().with(layer()));
        let command = tracing::info_span!("command", cmd = "outlived_test");
        // Like a cover download the chart stopped waiting for: it keeps running after the command is done.
        let child = command.in_scope(|| {
            tokio::spawn(tokio::time::sleep(Duration::from_millis(300)).instrument(tracing::info_span!("cover")))
        });
        let trace = trace_id(&command).unwrap();
        drop(command);
        child.await.unwrap();
        let spans = recorder().spans(|s| s.id == trace);
        assert!(spans[0].ms < 100.0, "command took {} ms", spans[0].ms);
    }

    #[test]
    fn spans_time_nest_and_carry_errors() {
        let subscriber = tracing_subscriber::registry().with(layer());
        tracing::subscriber::with_default(subscriber, || {
            let outer = tracing::info_span!("command", cmd = "telemetry_test", via = "test");
            outer.in_scope(|| {
                tracing::info_span!("request", path = "/channels/42/messages").in_scope(|| {
                    tracing::warn!("rate limited");
                });
                tracing::debug!(target: "sqlx::query", summary = "SELECT 1", elapsed_secs = 0.25, "query");
            });
        });
        let root = recorder().spans(|s| s.label == "telemetry_test")[0].id;
        let spans = recorder().spans(|s| s.trace == root);
        let command = spans.iter().find(|s| s.name == "command").unwrap();
        let request = spans.iter().find(|s| s.name == "request").unwrap();
        let db = spans.iter().find(|s| s.name == "db").unwrap();
        assert_eq!(request.label, "/channels/{id}/messages");
        assert_eq!(request.parent, Some(command.id));
        assert!(request.error && command.error, "a warning marks the span and its parents");
        assert_eq!((db.label.as_str(), db.parent, db.ms), ("SELECT 1", Some(command.id), 250.0));
        let logs = recorder().logs(|l| l.trace == Some(command.id), 10);
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].span.as_deref(), Some("request /channels/{id}/messages"));
        let timing = recorder().timings(|s| s.trace == command.id);
        assert!(timing.iter().any(|t| t.name == "db" && t.count == 1 && t.p99_ms == 250.0));
    }

    #[test]
    fn label_field_and_pool_acquire_events_are_recorded() {
        let before = recorder().pool_acquire_stats();
        let subscriber = tracing_subscriber::registry().with(layer());
        tracing::subscriber::with_default(subscriber, || {
            let outer = tracing::info_span!("command", cmd = "pool_acquire_test");
            outer.in_scope(|| {
                tracing::info_span!("phase", label = "history_load", windowed = true).in_scope(|| {});
                // Fast acquire: counted in atomics, no db_pool span emitted.
                tracing::debug!(target: "sqlx::pool::acquire", acquired_after_secs = 0.0002, "acquired connection");
                // Contended acquire (>= 2 ms): counted in atomics AND recorded as a db_pool span.
                tracing::debug!(target: "sqlx::pool::acquire", acquired_after_secs = 0.012, "acquired connection");
            });
        });
        let after = recorder().pool_acquire_stats();
        assert!(after.count >= before.count + 2);
        assert!(after.over_5ms > before.over_5ms);
        let root = recorder().spans(|s| s.label == "pool_acquire_test")[0].id;
        let spans = recorder().spans(|s| s.trace == root);
        let phase = spans.iter().find(|s| s.name == "phase").unwrap();
        assert_eq!(phase.label, "history_load");
        assert!(!phase.fields.contains("label="), "label shouldn't duplicate into fields: {}", phase.fields);
        let pool_spans: Vec<_> = spans.iter().filter(|s| s.name == "db_pool").collect();
        assert_eq!(pool_spans.len(), 1, "only contended acquires create db_pool spans");
        assert_eq!(pool_spans[0].label, "acquire");
        assert!((pool_spans[0].ms - 12.0).abs() < 0.01);
    }

    #[test]
    fn timings_aggregate_queued_ms_rows_and_bytes() {
        let rec = Recorder::new();
        {
            let mut state = rec.state.lock().unwrap();
            let now = Timestamp::now();
            state.spans.push_back(Arc::new(SpanRecord {
                id: 1, parent: None, trace: 1, name: "command".into(), label: "np".into(),
                fields: "cmd=np via=text queued_ms=5".into(), at: now, ms: 40.0, error: false,
            }));
            state.spans.push_back(Arc::new(SpanRecord {
                id: 2, parent: None, trace: 2, name: "command".into(), label: "np".into(),
                fields: "cmd=np via=text queued_ms=25".into(), at: now, ms: 80.0, error: false,
            }));
            state.spans.push_back(Arc::new(SpanRecord {
                id: 3, parent: Some(1), trace: 1, name: "db".into(), label: "SELECT * FROM history".into(),
                fields: "rows_returned=12 rows_affected=0".into(), at: now, ms: 10.0, error: false,
            }));
            state.spans.push_back(Arc::new(SpanRecord {
                id: 4, parent: Some(2), trace: 2, name: "db".into(), label: "SELECT * FROM history".into(),
                fields: "rows_returned=30 rows_affected=2".into(), at: now, ms: 20.0, error: false,
            }));
            state.spans.push_back(Arc::new(SpanRecord {
                id: 5, parent: Some(1), trace: 1, name: "http_body".into(), label: "coverartarchive.org/img".into(),
                fields: "bytes=4096".into(), at: now, ms: 15.0, error: false,
            }));
            state.spans.push_back(Arc::new(SpanRecord {
                id: 6, parent: Some(2), trace: 2, name: "http_body".into(), label: "coverartarchive.org/img".into(),
                fields: "bytes=8192".into(), at: now, ms: 25.0, error: false,
            }));
        }
        let rows = rec.timings(|_| true);
        let cmd = rows.iter().find(|t| t.name == "command").unwrap();
        assert_eq!(cmd.queued_max_ms, Some(25.0));
        assert!(cmd.queued_p50_ms.is_some() && cmd.queued_p95_ms.is_some());
        assert_eq!(cmd.total_rows, None);
        assert_eq!(cmd.total_bytes, None);

        let db = rows.iter().find(|t| t.name == "db").unwrap();
        assert_eq!(db.total_rows, Some(44));
        assert_eq!(db.max_rows, Some(32));
        assert_eq!(db.queued_max_ms, None);

        let body = rows.iter().find(|t| t.name == "http_body").unwrap();
        assert_eq!(body.total_bytes, Some(12_288));
        assert_eq!(body.max_bytes, Some(8192));
    }

    #[tokio::test]
    async fn wait_counter_distinguishes_fast_and_contended_acquires() {
        let sem = std::sync::Arc::new(tokio::sync::Semaphore::new(1));
        let counter = WaitCounter::default();
        // Fast acquire: no wait recorded.
        let permit = counter.acquire_owned(sem.clone()).await.unwrap();
        assert_eq!(counter.stats(sem.available_permits())["acquires"], 1);
        assert_eq!(counter.stats(sem.available_permits())["waits"], 0);
        // Contended acquire: waits until the first permit drops.
        let releaser = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            drop(permit);
        });
        let _p2 = counter.acquire(&sem).await.unwrap();
        releaser.await.unwrap();
        let stats = counter.stats(sem.available_permits());
        assert_eq!(stats["acquires"], 2);
        assert_eq!(stats["waits"], 1);
        assert!(stats["max_wait_ms"].as_f64().unwrap() >= 5.0);
    }

    proptest::proptest! {
        #[test]
        fn prop_route_masks_ids_uuids_tokens_and_strips_query(
            id in 10u64..u64::MAX,
            token in "[a-zA-Z0-9_-]{40,80}",
            query in "[a-zA-Z0-9=&_-]{1,40}",
            user in "[a-zA-Z0-9_-]{1,20}",
            raw_uuid in proptest::prelude::any::<[u8; 16]>(),
        ) {
            let mbid = uuid::Uuid::from_bytes(raw_uuid).hyphenated().to_string();
            let path = format!("/1/user/{user}/channels/{id}/{mbid}/{token}?secret={query}#frag");
            let r = route(&path);
            proptest::prop_assert_eq!(r, "/1/user/{user}/channels/{id}/{mbid}/{token}");
            let stripped = route(&format!("/channels/{id}?q={query}"));
            proptest::prop_assert!(!stripped.contains('?'));
        }
    }
}
