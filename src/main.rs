mod art;
mod bot;
mod card;
mod chart;
mod covers;
mod creative;
mod crypto;
mod db;
mod draw;
mod explore;
mod featured;
mod fun;
mod graph;
mod hist;
mod iceberg;
mod history;
mod ingest;
mod lb;
mod mcp;
mod meta;
mod platforms;
mod roster;
mod names;
mod social;
mod stats;
mod suggest;
mod telemetry;
mod tz;
mod warm;

use std::{env, sync::Arc};

use anyhow::{Context, Result};
use futures_util::StreamExt as _;
use twilight_gateway::{ConfigBuilder, EventTypeFlags, Intents, Shard, ShardId};
use tracing_subscriber::{EnvFilter, Layer as _, layer::SubscriberExt as _, util::SubscriberInitExt as _};
use twilight_model::gateway::{
    payload::outgoing::{UpdatePresence, update_presence::UpdatePresencePayload},
    presence::{Activity, ActivityType, Status},
};

fn var(name: &str) -> Result<String> {
    env::var(name).with_context(|| format!("{name} is not set"))
}

#[tokio::main]
async fn main() -> Result<()> {
    // Where the MCP server's logs and timings survive restarts; unset keeps them in memory only.
    let telemetry_file = env::var_os("TELEMETRY_FILE").map(std::path::PathBuf::from);
    // Before the subscriber starts, so this run's span ids follow the saved ones.
    let loaded = telemetry_file.as_deref().map(telemetry::load);
    // RUST_LOG picks what goes to stdout; telemetry keeps its own fixed set for the MCP server.
    tracing_subscriber::registry()
        .with(stdout_layer(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()), std::io::stdout))
        .with(telemetry::layer().with_filter(EnvFilter::new(telemetry::FILTER)))
        .init();
    if let Some(Err(e)) = loaded {
        tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "couldn't load saved telemetry");
    }
    tokio::spawn(telemetry_loop(telemetry_file.clone()));
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    let token = var("DISCORD_TOKEN")?;
    let enc_key = env::var("TOKEN_ENC_KEY").ok();
    let crypto = Arc::new(crypto::Crypto::from_base64_with_enc_key(&var("TOKEN_KEY")?, enc_key.as_deref())?);
    let fonts = tokio::task::spawn_blocking(draw::fonts);
    let db = db::connect(&var("DATABASE_URL")?, crypto).await?;
    let lb = lb::Lb::new(var("LB_TOKEN")?);
    // Card images need a valid token for LB's metadata endpoints; fail at startup rather than on every card.
    // An LB outage shouldn't keep the bot down: WhoKnows works from the database.
    match lb.validate_token(&var("LB_TOKEN")?).await {
        Ok(Some(_)) => {}
        Ok(None) => anyhow::bail!("LB_TOKEN is not a valid ListenBrainz token"),
        Err(e) => tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "couldn't check LB_TOKEN, ListenBrainz may be down"),
    }
    let ingest = ingest::Ingest::new(db.clone(), lb);
    for id in db.leftover_tokens().await? {
        db.drop_unkept_token(id).await?;
    }
    // Resume any pending history imports using their saved export IDs, most of them at their owner's next command.
    for id in db.unindexed_users().await? {
        ingest.spawn_index(id);
    }

    // Replies echo what users type and show text displays, which ping like message text: no mention pings anyone.
    let none = twilight_model::channel::message::AllowedMentions::default();
    let http = Arc::new(twilight_http::Client::builder().token(token.clone()).default_allowed_mentions(none).build());
    let app = http.current_user_application().await?.model().await?;
    let app_id = app.id;
    // For a team app, `owner` is a placeholder user; the team owner is the real one.
    let owner = app.team.map(|t| t.owner_user_id).or(app.owner.map(|u| u.id)).map(|id| id.get() as i64);
    let user_install = app.integration_types_config.as_ref().is_some_and(|c| c.user.is_some());
    let registered_commands = http.interaction(app_id).set_global_commands(&bot::slash_commands(user_install)).await?.model().await?;
    let slash_ids: std::collections::HashMap<String, u64> = registered_commands
        .into_iter()
        .filter_map(|c| c.id.map(|id| (c.name, id.get())))
        .collect();
    // Kept in the code so every deployment shows the same profile text; edits in the Developer Portal are overwritten.
    if let Err(e) = http.update_current_user_application().description(DESCRIPTION).await {
        tracing::warn!(error = %crate::bot::redacted(&e), "couldn't set the app description");
    }

    let platform_emojis = platforms::sync_application_emojis(&http, app_id).await;
    let featured = Arc::new(featured::Featured::default());
    tokio::spawn(featured::run(featured.clone(), http.clone(), ingest.clone()));
    tokio::spawn(ingest::refresh_loop(ingest.clone()));

    let bot = Arc::new_cyclic(|me| bot::Bot {
        me: me.clone(),
        http: http.clone(),
        app_id,
        ingest,
        prefixes: Default::default(),
        guild_names: Default::default(),
        art_cache: Default::default(),
        links_cache: Default::default(),
        np_overflow_cache: Default::default(),
        platform_emojis,
        popularity_cache: Default::default(),
        server_top_cache: crate::art::TtlCache::with_ttl(64, std::time::Duration::from_secs(60)),
        featured,
        owner,
        chart_uses: Default::default(),
        suggest_cache: Default::default(),
        members: Default::default(),
        chart_cache: Default::default(),
        chart_slots: tokio::sync::Semaphore::new(2),
        chart_slot_waits: Default::default(),
        roster_gate: Default::default(),
        index_notifications: Default::default(),
        slash_ids: std::sync::RwLock::new(slash_ids),
    });

    // Empty counts as unset: docker-compose always passes the variable.
    if let Some(token) = env::var("MCP_TOKEN").ok().filter(|t| !t.is_empty()) {
        anyhow::ensure!(token.len() >= mcp::MIN_TOKEN_LEN, "MCP_TOKEN must be at least {} characters", mcp::MIN_TOKEN_LEN);
        let addr = env::var("MCP_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into());
        let listener = tokio::net::TcpListener::bind(&addr).await.with_context(|| format!("MCP_ADDR {addr}"))?;
        let hosts: Vec<String> = env::var("MCP_ALLOWED_HOSTS").unwrap_or_default()
            .split(',').map(str::trim).filter(|h| !h.is_empty()).map(str::to_owned).collect();
        tracing::info!(%addr, ?hosts, "MCP server listening");
        let bot = bot.clone();
        tokio::spawn(async move {
            if let Err(e) = mcp::serve(listener, bot, token, hosts).await {
                tracing::error!(error = %crate::bot::redacted(e.as_ref()), "MCP server failed");
            }
        });
    }

    let intents = gateway_intents();
    let total = http.gateway().authed().await?.model().await?.shards;
    // Also given at login, so a shard that reconnects shows a status before the next count.
    let presence = UpdatePresencePayload::new(vec![status("/np · LBbot".into())], false, None, Status::Online)?;
    let config = ConfigBuilder::new(token, intents).presence(presence).build();
    fonts.await.context("loading chart fonts")?;
    let shards: Vec<Shard> = (0..total).map(|i| Shard::with_config(ShardId::new(i, total), config.clone())).collect();
    tokio::spawn(presence_loop(shards.iter().map(Shard::sender).collect(), bot.clone()));
    tokio::spawn(warm::run(bot.clone()));
    let mut tasks = tokio::task::JoinSet::new();
    for shard in shards {
        tasks.spawn(run_shard(shard, bot.clone()));
    }
    tracing::info!(shards = tasks.len(), "running");
    #[cfg(unix)]
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    #[cfg(not(unix))]
    let terminate = std::future::pending::<Option<()>>();
    let result = tokio::select! {
        signal = tokio::signal::ctrl_c() => signal.map_err(Into::into),
        _ = async {
            #[cfg(unix)]
            { terminate.recv().await; }
            #[cfg(not(unix))]
            let _ = terminate.await;
        } => Ok(()),
        // A closure, so a failing shard's error still reaches the telemetry save below.
        task = tasks.join_next() => (|| -> Result<()> {
            task.context("no Discord gateway shards")???;
            anyhow::bail!("Discord gateway shard stopped")
        })(),
    };
    if let Some(path) = telemetry_file
        && let Err(e) = telemetry::save(&path)
    {
        tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "couldn't save telemetry");
    }
    result
}

