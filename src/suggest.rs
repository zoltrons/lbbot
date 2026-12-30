//! Slash-command autocomplete: the user's own artists, albums and tracks by plays, and round play counts.

use std::{
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    time::{Duration, Instant},
};

use anyhow::Result;
use twilight_model::{
    application::{
        command::{CommandOptionChoice, CommandOptionChoiceValue},
        interaction::{
            Interaction,
            application_command::{CommandData, CommandDataOption, CommandOptionValue},
        },
    },
    http::interaction::{InteractionResponse, InteractionResponseData, InteractionResponseType},
};

use crate::{bot::Bot, db::Kind, stats};

/// Names kept per kind; suggestions come from these, filtered by what is typed.
const KEEP: usize = 1000;
/// Long enough for one command's keystrokes, short enough to show a new favorite soon.
const TTL: Duration = Duration::from_secs(600);
/// Discord's limit.
const MAX: usize = 25;

/// `(display_name, lowercased_name, plays)` so keystroke filtering never allocates.
type Suggestions = Vec<(String, String, u32)>;

/// One list per account and kind, shared across overlapping keystrokes (bounded, TTL + singleflight via moka).
/// `generation` prevents an in-flight load started before `forget_suggestions` from keeping stale data cached.
pub(crate) struct Cache {
    inner: moka::future::Cache<(i32, String, Kind), Arc<Suggestions>>,
    generation: AtomicU64,
    hits: AtomicU64,
    misses: AtomicU64,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            inner: moka::future::Cache::builder()
                .max_capacity(512)
                .time_to_live(TTL)
                .support_invalidation_closures()
                .build(),
            generation: AtomicU64::new(0),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        }
    }
}

impl Cache {
    pub(crate) async fn stats(&self) -> serde_json::Value {
        self.inner.run_pending_tasks().await;
        let hits = self.hits.load(Ordering::Relaxed);
        let misses = self.misses.load(Ordering::Relaxed);
        serde_json::json!({
            "entries": self.inner.entry_count(),
            "max_capacity": 512,
            "hits": hits,
            "misses": misses,
            "hit_rate": crate::telemetry::hit_rate(hits, misses),
        })
    }
}

/// The focused option and the others, from the command or its subcommand / subcommand group.
fn options(data: &CommandData) -> Vec<&CommandDataOption> {
    fn collect<'a>(opts: &'a [CommandDataOption], out: &mut Vec<&'a CommandDataOption>) {
        for o in opts {
            match &o.value {
                CommandOptionValue::SubCommand(sub) | CommandOptionValue::SubCommandGroup(sub) => collect(sub, out),
                _ => out.push(o),
            }
        }
    }
    let mut out = Vec::new();
    collect(&data.options, &mut out);
    out
}

/// First subcommand name if this interaction invoked a subcommand (e.g. `plays artist`).
fn subcommand_name(data: &CommandData) -> Option<&str> {
    data.options.iter().find_map(|o| match &o.value {
        CommandOptionValue::SubCommand(_) => Some(o.name.as_str()),
        CommandOptionValue::SubCommandGroup(sub) => sub.iter().find_map(|s| match &s.value {
            CommandOptionValue::SubCommand(_) => Some(s.name.as_str()),
            _ => None,
        }),
        _ => None,
    })
}

/// What a `query` names: the `type` option, else the subcommand, else the command (`wkalbum`, `gwktrack`, `album`, `track`…).
fn query_kind(command: &str, sub: Option<&str>, kind: Option<&str>) -> Kind {
    match kind.or(sub) {
        Some("album" | "albums") => Kind::Album,
        Some("track" | "tracks") => Kind::Track,
        Some("artist" | "artists") => Kind::Artist,
        Some(_) => Kind::Artist,
        None if command.ends_with("album") || matches!(command, "albumplays" | "albumtracks" | "cover") => Kind::Album,
        None if command.ends_with("track") || command == "trackplays" || command == "plays" => Kind::Track,
        None => Kind::Artist,
    }
}

