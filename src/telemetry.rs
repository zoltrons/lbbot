//! In-memory telemetry: a `tracing` layer keeps the latest log lines and the duration of every span
//! (commands, Discord and outside HTTP requests, database queries) for the MCP server to read.
//!
//! The buffers keep [`RETENTION`] and survive restarts through a zstd snapshot ([`save`], [`load`]).

use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fmt::Write as _,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tracing::{Event, Level, Subscriber, field::{Field, Visit}, span};
use tracing_subscriber::{Layer, layer::Context, registry::LookupSpan};

/// How long logs and spans are kept, across restarts.
pub const RETENTION: Duration = Duration::from_secs(48 * 3600);
// Memory guards for a busy 48 h: a span takes ~250 bytes, so at most ~50 MB.
const MAX_LOGS: usize = 50_000;
const MAX_SPANS: usize = 200_000;
/// What the recorder keeps, independent of RUST_LOG: sqlx logs every query's time at debug.
pub const FILTER: &str = "info,sqlx::query=debug,rmcp=warn";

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
    logs: VecDeque<Log>,
    spans: VecDeque<SpanRecord>,
    shards: BTreeMap<u32, ShardInfo>,
    gateway: HashMap<&'static str, u64>,
}

pub struct Recorder {
    state: Mutex<State>,
    started: Instant,
    next_id: std::sync::atomic::AtomicU64,
}

static RECORDER: OnceLock<Recorder> = OnceLock::new();

pub fn recorder() -> &'static Recorder {
    RECORDER.get_or_init(|| Recorder {
        state: Mutex::default(),
        started: Instant::now(),
        next_id: 1.into(),
    })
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
        if field.name() == "elapsed_secs" {
            self.elapsed_secs = Some(value);
        }
        self.put(field.name(), value.to_string());
    }
}