/// Log lines for stdout. twilight's REST spans and rate limiter events carry the raw request path, which for
/// interaction replies holds a live token: every `path` field prints as its route, with ids and tokens replaced, as
/// telemetry stores it. Nothing is filtered out, so RUST_LOG directives on those spans keep working.
fn stdout_layer<S, W>(filter: EnvFilter, writer: W) -> impl tracing_subscriber::Layer<S>
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
    W: for<'w> tracing_subscriber::fmt::MakeWriter<'w> + 'static,
{
    use tracing_subscriber::field::MakeExt as _;
    let fields = tracing_subscriber::fmt::format::debug_fn(|w, field, value| match field.name() {
        "message" => write!(w, "{value:?}"),
        "path" => write!(w, "path={}", telemetry::route(format!("{value:?}").trim_matches('"'))),
        name => write!(w, "{name}={value:?}"),
    })
    .delimited(" ");
    tracing_subscriber::fmt::layer().fmt_fields(fields).with_writer(writer).with_filter(filter)
}

/// Every 5 minutes: drops what is past the retention, then saves, so a crash loses at most that much (shutdown
/// saves the rest).
async fn telemetry_loop(path: Option<std::path::PathBuf>) {
    let mut every = tokio::time::interval(std::time::Duration::from_secs(300));
    every.tick().await;
    loop {
        every.tick().await;
        telemetry::prune();
        let Some(path) = path.clone() else { continue };
        match tokio::task::spawn_blocking(move || telemetry::save_if_dirty(&path)).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "couldn't save telemetry"),
            Err(e) => tracing::warn!(error = %crate::bot::redacted(&e), "telemetry save task failed"),
        }
    }
}