/// Years from `this_year` down to 1970, filtered by what was typed.
fn years(this_year: i64, typed: &str) -> Vec<CommandOptionChoice> {
    let typed = typed.trim();
    (1970..=this_year)
        .rev()
        .filter(|y| typed.is_empty() || y.to_string().contains(typed))
        .take(MAX)
        .map(|y| choice(y.to_string(), CommandOptionChoiceValue::Integer(y)))
        .collect()
}

/// Names containing `typed`, case ignored, most played first.
fn names(list: &[(String, String, u32)], typed: &str) -> Vec<CommandOptionChoice> {
    let typed = typed.trim().to_lowercase();
    list.iter()
        .filter(|(n, lower, _)| n.chars().count() <= 100 && lower.contains(&typed))
        .take(MAX)
        .map(|(n, _, plays)| {
            let label = format!(" · {plays} plays");
            let keep = 100 - label.chars().count();
            let shown: String = if n.chars().count() > keep { n.chars().take(keep - 1).chain(['…']).collect() } else { n.clone() };
            choice(format!("{shown}{label}"), CommandOptionChoiceValue::String(n.clone()))
        })
        .collect()
}

fn choice(name: String, value: CommandOptionChoiceValue) -> CommandOptionChoice {
    CommandOptionChoice { name, name_localizations: None, value }
}

/// What was typed if it is a number, then `numbers` that start with it.
fn numbers(numbers: impl IntoIterator<Item = i64>, typed: &str) -> Vec<CommandOptionChoice> {
    let typed = typed.trim().replace([',', '.'], "");
    let first: Option<i64> = typed.parse().ok().filter(|n| (1..=(1i64 << 53) - 1).contains(n));
    let rest = numbers.into_iter().filter(|n| n.to_string().starts_with(&typed) && Some(*n) != first);
    let out: Vec<i64> = first.into_iter().chain(rest).collect();
    out.into_iter().take(MAX).map(|n| choice(format!("{n}"), CommandOptionChoiceValue::Integer(n))).collect()
}

/// The next round play counts after `n`.
fn goals(n: i64, small: bool) -> Vec<i64> {
    std::iter::successors(Some(stats::next_goal(n, small)), |&g| Some(stats::next_goal(g, small))).take(10).collect()
}

/// Round listen numbers up to `total`, highest first: 1, 10, 100, 1000, 5000, then every 10,000.
fn milestones(total: i64) -> Vec<i64> {
    let mut v: Vec<i64> = [1, 10, 100, 1000, 5000].into_iter().chain((1..).map(|k| k * 10_000)).take_while(|&m| m <= total).collect();
    v.reverse();
    v
}

