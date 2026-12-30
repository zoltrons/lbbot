//! Commands computed from the stored history (fmbot's time-based and summary commands). Math lives in `stats`.

use std::collections::HashMap;

use anyhow::Result;
use twilight_model::channel::message::Embed;
use twilight_util::builder::embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFooterBuilder};

use twilight_model::{channel::message::Component, http::attachment::Attachment};
use twilight_util::builder::embed::ImageSource;

use crate::{
    art::Art,
    bot::{ARCHIVE_COLOR, Bot, Ctx, Hc, Out, escape, reply},
    db::{IdentityMatch, Kind, User},
    history::Entry,
    stats::{self, DAY},
    tz::Tz,
};

fn unique_tag_names<'a>(days: &[Option<&'a str>]) -> Vec<&'a str> {
    let mut names = Vec::new();
    for &name in days.iter().flatten() {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// A user's history with each track's artist, so any kind can be counted, and the time zone their days are in.
pub(crate) struct Hist {
    pub entries: Vec<Entry>,
    pub listens: i32,
    /// The artist of each track.
    pub artist: HashMap<i32, i32>,
    /// Each recording identity's other credited artists: (base artist, exact identity or the base artist). A listen
    /// counts for them too.
    pub credits: HashMap<i32, Vec<(i32, i32)>>,
    /// Counting keys may merge unambiguous legacy names; the entries retain their exact metadata IDs.
    pub artist_keys: HashMap<i32, i32>,
    pub recording_keys: HashMap<i32, i32>,
    pub tz: Tz,
}

/// The keys a listen counts for: one album or track, every credited artist.
pub(crate) struct Keys<'a> {
    first: Option<i32>,
    rest: std::slice::Iter<'a, (i32, i32)>,
    /// Applied to `rest`; `None` keeps the exact identities.
    merge: Option<&'a HashMap<i32, i32>>,
}

impl Iterator for Keys<'_> {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        if let Some(k) = self.first.take() {
            return Some(k);
        }
        let &(_, id) = self.rest.next()?;
        Some(self.merge.and_then(|m| m.get(&id)).copied().unwrap_or(id))
    }
}

impl Hist {
    pub(crate) fn key<'a>(&'a self, kind: Kind) -> impl Fn(&Entry) -> Keys<'a> + 'a {
        move |e| match kind {
            Kind::Artist => self.artists(e, Some(&self.artist_keys)),
            Kind::Album => self.single((e.album != 0).then_some(e.album)),
            Kind::Track => self.single(Some(self.recording_keys.get(&e.recording_key()).copied().unwrap_or(e.recording_key()))),
        }
    }

    pub(crate) fn credit_summary(&self, entries: &[Entry]) -> Option<String> {
        let linked = entries.iter().filter(|e| e.recording != 0).count();
        if linked == 0 { return None }
        let multi = entries.iter().filter(|e| {
            if !self.credits.contains_key(&e.recording) { return false }
            let mut artists = self.key(Kind::Artist)(e);
            artists.next().is_some_and(|main| artists.any(|id| id != main))
        }).count();
        let mut line = format!("**{:.1}%** matched tracks", 100.0 * linked as f64 / entries.len() as f64);
        if multi > 0 { line.push_str(&format!(" · {} with multiple artists", crate::bot::count(multi, "play"))); }
        Some(line)
    }

    fn single(&self, k: Option<i32>) -> Keys<'_> {
        Keys { first: k, rest: [].iter(), merge: None }
    }

    /// Every credited artist of the listen, the main one first; merged into counting keys when `merge` is given.
    fn artists<'a>(&'a self, entry: &Entry, merge: Option<&'a HashMap<i32, i32>>) -> Keys<'a> {
        let main = if entry.artist != 0 { Some(entry.artist) } else { self.artist.get(&entry.track).copied() };
        let rest = self.credits.get(&entry.recording).map_or(&[][..], Vec::as_slice);
        Keys { first: main.map(|id| merge.and_then(|m| m.get(&id)).copied().unwrap_or(id)), rest: rest.iter(), merge }
    }

    /// Every credited artist's exact identity, for looking artists up by their MusicBrainz id.
    pub(crate) fn artist_identities(&self, entry: &Entry) -> Keys<'_> {
        self.artists(entry, None)
    }

    /// Whether `artist` (a base artist, as `Db::find` gives) is credited on the listen.
    pub(crate) fn credits_artist(&self, entry: &Entry, artist: i32) -> bool {
        self.artist.get(&entry.track) == Some(&artist)
            || self.credits.get(&entry.recording).is_some_and(|c| c.iter().any(|&(base, _)| base == artist))
    }

    /// Whether the listen counts for `id` of `kind`.
    pub(crate) fn counts_for(&self, kind: Kind, id: i32) -> impl Fn(&Entry) -> bool + '_ {
        let key = self.key(kind);
        move |e| key(e).any(|k| k == id)
    }

    /// Today's local day number.
    pub(crate) fn today(&self) -> i64 {
        self.tz.day(now())
    }

    /// The listens of local day `day`.
    pub(crate) fn day(&self, day: i64) -> &[Entry] {
        stats::range(&self.entries, self.tz.start(day), self.tz.start(day + 1))
    }

    /// Footer line for commands that count by day or hour.
    pub(crate) fn tz_note(&self) -> String {
        tz_note(&self.tz)
    }
}

fn tz_note(tz: &Tz) -> String {
    if tz.is_set() { format!("Times shown in {}", tz.name()) } else { "Times shown in UTC · Change with /timezone".to_owned() }
}

fn day_report(entries: &[Entry], tz: &Tz, ranked: bool) -> String {
    if entries.is_empty() {
        return "No plays in this period.".to_owned();
    }
    let days = stats::buckets(entries, |ts| tz.day(ts));
    if !ranked {
        return format!("{} across {} · **{:.1}** plays per active day",
            crate::bot::bold_count(entries.len(), "play"), crate::bot::count(days.len(), "active day"), entries.len() as f64 / days.len() as f64);
    }
    let mut days: Vec<_> = days.into_iter().collect();
    days.sort_unstable_by_key(|&(day, plays)| std::cmp::Reverse((plays, day)));
    numbered(days.iter().take(10).map(|&(day, plays)| {
        format!("{} · {} · {:.1}% of period", day_label(day), crate::bot::bold_count(plays, "play"),
            crate::fun::percent(f64::from(plays), entries.len() as f64))
    }))
}

/// Words a command can take in any order: a period, a kind, a number.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Opts {
    pub period: Option<(Option<i64>, String)>,
    pub kind: Option<Kind>,
    pub number: Option<i64>,
}

pub(crate) fn opts(arg: &str) -> Opts {
    let mut o = Opts::default();
    for w in arg.split_whitespace() {
        let kind = match w.to_lowercase().as_str() {
            "artist" | "artists" => Some(Kind::Artist),
            "album" | "albums" => Some(Kind::Album),
            "track" | "tracks" => Some(Kind::Track),
            _ => None,
        };
        if o.kind.is_none() && kind.is_some() {
            o.kind = kind;
        } else if let Some(p) = o.period.is_none().then(|| stats::period(w)).flatten() {
            o.period = Some(p);
        } else if let Some(n) = o.number.is_none().then(|| w.replace([',', '.'], "").parse().ok()).flatten() {
            o.number = Some(n);
        }
    }
    o
}

/// The Discord id in a `<@id>` or `<@!id>` mention at the start of `arg`, and what follows it.
pub(crate) fn mention(arg: &str) -> Option<(i64, &str)> {
    let inner = arg.strip_prefix("<@")?;
    let (id, rest) = inner.split_once('>')?;
    Some((id.trim_start_matches('!').parse().ok()?, rest.trim()))
}

/// Pulls a `<@id>` or `<@!id>` mention from anywhere in `arg`, returning `(discord_id, remaining_arg)`.
/// When no mention is present, `arg` is returned verbatim so trailing sentinels like `"500 "` and internal spaces stay intact.
pub(crate) fn extract_mention(arg: &str) -> (Option<i64>, String) {
    let bytes = arg.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let end = i;
        if let Some((id, "")) = mention(&arg[start..end]) {
            let before = arg[..start].trim_end();
            let after = arg[end..].trim_start();
            let rest = match (before.is_empty(), after.is_empty()) {
                (true, true) => String::new(),
                (true, false) => after.to_owned(),
                (false, true) => before.to_owned(),
                (false, false) => format!("{before} {after}"),
            };
            return (Some(id), rest);
        }
    }
    (None, arg.to_owned())
}

/// A ListenBrainz username typed after a command (`,np rob`, `,ta week rob`), for people who aren't on the bot:
/// the words that aren't a time period, without a leading `@`.
pub(crate) fn lb_user(rest: &str) -> Option<String> {
    let name = rest.split_whitespace().filter(|w| stats::period(w).is_none()).collect::<Vec<_>>().join(" ");
    let name = name.trim_start_matches('@');
    (!name.is_empty()).then(|| name.to_owned())
}

/// The overview covers this many days, `PER_PAGE` days with listens per page.
const OVERVIEW_DAYS: i64 = 28;
const PER_PAGE: usize = 4;

/// « ‹ › ». The id carries who may press, the day the overview was made (so pages don't shift at midnight),
/// the target page, the slot, and optionally the target user's internal id (for `@user` overviews).
pub(crate) fn page_buttons(owner: i64, today: i64, page: usize, pages: usize, target_user_id: Option<i32>) -> Component {
    let suffix = target_user_id.map_or_else(String::new, |uid| format!(":{uid}"));
    crate::social::pager_row_with_suffix(&format!("ov:{owner}:{today}"), &suffix, page, pages)
}

