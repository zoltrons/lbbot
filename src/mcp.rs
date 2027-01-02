//! MCP server for development against a running bot: logs, request timings and traces from
//! `telemetry`, bot status, and posting cards or command replies to a Discord channel.
//!
//! Off unless `MCP_TOKEN` is set. Every request needs `Authorization: Bearer <MCP_TOKEN>`, and rmcp only
//! accepts a loopback `Host`, so the server is meant to be reached through an SSH tunnel.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use axum::{extract::Request, http::{StatusCode, header::AUTHORIZATION}, middleware::Next, response::IntoResponse};
use jiff::Timestamp;
use rmcp::{
    handler::server::wrapper::Parameters,
    schemars::JsonSchema,
    tool, tool_router,
    transport::streamable_http_server::{StreamableHttpService, session::local::LocalSessionManager},
};
use serde::Deserialize;
use serde_json::{Value, json};
use twilight_model::{channel::message::{Component, Embed}, id::Id};

use crate::{bot::Bot, telemetry::{Log, SpanRecord, recorder}};

/// Shorter tokens are refused at startup: the endpoint can post as the bot.
pub const MIN_TOKEN_LEN: usize = 32;

#[derive(Clone)]
pub struct Dev {
    bot: Arc<Bot>,
}

/// Serves `/mcp` on `listener` until the process ends. `hosts` are `Host` values accepted besides loopback,
/// for reaching the server by a LAN address or name (`MCP_ALLOWED_HOSTS`).
pub async fn serve(listener: tokio::net::TcpListener, bot: Arc<Bot>, token: String, hosts: Vec<String>) -> Result<()> {
    let mut config = rmcp::transport::streamable_http_server::StreamableHttpServerConfig::default();
    config.allowed_hosts.extend(hosts);
    let service = StreamableHttpService::new(
        move || Ok(Dev { bot: bot.clone() }),
        LocalSessionManager::default().into(),
        config,
    );
    // Comparing hashes keeps the check constant-time.
    let expected = blake3::hash(format!("Bearer {token}").as_bytes());
    let auth = move |req: Request, next: Next| async move {
        let ok = req.headers().get(AUTHORIZATION).is_some_and(|v| blake3::hash(v.as_bytes()) == expected);
        if ok { next.run(req).await } else { StatusCode::UNAUTHORIZED.into_response() }
    };
    let app = axum::Router::new().nest_service("/mcp", service).layer(axum::middleware::from_fn(auth));
    axum::serve(listener, app).await.context("MCP server stopped")
}

fn since(minutes: Option<u64>) -> Timestamp {
    let minutes = minutes.unwrap_or(60);
    let secs = i64::try_from(minutes).unwrap_or(i64::MAX).saturating_mul(60);
    Timestamp::now().checked_sub(jiff::SignedDuration::from_secs(secs)).unwrap_or(Timestamp::MIN)
}

/// Resident, peak, anonymous/file RSS, swap and thread count from /proc (Linux), to judge allocator and cache
/// changes against real use.
fn memory_kb() -> Option<serde_json::Value> {
    memory_from(&std::fs::read_to_string("/proc/self/status").ok()?)
}

fn memory_from(status: &str) -> Option<serde_json::Value> {
    let kb = |name: &str| status.lines().find_map(|l| l.strip_prefix(name)?.trim().strip_suffix(" kB")?.parse::<u64>().ok());
    let num = |name: &str| status.lines().find_map(|l| l.strip_prefix(name)?.trim().parse::<u64>().ok());
    let mut map = serde_json::Map::new();
    map.insert("resident".into(), json!(kb("VmRSS:")?));
    map.insert("peak".into(), json!(kb("VmHWM:")?));
    if let Some(v) = kb("RssAnon:") { map.insert("anon".into(), json!(v)); }
    if let Some(v) = kb("RssFile:") { map.insert("file".into(), json!(v)); }
    if let Some(v) = kb("VmSwap:") { map.insert("swap".into(), json!(v)); }
    if let Some(v) = num("Threads:") { map.insert("threads".into(), json!(v)); }
    Some(Value::Object(map))
}

fn open_fds() -> Option<usize> {
    Some(std::fs::read_dir("/proc/self/fd").ok()?.count())
}

fn level_rank(level: &str) -> u8 {
    match level.to_ascii_uppercase().as_str() {
        "ERROR" => 0,
        "WARN" => 1,
        "INFO" => 2,
        "DEBUG" => 3,
        _ => 4,
    }
}

fn contains(haystack: &str, needle: Option<&String>) -> bool {
    needle.is_none_or(|n| haystack.to_lowercase().contains(&n.to_lowercase()))
}

fn json_text(value: impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string(&value).map_err(|e| e.to_string())
}