impl Fields {
    fn put(&mut self, name: &str, value: String) {
        match name {
            "message" => self.message = value,
            // The full SQL; the four-word summary is enough to group queries.
            "db.statement" | "elapsed" | "elapsed_secs" | "slow_threshold" => {}
            "summary" => self.summary = Some(value),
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

fn push<T>(queue: &mut VecDeque<T>, item: T, max: usize) {
    if queue.len() == max {
        queue.pop_front();
    }
    queue.push_back(item);
}

fn push_log(state: &mut State, log: Log) {
    push(&mut state.logs, log, MAX_LOGS);
}

fn push_span(state: &mut State, span: SpanRecord) {
    push(&mut state.spans, span, MAX_SPANS);
}

/// Drops everything older than [`RETENTION`]. Every record is checked: a span is added when it ends, so the
/// queue isn't ordered by start time. Run every few minutes (`main`), so nothing outlives it by much.
pub fn prune() {
    recorder().prune();
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    logs: VecDeque<Log>,
    spans: VecDeque<SpanRecord>,
}

/// Writes the buffers to `path` (zstd JSON), through a temporary file so a crash never leaves half a snapshot.
pub fn save(path: &std::path::Path) -> anyhow::Result<()> {
    recorder().save(path)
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
        state.logs.retain(|l| l.at >= oldest);
        state.spans.retain(|s| s.at >= oldest);
    }

    fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let _saving = SAVING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let snapshot = {
            let state = self.state.lock().unwrap();
            Snapshot { logs: state.logs.clone(), spans: state.spans.clone() }
        };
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
        // Streamed: the JSON is never held whole next to the records and their copy.
        let mut encoder = zstd::Encoder::new(options.open(&tmp)?, 3)?;
        serde_json::to_writer(&mut encoder, &snapshot)?;
        encoder.finish()?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    fn load(&self, path: &std::path::Path) -> anyhow::Result<()> {
        // A snapshot within the record caps decodes to well under this; a bigger one fails to load (and is
        // replaced by the next save) instead of filling memory at every start.
        self.load_within(path, 256 << 20)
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
        for log in std::mem::take(&mut state.logs) {
            saved.logs.push_back(log);
        }
        for span in std::mem::take(&mut state.spans) {
            saved.spans.push_back(span);
        }
        while saved.logs.len() > MAX_LOGS {
            saved.logs.pop_front();
        }
        while saved.spans.len() > MAX_SPANS {
            saved.spans.pop_front();
        }
        (state.logs, state.spans) = (saved.logs, saved.spans);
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
        let now = Timestamp::now();
        let mut state = recorder().state.lock().unwrap();
        // A query's time becomes a span of its own, so it shows under the command that ran it.
        if meta.target() == "sqlx::query"
            && let Some(secs) = fields.elapsed_secs
        {
            let id = recorder().next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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
            push_span(&mut state, record);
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
        push_log(&mut state, log);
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
        push_span(&mut recorder().state.lock().unwrap(), record);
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
        let mut out: Vec<Log> = state.logs.iter().rev().filter(|l| keep(l)).take(limit).cloned().collect();
        out.reverse();
        out
    }

    pub fn spans(&self, keep: impl Fn(&SpanRecord) -> bool) -> Vec<SpanRecord> {
        self.state.lock().unwrap().spans.iter().filter(|s| keep(s)).cloned().collect()
    }

    /// The first `limit` matching spans, slowest or newest first. Only those are copied: the buffer can hold 200,000.
    pub fn top_spans(&self, keep: impl Fn(&SpanRecord) -> bool, slowest: bool, limit: usize) -> Vec<SpanRecord> {
        let state = self.state.lock().unwrap();
        if limit == 0 {
            return Vec::new();
        }
        if !slowest {
            return state.spans.iter().rev().filter(|s| keep(s)).take(limit).cloned().collect();
        }
        // Keep original index to break equal-ms ties oldest-first while using O(N) partial selection.
        let mut found: Vec<(usize, &SpanRecord)> = state.spans.iter().enumerate().filter(|(_, s)| keep(s)).collect();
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
        let mut groups: foldhash::HashMap<(String, String), (Vec<f64>, usize)> = foldhash::HashMap::default();
        {
            let state = self.state.lock().unwrap();
            for span in state.spans.iter().filter(|s| keep(s)) {
                let group = groups.entry((span.name.clone(), span.label.clone())).or_default();
                group.0.push(span.ms);
                group.1 += usize::from(span.error);
            }
        }
        let mut out: Vec<Timing> = groups.into_iter().map(|((name, label), (mut ms, errors))| {
            ms.sort_unstable_by(f64::total_cmp);
            Timing {
                name,
                label,
                count: ms.len(),
                errors,
                p50_ms: percentile(&ms, 0.5),
                p95_ms: percentile(&ms, 0.95),
                p99_ms: percentile(&ms, 0.99),
                max_ms: percentile(&ms, 1.0),
                total_ms: ms.iter().sum::<f64>().round(),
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

    pub fn buffered(&self) -> (usize, usize) {
        let state = self.state.lock().unwrap();
        (state.logs.len(), state.spans.len())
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
    fn a_snapshot_keeps_48_hours_across_a_restart() -> anyhow::Result<()> {
        let fresh = || Recorder { state: Mutex::default(), started: Instant::now(), next_id: 1.into() };
        let span = |id, at| SpanRecord {
            id, parent: None, trace: id, name: "command".into(), label: "np".into(), fields: String::new(), at, ms: 1.0, error: false,
        };
        let path = std::env::temp_dir().join(format!("lbbot-telemetry-test-{}.zst", std::process::id()));
        let before = fresh();
        {
            let mut state = before.state.lock().unwrap();
            state.spans.push_back(span(7, Timestamp::now() - RETENTION - Duration::from_secs(60)));
            state.spans.push_back(span(41, Timestamp::now()));
            // Root span 99 was still open: only its log made it into the snapshot.
            state.logs.push_back(Log { at: Timestamp::now(), level: "WARN".into(), target: "t".into(), message: "m".into(), trace: Some(99), span: None });
        }
        before.save(&path)?;
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&path)?.permissions()) & 0o777, 0o600);
        let after = fresh();
        after.state.lock().unwrap().spans.push_back(span(1, Timestamp::now()));
        after.load(&path)?;
        std::fs::remove_file(&path)?;
        let ids: Vec<u64> = after.state.lock().unwrap().spans.iter().map(|s| s.id).collect();
        assert_eq!(ids, [41, 1], "older than 48 h dropped, saved before this run's");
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
        let recorder = Recorder { state: Mutex::default(), started: Instant::now(), next_id: 1.into() };
        for (id, ms) in [(1, 1.0), (2, 5.0), (3, 3.0)] {
            recorder.state.lock().unwrap().spans.push_back(SpanRecord {
                id, parent: None, trace: id, name: "command".into(), label: "np".into(), fields: String::new(), at: Timestamp::now(), ms, error: false,
            });
        }
        let ids = |spans: Vec<SpanRecord>| spans.iter().map(|s| s.id).collect::<Vec<_>>();
        assert_eq!(ids(recorder.top_spans(|_| true, true, 2)), [2, 3], "slowest first");
        assert_eq!(ids(recorder.top_spans(|_| true, false, 2)), [3, 2], "newest first");
    }

    #[test]
    fn pruning_drops_expired_records_behind_newer_ones() {
        let recorder = Recorder { state: Mutex::default(), started: Instant::now(), next_id: 1.into() };
        let span = |id, at| SpanRecord {
            id, parent: None, trace: id, name: "command".into(), label: "np".into(), fields: String::new(), at, ms: 1.0, error: false,
        };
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