/// (owner, day, page, optional target_user_id) from an overview button id.
pub(crate) fn overview_button(id: &str) -> Option<(i64, i64, usize, Option<i32>)> {
    let mut parts = id.strip_prefix("ov:")?.split(':');
    let owner = parts.next()?.parse().ok()?;
    let today = parts.next()?.parse().ok()?;
    let page = parts.next()?.parse().ok()?;
    let _slot = parts.next()?;
    let target_uid = parts.next().and_then(|s| s.parse().ok());
    Some((owner, today, page, target_uid))
}

pub(crate) const ROSTER_PENDING: &str = "This server's member list is being refreshed. Try again shortly.";

pub(crate) fn roster_pending() -> Embed {
    reply(ROSTER_PENDING)
}

pub(crate) fn identity_unresolved() -> Embed {
    reply("This artist or recording cannot yet be matched to the stored history. Its counts cannot be verified yet. Try again after updating your history.")
}

pub(crate) fn member_missing() -> Embed {
    reply("They haven't connected a ListenBrainz account in this server.")
}

pub(crate) fn account_changed() -> Embed {
    reply("The linked ListenBrainz account changed. Run the command again.")
}

pub(crate) fn with_note(mut embed: Embed, note: Option<&str>) -> Embed {
    if let Some(n) = note {
        let footer = embed.footer.take().map_or(n.to_owned(), |f| format!("{}\n{n}", f.text));
        embed.footer = Some(EmbedFooterBuilder::new(footer).build());
    }
    embed
}

pub(crate) fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64
}

pub(crate) fn date(ts: i64) -> String {
    format!("<t:{ts}:D>")
}

pub(crate) fn ago(ts: i64) -> String {
    format!("<t:{ts}:R>")
}

pub(crate) fn days(secs: i64) -> String {
    match secs / DAY {
        0 => "less than a day".to_owned(),
        1 => "1 day".to_owned(),
        n => format!("{n} days"),
    }
}

/// "Mon 25 Nov 2026" for a day number; field names don't render Discord timestamps.
pub(crate) fn day_label(day: i64) -> String {
    const WEEK: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let (y, m, d) = stats::civil(day);
    format!("{} {d} {} {y}", WEEK[day.rem_euclid(7) as usize], MONTHS[m as usize - 1])
}

pub(crate) fn ordinal(n: i64) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{}{suffix}", crate::bot::num(n))
}

pub(crate) fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Artist => "artists",
        Kind::Album => "albums",
        Kind::Track => "tracks",
    }
}

/// `1\.` so Discord doesn't turn the lines into a Markdown list.
pub(crate) fn numbered(lines: impl IntoIterator<Item = String>) -> String {
    let lines: Vec<String> = lines.into_iter().enumerate().map(|(i, l)| format!("{}\\. {l}", i + 1)).collect();
    if lines.is_empty() { "Nothing yet.".to_owned() } else { lines.join("\n") }
}

/// From the period words: (start, label); `default_days` when none was given, `None` = all time.
pub(crate) fn since(o: &Opts, default_days: Option<i64>, default_label: &str) -> (i64, String) {
    let (d, label) = o.period.clone().unwrap_or((default_days, default_label.to_owned()));
    (d.map_or(i64::MIN, |d| now() - d * DAY), label)
}

pub(crate) fn affinity_button(id: &str) -> Option<(i64, usize)> {
    let ["aff", owner, page, "0" | "1" | "2" | "3"] = id.split(':').collect::<Vec<_>>()[..] else { return None };
    Some((owner.parse().ok()?, page.parse().ok()?))
}

fn overlap(a: &HashMap<String, i64>, b: &HashMap<String, i64>) -> Option<f64> {
    (!a.is_empty() && !b.is_empty()).then(|| stats::affinity(a, a.values().sum(), b, b.values().sum()))
}

fn neighbor_score(artists: f64, genres: Option<f64>, countries: Option<f64>) -> (f64, String) {
    let mut points = 6.0 * artists;
    let mut weight = 6.0;
    let mut detail = format!("`{:.0}%` artists", artists * 100.0);
    for (score, w, label) in [(genres, 3.0, "genres"), (countries, 1.0, "countries")] {
        if let Some(value) = score {
            points += w * value;
            weight += w;
            detail.push_str(&format!(" · `{:.0}%` {label}", value * 100.0));
        }
    }
    (points / weight, detail)
}

impl Bot {
    /// The import is still running for an account with nothing stored yet. Commands that count the stored
    /// history answer with this instead of an empty card; `None` once anything is stored.
    pub(crate) async fn first_import(&self, user: &User, name: &str) -> Option<Embed> {
        if user.indexed || user.stored_rows() > 0 {
            return None;
        }
        let mut text = match self.ingest.import_status(user.id) {
            Some(status) => format!(
                "**{}**'s history is still being imported from ListenBrainz, so there is nothing to count yet.\n{status}",
                escape(name),
            ),
            None if self.ingest.is_busy(user.discord_hash) => {
                format!("**{}**'s history is still being imported from ListenBrainz, so there is nothing to count yet.", escape(name))
            }
            None if user.lb_token.is_some() => {
                return Some(reply(format!("**{}**'s history import stopped before it finished. `/update` from that account restarts it.", escape(name))));
            }
            None => return Some(reply("This history hasn't been imported. Run `/login` to import it.")),
        };
        let count = self.ingest.lb.listen_count(&user.lb_name, crate::lb::Prio::Command);
        if let Ok(Ok(n)) = tokio::time::timeout(std::time::Duration::from_secs(2), count).await {
            text.push_str(&format!("\nListenBrainz has **{}** listens to import.", crate::bot::num(n)));
        }
        text.push_str("\nA message comes when it's done. Until then `/np`, `/recent` and `/top` show listens straight from ListenBrainz.");
        Some(reply(text))
    }