fn line(log: &Log) -> String {
    let span = log.span.as_deref().map(|s| format!(" [{s}]")).unwrap_or_default();
    let trace = log.trace.map(|t| format!(" trace={t}")).unwrap_or_default();
    format!("{} {} {}{span} {}{trace}", log.at, log.level, log.target, log.message)
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct LogsArgs {
    /// Lowest level to include: error, warn, info or debug. Default info.
    level: Option<String>,
    /// Case-insensitive text the line, its target or span must contain.
    contains: Option<String>,
    /// Only the last N minutes. Default 60.
    minutes: Option<u64>,
    /// Newest N lines. Default 100.
    limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct TimingArgs {
    /// Span name: command, phase, history, ingest, request (Discord REST), http, http_body, render, quota_wait, db, db_pool. Default all.
    name: Option<String>,
    /// Case-insensitive part of the label: command name, route or query summary.
    label: Option<String>,
    /// Only the last N minutes. Default 60.
    minutes: Option<u64>,
    /// At most N groups. Default 40.
    limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct DbStatsArgs {
    /// Also count dictionary rows in artists, albums, tracks and track_credits not referenced by active user counters (heavier scan). Default false.
    include_orphans: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct SpanArgs {
    /// Span name, as in `timings`.
    name: Option<String>,
    /// Case-insensitive part of the label.
    label: Option<String>,
    /// Only spans that took at least this long.
    min_ms: Option<f64>,
    /// Only spans with a warning or error logged inside.
    errors_only: Option<bool>,
    /// Only the last N minutes. Default 60.
    minutes: Option<u64>,
    /// "slowest" (default) or "recent".
    sort: Option<String>,
    /// At most N spans. Default 20.
    limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct TraceArgs {
    /// The trace id: a root span's `id`, or `trace` from a span or log line.
    trace: u64,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct CardArgs {
    /// Discord channel id, as a string.
    channel_id: String,
    /// A Discord embed object; it is drawn as the bot's card (Components V2), like a command reply.
    embed: Option<Value>,
    /// Raw Components V2 array, sent as it is (instead of `embed`).
    components: Option<Value>,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct CommandArgs {
    /// Discord channel id, as a string.
    channel_id: String,
    /// A text command without the prefix, e.g. "np", "w Radiohead", "chart 3x3 weekly".
    command: String,
}

#[tool_router(server_handler)]
impl Dev {
    #[tool(description = "Bot status: uptime, version, servers, gateway shards with heartbeat latency, gateway event counts, telemetry buffer use and snapshot stats, detailed memory/fd stats, contention and roster queue stats, and warnings/errors in the last hour.")]
    async fn status(&self) -> Result<String, String> {
        let r = recorder();
        let hour = since(Some(60));
        let recent = r.logs(|l| l.at >= hour && level_rank(&l.level) <= 1, usize::MAX);
        json_text(json!({
            "version": env!("CARGO_PKG_VERSION"),
            "uptime_secs": r.uptime().as_secs(),
            "servers": self.bot.guild_names.read().unwrap().len(),
            "chart_slots_free": self.bot.chart_slots.available_permits(),
            "contention": {
                "chart_slots": self.bot.chart_slot_waits.stats(self.bot.chart_slots.available_permits()),
                "ingest_heavy": self.bot.ingest.heavy_stats(),
                "roster": self.bot.roster_gate.lock().unwrap().stats(),
            },
            "db_pool": self.bot.db().pool_stats(),
            "shards": r.shards(),
            "gateway_events": r.gateway_events(),
            "buffered": r.buffer_stats(),
            "memory_kb": memory_kb(),
            "open_fds": open_fds(),
            "last_hour": {
                "errors": recent.iter().filter(|l| l.level == "ERROR").count(),
                "warnings": recent.iter().filter(|l| l.level == "WARN").count(),
            },
        }))
    }

    #[tool(description = "Recent log lines (oldest first), with the span and trace each was written in. Discord ids and command text are never logged.")]
    async fn logs(&self, Parameters(a): Parameters<LogsArgs>) -> Result<String, String> {
        let max = level_rank(a.level.as_deref().unwrap_or("info"));
        let from = since(a.minutes);
        let logs = recorder().logs(
            |l| l.at >= from && level_rank(&l.level) <= max
                && contains(&format!("{} {} {}", l.message, l.target, l.span.as_deref().unwrap_or_default()), a.contains.as_ref()),
            a.limit.unwrap_or(100),
        );
        Ok(if logs.is_empty() { "no matching log lines".into() } else { logs.iter().map(line).collect::<Vec<_>>().join("\n") })
    }

    #[tool(description = "Duration percentiles (p50/p95/p99/max in ms), counts and error counts per span name and label: commands, Discord REST routes, outside HTTP routes, database queries. Sorted by total time.")]
    async fn timings(&self, Parameters(a): Parameters<TimingArgs>) -> Result<String, String> {
        let from = since(a.minutes);
        let mut rows = recorder().timings(|s| keep(s, from, a.name.as_ref(), a.label.as_ref()));
        rows.truncate(a.limit.unwrap_or(40));
        json_text(rows)
    }

    #[tool(description = "Individual spans, slowest or most recent first. Use a result's `trace` with the `trace` tool to see what happened inside it.")]
    async fn spans(&self, Parameters(a): Parameters<SpanArgs>) -> Result<String, String> {
        let from = since(a.minutes);
        let keep = |s: &SpanRecord| {
            keep(s, from, a.name.as_ref(), a.label.as_ref())
                && s.ms >= a.min_ms.unwrap_or(0.0)
                && (!a.errors_only.unwrap_or(false) || s.error)
        };
        json_text(recorder().top_spans(keep, a.sort.as_deref() != Some("recent"), a.limit.unwrap_or(20)))
    }

    #[tool(description = "One trace as a tree: every span with its start offset from the root in ms, and the log lines written inside it. Shows where a slow or failed command spent its time.")]
    async fn trace(&self, Parameters(a): Parameters<TraceArgs>) -> Result<String, String> {
        let mut spans = recorder().spans(|s| s.trace == a.trace);
        if spans.is_empty() {
            return Err(format!("no spans for trace {} (still running, or dropped from the buffer)", a.trace));
        }
        spans.sort_by_key(|s| s.at);
        let start = spans.iter().find(|s| s.id == a.trace).unwrap_or(&spans[0]).at;
        let rows: Vec<Value> = spans.iter().map(|s| json!({
            "id": s.id,
            "parent": s.parent,
            "offset_ms": ((s.at - start).as_secs_f64() * 1000.0).round(),
            "ms": (s.ms * 10.0).round() / 10.0,
            "name": s.name,
            "label": s.label,
            "fields": s.fields,
            "error": s.error,
        })).collect();
        let logs: Vec<String> = recorder().logs(|l| l.trace == Some(a.trace), usize::MAX).iter().map(line).collect();
        json_text(json!({ "spans": rows, "logs": logs }))
    }

    #[tool(description = "PostgreSQL storage and query-performance stats: PgPool state and acquire latency, database/table/index/TOAST sizes, dead tuples and autovacuum, seq vs index scans, buffer cache hit ratios, history chunk size/format/tail distribution, WAL/checkpointer/activity lock summary, optional orphan dictionary counts, and top pg_stat_statements queries.")]
    async fn db_stats(&self, Parameters(a): Parameters<DbStatsArgs>) -> Result<String, String> {
        let stats = self.bot.db().db_stats(a.include_orphans.unwrap_or(false)).await.map_err(|e| format!("{e:#}"))?;
        json_text(stats)
    }

    #[tool(description = "In-memory cache utilization (hits, misses, hit rate, entries, byte budgets), CoverCache raw vs decoded tile breakdown, and ListenBrainz/MusicBrainz quota wait and retry counters.")]
    async fn cache_stats(&self) -> Result<String, String> {
        let (suggest, profiles, reads) = tokio::join!(
            self.bot.suggest_cache.stats(),
            self.bot.ingest.lb.profiles_cache_stats(),
            self.bot.ingest.lb.read_cache_stats(),
        );
        json_text(json!({
            "caches": {
                "art": self.bot.art_cache.stats(),
                "links": self.bot.links_cache.stats(),
                "np_overflow": self.bot.np_overflow_cache.stats(),
                "popularity": self.bot.popularity_cache.stats(),
                "server_top": self.bot.server_top_cache.stats(),
                "chart": self.bot.chart_cache.stats(),
                "suggest": suggest,
                "profiles": profiles,
                "listenbrainz": reads,
                "ingest_recent": self.bot.ingest.recent_cache_stats(),
                "font_fallbacks": crate::draw::fallback_cache_stats(),
            },
            "quota": self.bot.ingest.lb.quota_stats(),
        }))
    }

    #[tool(description = "Post a card to a Discord channel to see how it renders: an embed drawn the way the bot draws its replies, or a raw Components V2 array.")]
    async fn send_card(&self, Parameters(a): Parameters<CardArgs>) -> Result<String, String> {
        let channel = channel(&a.channel_id)?;
        let components: Vec<Component> = match (a.embed, a.components) {
            (Some(mut embed), None) => {
                if let Some(o) = embed.as_object_mut() {
                    o.entry("type").or_insert("rich".into());
                    o.entry("color").or_insert(crate::bot::COLOR.into());
                }
                let embed: Embed = serde_json::from_value(embed).map_err(|e| format!("embed: {e}"))?;
                crate::card::card(&embed, &[])
            }
            (None, Some(components)) => serde_json::from_value(components).map_err(|e| format!("components: {e}"))?,
            _ => return Err("give exactly one of `embed` or `components`".into()),
        };
        let message = crate::card::send::<twilight_model::channel::Message>(
            &self.bot.http,
            self.bot.http.create_message(channel).flags(crate::card::V2).components(&components),
        )
        .await
            .map_err(|e| format!("Discord: {e}"))?.model().await.map_err(|e| e.to_string())?;
        Ok(format!("posted message {}", message.id))
    }

    #[tool(description = "Run a text command as the bot owner and post the reply in a Discord channel. Commands that change the owner's account or settings are refused. Returns the duration and the trace id.")]
    async fn run_command(&self, Parameters(a): Parameters<CommandArgs>) -> Result<String, String> {
        let channel = channel(&a.channel_id)?;
        let started = std::time::Instant::now();
        let trace = self.bot.run_as_owner(channel, &a.command).await.map_err(|e| format!("{e:#}"))?;
        json_text(json!({ "ms": started.elapsed().as_millis(), "trace": trace }))
    }
}

fn keep(s: &SpanRecord, from: Timestamp, name: Option<&String>, label: Option<&String>) -> bool {
    s.at >= from && name.is_none_or(|n| &s.name == n) && contains(&s.label, label)
}

fn channel(id: &str) -> Result<Id<twilight_model::id::marker::ChannelMarker>, String> {
    id.trim().parse::<u64>().ok().and_then(Id::new_checked).ok_or_else(|| format!("bad channel id {id:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_comes_from_proc_status() {
        let status = "Name:\tlbbot\nVmHWM:\t  188304 kB\nVmRSS:\t    5488 kB\nRssAnon:\t  3200 kB\nRssFile:\t  2288 kB\nVmSwap:\t     0 kB\nThreads:\t5\n";
        assert_eq!(memory_from(status), Some(json!({
            "resident": 5488,
            "peak": 188304,
            "anon": 3200,
            "file": 2288,
            "swap": 0,
            "threads": 5,
        })));
        assert_eq!(memory_from("Name:\tlbbot\n"), None);
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn owner_commands_that_change_the_account_are_refused() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let mut bot = crate::meta::tests::bot(db, crate::lb::Lb::new(String::new()));
        bot.owner = Some(1);
        // Refused before any Discord call, so the test bot's empty token never matters.
        for command in ["remove confirm", "privacy", "login", "featured block", "timezone Istanbul"] {
            let error = bot.run_as_owner(Id::new(1), command).await.expect_err(command).to_string();
            assert!(error.contains("changes the owner's account"), "{command}: {error}");
        }
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn needs_the_token_and_lists_tools() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let bot = Arc::new(crate::meta::tests::bot(db, crate::lb::Lb::new(String::new())));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let endpoint = format!("http://{}/mcp", listener.local_addr()?);
        let token = "t".repeat(MIN_TOKEN_LEN);
        tokio::spawn(serve(listener, bot, token.clone(), vec!["mcp.test".into()]));
        let http = reqwest::Client::new();
        let post = |body: Value, auth: Option<&str>| {
            let mut req = http.post(&endpoint).header("accept", "application/json, text/event-stream").json(&body);
            if let Some(t) = auth {
                req = req.bearer_auth(t);
            }
            req.send()
        };
        let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}});
        assert_eq!(post(init.clone(), None).await?.status(), 401);
        assert_eq!(post(init.clone(), Some("wrong")).await?.status(), 401);
        let with_host = |host: &'static str| http.post(&endpoint).header("host", host).header("accept", "application/json, text/event-stream")
            .bearer_auth(&token).json(&init).send();
        assert_eq!(with_host("evil.test:80").await?.status(), 403, "a Host outside the list is refused");
        assert!(with_host("mcp.test:8787").await?.status().is_success(), "a listed Host is accepted on any port");
        let resp = post(init, Some(&token)).await?;
        assert!(resp.status().is_success());
        let session = resp.headers().get("mcp-session-id").map(|v| v.to_str().unwrap().to_owned());
        let mut list = http.post(&endpoint).header("accept", "application/json, text/event-stream").bearer_auth(&token)
            .json(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        if let Some(s) = &session {
            list = list.header("mcp-session-id", s);
        }
        list.send().await?;
        let mut list = http.post(&endpoint).header("accept", "application/json, text/event-stream").bearer_auth(&token)
            .json(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
        if let Some(s) = &session {
            list = list.header("mcp-session-id", s);
        }
        let body = list.send().await?.text().await?;
        for tool in ["status", "logs", "timings", "spans", "trace", "db_stats", "cache_stats", "send_card", "run_command"] {
            assert!(body.contains(&format!("\"name\":\"{tool}\"")), "{tool} missing from {body}");
        }
        Ok(())
    }
}