fn gateway_intents() -> Intents {
    Intents::GUILDS | Intents::GUILD_MEMBERS | Intents::GUILD_MESSAGES | Intents::DIRECT_MESSAGES | Intents::MESSAGE_CONTENT
}

const DESCRIPTION: &str = "Shows what you're listening to and who in your server listens to the same artist, album or track, from your ListenBrainz history. Start with /login.\n\nOpen source: https://github.com/zoltrons/lbbot";

/// fmbot-style status: "/np · LBbot · N servers · M users", refreshed every 10 minutes on every shard.
async fn presence_loop(senders: Vec<twilight_gateway::MessageSender>, bot: Arc<bot::Bot>) {
    // Let the shards connect and the GUILD_CREATE events arrive before the first count.
    tokio::time::sleep(std::time::Duration::from_secs(30)).await;
    loop {
        let servers = bot.guild_names.read().unwrap().len();
        let users = match bot.db().user_count().await {
            Ok(n) => format!(" · {}", bot::count(n, "user")),
            Err(e) => {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "user count");
                String::new()
            }
        };
        match UpdatePresence::new(vec![status(format!("/np · LBbot · {}{users}", bot::count(servers, "server")))], false, None, Status::Online) {
            Ok(presence) => senders.iter().for_each(|s| {
                let _ = s.command(&presence);
            }),
            Err(e) => tracing::warn!(error = %crate::bot::redacted(&e), "bad presence"),
        }
        bot.prune_suggestions().await;
        bot.prune_member_refreshes();
        tokio::time::sleep(std::time::Duration::from_secs(600)).await;
    }
}