    pub(crate) async fn hist(&self, ctx: &Ctx, user: &User, cmd: Hc, kind: Kind, arg: &str) -> Result<Out> {
        let note = user.indexing_note();
        // The server iceberg reads the members' counters, not this user's history.
        if cmd == Hc::ServerIceberg {
            return match ctx.guild {
                Some(g) => Ok(self.server_iceberg(g, note).await?.with_reexport(ctx.discord_id, true, user)),
                None => Ok(reply("The server iceberg only works in servers.").into()),
            };
        }
        if cmd == Hc::Taste {
            let Some(guild) = ctx.guild else { return Ok(reply("Taste only works in servers.").into()) };
            if self.roster_ticket(guild).is_none() {
                return Ok(roster_pending().into());
            }
            let (Some(id), rest) = extract_mention(arg) else { return Ok(reply("Mention someone to compare with: `,taste @user`").into()) };
            let Some(other) = self.db().user_by_discord(id).await? else { return Ok(member_missing().into()) };
            if other.id == user.id {
                return Ok(reply("That's you. Mention someone else.").into());
            }
            // Only the caller: whether the mentioned account is importing is theirs to know (see `load_member`).
            if let Some(card) = self.first_import(user, &ctx.name).await {
                return Ok(card.into());
            }
            let (r1, r2) = tokio::join!(self.ingest.refresh_for_command(user), self.ingest.refresh_for_command(&other));
            if let Err(e) = r1 {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during taste failed");
            }
            if let Err(e) = r2 {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "target update during taste failed");
            }
            let o = opts(&rest);
            let taste_kind = o.kind.unwrap_or(Kind::Artist);
            let (from, label) = since(&o, None, "all time");
            let theirs = match self.load_member(guild, &other, from).await? {
                Ok(history) => history,
                Err(response) => return Ok(response.into()),
            };
            let Some(mine) = self.load_window(user, from, true).await? else { return Ok(account_changed().into()) };
            return Ok(Out::from(with_note(self.taste(&mine, &theirs, &other, taste_kind, from, &label).await?, note)).with_reexport(ctx.discord_id, true, user));
        }
        if cmd == Hc::Affinity {
            let Some(guild) = ctx.guild else { return Ok(reply("Affinity only works in servers.").into()) };
            if self.roster_ticket(guild).is_none() {
                return Ok(roster_pending().into());
            }
        }
        // Optional `@user` target for personal history commands in servers.
        let (target_id, cleaned_arg) = if cmd != Hc::Affinity { extract_mention(arg) } else { (None, arg.to_owned()) };
        let (target_user, target_name, target_guild) = match self.resolve_target(ctx, user, target_id).await? {
            Ok(resolved) => resolved,
            Err(response) => return Ok(response.into()),
        };
        let target_ctx = Ctx {
            received: ctx.received,
            discord_id: target_id.unwrap_or(ctx.discord_id),
            guild: ctx.guild,
            name: target_name,
        };
        let is_self = target_guild.is_none();
        let owner_discord = ctx.discord_id;
        let user = &target_user;
        let arg = cleaned_arg.as_str();
        if let Some(card) = self.first_import(user, &target_ctx.name).await {
            return Ok(card.into());
        }
        let note = user.indexing_note();
        if let Err(e) = self.ingest.refresh_for_command(user).await {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during history command failed");
        }
        if cmd == Hc::Overview {
            let tz = Tz::new(user.tz.as_deref());
            let target_uid = target_guild.map(|_| user.id);
            return self.load_overview(owner_discord, &target_ctx, user, target_guild, target_uid, tz.day(now()), 0, note).await;
        }
        let o = opts(arg);
        if cmd == Hc::Milestone {
            let Some((total, n, entry)) = self.db().milestone_in_guild(user, target_guild, o.number).await? else {
                return Ok(if target_guild.is_some() { member_missing() } else { account_changed() }.into());
            };
            if total == 0 {
                return Ok(reply("No listens yet.").into());
            }
            let Some(entry) = entry else {
                return Ok(reply(format!("{} has {} stored listens; pick a number from 1 to {}.", escape(&target_ctx.name), crate::bot::num(total), crate::bot::num(total))).into());
            };
            let (artist, track) = match self.db().name_parts(Kind::Track, &[entry.track]).await?.remove(&entry.track) {
                Some(parts) => parts,
                None => (String::new(), "?".into()),
            };
            let album = if entry.album > 0 {
                self.db().name_parts(Kind::Album, &[entry.album]).await?.remove(&entry.album).map(|(_, name)| name)
            } else {
                None
            };
            let fact_ids: Vec<i32> = if entry.recording > 0 && entry.recording != entry.track {
                vec![entry.recording, entry.track]
            } else {
                vec![entry.track]
            };
            let facts = self.db().track_facts(&fact_ids).await.unwrap_or_default();
            let db_mbid = (entry.recording > 0)
                .then(|| facts.get(&entry.recording).and_then(|f| f.mbid.clone()))
                .flatten()
                .or_else(|| facts.get(&entry.track).and_then(|f| f.mbid.clone()));
            let mapping = match db_mbid.as_deref() {
                Some(id) => serde_json::json!({ "recording_mbid": id }),
                None => serde_json::Value::Null,
            };
            let art = if !artist.is_empty() {
                self.art(Kind::Track, &artist, Some(&track), album.as_deref(), mapping).await
            } else {
                Art::default()
            };
            let mb = db_mbid
                .map(|id| format!("https://musicbrainz.org/recording/{id}"))
                .or_else(|| crate::art::mb_url(Kind::Track, &art));
            let mut desc = if artist.is_empty() {
                String::new()
            } else {
                match &album {
                    Some(al) => format!("**{}** · *{}*", escape(&artist), escape(al)),
                    None => format!("**{}**", escape(&artist)),
                }
            };
            let mut meta = vec![format!("Played {} ({})", date(entry.ts), ago(entry.ts))];
            if let Some(mb) = mb {
                meta.push(format!("[MusicBrainz]({mb})"));
            }
            if !desc.is_empty() { desc.push('\n'); }
            desc.push_str(&format!("-# {}", meta.join(" · ")));
            let out = embed(track, desc)
                .author(EmbedAuthorBuilder::new(format!("{}'s {} listen", target_ctx.name, ordinal(n))).url(crate::lb::profile_url(&user.lb_name)))
                .color(self.accent_color(&art))
                .footer(EmbedFooterBuilder::new(format!("Listen #{} of {} in library", crate::bot::num(n), crate::bot::num(total))));
            return Ok(Out::from(with_note(crate::art::with_art(out, art), note)).with_reexport(owner_discord, is_self, user));
        }
        if matches!(cmd, Hc::Total | Hc::TopDays) {
            // Only timestamps matter. Skip artist, credit and recording identity lookups.
            let (from, label) = since(&o, None, "all time");
            let read = self.db().history_since(user, target_guild, from);
            let Some(history) = self.roster_read(target_guild, read).await? else { return Ok(roster_pending().into()) };
            let Some((entries, _)) = history else {
                return Ok(if target_guild.is_some() { member_missing() } else { account_changed() }.into());
            };
            let tz = Tz::new(user.tz.as_deref());
            let title = if cmd == Hc::TopDays { "busiest days" } else { "plays" };
            let out = embed(format!("{}'s {title} · {label}", target_ctx.name), day_report(&entries, &tz, cmd == Hc::TopDays))
                .footer(EmbedFooterBuilder::new(tz_note(&tz)));
            return Ok(Out::from(with_note(out.build(), note)).with_reexport(owner_discord, is_self, user));
        }
        let (from, need_artists) = match cmd {
            Hc::Pace | Hc::Hidden | Hc::Unlinked => (i64::MIN, false),
            Hc::Receipt => (since(&o, Some(30), "month").0, false),
            Hc::Decades | Hc::Clock => (since(&o, None, "all time").0, false),
            Hc::Iceberg | Hc::Obscurity | Hc::Collabs => (since(&o, None, "all time").0, true),
            Hc::Growth => {
                let tz = Tz::new(user.tz.as_deref());
                let this = stats::civil(tz.day(now())).0;
                let (year, artist) = crate::fun::year_and_artist(arg, this);
                (year.map_or(i64::MIN, |y| tz.start(stats::days_from_civil(y, 1, 1))), !artist.is_empty())
            }
            _ => (i64::MIN, true),
        };
        let h = match target_guild {
            Some(guild) => match self.load_member(guild, user, from).await? {
                Ok(h) => h,
                Err(response) => return Ok(response.into()),
            },
            None => match self.load_window(user, from, need_artists).await? {
                Some(h) => h,
                None => return Ok(account_changed().into()),
            },
        };
        let ctx = &target_ctx;
        let out = match cmd {
            Hc::Overview | Hc::Taste | Hc::Milestone | Hc::ServerIceberg | Hc::Total | Hc::TopDays => unreachable!("handled above"),
            Hc::Collabs => {
                let label = since(&o, None, "all time").1;
                self.collaborations(&h, from, &ctx.name, &label).await?
            }
            Hc::Streak => self.streak(&h).await?,
            Hc::Streaks => {
                let kind = o.kind.unwrap_or(Kind::Artist);
                let rows = stats::streaks(&h.entries, h.key(kind), 3);
                let names = self.names_of(kind, rows.iter().take(10).map(|r| r.0)).await?;
                let lines = rows.iter().take(10).map(|(k, n, t)| format!("**{}**: {} in a row from {}", names[k], crate::bot::count(*n, "play"), date(*t)));
                embed(format!("Longest {} streaks", &kind_word(kind)[..kind_word(kind).len() - 1]), numbered(lines))
            }
            Hc::Gaps => {
                let kind = o.kind.unwrap_or(Kind::Artist);
                let rows = stats::gaps(&h.entries, h.key(kind));
                let names = self.names_of(kind, rows.iter().take(10).map(|r| r.0)).await?;
                let lines = rows.iter().take(10).map(|(k, g, t)| format!("**{}** · {} → {} · {}", names[k], date(*t - *g), date(*t), days(*g)));
                // `,comebacks` is "came back to (period)"; this one is about the length of the break.
                embed(format!("Longest breaks from {}", kind_word(kind)), numbered(lines))
            }
            Hc::Discoveries => {
                let kind = o.kind.unwrap_or(Kind::Artist);
                let (from, label) = since(&o, Some(30), "month");
                let first = stats::first_plays(&h.entries, h.key(kind));
                let new: Vec<(i32, u32)> =
                    stats::top(stats::range(&h.entries, from, i64::MAX), h.key(kind)).into_iter().filter(|(k, _)| first[k] >= from).collect();
                let names = self.names_of(kind, new.iter().take(15).map(|r| r.0)).await?;
                let lines = new.iter().take(15).map(|(k, n)| format!("**{}**: {}, first on {}", names[k], crate::bot::count(*n, "play"), date(first[k])));
                embed(format!("New {} ({label}): {}", kind_word(kind), new.len()), numbered(lines))
                    .footer(EmbedFooterBuilder::new(format!("{} played again · {} played once",
                        new.iter().filter(|r| r.1 > 1).count(), new.iter().filter(|r| r.1 == 1).count())))
            }
            Hc::DiscoveryDate | Hc::LastListened => match self.find_in(user, kind, arg).await? {
                Ok((raw_name, id)) => {
                    let name = escape(&raw_name);
                    let of_id = h.counts_for(kind, id);
                    let ts: Vec<i64> = h.entries.iter().filter(|e| of_id(e)).map(|e| e.ts).collect();
                    let (count, first, last) = (ts.len(), ts.first().copied(), ts.last().copied());
                    let header = if cmd == Hc::DiscoveryDate { "First listen" } else { "Last listen" };
                    let text = match (cmd, first, last) {
                        (Hc::DiscoveryDate, Some(t), _) => format!("First played **{name}** on **{}** ({}).", date(t), ago(t)),
                        (_, _, Some(t)) => format!("Last played **{name}** on **{}** ({}).", date(t), ago(t)),
                        _ => format!("You haven't listened to **{name}**."),
                    };
                    let art = self.art_for_id(kind, id, &raw_name).await;
                    let mut body = format!("{text}\n{} in total.", crate::bot::bold_count(count, "play"));
                    if let Some(mb) = crate::art::mb_url(kind, &art) {
                        body.push_str(&format!("\n-# [MusicBrainz]({mb})"));
                    }
                    let mut e = crate::art::apply_art(embed(raw_name, body), &art)
                        .author(EmbedAuthorBuilder::new(header))
                        .color(self.accent_color(&art));
                    if count > 1 {
                        let distinct = ts.iter().map(|&t| h.tz.day(t)).collect::<foldhash::HashSet<_>>().len();
                        let other = if cmd == Hc::DiscoveryDate {
                            format!("Latest {}", day_label(h.tz.day(ts[count - 1])))
                        } else {
                            format!("First {}", day_label(h.tz.day(ts[0])))
                        };
                        e = e.footer(EmbedFooterBuilder::new(format!("{other} · {}", crate::bot::count(distinct, "active day"))));
                    }
                    e
                }
                Err(e) => return Ok(e.into()),
            },
            Hc::Pace => {
                let total = h.entries.len() as i64;
                let goal = o.number.filter(|&g| g > 0).unwrap_or_else(|| stats::next_goal(total, false));
                embed("Your pace".into(), pace_desc(&o, total, goal, &h.entries, |_| true))
            }
            Hc::ArtistPace => {
                // A full artist name wins over the optional leading goal: "50 Cent".
                let full = if arg.trim().is_empty() { None } else { self.db().find(Kind::Artist, arg.trim(), None).await? };
                let (goal, artist) = if full.is_some() { (None, arg.trim()) } else { goal_and_name(arg) };
                match self.find_in(user, Kind::Artist, artist).await? {
                    Ok((name, id)) => {
                        let of_artist = h.counts_for(Kind::Artist, id);
                        let total = h.entries.iter().filter(|e| of_artist(e)).count() as i64;
                        let goal = goal.filter(|&g| g > 0).unwrap_or_else(|| stats::next_goal(total, true));
                        let art = self.art(Kind::Artist, &name, None, None, serde_json::Value::Null).await;
                        let mut desc = pace_desc(&Opts::default(), total, goal, &h.entries, of_artist);
                        if let Some(mb) = crate::art::mb_url(Kind::Artist, &art) {
                            desc.push_str(&format!("\n-# [MusicBrainz]({mb})"));
                        }
                        crate::art::apply_art(embed(name, desc), &art)
                            .author(EmbedAuthorBuilder::new("Artist pace"))
                            .color(self.accent_color(&art))
                    }
                    Err(e) => return Ok(e.into()),
                }
            }
            Hc::Year => {
                let this = stats::civil(h.today()).0;
                let year = o.number.filter(|y| (1970..=this).contains(y)).unwrap_or(this);
                let start = |y: i64| h.tz.start(stats::days_from_civil(y, 1, 1));
                let (from, to) = (start(year), start(year + 1));
                let before = stats::range(&h.entries, start(year - 1), from).len();
                let e = self.summary(&h, from, to, format!("{year} in music")).await?;
                let plays = stats::range(&h.entries, from, to).len();
                let mut footer = h.tz_note();
                if before > 0 {
                    footer = format!("{:+.0}% plays compared to {}\n{footer}", pct_delta(plays, before), year - 1);
                }
                e.footer(EmbedFooterBuilder::new(footer))
            }
            Hc::Recap => {
                let (from, label) = since(&o, Some(30), "month");
                let e = self.summary(&h, from, i64::MAX, format!("Your {label}")).await?;
                let mut footer = h.tz_note();
                // Alistral's reports compare each period with the one just before it, of the same length; all time has none.
                if let Some(days) = o.period.as_ref().map_or(Some(30), |p| p.0) {
                    let plays = stats::range(&h.entries, from, i64::MAX).len();
                    let before = stats::range(&h.entries, from - days * DAY, from).len();
                    if before > 0 {
                        footer = format!("{:+.0}% plays compared to the {label} before\n{footer}", pct_delta(plays, before));
                    }
                }
                e.footer(EmbedFooterBuilder::new(footer))
            }
            Hc::Affinity => match ctx.guild {
                Some(g) => return self.affinity(ctx, user, &h, g, None).await,
                None => unreachable!("checked above"),
            },
            Hc::Iceberg => {
                let (from, label) = since(&o, None, "all time");
                return Ok(self.iceberg(ctx, &h, from, &label, note).await?.with_reexport(owner_discord, is_self, user));
            }
            Hc::Receipt => {
                let (from, label) = since(&o, Some(30), "month");
                self.receipt(&h, user, from, &label).await?
            }
            Hc::Overdue => self.overdue(user.id, &h, &o).await?,
            Hc::Comebacks => self.comebacks(&h, &o).await?,
            Hc::OnThisDay => self.on_this_day(&h).await?,
            Hc::Movers => self.movers(&h, &o).await?,
            Hc::Growth => return Ok(self.growth(ctx, user, &h, arg, note).await?.with_reexport(owner_discord, is_self, user)),
            Hc::Obsessions => self.obsessions(&h).await?,
            Hc::Hidden => self.hidden(user.id, &h, &o).await?,
            Hc::Obscurity => self.obscurity(ctx, user, &h, &o).await?,
            Hc::Decades => return Ok(self.decades(ctx, &h, &o, note).await?.with_reexport(owner_discord, is_self, user)),
            Hc::ListeningTime => self.listening_time(&h, &o).await?,
            Hc::Clock => return Ok(self.clock(ctx, &h, &o, note).await?.with_reexport(owner_discord, is_self, user)),
            Hc::Unlinked => self.unlinked(&h).await?,
        };
        Ok(Out::from(with_note(out.build(), note)).with_reexport(owner_discord, is_self, user))
    }

    /// Resolves an optional `@user` target in a server; returns `(User, display_name, Option<guild_for_member_check>)`.
    pub(crate) async fn resolve_target(&self, ctx: &Ctx, caller: &User, target_discord: Option<i64>) -> Result<Result<(User, String, Option<i64>), Embed>> {
        let Some(id) = target_discord.filter(|&id| id != ctx.discord_id) else {
            return Ok(Ok((caller.clone(), ctx.name.clone(), None)));
        };
        let Some(guild) = ctx.guild else {
            return Ok(Err(reply("Viewing another user's stats only works in servers.")));
        };
        if self.roster_ticket(guild).is_none() {
            return Ok(Err(roster_pending()));
        }
        let Some(other) = self.db().user_by_discord(id).await? else {
            return Ok(Err(member_missing()));
        };
        let Some(name) = self.roster_read(Some(guild), self.db().member_name(guild, other.id)).await? else {
            return Ok(Err(roster_pending()));
        };
        let Some(name) = name else {
            return Ok(Err(member_missing()));
        };
        Ok(Ok((other, name, Some(guild))))
    }

    /// A page turn on an overview: the same days as when it was sent, without fetching new listens.
    pub(crate) async fn overview_turn(&self, ctx: &Ctx, today: i64, page: usize, target_user_id: Option<i32>) -> Result<Out> {
        if let Some(uid) = target_user_id {
            let Some(guild) = ctx.guild else { return Ok(member_missing().into()) };
            let Ok(user) = self.db().user(uid).await else { return Ok(reply("That account is gone.").into()) };
            let Some(name) = self.roster_read(Some(guild), self.db().member_name(guild, uid)).await? else {
                return Ok(roster_pending().into());
            };
            let Some(name) = name else { return Ok(member_missing().into()) };
            let target_ctx = Ctx { received: ctx.received, discord_id: ctx.discord_id, guild: ctx.guild, name };
            return self.load_overview(ctx.discord_id, &target_ctx, &user, Some(guild), Some(uid), today, page, user.indexing_note()).await;
        }
        let Some(user) = self.registered(ctx).await? else { return Ok(reply("Your account is gone.").into()) };
        self.load_overview(ctx.discord_id, ctx, &user, None, None, today, page, user.indexing_note()).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn load_overview(
        &self, owner_discord: i64, ctx: &Ctx, user: &User, guild: Option<i64>, target_uid: Option<i32>,
        today: i64, page: usize, note: Option<&str>,
    ) -> Result<Out> {
        let from = Tz::new(user.tz.as_deref()).start(today - OVERVIEW_DAYS + 1);
        let h = match guild {
            Some(g) => match self.load_member(g, user, from).await? {
                Ok(h) => h,
                Err(response) => return Ok(response.into()),
            },
            None => match self.load_since(user, from).await? {
                Some(h) => h,
                None => return Ok(account_changed().into()),
            },
        };
        Ok(self.overview(owner_discord, ctx, &h, target_uid, today, page, note).await?.with_reexport(owner_discord, guild.is_none(), user))
    }

    /// Genres of an artist from ListenBrainz's tags: the card cache first, else its record by the stored id, cached for
    /// a day under its own key. `None` without a stored id or tags; a failed answer isn't cached.
    async fn artist_tags(&self, artist: &str) -> Option<String> {
        let name = artist.to_lowercase();
        let (card, own) = ((Kind::Artist, name.clone(), String::new()), (Kind::Artist, name, "tags".to_owned()));
        if let Some(art) = [&card, &own].into_iter().find_map(|k| self.art_cache.get(k)) {
            return art.tags;
        }
        // The stored id reads the right artist's record; a name search could pick a namesake.
        let mbid = self.stored_artist_mbid(artist).await?;
        let found = self.ingest.lb.artist_meta(&mbid).await;
        let found = found.inspect_err(|e| tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "genre lookup skipped")).ok()?;
        let tags = crate::lb::tags(&found["tag"]["artist"]);
        let art = Art { tags: tags.clone(), ..Art::default() };
        self.art_cache.insert(own, art);
        tags
    }

    #[cfg(all(test, feature = "db-tests"))]
    pub(crate) async fn load(&self, user: &User) -> Result<Option<Hist>> {
        self.load_window(user, i64::MIN, true).await
    }

    pub(crate) async fn load_since(&self, user: &User, from: i64) -> Result<Option<Hist>> {
        self.load_window(user, from, true).await
    }

    pub(crate) async fn load_window(&self, user: &User, from: i64, need_artists: bool) -> Result<Option<Hist>> {
        let Some((entries, listens)) = self.db().history_since(user, None, from).await? else { return Ok(None) };
        Ok(Some(self.history_stats(user, entries, listens, need_artists).await?))
    }

    pub(crate) async fn load_member(&self, guild: i64, user: &User, from: i64) -> Result<Result<Hist, Embed>> {
        let Some(entries) = self.roster_read(Some(guild), self.db().history_since(user, Some(guild), from)).await? else {
            return Ok(Err(roster_pending()));
        };
        let Some((entries, listens)) = entries else { return Ok(Err(member_missing())) };
        Ok(Ok(self.history_stats(user, entries, listens, true).await?))
    }

    async fn history_stats(&self, user: &User, entries: Vec<Entry>, listens: i32, need_artists: bool) -> Result<Hist> {
        use tracing::Instrument as _;
        let span = tracing::info_span!("phase", label = "stats_compute", entries = entries.len(), need_artists);
        async {
            let mut recording_set = foldhash::HashSet::default();
            let mut track_set = foldhash::HashSet::default();
            let mut artist_set = foldhash::HashSet::default();
            for e in &entries {
                if e.recording != 0 {
                    recording_set.insert(e.recording);
                }
                if need_artists {
                    track_set.insert(e.track);
                    if e.artist != 0 {
                        artist_set.insert(e.artist);
                    }
                }
            }
            let recordings: Vec<i32> = recording_set.into_iter().collect();
            let (artist, credits, artist_keys, recording_keys) = if need_artists {
                let tracks: Vec<i32> = track_set.into_iter().collect();
                let (artist, credits, recording_keys) = tokio::try_join!(
                    self.db().track_artists(&tracks),
                    self.db().track_credits(&recordings),
                    self.db().history_identities(Kind::Track, &recordings),
                )?;
                artist_set.extend(credits.values().flatten().map(|c| c.1));
                let artists: Vec<i32> = artist_set.into_iter().collect();
                let artist_keys = self.db().history_identities(Kind::Artist, &artists).await?;
                (artist, credits, artist_keys, recording_keys)
            } else {
                (HashMap::new(), HashMap::new(), HashMap::new(), self.db().history_identities(Kind::Track, &recordings).await?)
            };
            Ok(Hist { artist, credits, artist_keys, recording_keys, entries, listens, tz: Tz::new(user.tz.as_deref()) })
        }.instrument(span).await
    }

    /// Escaped display names; an id without one shows as "?".
    pub(crate) async fn names_of(&self, kind: Kind, ids: impl IntoIterator<Item = i32>) -> Result<HashMap<i32, String>> {
        let ids: Vec<i32> = ids.into_iter().collect();
        let mut names: HashMap<i32, String> = self.db().names(kind, &ids).await?.into_iter().map(|(k, v)| (k, escape(&v))).collect();
        for id in ids {
            names.entry(id).or_insert_with(|| "?".into());
        }
        Ok(names)
    }

    /// The id of the typed or playing artist/album/track, with its name, unescaped (it also goes into titles,
    /// where Discord shows backslashes as they are). `Err` is a reply for the user.
    pub(crate) async fn find_in(&self, user: &User, kind: Kind, query: &str) -> Result<Result<(String, i32), Embed>> {
        let query = (!query.trim().is_empty()).then(|| query.trim().to_owned());
        let (artist, name, (_, mapping)) = match self.subject(user, kind, query).await? {
            Ok(s) => s,
            Err(e) => return Ok(Err(e)),
        };
        Ok(match self.db().find_mapped(kind, &artist, name.as_deref(), &mapping).await? {
            IdentityMatch::Found(id, title) => Ok((title, id)),
            IdentityMatch::Unresolved => Err(identity_unresolved()),
            IdentityMatch::Missing => Err(reply(format!("You haven't listened to **{}**.", escape(&name.unwrap_or(artist))))),
        })
    }

    /// fmbot's overview: days with listens from the last four weeks, four per page, newest first.
    #[allow(clippy::too_many_arguments)]
    async fn overview(&self, owner_discord: i64, ctx: &Ctx, h: &Hist, target_uid: Option<i32>, today: i64, page: usize, note: Option<&str>) -> Result<Out> {
        let days: Vec<i64> = (today - OVERVIEW_DAYS + 1..=today).rev().filter(|d| !h.day(*d).is_empty()).collect();
        if days.is_empty() {
            return Ok(reply("No listens in the last four weeks.").into());
        }
        let pages = days.len().div_ceil(PER_PAGE);
        let page = page.min(pages - 1);
        let shown = &days[page * PER_PAGE..((page + 1) * PER_PAGE).min(days.len())];
        let kinds = [Kind::Artist, Kind::Album, Kind::Track];
        let rows: Vec<_> = shown.iter().map(|&day| {
            let slice = h.day(day);
            (day, slice.len(), kinds.map(|kind| stats::top(slice, h.key(kind)).first().copied()))
        }).collect();
        let ids = |slot: usize| rows.iter().filter_map(move |(_, _, top)| top[slot].map(|r| r.0)).collect::<Vec<_>>();
        let (artists, albums, tracks) = (ids(0), ids(1), ids(2));
        let (artists, albums, tracks) = tokio::try_join!(
            self.db().names(Kind::Artist, &artists),
            self.db().names(Kind::Album, &albums),
            self.db().names(Kind::Track, &tracks),
        )?;
        let names = [&artists, &albums, &tracks];
        let artists_by_day: Vec<_> = rows.iter().map(|(_, _, top)| {
            let (slot, (id, _)) = top.iter().copied().enumerate().find_map(|(slot, row)| Some((slot, row?)))?;
            names[slot].get(&id).map(String::as_str)
        }).collect();
        let artists = unique_tag_names(&artists_by_day);
        let tags: HashMap<_, _> = futures_util::future::join_all(artists.into_iter().map(|name| async move {
            (name, tokio::time::timeout(std::time::Duration::from_millis(1200), self.artist_tags(name)).await.ok().flatten())
        })).await.into_iter().collect();
        let mut sections = Vec::new();
        for ((day, count, top), artist) in rows.into_iter().zip(artists_by_day) {
            let mut lines = vec![format!("**{}** · {}", day_label(day), crate::bot::count(count, "play"))];
            if let Some(tags) = artist.and_then(|name| tags.get(name)).and_then(Option::as_deref) {
                lines.push(format!("-# {}", escape(tags)));
            }
            const LABELS: [&str; 3] = ["Artist", "Album", "Track"];
            for (slot, (id, plays)) in top.into_iter().enumerate().filter_map(|(slot, row)| Some((slot, row?))) {
                let name = names[slot].get(&id).map_or("?", String::as_str);
                lines.push(format!("{}: **{}** · {}", LABELS[slot], escape(name), crate::bot::count(plays, "play")));
            }
            sections.push(lines.join("\n"));
        }
        let slice = stats::range(&h.entries, h.tz.start(shown[shown.len() - 1]), h.tz.start(shown[0] + 1));
        let plays: usize = shown.iter().map(|d| h.day(*d).len()).sum();
        let tracks = stats::top(slice, h.key(Kind::Track)).len();
        let footer = format!(
            "Page {}/{pages} · {}: {} · {} · {:.1} a day\n{}",
            page + 1,
            crate::bot::count(shown.len(), "day"),
            crate::bot::count(tracks, "different track"),
            crate::bot::count(plays, "play"),
            plays as f64 / shown.len() as f64,
            h.tz_note()
        );
        let embed = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Daily overview for {}", ctx.name).chars().take(256).collect::<String>())
            .description(sections.join("\n\n").chars().take(4096).collect::<String>())
            .footer(EmbedFooterBuilder::new(footer))
            .build();
        let components = if pages > 1 { vec![page_buttons(owner_discord, today, page, pages, target_uid)] } else { Vec::new() };
        Ok(Out { embed: with_note(embed, note), components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None })
    }

    async fn art_for_id(&self, kind: Kind, id: i32, raw_name: &str) -> Art {
        match kind {
            Kind::Artist => self.art(Kind::Artist, raw_name, None, None, serde_json::Value::Null).await,
            Kind::Album | Kind::Track => match self.db().name_parts(kind, &[id]).await.ok().and_then(|mut m| m.remove(&id)) {
                Some((artist, name)) if kind == Kind::Album => self.art(Kind::Album, &artist, None, Some(&name), serde_json::Value::Null).await,
                Some((artist, name)) => self.art(Kind::Track, &artist, Some(&name), None, serde_json::Value::Null).await,
                None => Art::default(),
            },
        }
    }

    async fn streak(&self, h: &Hist) -> Result<EmbedBuilder> {
        let mut lines = Vec::new();
        let mut started = None;
        let mut best: Option<(Kind, i32, String)> = None;
        for kind in [Kind::Artist, Kind::Album, Kind::Track] {
            if let Some((id, n, t)) = stats::streak(&h.entries, h.key(kind)).filter(|s| s.1 >= 2) {
                let raw = self.db().names(kind, &[id]).await?.remove(&id).unwrap_or_else(|| "?".into());
                lines.push(format!("{}: **{}**, {} in a row", capitalized(&kind_word(kind)[..kind_word(kind).len() - 1]), escape(&raw), crate::bot::count(n, "play")));
                started = started.min(Some(t)).or(Some(t));
                best = Some((kind, id, raw));
            }
        }
        Ok(match (started, best) {
            (Some(t), Some((kind, id, raw))) => {
                let art = self.art_for_id(kind, id, &raw).await;
                let mut meta = vec![format!("Started {}", ago(t))];
                if let Some(mb) = crate::art::mb_url(kind, &art) {
                    meta.push(format!("[MusicBrainz]({mb})"));
                }
                crate::art::apply_art(embed("Current streak".into(), format!("{}\n-# {}", lines.join("\n"), meta.join(" · "))), &art)
                    .color(self.accent_color(&art))
            }
            _ => embed("Current streak".into(), "No streak: your last two listens are by different artists.".into()),
        })
    }

    pub(crate) async fn collaborations(&self, h: &Hist, from: i64, name: &str, label: &str) -> Result<EmbedBuilder> {
        let slice = stats::range(&h.entries, from, i64::MAX);
        let title = format!("Top collaborations · {name} · {label}");
        let mut groups = HashMap::new();
        let mut total = 0;
        for e in slice.iter().filter(|e| h.credits.contains_key(&e.recording)) {
            let mut artists: Vec<_> = h.key(Kind::Artist)(e).collect();
            artists.sort_unstable();
            artists.dedup();
            if artists.len() < 2 { continue }
            let tracks = groups.entry(artists).or_insert_with(HashMap::new);
            *tracks.entry(e.recording).or_insert(0u32) += 1;
            total += 1;
        }
        if groups.is_empty() {
            return Ok(embed(title, "No plays with multiple credited artists in this period. ListenBrainz needs a recording ID and artist credits to count a collaboration.".into()));
        }
        let mut rows: Vec<_> = groups.into_iter().map(|(artists, tracks)| {
            let plays = tracks.values().sum::<u32>();
            let best = tracks.into_iter().max_by_key(|&(id, n)| (n, std::cmp::Reverse(id))).unwrap();
            (artists, plays, best)
        }).collect();
        rows.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let summary = format!("{} across {} · **{:.1}%** of all plays in this period",
            crate::bot::bold_count(total, "play"), crate::bot::count(rows.len(), "lineup"), 100.0 * total as f64 / slice.len() as f64);
        rows.truncate(10);
        let artists = self.names_of(Kind::Artist, rows.iter().flat_map(|r| r.0.iter().take(3).copied())).await?;
        let tracks = self.db().name_parts(Kind::Track, &rows.iter().map(|r| r.2.0).collect::<Vec<_>>()).await?;
        let lines = numbered(rows.iter().map(|(ids, plays, (best, n))| {
            let mut lineup = ids.iter().take(3).map(|id| crate::draw::clip(&artists[id], 34)).collect::<Vec<_>>().join(" × ");
            if ids.len() > 3 { lineup.push_str(&format!(" +{}", ids.len() - 3)); }
            format!("**{lineup}** · {}\n-# Most played · {} ({})", crate::bot::count(*plays, "play"),
                escape(&crate::draw::clip(tracks.get(best).map_or("?", |t| &t.1), 68)), crate::bot::count(*n, "play"))
        }));
        Ok(embed(title, format!("{summary}\n\n{lines}")).footer(EmbedFooterBuilder::new("Each play counts once for the full credited lineup")))
    }

    /// Plays, new artists, the busiest day and the top 5 of each kind in [from, to).
    async fn summary(&self, h: &Hist, from: i64, to: i64, title: String) -> Result<EmbedBuilder> {
        let slice = stats::range(&h.entries, from, to);
        if slice.is_empty() {
            return Ok(embed(title, "No listens in this period.".into()));
        }
        let first = stats::first_plays(&h.entries, h.key(Kind::Artist));
        let [artists, albums, tracks] = [Kind::Artist, Kind::Album, Kind::Track].map(|k| stats::top(slice, h.key(k)));
        let new = artists.iter().filter(|(k, _)| first[k] >= slice[0].ts).count();
        let days = stats::buckets(slice, |ts| h.tz.day(ts));
        let (&day, &peak) = days.iter().max_by_key(|&(_, n)| n).unwrap();
        let mut desc = format!(
            "{} · {}{} · {} · {}\nBusiest day: {} with {}",
            crate::bot::bold_count(slice.len(), "play"),
            crate::bot::bold_count(artists.len(), "artist"),
            // When every artist is new (a short history), "(188 new)" only repeats the count.
            if new < artists.len() { format!(" ({} new)", crate::bot::num(new)) } else { String::new() },
            crate::bot::bold_count(albums.len(), "album"),
            crate::bot::bold_count(tracks.len(), "track"),
            day_label(day),
            crate::bot::count(peak, "play"),
        );
        desc.push_str(&format!("\n{} · **{:.1}** plays per active day · {} played once",
            crate::bot::count(days.len(), "active day"), slice.len() as f64 / days.len() as f64,
            crate::bot::count(tracks.iter().filter(|r| r.1 == 1).count(), "track")));
        if let Some(line) = h.credit_summary(slice) {
            desc.push_str(&format!("\n{line}"));
        }
        for (kind, all) in [(Kind::Artist, &artists), (Kind::Album, &albums), (Kind::Track, &tracks)] {
            let top = &all[..all.len().min(5)];
            let names = self.names_of(kind, top.iter().map(|t| t.0)).await?;
            desc.push_str(&format!("\n\n**Top {}**\n{}", kind_word(kind), numbered(top.iter().map(|(k, n)| format!("{} · {} · {:.1}%", crate::draw::clip(&names[k], 135), crate::bot::count(*n, "play"), crate::fun::percent(f64::from(*n), slice.len() as f64))))));
        }
        Ok(embed(title, desc))
    }

    /// Only with members of this server: a mention is just an id, and hidden (`/privacy`) users appear only in their own servers.
    async fn taste(&self, mine: &Hist, theirs: &Hist, other: &User, kind: Kind, from: i64, label: &str) -> Result<Embed> {
        let count = |h: &Hist| -> (HashMap<i32, i64>, i64) {
            let slice = stats::range(&h.entries, from, i64::MAX);
            let plays: HashMap<i32, i64> = stats::top(slice, h.key(kind)).into_iter().map(|(k, n)| (k, i64::from(n))).collect();
            // A listen counts for each credited artist, so the shares are of all artist plays, not of the listens.
            let total = plays.values().sum();
            (plays, total)
        };
        let ((a, at), (b, bt)) = (count(mine), count(theirs));
        let score = stats::affinity(&a, at, &b, bt) * 100.0;
        let mut shared: Vec<(i32, i64, i64)> = a.iter().filter_map(|(k, pa)| b.get(k).map(|pb| (*k, *pa, *pb))).collect();
        shared.sort_unstable_by_key(|(k, pa, pb)| (std::cmp::Reverse((*pa * bt).min(*pb * at)), *k));
        let mut only_theirs: Vec<(i32, i64)> = b.iter().filter(|(k, _)| !a.contains_key(k)).map(|(&k, &p)| (k, p)).collect();
        only_theirs.sort_unstable_by_key(|&(k, p)| (std::cmp::Reverse(p), k));
        let rec_ids: Vec<i32> = only_theirs.iter().take(3).map(|r| r.0).collect();
        let shared_ids: Vec<i32> = shared.iter().take(15).map(|s| s.0).collect();
        let names = self.names_of(kind, shared_ids.iter().chain(&rec_ids).copied()).await?;
        let lines = shared.iter().take(15).map(|(k, pa, pb)| format!("**{}** · {} / {}", crate::draw::clip(&names[k], 140), crate::bot::num(*pa), crate::bot::num(*pb)));
        let noun = &kind_word(kind)[..kind_word(kind).len() - 1];
        let mut desc = format!(
            "**{score:.1}%** match · {}\n{} only in yours · {} only in theirs\n\n**Your plays / their plays**\n{}",
            crate::bot::count(shared.len(), &format!("shared {noun}")),
            crate::bot::num(a.len() - shared.len()), crate::bot::num(only_theirs.len()),
            if shared.is_empty() { format!("No shared {} in this period.", kind_word(kind)) } else { numbered(lines) }
        );
        if !rec_ids.is_empty() {
            let recs: Vec<String> = only_theirs.iter().take(3).map(|(k, p)| format!("{} ({p})", crate::draw::clip(&names[k], 120))).collect();
            desc.push_str(&format!("\n\n**Try from {}'s top**\n{}", escape(&other.lb_name), recs.join(", ")));
        }
        Ok(embed(format!("Taste: you vs {} ({label})", other.lb_name), desc).url(crate::lb::profile_url(&other.lb_name)).build())
    }

    pub(crate) async fn affinity_turn(&self, ctx: &Ctx, page: usize) -> Result<Out> {
        let Some(guild) = ctx.guild else { return Ok(roster_pending().into()) };
        let Some(user) = self.registered(ctx).await? else { return Ok(crate::bot::login_first()) };
        let Some(h) = self.load_since(&user, i64::MIN).await? else { return Ok(account_changed().into()) };
        self.affinity(ctx, &user, &h, guild, Some(page)).await
    }

    async fn affinity(&self, ctx: &Ctx, user: &User, h: &Hist, guild: i64, turn: Option<usize>) -> Result<Out> {
        use futures_util::StreamExt;
        const SIZE: usize = 10;
        let Some(ticket) = self.roster_ticket(guild) else { return Ok(roster_pending().into()) };
        let all = stats::top(&h.entries, h.key(Kind::Artist));
        let my_total: i64 = all.iter().map(|r| i64::from(r.1)).sum();
        if my_total == 0 {
            return Ok(reply("You need artist plays to compare with this server.").into());
        }
        let mine: HashMap<i32, i64> = all.into_iter().take(500).map(|(k, n)| (k, i64::from(n))).collect();
        let ids: Vec<i32> = mine.keys().copied().collect();
        let eligible = |(id, _, lb, plays): &(i32, String, String, i32)| {
            *id != user.id && !lb.eq_ignore_ascii_case(&user.lb_name) && *plays > 0
        };
        let mut members = self.db().server_members(guild, i64::MAX).await?;
        members.retain(eligible);
        let lb = &self.ingest.lb;
        // Bound cold lookups independently of guild size. Page turns only read cached data.
        if turn.is_none() && !members.is_empty() {
            let mut cold = vec![user.lb_name.clone()];
            for (_, _, name, _) in &members {
                if !lb.profiles.contains_key(name) {
                    cold.push(name.clone());
                    if cold.len() == 33 { break }
                }
            }
            // Let a slow batch finish for later commands without holding the Discord reply open.
            if (cold.len() > 1 || !lb.profiles.contains_key(&user.lb_name))
                && let Ok(permit) = lb.profile_batches.clone().try_acquire_owned()
            {
                let ingest = self.ingest.clone();
                let task = tokio::spawn(crate::lb::in_background(async move {
                    let _permit = permit;
                    let fetch = futures_util::stream::iter(cold).for_each_concurrent(3, |name| {
                        let lb = &ingest.lb;
                        async move { lb.taste_profile(&name).await; }
                    });
                    let _ = tokio::time::timeout(std::time::Duration::from_secs(60), fetch).await;
                }));
                let _ = tokio::time::timeout(std::time::Duration::from_secs(3), task).await;
                // A block or unlink during the wait must also remove zero-overlap neighbors.
                members = self.db().server_members(guild, i64::MAX).await?;
                members.retain(eligible);
            }
        }
        if members.is_empty() {
            return Ok(reply("No other ranked listeners here yet. Members can link their ListenBrainz accounts with `/login`.").into());
        }
        let own = lb.profiles.get(&user.lb_name).await.unwrap_or_default();
        let mut others: HashMap<i32, (i64, HashMap<i32, i64>)> = HashMap::new();
        for (uid, _, total, artist, plays) in self.db().member_artist_plays(guild, &ids).await? {
            others.entry(uid).or_insert_with(|| (total, HashMap::new())).1.insert(artist, plays);
        }
        let mut ranked = Vec::new();
        let mut complete = 0;
        for (uid, name, account, _) in members {
            let (total, plays) = others.remove(&uid).unwrap_or_default();
            let artists = stats::affinity(&plays, total, &mine, my_total);
            let other = lb.profiles.get(&account).await.unwrap_or_default();
            let genres = overlap(&own.genres, &other.genres);
            let countries = overlap(&own.countries, &other.countries);
            complete += usize::from(genres.is_some() && countries.is_some());
            let (score, detail) = neighbor_score(artists, genres, countries);
            let strongest = plays.iter().max_by_key(|&(&id, &n)| ((n * my_total).min(mine[&id] * total), std::cmp::Reverse(id))).map(|(&id, _)| id);
            ranked.push((score, uid, name, account, detail, plays.len(), strongest));
        }
        ranked.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(b.5.cmp(&a.5)).then(a.1.cmp(&b.1)));
        let pages = ranked.len().div_ceil(SIZE);
        let page = turn.unwrap_or(0).min(pages - 1);
        let start = page * SIZE;
        let shown = &ranked[start..(start + SIZE).min(ranked.len())];
        let names = self.names_of(Kind::Artist, shown.iter().filter_map(|r| r.6)).await?;
        if self.roster_ticket(guild) != Some(ticket) { return Ok(roster_pending().into()) }
        let lines = shown.iter().enumerate().map(|(i, (score, _, name, account, detail, shared, best))| {
            let artist = best.map(|id| format!(" · {}", crate::draw::clip(&names[&id], 40))).unwrap_or_default();
            format!("{}\\. **{:.0}%** · [{}]({}) · {shared} shared artist{plural}{artist}\n-# {detail}", start + i + 1,
                score * 100.0, crate::bot::link_text(name), crate::lb::profile_url(account), plural = if *shared == 1 { "" } else { "s" })
        }).collect::<Vec<_>>();
        let mut footer = format!("Page {}/{pages} · {} compared · Your top {}\nWeighted match: 60% artists · 30% genres · 10% countries",
            page + 1, crate::bot::count(ranked.len(), "listener"), crate::bot::count(mine.len(), "artist"));
        if complete < ranked.len() {
            footer.push_str(&format!("\n{} with partial data · Only available scores count", crate::bot::count(ranked.len() - complete, "listener")));
        }
        let card = embed(format!("Closest taste matches for {}", ctx.name), lines.join("\n"))
            .footer(EmbedFooterBuilder::new(footer)).build();
        let mut out = Out::from(with_note(card, user.indexing_note()));
        if pages > 1 {
            out.components.push(crate::social::pager_row(&format!("aff:{}", ctx.discord_id), page, pages));
        }
        Ok(out.with_reexport(ctx.discord_id, true, user))
    }

    async fn iceberg(&self, ctx: &Ctx, h: &Hist, from: i64, label: &str, note: Option<&str>) -> Result<Out> {
        let slice = stats::range(&h.entries, from, i64::MAX);
        let plays = stats::top(slice, |e| h.artist_identities(e)).into_iter()
            .map(|(id, count)| (id, i64::from(count))).collect();
        let (ranked, mbids) = self.ranked_artists(plays, 50).await?;
        if ranked.is_empty() {
            return Ok(reply(format!("No listens ({label}).")).into());
        }
        let artists: Vec<_> = ranked.into_iter().map(|(id, _)| id).collect();
        self.iceberg_picture(&ctx.name, label, &artists, &mbids, "Top 50 artists", note).await
    }

    /// Draw ranked artists with their already resolved MusicBrainz IDs.
    pub(crate) async fn iceberg_picture(
        &self, title: &str, label: &str, artists: &[i32], mbids: &HashMap<i32, String>, what: &str, note: Option<&str>,
    ) -> Result<Out> {
        let counts = self.popularity("artist", &mbids.values().map(String::as_str).collect::<Vec<_>>()).await?;
        let names = self.db().names(Kind::Artist, artists).await?;
        let mut tiers: Vec<Vec<String>> = vec![Vec::new(); stats::TIERS.len()];
        let mut unknown = 0;
        for a in artists {
            match mbids.get(a).and_then(|m| counts.get(m)) {
                Some(&(listeners, _)) => tiers[stats::tier(listeners)].push(names.get(a).cloned().unwrap_or_else(|| "?".into())),
                None => unknown += 1,
            }
        }
        let shown: usize = tiers.iter().map(|names| names.len().min(crate::iceberg::PER_TIER)).sum();
        let (title, label) = (title.to_owned(), label.to_owned());
        let parent = tracing::Span::current();
        let png = tokio::task::spawn_blocking(move || parent.in_scope(|| crate::iceberg::render(&title, &label, &tiers))).await??;
        let mut footer = format!("{what} · {shown} shown · deeper = fewer ListenBrainz listeners");
        if unknown > 0 {
            footer.push_str(&format!(" · {unknown} not found on ListenBrainz"));
        }
        Ok(picture("iceberg.png", png, footer, note))
    }

    async fn receipt(&self, h: &Hist, user: &User, from: i64, label: &str) -> Result<EmbedBuilder> {
        let slice = stats::range(&h.entries, from, i64::MAX);
        let all = stats::top(slice, h.key(Kind::Track));
        let top = &all[..all.len().min(12)];
        let names = self.db().names(Kind::Track, &top.iter().map(|t| t.0).collect::<Vec<_>>()).await?;
        let items: Vec<(u32, &str)> = top.iter().map(|(k, n)| (*n, names.get(k).map_or("?", String::as_str))).collect();
        Ok(embed(String::new(), format_receipt(&user.lb_name, label, &items, all.len(), slice.len())))
    }
}