impl Bot {
    pub(crate) async fn autocomplete(&self, i: &Interaction, data: &CommandData, received: Instant) -> Result<()> {
        // Autocomplete cannot be deferred; leave time for Discord's HTTP response.
        let deadline = tokio::time::Instant::from_std(received + Duration::from_secs(2));
        let choices = match tokio::time::timeout_at(deadline, self.choices(i, data)).await {
            Ok(Ok(choices)) => choices,
            Ok(Err(e)) => {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "autocomplete failed");
                Vec::new()
            }
            Err(_) => Vec::new(),
        };
        let resp = InteractionResponse {
            kind: InteractionResponseType::ApplicationCommandAutocompleteResult,
            data: Some(InteractionResponseData { choices: Some(choices), ..Default::default() }),
        };
        if let Err(e) = self.http.interaction(self.app_id).create_response(i.id, &i.token, &resp).await {
            tracing::debug!(error = %crate::bot::redacted(&e), "autocomplete answer not delivered");
        }
        Ok(())
    }

    async fn choices(&self, i: &Interaction, data: &CommandData) -> Result<Vec<CommandOptionChoice>> {
        let opts = options(data);
        let Some((field, typed)) = opts.iter().find_map(|o| match &o.value {
            CommandOptionValue::Focused(typed, _) => Some((o.name.as_str(), typed.as_str())),
            _ => None,
        }) else {
            return Ok(Vec::new());
        };
        let string = |name: &str| {
            opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
                CommandOptionValue::String(s) => Some(s.as_str()),
                _ => None,
            })
        };
        if data.name == "timezone" {
            // Matches of what was typed, else the zones of the user's language.
            let locales: Vec<&str> = [i.locale.as_deref(), i.guild_locale.as_deref()].into_iter().flatten().collect();
            return Ok(crate::tz::suggest(typed, &locales)
                .into_iter()
                .map(|zone| choice(crate::tz::label(&zone), CommandOptionChoiceValue::String(zone)))
                .collect());
        }
        if field == "year" {
            let this_year = stats::civil(crate::hist::now().div_euclid(stats::DAY)).0;
            return Ok(years(this_year, typed));
        }
        let Some(discord) = i.author().map(|u| u.id.get() as i64) else { return Ok(Vec::new()) };
        if !self.db().is_registered(discord) {
            return Ok(Vec::new());
        }
        let Some(user) = self.db().user_by_discord(discord).await? else { return Ok(Vec::new()) };
        let command = data.name.as_str();
        let sub = subcommand_name(data);
        let stored = i64::from(user.listens);
        if field == "number" {
            return Ok(numbers(milestones(stored), typed));
        }
        if field == "goal" && command != "artistpace" {
            return Ok(numbers(goals(stored, false), typed));
        }
        let kind = match field {
            "query" => query_kind(command, sub, string("type")),
            "artist" | "goal" => Kind::Artist,
            _ => return Ok(Vec::new()),
        };
        let s = self.suggestions(&user, kind).await?;
        Ok(match field {
            "query" | "artist" => names(&s, typed),
            "goal" => {
                let artist = string("artist").map(str::to_lowercase);
                let plays = s.iter().find(|(_, lower, _)| artist.as_deref() == Some(lower.as_str())).map_or(0, |(_, _, p)| i64::from(*p));
                numbers(goals(plays, true), typed)
            }
            _ => Vec::new(),
        })
    }

    /// Runs pending TTL evictions so expired lists leave memory without new autocompletes.
    pub(crate) async fn prune_suggestions(&self) {
        self.suggest_cache.inner.run_pending_tasks().await;
    }

    /// Drops a user's lists, for `/remove` and a new `/login`.
    pub(crate) fn forget_suggestions(&self, user_id: i32) {
        self.suggest_cache.generation.fetch_add(1, Ordering::AcqRel);
        self.suggest_cache
            .inner
            .invalidate_entries_if(move |(id, _, _), _| *id == user_id)
            .expect("invalidation closures enabled");
    }

    /// The registered user's suggestions, built at most once per `TTL` even while keystrokes overlap.
    async fn suggestions(&self, user: &crate::db::User, kind: Kind) -> Result<Arc<Suggestions>> {
        let key = (user.id, user.lb_name.to_lowercase(), kind);
        let gen_before = self.suggest_cache.generation.load(Ordering::Acquire);
        let mut missed = false;
        let res = self
            .suggest_cache
            .inner
            .try_get_with(key.clone(), async {
                missed = true;
                let rows = self.db().top_names(user, kind, KEEP as i64).await?;
                let list = rows.into_iter().map(|(n, p)| {
                    let lower = n.to_lowercase();
                    (n, lower, p)
                }).collect();
                anyhow::Ok(Arc::new(list))
            })
            .await;
        if missed {
            self.suggest_cache.misses.fetch_add(1, Ordering::Relaxed);
        } else if res.is_ok() {
            self.suggest_cache.hits.fetch_add(1, Ordering::Relaxed);
        }
        let out = res.map_err(|e| anyhow::anyhow!("{e}"))?;
        if self.suggest_cache.generation.load(Ordering::Acquire) != gen_before {
            self.suggest_cache.inner.invalidate(&key).await;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn autocomplete_answers_before_deadline_when_database_is_busy() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let mut held = Vec::new();
        for _ in 0..8 { held.push(db.0.acquire().await?); }
        let (addr, server) = crate::lb::tests::fake_lb(&[(204, 10, "")]).await;
        let mut bot = crate::meta::tests::bot(db, crate::lb::Lb::new(String::new()));
        bot.http = Arc::new(twilight_http::Client::builder().proxy(addr.to_string(), true).build());
        let interaction: Interaction = serde_json::from_value(serde_json::json!({
            "id": "1", "application_id": "1", "type": 4, "token": "fixture",
            "attachment_size_limit": 0, "authorizing_integration_owners": {}, "entitlements": [],
            "data": {"id": "3", "name": "wk", "type": 1,
                "options": [{"name": "query", "type": 3, "value": "test", "focused": true}]},
            "user": {"id": "4", "username": "tester", "discriminator": "0"}
        }))?;
        let Some(twilight_model::application::interaction::InteractionData::ApplicationCommand(data)) = &interaction.data else { panic!("command data") };
        // Most of the response budget has already elapsed before this handler starts.
        tokio::time::timeout(Duration::from_millis(900), bot.autocomplete(&interaction, data, Instant::now() - Duration::from_millis(1900))).await??;
        drop(held);
        assert!(server.await?[0].1.contains("interactions/1/fixture/callback"));
        Ok(())
    }

    #[test]
    fn library_commands_suggest_the_subject_not_the_result_type() {
        for command in ["artisttracks", "artistalbums"] {
            assert_eq!(query_kind(command, None, None), Kind::Artist);
        }
        for command in ["albumtracks", "cover"] {
            assert_eq!(query_kind(command, None, None), Kind::Album);
        }
    }

    #[test]
    fn suggestion_lists() {
        assert_eq!(milestones(25_000), [20_000, 10_000, 5000, 1000, 100, 10, 1]);
        assert_eq!(goals(1234, false)[..2], [2000, 3000]);
        let picked: Vec<_> = numbers([100, 1000, 2000], "1").into_iter().map(|c| c.value).collect();
        assert_eq!(picked, [1, 100, 1000].map(CommandOptionChoiceValue::Integer));
        assert!(numbers([], "9007199254740992").is_empty());
        assert_eq!(numbers([], "9007199254740991").len(), 1);
        let list: Suggestions = [("Radiohead", 50), ("Röyksopp", 9)]
            .into_iter()
            .map(|(n, p)| (n.to_owned(), n.to_lowercase(), p))
            .chain(std::iter::once(("x".repeat(120), "x".repeat(120), 1)))
            .collect();
        let found = names(&list, "RÖY");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Röyksopp · 9 plays");
        assert_eq!(names(&list, "").len(), 2, "names over 100 characters can't be values");
        assert_eq!(query_kind("lastlistened", None, Some("album")), Kind::Album);
        assert_eq!(query_kind("discoverydate", None, None), Kind::Artist);
        assert_eq!(query_kind("gwktrack", None, None), Kind::Track);
        assert_eq!(query_kind("wkalbum", None, None), Kind::Album);
        assert_eq!(query_kind("plays", Some("artist"), None), Kind::Artist);
        assert_eq!(query_kind("plays", Some("album"), None), Kind::Album);
        assert_eq!(query_kind("plays", Some("track"), None), Kind::Track);
        let y = years(2026, "199");
        assert_eq!(y.len(), 10);
        assert_eq!(y[0].value, CommandOptionChoiceValue::Integer(1999));
        assert_eq!(years(2026, "").len(), MAX);
    }

    #[tokio::test]
    async fn forget_suggestions_evicts_only_that_users_entries() {
        let cache = Cache::default();
        let kept = Arc::new(vec![("Radiohead".to_owned(), "radiohead".to_owned(), 10)]);
        cache.inner.insert((1, "alice".into(), Kind::Artist), kept.clone()).await;
        cache.inner.insert((1, "alice".into(), Kind::Album), kept.clone()).await;
        cache.inner.insert((2, "bob".into(), Kind::Artist), kept.clone()).await;

        cache.inner.invalidate_entries_if(|(id, _, _), _| *id == 1).expect("invalidation closures enabled");
        cache.inner.run_pending_tasks().await;

        assert!(cache.inner.get(&(1, "alice".into(), Kind::Artist)).await.is_none());
        assert!(cache.inner.get(&(1, "alice".into(), Kind::Album)).await.is_none());
        assert!(cache.inner.get(&(2, "bob".into(), Kind::Artist)).await.is_some());
    }
}