fn status(text: String) -> Activity {
    Activity {
        application_id: None,
        assets: None,
        buttons: Vec::new(),
        created_at: None,
        details: None,
        details_url: None,
        emoji: None,
        flags: None,
        id: None,
        instance: None,
        kind: ActivityType::Custom,
        name: "Custom Status".into(),
        party: None,
        secrets: None,
        state: Some(text),
        state_url: None,
        timestamps: None,
        url: None,
        status_display_type: None,
    }
}

const ROSTER_WORKERS: usize = 4;
const ROSTER_QUEUE: usize = 128;
type RosterEvent = (twilight_gateway::Event, std::time::Instant, i64, tokio::sync::OwnedSemaphorePermit);

fn send_roster_event(
    bot: &bot::Bot, queues: &tokio::sync::mpsc::Sender<RosterEvent>, capacity: &Arc<tokio::sync::Semaphore>,
    event: twilight_gateway::Event, received: std::time::Instant, guild: i64,
) -> Result<()> {
    let mut gate = bot.roster_gate.lock().unwrap();
    if gate.coalescing(guild) {
        gate.record_coalesced();
        gate.recover_event(guild, &event, received);
        return Ok(());
    }
    let Ok(permit) = capacity.clone().try_acquire_owned() else {
        gate.record_overflow();
        gate.recover_event(guild, &event, received);
        return Ok(());
    };
    let invalidate = matches!(event, twilight_gateway::Event::GuildCreate(_) | twilight_gateway::Event::GuildDelete(_));
    queues.try_send((event, received, guild, permit)).context("Discord membership dispatcher stopped")?;
    gate.enqueue(guild, invalidate);
    Ok(())
}

async fn run_roster(
    bot: Arc<bot::Bot>, shard_id: ShardId, sender: twilight_gateway::MessageSender,
    mut events: tokio::sync::mpsc::Receiver<RosterEvent>,
) -> Result<()> {
    use std::collections::{HashSet, VecDeque};
    let mut waiting = VecDeque::<RosterEvent>::new();
    let mut active = HashSet::new();
    let mut jobs = tokio::task::JoinSet::new();
    let mut repairs = tokio::time::interval(std::time::Duration::from_secs(1));
    repairs.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut closed = false;
    let mut repair_due = false;
    loop {
        if !closed && repair_due && active.len() < ROSTER_WORKERS {
            repair_due = false;
            let repair = bot.roster_gate.lock().unwrap()
                .next_repair(shard_id.number(), shard_id.total(), &active);
            if let Some((guild, repair, cleanup)) = repair {
                active.insert(guild);
                let bot = bot.clone();
                let sender = sender.clone();
                jobs.spawn(async move {
                    bot.repair_roster(guild, repair, cleanup, &sender).await;
                    guild
                });
            }
        }
        // Run the oldest event whose guild has no event or repair in flight.
        while active.len() < ROSTER_WORKERS {
            let Some(index) = waiting.iter().position(|(_, _, guild, _)| !active.contains(guild)) else { break };
            let (event, received, guild, permit) = waiting.remove(index).unwrap();
            drop(permit);
            active.insert(guild);
            let bot = bot.clone();
            let sender = sender.clone();
            jobs.spawn(async move {
                bot.clone().handle(event, sender, received, None, std::collections::HashMap::new()).await;
                bot.roster_gate.lock().unwrap().complete(guild);
                guild
            });
        }
        if closed && jobs.is_empty() {
            return Ok(());
        }
        tokio::select! {
            event = events.recv(), if !closed => match event {
                Some(event) => waiting.push_back(event),
                None => closed = true,
            },
            job = jobs.join_next(), if !jobs.is_empty() => {
                let guild = job.expect("nonempty roster jobs").context("guild event worker failed")?;
                active.remove(&guild);
            }
            _ = repairs.tick(), if !closed && !repair_due => repair_due = true,
        }
    }
}