fn clean_receipt_cell(s: &str) -> String {
    // Backticks would close the Discord code block and newlines would inject forged rows.
    s.chars().map(|c| match c { '`' => '\'', '\r' | '\n' => ' ', c => c }).collect()
}

fn format_receipt(lb_name: &str, label: &str, items: &[(u32, &str)], tracks: usize, total: usize) -> String {
    const WIDTH: usize = 44;
    let rule = "-".repeat(WIDTH);
    let header = format!("{} · {label}", clean_receipt_cell(lb_name));
    let mut text = format!("{:^WIDTH$}\n{:^WIDTH$}\n{rule}\nQTY  ITEM\n", "LISTENBRAINZ RECEIPT", header);
    for (n, raw) in items {
        let cell = clean_receipt_cell(raw);
        let item: String = if cell.chars().count() > WIDTH - 5 {
            cell.chars().take(WIDTH - 6).chain(['…']).collect()
        } else {
            cell
        };
        text.push_str(&format!("{n:>3}  {item}\n"));
    }
    text.push_str(&format!("{rule}\nTOTAL PLAYS{:>w$}\nTRACKS{:>v$}\n{rule}\n{:^WIDTH$}", total, tracks, "THANK YOU FOR LISTENING", w = WIDTH - 11, v = WIDTH - 6));
    format!("```\n{text}\n```")
}

fn pct_delta(plays: usize, before: usize) -> f64 {
    let p = ((plays as f64 / before as f64 - 1.0) * 100.0).round();
    if p == 0.0 { 0.0 } else { p }
}

/// A reply that is one picture, with a footer.
pub(crate) fn picture(file: &str, png: Vec<u8>, footer: String, note: Option<&str>) -> Out {
    let mut embed = EmbedBuilder::new().color(ARCHIVE_COLOR).footer(EmbedFooterBuilder::new(footer));
    if let Ok(img) = ImageSource::attachment(file) {
        embed = embed.image(img);
    }
    Out { embed: with_note(embed.build(), note), components: Vec::new(), below: Vec::new(), overflow: None, files: vec![Attachment::from_bytes(file.into(), png, 0)], reexport_owner: None }
}

pub(crate) fn embed(title: String, desc: String) -> EmbedBuilder {
    let mut e = EmbedBuilder::new().color(ARCHIVE_COLOR).description(desc.chars().take(4096).collect::<String>());
    if !title.is_empty() {
        e = e.title(title.chars().take(256).collect::<String>());
    }
    e
}

pub(crate) fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// A leading goal, only when a name follows it: `,apc 1000 Radiohead`, but `,apc 311` is the artist 311.
fn goal_and_name(arg: &str) -> (Option<i64>, &str) {
    match arg.split_once(' ').map(|(n, a)| (n.replace(',', "").parse(), a)) {
        Some((Ok(n), a)) => (Some(n), a.trim()),
        _ => (None, arg),
    }
}