/// Discord's name for an event; the gateway's own messages have none, so they get one here.
fn gateway_event_label(kind: twilight_model::gateway::event::EventType) -> &'static str {
    use twilight_model::gateway::event::EventType;
    match kind {
        EventType::GatewayHeartbeatAck => "GATEWAY_HEARTBEAT_ACK",
        EventType::GatewayClose => "GATEWAY_CLOSE",
        EventType::GatewayReconnect => "GATEWAY_RECONNECT",
        EventType::GatewayInvalidateSession => "GATEWAY_INVALIDATE_SESSION",
        other => other.name().unwrap_or("OTHER"),
    }
}

async fn run_shard(mut shard: Shard, bot: Arc<bot::Bot>) -> Result<()> {
    let wanted = EventTypeFlags::READY
        | EventTypeFlags::GUILD_CREATE
        | EventTypeFlags::GUILD_DELETE
        | EventTypeFlags::GUILD_UPDATE
        | EventTypeFlags::MEMBER_CHUNK
        | EventTypeFlags::MEMBER_ADD
        | EventTypeFlags::MEMBER_REMOVE
        | EventTypeFlags::MEMBER_UPDATE
        | EventTypeFlags::MESSAGE_CREATE
        | EventTypeFlags::INTERACTION_CREATE
        | EventTypeFlags::GATEWAY_HEARTBEAT_ACK
        | EventTypeFlags::GATEWAY_RECONNECT
        | EventTypeFlags::GATEWAY_INVALIDATE_SESSION
        | EventTypeFlags::RESUMED;
    let (guild_events, ordered) = tokio::sync::mpsc::channel(ROSTER_QUEUE);
    let capacity = Arc::new(tokio::sync::Semaphore::new(ROSTER_QUEUE));
    let roster = run_roster(bot.clone(), shard.id(), shard.sender(), ordered);
    tokio::pin!(roster);
    loop {
        let raw = tokio::select! {
            raw = shard.next() => raw,
            result = &mut roster => return result,
        };
        let Some(raw) = raw else { break };
        let received = std::time::Instant::now();
        let (item, color_values) = match raw {
            Ok(twilight_gateway::Message::Close(frame)) => {
                (Ok(twilight_gateway::Event::GatewayClose(frame)), std::collections::HashMap::new())
            }
            Ok(twilight_gateway::Message::Text(json)) => {
                let colors = card::extract_color_picker_values(&json);
                let Some(parsed) = twilight_gateway::parse(json, wanted).transpose() else { continue };
                (parsed.map(Into::into), colors)
            }
            Err(e) => (Err(e), std::collections::HashMap::new()),
        };
        if let Ok(event) = &item {
            telemetry::gateway_event(gateway_event_label(event.kind()));
        }
        match item {
            Ok(twilight_gateway::Event::GatewayHeartbeatAck) => {
                telemetry::shard(&shard);
            }
            Ok(event @ (twilight_gateway::Event::GatewayClose(_) | twilight_gateway::Event::GatewayReconnect
                | twilight_gateway::Event::GatewayInvalidateSession(_) | twilight_gateway::Event::Resumed)) => {
                tracing::info!(shard = shard.id().number(), event = ?event.kind(), "gateway connection change");
                telemetry::shard(&shard);
            }
            Ok(twilight_gateway::Event::Ready(ready)) => {
                tracing::info!(shard = shard.id().number(), guilds = ready.guilds.len(), "shard ready");
                telemetry::shard(&shard);
                let live_guilds: std::collections::HashSet<i64> = ready.guilds.iter().map(|g| g.id.get() as i64).collect();
                if let Some(live) = bot.reconcile_ready(shard.id().number(), shard.id().total(), live_guilds, received) {
                    let bot = bot.clone();
                    tokio::spawn(async move {
                        if let Err(error) = bot.discard_offline_guilds(live).await {
                            tracing::warn!(error = %bot::redacted(error.as_ref()), "couldn't discard servers left while offline");
                        }
                    });
                }
            }
            Ok(event @ (twilight_gateway::Event::MessageCreate(_) | twilight_gateway::Event::InteractionCreate(_))) => {
                let login_guard = bot.reserve_login(&event);
                tokio::spawn(bot.clone().handle(event, shard.sender(), received, login_guard, color_values));
            }
            Ok(event) => {
                let member_id = match &event {
                    twilight_gateway::Event::MemberAdd(m) => Some(m.member.user.id.get() as i64),
                    twilight_gateway::Event::MemberUpdate(m) => Some(m.user.id.get() as i64),
                    twilight_gateway::Event::MemberRemove(m) => Some(m.user.id.get() as i64),
                    _ => None,
                };
                if let Some(user_id) = member_id
                    && !bot.db().is_registered(user_id)
                {
                    continue;
                }
                let Some(guild) = event.guild_id().map(|id| id.get() as i64) else { continue };
                send_roster_event(&bot, &guild_events, &capacity, event, received, guild)?;
            }
            Err(e) => {
                // Only the kind: a deserializing error carries the whole event, which can hold a /login token
                // (a modal submission) or a message's text.
                let kind = match e.kind() {
                    twilight_gateway::error::ReceiveMessageErrorType::Deserializing { .. } => "event could not be deserialized",
                    twilight_gateway::error::ReceiveMessageErrorType::Reconnect => "reconnect failed",
                    _ => "message could not be decompressed",
                };
                tracing::warn!(kind, "gateway error");
                telemetry::shard(&shard);
            }
        }
    }
    drop(guild_events);
    roster.await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stdout_logs_leave_out_tokens_in_rest_paths() {
        #[derive(Clone, Default)]
        struct Buffer(Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for Buffer {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let buffer = Buffer::default();
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::registry().with(stdout_layer(EnvFilter::new("debug"), move || writer.clone()));
        tracing::subscriber::with_default(subscriber, || {
            tracing::callsite::rebuild_interest_cache();
            // What twilight's rate limiter does when Discord answers 429 to an interaction follow-up.
            let _span = tracing::info_span!(target: "twilight_http_ratelimiting::actor", "response", method = "POST", path = format!("webhooks/1234567890/SENTINEL{}", "x".repeat(60))).entered();
            tracing::info!(target: "twilight_http_ratelimiting::actor", "exhausted");
            // At RUST_LOG=debug the rate limiter also logs the path as a field of its own.
            tracing::debug!(target: "twilight_http_ratelimiting::actor", path = format!("webhooks/1234567890/SENTINEL{}", "x".repeat(60)), "permitted");
        });
        let out = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert!(out.contains("exhausted"), "{out}");
        assert!(!out.contains("SENTINEL"), "{out}");
        assert!(out.contains("path=webhooks/{id}/{token}") && out.contains("permitted"), "{out}");
    }
    #[cfg(feature = "db-tests")]
    use std::time::{Duration, Instant};
    #[cfg(feature = "db-tests")]
    use twilight_model::{gateway::payload::incoming::GuildDelete, id::Id};

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn slow_roster_write_does_not_hold_another_guild() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = db::connect(&url, Arc::new(crypto::test_crypto())).await?;
        let bot = Arc::new(meta::tests::bot(db.clone(), lb::Lb::new(String::new())));
        let slow = 356;
        let fast = 357;
        for id in [slow, fast] {
            db.set_prefix(id, "!").await?;
            bot.guild_names.write().unwrap().insert(id, "Test guild".into());
        }

        let mut lock = db.0.begin().await?;
        sqlx::query("SELECT guild_hash FROM guilds WHERE guild_hash = $1 FOR UPDATE")
            .bind(db.1.id(slow)).execute(&mut *lock).await?;
        let shard = Shard::with_config(ShardId::new(0, 1), ConfigBuilder::new("test".into(), Intents::GUILDS).build());
        let (queue, ordered) = tokio::sync::mpsc::channel(ROSTER_QUEUE);
        let capacity = Arc::new(tokio::sync::Semaphore::new(ROSTER_QUEUE));
        let worker = tokio::spawn(run_roster(bot.clone(), shard.id(), shard.sender(), ordered));
        let send = |guild| {
            let event = twilight_gateway::Event::GuildDelete(GuildDelete { id: Id::new(guild as u64), unavailable: None });
            send_roster_event(&bot, &queue, &capacity, event, Instant::now(), guild)
        };
        send(slow)?;
        tokio::time::timeout(Duration::from_secs(2), async {
            while bot.guild_names.read().unwrap().contains_key(&slow) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }).await?;
        for _ in 0..33 {
            send(slow)?;
        }
        assert!(!bot.roster_gate.lock().unwrap().coalescing(slow));
        send(fast)?;
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                let waiting = bot.guild_names.read().unwrap().contains_key(&slow);
                if !waiting && db.prefix(fast).await?.is_none() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            anyhow::Ok(())
        }).await??;
        assert!(db.prefix(slow).await?.is_some(), "first worker is still blocked by the row lock");
        lock.commit().await?;
        drop(queue);
        worker.await??;
        assert!(db.prefix(slow).await?.is_none());
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn pending_repair_claims_the_next_free_worker() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = db::connect(&url, Arc::new(crypto::test_crypto())).await?;
        let bot = Arc::new(meta::tests::bot(db.clone(), lb::Lb::new(String::new())));
        let running = [370, 371, 372, 373];
        let queued = 374;
        let repair = 375;
        for guild in running.into_iter().chain([queued, repair]) {
            db.set_prefix(guild, "!").await?;
            bot.guild_names.write().unwrap().insert(guild, "Test guild".into());
        }
        let mut first = db.0.begin().await?;
        sqlx::query("SELECT guild_hash FROM guilds WHERE guild_hash = $1 FOR UPDATE")
            .bind(db.1.id(running[0])).execute(&mut *first).await?;
        let mut blocked = db.0.begin().await?;
        let ids: Vec<_> = running[1..].iter().copied().chain([queued]).map(|guild| db.1.id(guild)).collect();
        sqlx::query("SELECT guild_hash FROM guilds WHERE guild_hash = ANY($1) FOR UPDATE")
            .bind(ids).execute(&mut *blocked).await?;

        let shard = Shard::with_config(ShardId::new(0, 1), ConfigBuilder::new("test".into(), Intents::GUILDS).build());
        let (queue, ordered) = tokio::sync::mpsc::channel(ROSTER_QUEUE);
        let capacity = Arc::new(tokio::sync::Semaphore::new(ROSTER_QUEUE));
        let worker = tokio::spawn(run_roster(bot.clone(), shard.id(), shard.sender(), ordered));
        let leave = |guild| twilight_gateway::Event::GuildDelete(GuildDelete { id: Id::new(guild as u64), unavailable: None });
        for guild in running {
            send_roster_event(&bot, &queue, &capacity, leave(guild), Instant::now(), guild)?;
        }
        tokio::time::timeout(Duration::from_secs(2), async {
            while running.iter().any(|guild| bot.guild_names.read().unwrap().contains_key(guild)) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }).await?;
        send_roster_event(&bot, &queue, &capacity, leave(queued), Instant::now(), queued)?;
        bot.roster_gate.lock().unwrap().recover_event(repair, &leave(repair), Instant::now());
        // The repair tick arrives while all four slots are occupied.
        tokio::time::sleep(Duration::from_millis(1100)).await;
        first.commit().await?;
        tokio::time::timeout(Duration::from_secs(2), async {
            while db.prefix(repair).await?.is_some() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            anyhow::Ok(())
        }).await??;
        assert!(db.prefix(queued).await?.is_some(), "queued event's database row is still locked");
        blocked.commit().await?;
        drop(queue);
        worker.await??;
        Ok(())
    }

    #[test]
    fn gateway_intents_include_direct_messages() {
        let intents = gateway_intents();
        assert!(intents.contains(Intents::DIRECT_MESSAGES));
        assert!(intents.contains(Intents::GUILD_MESSAGES));
        assert!(intents.contains(Intents::MESSAGE_CONTENT));
    }
}