/// When `matching` listens reach `goal` at the rate of the period (default: the last month; all time: since the first play).
fn pace_desc(o: &Opts, total: i64, goal: i64, entries: &[Entry], matching: impl Fn(&Entry) -> bool) -> String {
    let (from, label) = match o.period.clone() {
        Some((Some(d), l)) => (now() - d * DAY, format!("last {l}")),
        Some((None, l)) => (entries.iter().find(|e| matching(e)).map_or(now(), |e| e.ts), l),
        None => (now() - 30 * DAY, "last month".to_owned()),
    };
    let recent = stats::range(entries, from, i64::MAX).iter().filter(|e| matching(e)).count() as f64;
    let per_day = recent / ((now() - from) as f64 / DAY as f64).max(1.0);
    pace_text(total, goal, per_day, &label, now())
}

fn pace_text(total: i64, goal: i64, per_day: f64, label: &str, current: i64) -> String {
    const MAX_DISCORD_TS: f64 = 253_402_300_799.0;
    if goal <= total {
        return format!("You're already past **{goal}**: you have **{total}** plays.");
    }
    if per_day <= 0.0 {
        return format!("No plays ({label}), so there's no pace to go by. You have **{total}** plays.");
    }
    // Two decimals below one a day, so the rate shown agrees with the date it leads to (0.066 is not "0.1").
    let rate = match per_day {
        r if r < 0.005 => "<0.01".to_owned(),
        r if r < 1.0 => format!("{r:.2}").trim_end_matches('0').trim_end_matches('.').to_owned(),
        r => format!("{r:.1}").trim_end_matches(".0").to_owned(),
    };
    let wait_secs = (goal - total) as f64 / per_day * DAY as f64;
    let (goal, total) = (crate::bot::num(goal), crate::bot::num(total));
    if !wait_secs.is_finite() || current as f64 + wait_secs > MAX_DISCORD_TS {
        let years = wait_secs / (365.25 * DAY as f64);
        if years.is_finite() && years <= 1_000_000.0 {
            return format!("At **{rate}** plays a day ({label}), you'll reach **{goal}** plays in about **{years:.0}** years.\nYou have **{total}** now.");
        }
        return format!("At **{rate}** plays a day ({label}), reaching **{goal}** plays is thousands of years away.\nYou have **{total}** now.");
    }
    let eta = current + wait_secs.round() as i64;
    format!("At **{rate}** plays a day ({label}), you'll reach **{goal}** plays on {} ({}).\nYou have **{total}** now.", date(eta), ago(eta))
}

#[cfg(test)]
mod tests {
    #[test]
    fn neighbor_components_handle_missing_and_disjoint_profiles() {
        let a = HashMap::from([("rock".into(), 5)]);
        let b = HashMap::from([("jazz".into(), 2)]);
        assert_eq!(overlap(&a, &HashMap::new()), None);
        assert_eq!(overlap(&a, &b), Some(0.0));
        assert_eq!(neighbor_score(0.5, None, None).0, 0.5);
        assert_eq!(neighbor_score(0.0, Some(1.0), Some(1.0)).0, 0.4);
        assert_eq!(neighbor_score(0.5, Some(1.0), None).0, 6.0 / 9.0);
        assert_eq!(affinity_button("aff:42:9:3"), Some((42, 9)));
        assert_eq!(affinity_button("aff:42:9:4"), None);
    }

    #[test]
    fn day_reports_respect_local_midnight_empty_periods_and_ties() {
        let tz = Tz::new(Some("Europe/Istanbul"));
        let day = stats::days_from_civil(2026, 12, 12);
        let at = |ts| Entry { ts, ..Default::default() };
        let start = tz.start(day);
        let entries = [at(start - 1), at(start), at(start + 1)];
        assert!(day_report(&entries, &tz, false).contains("2 active days · **1.5**"));
        assert!(day_report(&entries, &tz, true).lines().next().unwrap().contains("12 Dec 2026 · **2**"));
        for ranked in [false, true] {
            assert_eq!(day_report(&[], &tz, ranked), "No plays in this period.");
        }
        for n in [9, 10, 11] {
            let entries: Vec<_> = (0..n).map(|i| at(tz.start(day + i))).collect();
            let text = day_report(&entries, &tz, true);
            assert_eq!(text.lines().count(), n.min(10) as usize);
            assert!(text.lines().next().unwrap().contains(&day_label(day + n - 1)));
        }
    }

    #[test]
    fn overview_shares_tag_lookups_for_repeated_artists() {
        assert_eq!(super::unique_tag_names(&[Some("A"), Some("B"), Some("A"), None]), ["A", "B"]);
    }

    use super::*;

    #[test]
    fn listenbrainz_names_skip_periods() {
        assert_eq!(lb_user("week zoltirik").as_deref(), Some("zoltirik"));
        assert_eq!(lb_user("@rob 30d").as_deref(), Some("rob"));
        assert_eq!(lb_user(" month "), None);
        assert_eq!(lb_user(""), None);
    }

    #[test]
    fn options_and_mentions() {
        let o = opts("tracks 2,000 week Radiohead live");
        assert_eq!((o.kind, o.number), (Some(Kind::Track), Some(2000)));
        assert_eq!(o.period.map(|p| p.0), Some(Some(7)));
        assert_eq!(opts(""), Opts::default());
        assert_eq!(mention("<@!123> month"), Some((123, "month")));
        assert_eq!(mention("<@45>"), Some((45, "")));
        assert_eq!(mention("someone"), None);
        assert_eq!(numbered(["a".into(), "b".into()]), "1\\. a\n2\\. b");
        assert_eq!(capitalized("albums"), "Albums");
        assert_eq!(goal_and_name("1,000 Radiohead"), (Some(1000), "Radiohead"));
        // Page buttons: unique ids (Discord rejects duplicates), the current page's way disabled, ids read back.
        let Component::ActionRow(row) = page_buttons(7, 20_000, 0, 3, None) else { panic!("not a row") };
        let buttons: Vec<_> = row.components.iter().map(|c| match c { Component::Button(b) => b, _ => panic!() }).collect();
        let ids: std::collections::HashSet<_> = buttons.iter().map(|b| b.custom_id.clone()).collect();
        assert_eq!(ids.len(), 4);
        assert_eq!(buttons.iter().map(|b| b.disabled).collect::<Vec<_>>(), [true, true, false, false]);
        assert_eq!(overview_button(buttons[3].custom_id.as_deref().unwrap()), Some((7, 20_000, 2, None)));
        let Component::ActionRow(other_row) = page_buttons(7, 20_000, 0, 3, Some(42)) else { panic!("not a row") };
        let other_btn = match &other_row.components[2] { Component::Button(b) => b, _ => panic!() };
        assert_eq!(overview_button(other_btn.custom_id.as_deref().unwrap()), Some((7, 20_000, 1, Some(42))));
        assert_eq!(overview_button("other:1"), None);
        assert_eq!(goal_and_name("Radiohead"), (None, "Radiohead"));
        assert_eq!(goal_and_name("311"), (None, "311"), "a lone number is an artist");
        assert_eq!(goal_and_name("The 1975"), (None, "The 1975"));
        assert_eq!(goal_and_name("0 50 Cent"), (Some(0), "50 Cent"), "slash: goal 0 is the default goal");
        assert_eq!(goal_and_name("500 "), (Some(500), ""), "slash: no artist is what's playing");
        assert_eq!(extract_mention("500 "), (None, "500 ".into()), "trailing sentinel must survive extract_mention");
        assert_eq!(extract_mention("foo  bar"), (None, "foo  bar".into()), "internal spaces stay intact without a mention");
        assert_eq!(extract_mention("<@123> 500"), (Some(123), "500".into()));
        assert_eq!(extract_mention("500 <@!123>"), (Some(123), "500".into()));
        assert_eq!(extract_mention("a <@42> b"), (Some(42), "a b".into()));
    }

    #[test]
    fn pace_and_receipt_edge_cases() {
        let now_ts = 1_750_000_000;
        assert!(pace_text(100, 100, 1.0, "last month", now_ts).contains("already past"));
        assert!(pace_text(100, 200, 0.0, "last month", now_ts).contains("no pace to go by"));
        assert!(pace_text(10, 100, 0.01, "last month", now_ts).contains("**0.01** plays a day"));
        assert!(pace_text(2, 10, 0.066, "last month", now_ts).contains("**0.07** plays a day"));
        assert!(pace_text(2, 10, 0.5, "last month", now_ts).contains("**0.5** plays a day"));
        assert!(pace_text(2, 10, 0.996, "last month", now_ts).contains("**1** plays a day"));
        assert!(pace_text(2, 10_000, 2.0, "last month", now_ts).contains("At **2** plays a day (last month)"));
        assert!(pace_text(2, 10, 0.001, "last month", now_ts).contains("**<0.01** plays a day"));
        assert!(pace_text(10, i64::MAX, 0.01, "last month", now_ts).contains("thousands of years away"));
        assert_eq!(format!("{:+.0}%", pct_delta(999, 1000)), "+0%");

        let rendered = format_receipt("user`\ninjected", "month", &[(3, "Song`\r\nfake line")], 1, 3);
        // Only the opening and closing fence may hold triple backticks.
        assert_eq!(rendered.matches("```").count(), 2);
        assert!(!rendered.contains("fake line\nTOTAL"));
    }
}
