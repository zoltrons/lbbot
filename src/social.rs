//! Core `.fmbot`-style stats, info cards, persistent server crowns, server leaderboards,
//! server moderation (`block`/`unblock`/`selfblock`), pagination, and namesake disambiguation.

use std::collections::HashMap;

use anyhow::Result;
use futures_util::{StreamExt as _, TryStreamExt as _};
use twilight_model::{
    channel::message::{
        Component, Embed, EmojiReactionType,
        component::{ActionRow, Button, ButtonStyle, SelectMenu, SelectMenuOption, SelectMenuType},
        embed::EmbedField,
    },
    id::Id,
    util::ImageHash,
};
use twilight_util::builder::embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFooterBuilder, ImageSource};

use crate::{
    art::with_art,
    bot::{ARCHIVE_COLOR, Bot, COLOR, Ctx, Out, PERIOD_CHOICES, bold_count, count, escape, link_text, num, reply},
    db::{IdentityMatch, Kind, User},
    hist::{
        account_changed, ago, date, embed, extract_mention, kind_word, lb_user, member_missing,
        now, numbered, opts, roster_pending, since, with_note,
    },
    stats::{self, DAY},
};

pub(crate) const PAGE_SIZE: usize = 15;
const LIVE_NOTE: &str = "Straight from ListenBrainz while the history imports.";
const OUTSIDER_NOTE: &str = "Not on the bot: straight from ListenBrainz.";
const STATS_NOTE: &str = "Live ListenBrainz stats while importing (imports/deletions can lag up to 2 weeks).";
const OUTSIDER_STATS_NOTE: &str = "Not on the bot — live ListenBrainz stats (imports/deletions can lag up to 2 weeks).";

// Leave room for 15 ranks, counts and shares, plus the title and import note in a 4000-character card.
fn list_name(escaped: &str) -> String {
    crate::draw::clip(&escaped.replace(['\n', '\r'], " "), 170)
}

fn now_playing_line(t: &crate::lb::TrackMetadata) -> String {
    format!("▶ **{}** — {} *(now playing)*", escape(&t.track_name), escape(&t.artist_name))
}

fn listen_line(title: &str, artist: &str, at: i64) -> String {
    format!("**{}** — {} · {}", escape(title), escape(artist), ago(at))
}

/// The ListenBrainz stats range that covers `days` (`None` = all time), with its label.
pub(crate) fn lb_range(days: Option<i64>) -> (&'static str, &'static str) {
    match days {
        Some(..=7) => ("week", "last week"),
        Some(..=30) => ("month", "last month"),
        Some(..=90) => ("quarter", "last quarter"),
        Some(..=182) => ("half_yearly", "last half year"),
        Some(..=365) => ("year", "last year"),
        _ => ("all_time", "all time"),
    }
}

fn kind_code(kind: Kind) -> char {
    match kind {
        Kind::Artist => 'a',
        Kind::Album => 'l',
        Kind::Track => 't',
    }
}

fn parse_kind_code(c: &str) -> Option<Kind> {
    match c {
        "a" => Some(Kind::Artist),
        "l" => Some(Kind::Album),
        "t" => Some(Kind::Track),
        _ => None,
    }
}

/// Generic `« ‹ › »` pager row. `prefix` precedes `:{target}:{slot}`, with an optional `suffix` after `:{slot}`.
pub(crate) fn pager_row_with_suffix(prefix: &str, suffix: &str, page: usize, pages: usize) -> Component {
    let targets = [0, page.saturating_sub(1), (page + 1).min(pages - 1), pages - 1];
    let components = ["«", "‹", "›", "»"]
        .into_iter()
        .zip(targets)
        .enumerate()
        .map(|(slot, (label, target))| {
            Component::Button(Button {
                custom_id: Some(format!("{prefix}:{target}:{slot}{suffix}")),
                disabled: target == page,
                emoji: None,
                id: None,
                label: Some(label.to_owned()),
                sku_id: None,
                style: ButtonStyle::Secondary,
                url: None,
            })
        })
        .collect();
    Component::ActionRow(ActionRow { components, id: None })
}

/// Generic `« ‹ › »` pager row without a trailing suffix.
pub(crate) fn pager_row(prefix: &str, page: usize, pages: usize) -> Component {
    pager_row_with_suffix(prefix, "", page, pages)
}

/// Quick WhoKnows button attached to `,np` in servers.
pub(crate) fn np_wk_button(artist_id: i32) -> Component {
    Component::ActionRow(ActionRow {
        components: vec![Component::Button(Button {
            custom_id: Some(format!("npwk:{artist_id}")),
            disabled: false,
            emoji: None,
            id: None,
            label: Some("WhoKnows".into()),
            sku_id: None,
            style: ButtonStyle::Secondary,
            url: None,
        })],
        id: None,
    })
}

/// Parses `npwk:{artist_id}`.
pub(crate) fn parse_np_wk(id: &str) -> Option<i32> {
    id.strip_prefix("npwk:")?.parse().ok()
}

/// Love / Hate buttons for `,np`.
pub(crate) fn np_feedback_buttons(owner: i64, recording_mbid: &str, active: Option<i16>) -> Vec<Component> {
    let love = Component::Button(Button {
        custom_id: Some(format!("npfb:l:{owner}:{recording_mbid}")),
        disabled: false,
        emoji: Some(EmojiReactionType::Unicode { name: "❤️".into() }),
        id: None,
        label: Some("Love".into()),
        sku_id: None,
        style: if active == Some(1) { ButtonStyle::Success } else { ButtonStyle::Secondary },
        url: None,
    });
    let hate = Component::Button(Button {
        custom_id: Some(format!("npfb:h:{owner}:{recording_mbid}")),
        disabled: false,
        emoji: Some(EmojiReactionType::Unicode { name: "💔".into() }),
        id: None,
        label: Some("Hate".into()),
        sku_id: None,
        style: if active == Some(-1) { ButtonStyle::Danger } else { ButtonStyle::Secondary },
        url: None,
    });
    vec![love, hate]
}

/// Love / Hate button row placed below the `,np` card container (Components V2 top-level Action Row).
/// Highlights the active button (`Success` for loved, `Danger` for hated) and uses `Secondary` when neutral.
#[cfg(test)]
pub(crate) fn np_feedback_row(owner: i64, recording_mbid: &str, active: Option<i16>) -> Component {
    Component::ActionRow(ActionRow { components: np_feedback_buttons(owner, recording_mbid, active), id: None })
}

/// Single-platform link button for `,np`: textless with the platform's custom emoji when available,
/// falling back to the platform name if its application emoji isn't loaded.
pub(crate) fn np_link_button(
    link: &crate::platforms::TrackLink,
    emojis: &std::collections::HashMap<crate::platforms::Platform, EmojiReactionType>,
) -> Component {
    let emoji = emojis.get(&link.platform).cloned();
    let label = emoji.is_none().then(|| link.platform.label().to_owned());
    Component::Button(Button {
        custom_id: None,
        disabled: false,
        emoji,
        id: None,
        label,
        sku_id: None,
        style: ButtonStyle::Link,
        url: Some(link.url.clone()),
    })
}

/// Overflow Menu (`type: 25`) with a single Overflow Menu Group containing link Menu Action Items
/// for tracks available on two or more public streaming platforms.
pub(crate) fn np_overflow_menu(
    links: &[crate::platforms::TrackLink],
    emojis: &std::collections::HashMap<crate::platforms::Platform, EmojiReactionType>,
) -> Option<crate::card::OverflowMenu> {
    if links.len() < 2 {
        return None;
    }
    let components = links
        .iter()
        .take(crate::platforms::MAX_OVERFLOW_LINKS)
        .map(|link| crate::card::MenuActionItem {
            kind: crate::card::MENU_ACTION_ITEM_TYPE,
            label: link.platform.label().to_owned(),
            style: crate::card::MENU_ACTION_ITEM_STYLE_LINK,
            url: link.url.clone(),
            emoji: emojis.get(&link.platform).map(crate::card::MenuEmoji::from),
        })
        .collect();
    Some(crate::card::OverflowMenu {
        kind: crate::card::OVERFLOW_MENU_TYPE,
        groups: vec![crate::card::OverflowMenuGroup {
            label: Some("Listen on".into()),
            components,
        }],
    })
}

/// Builds the top-level row(s) below the `,np` card: Love/Hate buttons (when `recording_mbid` is known)
/// plus a textless platform link button (1 link) or an Overflow Menu (2+ links).
pub(crate) fn np_below(
    owner: i64,
    recording_mbid: Option<&str>,
    active: Option<i16>,
    links: &[crate::platforms::TrackLink],
    emojis: &std::collections::HashMap<crate::platforms::Platform, EmojiReactionType>,
) -> (Vec<Component>, Option<crate::card::OverflowMenu>) {
    let mut buttons = recording_mbid
        .map(|rec| np_feedback_buttons(owner, rec, active))
        .unwrap_or_default();
    let overflow = match links {
        [single] => {
            buttons.push(np_link_button(single, emojis));
            None
        }
        many if many.len() >= 2 => np_overflow_menu(many, emojis),
        _ => None,
    };
    let below = if buttons.is_empty() {
        Vec::new()
    } else {
        vec![Component::ActionRow(ActionRow { components: buttons, id: None })]
    };
    (below, overflow)
}

/// Parses `npfb:{l|h}:{owner}:{recording_mbid}` into `(score, owner_discord_id, recording_mbid)`.
pub(crate) fn parse_np_feedback(id: &str) -> Option<(i8, i64, &str)> {
    let mut parts = id.strip_prefix("npfb:")?.splitn(3, ':');
    let score = match parts.next()? {
        "l" => 1,
        "h" => -1,
        _ => return None,
    };
    let owner: i64 = parts.next()?.parse().ok()?;
    let rec = parts.next()?;
    if crate::names::uuid(&serde_json::Value::String(rec.to_owned())).is_none() {
        return None;
    }
    Some((score, owner, rec))
}

pub(crate) fn parse_server_sort(arg: &str) -> (crate::db::ServerSort, String) {
    let mut sort = crate::db::ServerSort::Plays;
    let mut rest = Vec::new();
    for word in arg.split_whitespace() {
        match word.to_ascii_lowercase().as_str() {
            "listeners" | "listener" | "l" | "people" | "users" => sort = crate::db::ServerSort::Listeners,
            "avg" | "average" | "perlistener" => sort = crate::db::ServerSort::Avg,
            "plays" | "p" => sort = crate::db::ServerSort::Plays,
            _ => rest.push(word),
        }
    }
    (sort, rest.join(" "))
}

fn server_sort_row(owner: i64, kind: Kind, period_days: Option<i64>, active: crate::db::ServerSort) -> Component {
    let days = period_days.unwrap_or(0);
    let btn = |label: &str, sort: crate::db::ServerSort| {
        Component::Button(Button {
            custom_id: Some(format!("srv:{owner}:{}:{days}:{}", kind_code(kind), sort.code())),
            disabled: sort == active,
            emoji: None,
            id: None,
            label: Some(label.into()),
            sku_id: None,
            style: if sort == active { ButtonStyle::Primary } else { ButtonStyle::Secondary },
            url: None,
        })
    };
    Component::ActionRow(ActionRow {
        components: vec![
            btn("Plays", crate::db::ServerSort::Plays),
            btn("Listeners", crate::db::ServerSort::Listeners),
            btn("Avg/listener", crate::db::ServerSort::Avg),
        ],
        id: None,
    })
}

pub(crate) fn parse_server_sort_button(id: &str) -> Option<(i64, Kind, Option<i64>, crate::db::ServerSort)> {
    let mut p = id.split(':');
    (p.next() == Some("srv")).then_some(())?;
    let owner: i64 = p.next()?.parse().ok()?;
    let kind = parse_kind_code(p.next()?)?;
    let days: i64 = p.next()?.parse().ok()?;
    let sort = crate::db::ServerSort::from_code(p.next()?)?;
    p.next().is_none().then_some((owner, kind, (days > 0).then_some(days), sort))
}

/// Parses `wkp:{owner}:{kind}:{global}:{entity_id}:{page}:{slot}`.
pub(crate) fn parse_wk_button(id: &str) -> Option<(i64, Kind, bool, i32, usize)> {
    let mut p = id.strip_prefix("wkp:")?.split(':');
    Some((
        p.next()?.parse().ok()?,
        parse_kind_code(p.next()?)?,
        p.next()? == "1",
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
    ))
}

/// Parses `top:{owner}:{target_user_id}:{kind}:{days}:{page}:{slot}`.
pub(crate) fn parse_top_button(id: &str) -> Option<(i64, i32, Kind, i64, usize)> {
    let mut p = id.strip_prefix("top:")?.split(':');
    Some((
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
        parse_kind_code(p.next()?)?,
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
    ))
}

/// Parses `crp:{owner}:{target_user_id}:{page}:{slot}`.
pub(crate) fn parse_crowns_button(id: &str) -> Option<(i64, i32, usize)> {
    let mut p = id.strip_prefix("crp:")?.split(':');
    Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?))
}

/// Parses `ns:{owner}:{kind}:{global}`.
pub(crate) fn parse_namesake_select(id: &str) -> Option<(i64, Kind, bool)> {
    let mut p = id.strip_prefix("ns:")?.split(':');
    Some((p.next()?.parse().ok()?, parse_kind_code(p.next()?)?, p.next()? == "1"))
}

fn avatar_url(id: u64, avatar: Option<ImageHash>) -> String {
    match avatar {
        Some(hash) => {
            let ext = if hash.is_animated() { "gif" } else { "png" };
            format!("https://cdn.discordapp.com/avatars/{id}/{hash}.{ext}?size=256")
        }
        None => format!("https://cdn.discordapp.com/embed/avatars/{}.png", (id >> 22) % 6),
    }
}

/// Entries per top list on `/profile`.
const PROFILE_TOP: usize = 5;

fn top_field(kind: Kind, label: &str, lines: Vec<String>, none: &str) -> EmbedField {
    let value = if lines.is_empty() { none.to_owned() } else { numbered(lines) };
    EmbedField { inline: false, name: format!("Top {} ({label})", kind_word(kind)), value }
}

/// `/profile`'s period menu. `target` is the command's own argument (a mention, a ListenBrainz name, or empty for the
/// caller), so a pick reruns the command. Fits the 100 character id: MusicBrainz names have at most 64.
fn profile_menu(owner: i64, target: &str, days: Option<i64>) -> Component {
    let options = PERIOD_CHOICES
        .iter()
        .map(|(label, value)| SelectMenuOption {
            default: stats::period(value).is_some_and(|p| p.0 == days),
            description: None,
            emoji: None,
            label: (*label).to_owned(),
            value: (*value).to_owned(),
        })
        .collect();
    let menu = Component::SelectMenu(SelectMenu {
        channel_types: None,
        custom_id: format!("prf:{owner}:{target}"),
        default_values: None,
        disabled: false,
        id: None,
        kind: SelectMenuType::Text,
        max_values: Some(1),
        min_values: Some(1),
        options: Some(options),
        placeholder: Some("Top lists period".into()),
        required: None,
    });
    Component::ActionRow(ActionRow { components: vec![menu], id: None })
}

/// Parses `prf:{owner}:{target}`.
pub(crate) fn parse_profile_select(id: &str) -> Option<(i64, &str)> {
    let (owner, target) = id.strip_prefix("prf:")?.split_once(':')?;
    Some((owner.parse().ok()?, target))
}

impl Bot {
    /// Returns a select menu card when a typed name matches multiple MusicBrainz identities.
    pub(crate) async fn namesake_prompt(
        &self, ctx: &Ctx, kind: Kind, global: bool, base_id: i32, display: &str,
    ) -> Result<Out> {
        let guild = if global { None } else { ctx.guild };
        let candidates = self.db().namesake_candidates(kind, base_id, guild).await?;
        if candidates.is_empty() {
            return Ok(reply("That name matches more than one entry. Run the command without a name while playing the one you mean.").into());
        }
        let options: Vec<SelectMenuOption> = candidates
            .into_iter()
            .enumerate()
            .map(|(i, (id, hint, plays))| {
                let label = format!("{} (#{})", display.chars().take(80).collect::<String>(), i + 1);
                let desc = format!("{hint} · {}", count(plays, "play")).chars().take(100).collect();
                SelectMenuOption {
                    default: false,
                    description: Some(desc),
                    emoji: None,
                    label,
                    value: id.to_string(),
                }
            })
            .collect();
        let menu = Component::SelectMenu(SelectMenu {
            channel_types: None,
            custom_id: format!("ns:{}:{}:{}", ctx.discord_id, kind_code(kind), i32::from(global)),
            default_values: None,
            disabled: false,
            id: None,
            kind: SelectMenuType::Text,
            max_values: Some(1),
            min_values: Some(1),
            options: Some(options),
            placeholder: Some("Pick which one you mean…".into()),
            required: None,
        });
        let embed = embed(
            format!("Multiple matches for {display}"),
            "More than one match for this name. Pick one below:".into(),
        )
        .build();
        Ok(Out {
            embed,
            components: vec![Component::ActionRow(ActionRow { components: vec![menu], id: None })],
            below: Vec::new(),
            overflow: None,
            files: Vec::new(),
            reexport_owner: None,
        })
    }

    /// Refresh the two leading listeners and incumbent before opening the crown transaction.
    pub(crate) async fn checked_crown(&self, guild: i64, artist: i32)
        -> Result<(Vec<crate::db::WkRow>, Option<crate::db::CrownStatus>)>
    {
        let rows = self.db().who_knows_page(Kind::Artist, artist, Some(guild), 0, PAGE_SIZE as i64).await?;
        if !self.db().guild_settings(guild).await?.crowns_enabled {
            return Ok((rows, None));
        }
        let mut candidates = self.db().crown_holder_ids(guild, artist).await?;
        if candidates.is_empty() && rows.len() < 2 {
            return Ok((rows, None));
        }
        candidates.extend(rows.iter().take(2).map(|r| r.user_id));
        candidates.sort_unstable();
        candidates.dedup();
        let checks = candidates.iter().copied().map(|id| async move {
            let u = self.db().user(id).await.ok()?;
            if !u.indexed { return None; }
            self.ingest.refresh_for_command(&u).await.ok().flatten().map(|_| (id, u.lb_name))
        });
        let verified: HashMap<_, _> = futures_util::future::join_all(checks).await.into_iter().flatten().collect();
        if verified.len() != candidates.len() {
            return Ok((rows, None));
        }
        self.db().who_knows_and_reconcile_crown(guild, artist, PAGE_SIZE as i64, &verified).await
    }

    /// Renders a paginated WhoKnows page for a known entity ID (used by buttons, namesake picker, and `np` WhoKnows button).
    pub(crate) async fn wk_by_id(
        &self, ctx: &Ctx, user: &User, kind: Kind, global: bool, entity_id: i32, page: usize,
    ) -> Result<Out> {
        let guild = if global { None } else { ctx.guild };
        if !global && guild.is_none() {
            return Ok(reply(format!("Server WhoKnows only works in servers. Use {} for global.", self.cmd_mention("gwk"))).into());
        }
        let offset = (page * PAGE_SIZE) as i64;
        let check_crown = kind == Kind::Artist && !global && page == 0;
        let ready = !check_crown || matches!(self.ingest.refresh_for_command(user).await, Ok(Some(_)));
        let counts = async {
            if check_crown && ready && let Some(g) = guild {
                let ((rows, crown), own) = tokio::try_join!(
                    self.checked_crown(g, entity_id),
                    self.db().plays_in_scope(kind, entity_id, user.id, guild, global),
                )?;
                Ok::<_, anyhow::Error>((rows, own, crown, page))
            } else {
                let (mut rows, own) = tokio::try_join!(
                    self.db().who_knows_page(kind, entity_id, guild, offset, PAGE_SIZE as i64),
                    self.db().plays_in_scope(kind, entity_id, user.id, guild, global),
                )?;
                let mut page = page;
                if rows.is_empty() && page > 0 {
                    // An old button asked for a page past a list that has become shorter.
                    page = 0;
                    rows = self.db().who_knows_page(kind, entity_id, guild, 0, PAGE_SIZE as i64).await?;
                }
                Ok((rows, own, None, page))
            }
        };
        let Some((rows, own, crown, page)) = self.roster_read(guild, counts).await? else {
            return Ok(roster_pending().into());
        };
        let title = self
            .db()
            .names(kind, &[entity_id])
            .await?
            .remove(&entity_id)
            .unwrap_or_else(|| "?".into());
        let mut art = match kind {
            Kind::Artist => self.art(Kind::Artist, &title, None, None, serde_json::Value::Null).await,
            Kind::Album | Kind::Track => match self.db().name_parts(kind, &[entity_id]).await?.remove(&entity_id) {
                Some((artist, name)) => {
                    let (track, album) = if kind == Kind::Track { (Some(name.as_str()), None) } else { (None, Some(name.as_str())) };
                    self.art(kind, &artist, track, album, serde_json::Value::Null).await
                }
                None => Default::default(),
            },
        };
        let accent = self.accent_color(&art);
        let tags = art.tags.take();
        let listeners = rows.first().map_or(0, |r| r.listeners) as usize;
        let pages = listeners.div_ceil(PAGE_SIZE).max(1);
        let embed = self
            .who_knows_embed_paged(
                user, kind, own, global, ctx, &title, &rows, tags,
                user.indexing_note().or_else(|| (!ready).then_some("Showing cached counts while the refresh is incomplete.")),
                page, pages, crown.as_ref(),
            )
            .color(accent);
        let components = if pages > 1 {
            let prefix = format!("wkp:{}:{}:{}:{}", ctx.discord_id, kind_code(kind), i32::from(global), entity_id);
            vec![pager_row(&prefix, page, pages)]
        } else {
            Vec::new()
        };
        Ok(Out { embed: with_art(embed, art), components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None }
            .with_reexport(ctx.discord_id, true, user))
    }

    /// `,recent` / `,r` — shows the user's most recent 10 listens (plus now playing if active).
    pub(crate) async fn recent(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (target_id, rest) = extract_mention(arg);
        if let (None, Some(lb_name)) = (target_id, lb_user(&rest)) {
            let down = reply("ListenBrainz can't be reached right now.");
            let (found, out) = tokio::join!(self.outsider(&lb_name), self.recent_live(&lb_name, &lb_name, down, OUTSIDER_NOTE));
            if let Err(e) = found? {
                return Ok(e.into());
            }
            return out;
        }
        let (user, name, target_guild) = match self.resolve_target(ctx, caller, target_id).await? {
            Ok(r) => r,
            Err(e) => return Ok(e.into()),
        };
        if let Some(card) = self.first_import(&user, &name).await {
            return self.recent_live(&user.lb_name, &name, card, LIVE_NOTE).await;
        }
        let (now_playing, refreshed) = tokio::join!(
            self.ingest.lb.now_or_last(&user.lb_name),
            self.ingest.refresh_for_command(&user),
        );
        if let Err(e) = refreshed {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during recent failed");
        }
        let mut from = now() - 90 * DAY;
        let h = loop {
            let history = match target_guild {
                Some(g) => self.load_member(g, &user, from).await?,
                None => self.load_window(&user, from, false).await?.ok_or_else(account_changed),
            };
            let h = match history {
                Ok(h) => h,
                Err(e) => return Ok(e.into()),
            };
            if from == i64::MIN || h.entries.len() >= 10 || h.listens <= h.entries.len() as i32 {
                break h;
            }
            from = i64::MIN;
        };
        let mut lines = Vec::new();
        if let Ok(Some((t, None, _))) = now_playing {
            lines.push(now_playing_line(&t));
        }
        let recent_entries: Vec<_> = h.entries.iter().rev().take(10).collect();
        let parts = self
            .db()
            .name_parts(Kind::Track, &recent_entries.iter().map(|e| e.track).collect::<Vec<_>>())
            .await?;
        for run in recent_entries.chunk_by(|a, b| a.recording_key() == b.recording_key()) {
            let e = run[0];
            let (artist, title) = parts.get(&e.track).map_or(("?", "?"), |(a, t)| (a.as_str(), t.as_str()));
            let mut line = listen_line(title, artist, e.ts);
            if run.len() > 1 {
                line.push_str(&format!(" · **{}×** in a row", run.len()));
            }
            lines.push(line);
        }
        if lines.is_empty() {
            lines.push("No listens yet.".into());
        }
        let footer = if recent_entries.is_empty() {
            format!("{} in total", count(h.listens, "play"))
        } else {
            let distinct = recent_entries.iter().map(|e| e.recording_key()).collect::<foldhash::HashSet<_>>().len();
            format!("{} in total · {} in the last {}", count(h.listens, "play"),
                count(distinct, "different track"), count(recent_entries.len(), "play"))
        };
        let e = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("Recent tracks · {name}"))
            .url(crate::lb::profile_url(&user.lb_name))
            .description(lines.join("\n"))
            .footer(EmbedFooterBuilder::new(footer))
            .build();
        Ok(Out::from(with_note(e, user.indexing_note())).with_reexport(ctx.discord_id, target_guild.is_none(), &user))
    }

    /// `,recent` while the first import runs: the listens straight from ListenBrainz, or the import's status
    /// when ListenBrainz can't be read either.
    async fn recent_live(&self, lb_name: &str, name: &str, status: Embed, note: &str) -> Result<Out> {
        let (playing, listens) = tokio::join!(self.ingest.lb.playing_now(lb_name, crate::lb::Prio::Command), self.ingest.lb.recent_listens(lb_name, 10));
        let Ok(listens) = listens else { return Ok(status.into()) };
        let mut lines = Vec::new();
        if let Ok(Some((t, _))) = playing {
            lines.push(now_playing_line(&t));
        }
        lines.extend(listens.iter().map(|(t, at)| listen_line(&t.track_name, &t.artist_name, *at)));
        if lines.is_empty() {
            lines.push("No listens yet.".into());
        }
        let e = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("Recent tracks · {name}"))
            .url(crate::lb::profile_url(lb_name))
            .description(lines.join("\n"))
            .build();
        Ok(with_note(e, Some(note)).into())
    }

    /// `,top` while the first import runs or for non-bot LB users: ListenBrainz's own stats (supports `p2`, `p3`, … via `offset`).
    async fn top_live(&self, lb_name: &str, name: &str, kind: Kind, days: Option<i64>, page: usize, status: Embed, note: &str) -> Result<Out> {
        let (range, label) = lb_range(days);
        let endpoint = match kind { Kind::Artist => "artists", Kind::Album => "release-groups", Kind::Track => "recordings" };
        let offset = (page * PAGE_SIZE) as i64;
        let rows = match self.ingest.lb.top_stats_page(lb_name, endpoint, range, PAGE_SIZE as i64, offset).await {
            Ok(rows) if !rows.is_empty() => rows,
            // No stats yet (a new ListenBrainz account) or ListenBrainz can't be read: the import's status says more.
            _ => return Ok(status.into()),
        };
        let lines: Vec<String> = rows.iter().enumerate().map(|(i, (title, artist, plays))| {
            let item = if kind == Kind::Artist { format!("**{}**", escape(artist)) } else { format!("**{}** — {}", escape(title), escape(artist)) };
            format!("{}\\. {item} · {}", page * PAGE_SIZE + i + 1, count(*plays, "play"))
        }).collect();
        let page_tag = if page > 0 { format!(" · p{}", page + 1) } else { String::new() };
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .author(EmbedAuthorBuilder::new(format!("Top {} for {name} ({label}{page_tag})", kind_word(kind))).url(crate::lb::profile_url(lb_name)))
            .description(lines.join("\n"))
            .build();
        Ok(with_note(e, Some(note)).into())
    }

    /// `,topartists` / `,topalbums` / `,toptracks` — paginated text top list with period & `@user`.
    pub(crate) async fn top_list(&self, ctx: &Ctx, caller: &User, kind: Kind, arg: &str) -> Result<Out> {
        let (target_id, rest) = extract_mention(arg);
        let words: Vec<&str> = rest.split_whitespace().collect();
        // Accept `page:N` anywhere, or trailing `p2`..`p50` when another word is present (so username `p2` isn't hijacked).
        let (page, rest_clean) = parse_live_page(&words);
        let o = opts(&rest_clean);
        let days = o.period.as_ref().and_then(|p| p.0);
        if let (None, Some(lb_name)) = (target_id, lb_user(&rest_clean)) {
            let none = reply(format!("ListenBrainz has no stats for **{}** for that period yet.", escape(&lb_name)));
            let (found, out) = tokio::join!(self.outsider(&lb_name), self.top_live(&lb_name, &lb_name, kind, days, page, none, OUTSIDER_STATS_NOTE));
            if let Err(e) = found? {
                return Ok(e.into());
            }
            return out;
        }
        let (user, name, target_guild) = match self.resolve_target(ctx, caller, target_id).await? {
            Ok(r) => r,
            Err(e) => return Ok(e.into()),
        };
        if let Some(card) = self.first_import(&user, &name).await {
            return self.top_live(&user.lb_name, &name, kind, days, page, card, STATS_NOTE).await;
        }
        if let Err(e) = self.ingest.refresh_for_command(&user).await {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during top list failed");
        }
        let label = o.period.as_ref().map_or("all time".to_owned(), |p| p.1.clone());
        self.render_top_page(ctx.discord_id, &user, &name, target_guild, kind, days, &label, page).await
    }

    pub(crate) async fn top_turn(&self, ctx: &Ctx, target_user_id: i32, kind: Kind, days: i64, page: usize) -> Result<Out> {
        let Ok(user) = self.db().user(target_user_id).await else {
            return Ok(reply("That account is no longer available.").into());
        };
        let (name, target_guild) = if self.db().1.id(ctx.discord_id) == user.discord_hash {
            (ctx.name.clone(), None)
        } else {
            let Some(g) = ctx.guild else { return Ok(member_missing().into()) };
            let Some(name) = self.roster_read(Some(g), self.db().member_name(g, user.id)).await? else {
                return Ok(roster_pending().into());
            };
            let Some(name) = name else { return Ok(member_missing().into()) };
            (name, Some(g))
        };
        let days_opt = (days > 0).then_some(days);
        let label = match days_opt {
            None => "all time".to_owned(),
            Some(7) => "week".to_owned(),
            Some(30) => "month".to_owned(),
            Some(90) => "quarter".to_owned(),
            Some(182) => "half year".to_owned(),
            Some(365) => "year".to_owned(),
            Some(n) => format!("{n} days"),
        };
        self.render_top_page(ctx.discord_id, &user, &name, target_guild, kind, days_opt, &label, page).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn render_top_page(
        &self, owner_discord: i64, user: &User, name: &str, target_guild: Option<i64>,
        kind: Kind, days: Option<i64>, label: &str, page: usize,
    ) -> Result<Out> {
        let from = days.map_or(i64::MIN, |d| now() - d * DAY);
        let h = match target_guild {
            Some(g) => match self.load_member(g, user, from).await? {
                Ok(h) => h,
                Err(e) => return Ok(e.into()),
            },
            None => match self.load_window(user, from, kind == Kind::Artist).await? {
                Some(h) => h,
                None => return Ok(account_changed().into()),
            },
        };
        let slice = stats::range(&h.entries, from, i64::MAX);
        let ranked = stats::top(slice, h.key(kind));
        let total_items = ranked.len();
        let pages = total_items.div_ceil(PAGE_SIZE).max(1);
        let page = page.min(pages - 1);
        let start = page * PAGE_SIZE;
        let shown = &ranked[start..(start + PAGE_SIZE).min(total_items)];
        let names = self.names_of(kind, shown.iter().map(|r| r.0)).await?;
        let lines: Vec<String> = shown
            .iter()
            .enumerate()
            .map(|(i, (id, plays))| format!("{}\\. **{}** · {} · `{:.1}%`", start + i + 1, list_name(&names[id]), count(*plays, "play"), crate::fun::percent(f64::from(*plays), slice.len() as f64)))
            .collect();
        let desc = if lines.is_empty() { "No listens in this period.".to_owned() } else { lines.join("\n") };
        let footer = format!(
            "Page {}/{pages} · {} · {}",
            page + 1,
            count(total_items, &format!("different {}", &kind_word(kind)[..kind_word(kind).len() - 1])),
            count(slice.len(), "play"),
        );
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Top {} · {name} ({label})", kind_word(kind)))
            .url(crate::lb::profile_url(&user.lb_name))
            .description(desc)
            .footer(EmbedFooterBuilder::new(footer))
            .build();
        let components = if pages > 1 {
            let prefix = format!("top:{owner_discord}:{}:{}:{}", user.id, kind_code(kind), days.unwrap_or(0));
            vec![pager_row(&prefix, page, pages)]
        } else {
            Vec::new()
        };
        Ok(Out { embed: with_note(e, user.indexing_note()), components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None }
            .with_reexport(owner_discord, target_guild.is_none(), user))
    }

    /// `,artist` / `,album` / `,track` — detailed entity card with cover, tags, personal stats, sub-items, and server rank.
    pub(crate) async fn entity_info(&self, ctx: &Ctx, user: &User, kind: Kind, query: Option<String>) -> Result<Out> {
        let (subject, refreshed) = tokio::join!(self.subject(user, kind, query), self.ingest.refresh_for_command(user));
        if let Err(e) = refreshed {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during entity info failed");
        }
        let (artist, name, now_meta) = match subject? {
            Ok(s) => s,
            Err(e) => return Ok(e.into()),
        };
        let (track_for_art, album_for_art) = match kind {
            Kind::Artist => (now_meta.0.clone(), None),
            Kind::Album => (now_meta.0.clone(), name.as_deref()),
            Kind::Track => (name.clone(), None),
        };
        let (art, found) = tokio::join!(
            self.art(kind, &artist, track_for_art.as_deref(), album_for_art, now_meta.1.clone()),
            self.db().find_mapped(kind, &artist, name.as_deref(), &now_meta.1),
        );
        let (id, title) = match found? {
            IdentityMatch::Found(id, title) => (id, title),
            IdentityMatch::Unresolved => return Ok(crate::hist::identity_unresolved().into()),
            IdentityMatch::Missing => {
                return Ok(reply(format!("You haven't listened to **{}**.", escape(name.as_deref().unwrap_or(&artist)))).into());
            }
        };
        let Some(h) = self.load_window(user, i64::MIN, true).await? else { return Ok(account_changed().into()) };
        let matching: Vec<_> = self.matching_entries(&h, kind, id).await?.copied().collect();
        let total_plays = matching.len();
        let month_cut = now() - 30 * DAY;
        let month_plays = matching.iter().filter(|e| e.ts >= month_cut).count();
        let ranked = if kind == Kind::Artist {
            let all_keys: Vec<i32> = h.entries.iter().flat_map(h.key(kind)).collect::<foldhash::HashSet<_>>().into_iter().collect();
            let canonical = self.db().artist_canonical_ids(&all_keys).await?;
            let target_key = canonical.get(&id).copied().unwrap_or(id);
            let ranked = stats::top(&h.entries, |e| {
                let mut seen: Vec<i32> = h.key(kind)(e).map(|k| canonical.get(&k).copied().unwrap_or(k)).collect();
                seen.sort_unstable();
                seen.dedup();
                seen
            });
            (ranked, target_key)
        } else {
            (stats::top(&h.entries, h.key(kind)), id)
        };
        let rank = ranked.0.iter().position(|(k, _)| *k == ranked.1).map(|i| i + 1);

        let mut lines = Vec::new();
        let pct = crate::fun::percent(total_plays as f64, h.entries.len() as f64);
        let mut head = format!("{} ({pct:.2}%)", bold_count(total_plays, "play"));
        if let Some(r) = rank {
            head.push_str(&format!(" · **#{}** in your library", num(r)));
        }
        lines.push(head);
        let previous = matching.iter().filter(|e| (month_cut - 30 * DAY..month_cut).contains(&e.ts)).count();
        if month_plays + previous > 0 {
            lines.push(format!("**{}** in last 30 days ({:+} vs prior 30)", num(month_plays), month_plays as i64 - previous as i64));
        }
        if let (Some(first), Some(last)) = (matching.first(), matching.last()) {
            lines.push(format!("-# First played {} · Last played {}", date(first.ts), ago(last.ts)));
        }

        // Sub-items: top tracks & albums for Artist, top tracks for Album.
        if kind == Kind::Artist && !matching.is_empty() {
            let top_tracks = stats::top(&matching, h.key(Kind::Track));
            let top_albums = stats::top(&matching, h.key(Kind::Album));
            let track_ids: Vec<i32> = top_tracks.iter().take(5).map(|r| r.0).collect();
            let album_ids: Vec<i32> = top_albums.iter().take(5).map(|r| r.0).collect();
            let (t_parts, a_parts) = tokio::try_join!(
                self.db().name_parts(Kind::Track, &track_ids),
                self.db().name_parts(Kind::Album, &album_ids),
            )?;
            if !top_tracks.is_empty() {
                let items = top_tracks.iter().take(5).map(|(tid, n)| {
                    let t = t_parts.get(tid).map_or("?", |p| p.1.as_str());
                    format!("{} · {}", escape(t), count(*n, "play"))
                });
                lines.push(format!("\n**Your top tracks**\n{}", numbered(items)));
            }
            if !top_albums.is_empty() {
                let items = top_albums.iter().take(5).map(|(aid, n)| {
                    let a = a_parts.get(aid).map_or("?", |p| p.1.as_str());
                    format!("{} · {}", escape(a), count(*n, "play"))
                });
                lines.push(format!("\n**Your top albums**\n{}", numbered(items)));
            }
        } else if kind == Kind::Album && !matching.is_empty() {
            let top_tracks = stats::top(&matching, h.key(Kind::Track));
            let track_ids: Vec<i32> = top_tracks.iter().take(10).map(|r| r.0).collect();
            let t_parts = self.db().name_parts(Kind::Track, &track_ids).await?;
            let items = top_tracks.iter().take(10).map(|(tid, n)| {
                let t = t_parts.get(tid).map_or("?", |p| p.1.as_str());
                format!("{} · {}", escape(t), count(*n, "play"))
            });
            lines.push(format!("\n**Your tracks on this album**\n{}", numbered(items)));
        }

        // Server summary line when in a guild.
        let mut footer_lines = Vec::new();
        if let Some(tags) = art.tags.clone() {
            footer_lines.push(tags);
        }
        if let Some(g) = ctx.guild
            && let Some(wk) = self.roster_read(Some(g), self.db().who_knows_page(kind, id, Some(g), 0, 100)).await?
            && let Some(first) = wk.first()
        {
            let mut srv = format!("Server: {} · {}", count(first.listeners, "listener"), count(first.total, "play"));
            if let Some(pos) = wk.iter().position(|r| r.user_id == user.id) {
                srv.push_str(&format!(" · you're #{}", pos + 1));
            }
            footer_lines.push(srv);
        }
        if let Some(note) = user.indexing_note() {
            footer_lines.push(note.to_owned());
        }

        let mut art = art;
        if kind == Kind::Artist && art.cover.is_none() {
            art.cover = crate::lb::cover_url(&now_meta.1);
        }
        let accent = self.accent_color(&art);
        let kind_label = match kind { Kind::Artist => "Artist", Kind::Album => "Album", Kind::Track => "Track" };
        let mut eb = EmbedBuilder::new()
            .color(accent)
            .author(EmbedAuthorBuilder::new(format!("{kind_label} info · {}", ctx.name)))
            .title(title.chars().take(256).collect::<String>())
            .description(lines.join("\n"));
        if !footer_lines.is_empty() {
            eb = eb.footer(EmbedFooterBuilder::new(footer_lines.join("\n")));
        }
        Ok(Out::from(with_art(eb, art)).with_reexport(ctx.discord_id, true, user))
    }

    pub(crate) async fn album_cover(&self, user: &User, query: Option<String>) -> Result<Out> {
        let (artist, album, (track, mapping)) = match self.subject(user, Kind::Album, query).await? {
            Ok(subject) => subject,
            Err(e) => return Ok(e.into()),
        };
        let album = album.unwrap_or_default();
        let art = self.art(Kind::Album, &artist, track.as_deref(), Some(&album), mapping).await;
        let mut card = EmbedBuilder::new().color(self.accent_color(&art))
            .title(format!("{artist} — {album}").chars().take(256).collect::<String>());
        if let Some(url) = art.url {
            card = card.url(url);
        }
        if let Some(image) = art.cover.and_then(|url| ImageSource::url(crate::lb::thumb(&url, crate::lb::CARD_COVER_PX)).ok()) {
            card = card.image(image);
        } else {
            card = card.description("No cover available. Open the album title to look it up on ListenBrainz.");
        }
        Ok(card.build().into())
    }

    pub(crate) async fn library_search(&self, ctx: &Ctx, user: &User, query: &str) -> Result<Out> {
        if query.trim().is_empty() || query.chars().count() > 100 {
            return Ok(reply("Enter 1–100 characters to search your library.").into());
        }
        if let Some(card) = self.first_import(user, &ctx.name).await {
            return Ok(card.into());
        }
        let terms: Vec<_> = query.split_whitespace().map(str::to_owned).collect();
        let search = |kind| self.db().search_library(user, kind, &terms, 5);
        let (artists, albums, tracks) = tokio::try_join!(search(Kind::Artist), search(Kind::Album), search(Kind::Track))?;
        let mut sections = Vec::new();
        for (label, rows) in [("Artists", artists), ("Albums", albums), ("Tracks", tracks)] {
            if !rows.is_empty() {
                let lines = rows.iter().map(|(name, n)| format!("{} · {}", list_name(&escape(name)), count(*n, "play")));
                sections.push(format!("**{label}**\n{}", numbered(lines)));
            }
        }
        if sections.is_empty() {
            sections.push("No matches in your stored library. Try fewer words or run /update.".into());
        }
        let result = embed(format!("Library search · {query}"), sections.join("\n\n")).build();
        Ok(Out::from(with_note(result, user.indexing_note())).with_reexport(ctx.discord_id, true, user))
    }

    async fn matching_entries<'a>(&self, h: &'a crate::hist::Hist, kind: Kind, id: i32)
        -> Result<impl Iterator<Item = &'a crate::history::Entry>> {
        let ids = if kind == Kind::Artist { self.db().artist_alias_ids(id).await? } else { vec![id] };
        let key = h.key(kind);
        // artist_alias_ids returns sorted IDs. Each listen counts once even with multiple matching credits.
        Ok(h.entries.iter().filter(move |e| key(e).any(|k| ids.binary_search(&k).is_ok())))
    }

    pub(crate) async fn plays_cmd(&self, ctx: &Ctx, user: &User, kind: Kind, list: Option<Kind>, query: Option<String>, period: &str) -> Result<Out> {
        if let Some(card) = self.first_import(user, &ctx.name).await {
            return Ok(card.into());
        }
        let (subject, refreshed) = tokio::join!(self.subject(user, kind, query), self.ingest.refresh_for_command(user));
        if let Err(e) = refreshed {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during plays failed");
        }
        let (artist, name, now_meta) = match subject? {
            Ok(s) => s,
            Err(e) => return Ok(e.into()),
        };
        let (from, label) = since(&opts(period), None, "all time");
        let (id, title) = match self.db().find_mapped(kind, &artist, name.as_deref(), &now_meta.1).await? {
            IdentityMatch::Found(id, title) => (id, title),
            IdentityMatch::Unresolved => return Ok(crate::hist::identity_unresolved().into()),
            IdentityMatch::Missing => {
                let title = match name { Some(name) => format!("{artist} - {name}"), None => artist };
                return Ok(Out::from(with_note(embed(title, format!("**0** plays · {label}")).build(), user.indexing_note())).with_reexport(ctx.discord_id, true, user));
            }
        };
        let (track_hint, album_hint) = match kind {
            Kind::Artist => (now_meta.0.as_deref(), None),
            Kind::Album => (now_meta.0.as_deref(), name.as_deref()),
            Kind::Track => (name.as_deref(), None),
        };
        let build_card = |art: crate::art::Art, body: String, author: Option<String>| {
            let mut eb = EmbedBuilder::new()
                .color(self.accent_color(&art))
                .title(title.chars().take(256).collect::<String>())
                .description(body.chars().take(4096).collect::<String>());
            if let Some(a) = author {
                eb = eb.author(EmbedAuthorBuilder::new(a));
            }
            Out::from(with_note(with_art(eb, art), user.indexing_note())).with_reexport(ctx.discord_id, true, user)
        };
        if list.is_none() && from == i64::MIN {
            let (art, n, current) = tokio::join!(
                self.art(kind, &artist, track_hint, album_hint, now_meta.1.clone()),
                self.db().plays(kind, id, user.id, false),
                self.db().current_account(user),
            );
            let n = n?;
            let Some(current) = current? else { return Ok(account_changed().into()) };
            let mut body = format!("{} · all time", bold_count(n, "play"));
            if current.indexed && current.listens > 0 {
                body.push_str(&format!("\n**{:.2}%** of {} all time", crate::fun::percent(f64::from(n), f64::from(current.listens)), count(current.listens, "listen")));
            }
            return Ok(build_card(art, body, Some(format!("{}'s plays", ctx.name))));
        }
        let (art, h) = tokio::join!(
            self.art(kind, &artist, track_hint, album_hint, now_meta.1.clone()),
            self.load_window(user, from, kind == Kind::Artist),
        );
        let Some(h) = h? else { return Ok(account_changed().into()) };
        let matching = self.matching_entries(&h, kind, id).await?;
        let Some(list) = list else {
            let plays = matching.count();
            let mut body = format!("{} · {label}", bold_count(plays, "play"));
            let total = stats::range(&h.entries, from, i64::MAX).len();
            if total > 0 {
                body.push_str(&format!("\n**{:.2}%** of {} in this period", crate::fun::percent(plays as f64, total as f64), count(total, "listen")));
            }
            return Ok(build_card(art, body, Some(format!("{}'s plays", ctx.name))));
        };
        let (mut total, mut missing) = (0usize, 0usize);
        let counted = matching.inspect(|e| {
            total += 1;
            missing += usize::from(e.album == 0);
        });
        let rows = stats::ranked_keys(counted.flat_map(h.key(list)));
        let mut body = format!("{} · {label}", bold_count(total, "play"));
        if total == 0 {
            body.push_str("\nNo plays in this period.");
        } else if rows.is_empty() {
            body.push_str("\nNone of these plays have album metadata.");
        } else {
            let shown_ids: Vec<i32> = rows.iter().take(PAGE_SIZE).map(|r| r.0).collect();
            let parts = self.db().name_parts(list, &shown_ids).await?;
            let lines = rows.iter().take(PAGE_SIZE).map(|(key, n)| {
                let item = parts.get(key).map_or("?", |p| p.1.as_str());
                format!("{} · {} ({:.1}%)", list_name(&escape(item)), count(*n, "play"), 100.0 * f64::from(*n) / total as f64)
            });
            let heading = if rows.len() > PAGE_SIZE {
                format!("Top {PAGE_SIZE} of {} {}", rows.len(), kind_word(list))
            } else {
                crate::hist::capitalized(kind_word(list))
            };
            body.push_str(&format!("\n\n**{heading}**\n{}", numbered(lines)));
            if list == Kind::Album && missing > 0 {
                body.push_str(&format!("\n{} without album metadata.", count(missing, "play")));
            }
        }
        Ok(build_card(art, body, None))
    }

    /// `,profile` / `,user` / `,stats` — user summary card with `@user` support, and the top artists and tracks of a
    /// period (default: all time) that the menu switches.
    pub(crate) async fn profile(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (target_id, rest) = extract_mention(arg);
        let period = opts(&rest).period;
        if let (None, Some(lb_name)) = (target_id, lb_user(&rest)) {
            return self.profile_live(ctx, &lb_name, period.and_then(|p| p.0)).await;
        }
        let (user, name, target_guild) = match self.resolve_target(ctx, caller, target_id).await? {
            Ok(r) => r,
            Err(e) => return Ok(e.into()),
        };
        if let Some(card) = self.first_import(&user, &name).await {
            return Ok(card.into());
        }
        let (refreshed, avatar) = tokio::join!(self.ingest.refresh_for_command(&user), self.avatar(target_id.unwrap_or(ctx.discord_id)));
        if let Err(e) = refreshed {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during profile failed");
        }
        let h = match target_guild {
            Some(g) => match self.load_member(g, &user, i64::MIN).await? {
                Ok(h) => h,
                Err(e) => return Ok(e.into()),
            },
            None => match self.load_window(&user, i64::MIN, true).await? {
                Some(h) => h,
                None => return Ok(account_changed().into()),
            },
        };
        let artists = stats::top(&h.entries, h.key(Kind::Artist));
        let albums = stats::top(&h.entries, h.key(Kind::Album));
        let tracks = stats::top(&h.entries, h.key(Kind::Track));
        let total = h.entries.len();
        let span_days = h.entries.first().map_or(1.0, |e| ((now() - e.ts).max(DAY) as f64) / DAY as f64);
        let avg_day = total as f64 / span_days;

        let mut lines = vec![
            format!(
                "All time · {} · {} · {} · {}",
                bold_count(total, "play"),
                bold_count(artists.len(), "artist"),
                bold_count(albums.len(), "album"),
                bold_count(tracks.len(), "track"),
            ),
            format!("Average: **{avg_day:.1}** plays/day"),
        ];
        if let Some(first) = h.entries.first() {
            lines.push(format!("Listening since {} ({})", date(first.ts), ago(first.ts)));
        }
        lines.extend(h.credit_summary(&h.entries));
        let mut extras = Vec::new();
        if let Some(obs) = self.db().user_obscurity(user.id).await? {
            extras.push(format!("Obscurity: **{obs}**/100"));
        }
        if let Some(g) = ctx.guild
            && let Some(crowns) = self.roster_read(Some(g), self.db().user_crown_count(g, user.id)).await?
            && crowns > 0
        {
            extras.push(format!("Server crowns: 👑 **{}**", num(crowns)));
        }
        let featured = self.db().user_featured_count(user.id).await?;
        if featured > 0 {
            extras.push(format!("Featured: ⭐ {}", bold_count(featured, "time")));
        }
        if !extras.is_empty() {
            lines.push(extras.join(" · "));
        }
        if let Ok(Some(pin)) = self.ingest.lb.current_pin(&user.lb_name).await {
            lines.push(self.format_resolved_pin(&pin).await);
        }
        let (days, label) = period.unwrap_or((None, "all time".to_owned()));
        let (artists, albums, tracks) = match days {
            None => (artists, albums, tracks),
            Some(d) => {
                let slice = stats::range(&h.entries, now() - d * DAY, i64::MAX);
                (stats::top(slice, h.key(Kind::Artist)), stats::top(slice, h.key(Kind::Album)), stats::top(slice, h.key(Kind::Track)))
            }
        };
        let mut e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Profile · {name}"))
            .url(crate::lb::profile_url(&user.lb_name))
            .description(lines.join("\n"))
            .footer(EmbedFooterBuilder::new(format!("ListenBrainz: {} · {}", user.lb_name, h.tz_note())));
        for (kind, ranked) in [(Kind::Artist, artists), (Kind::Album, albums), (Kind::Track, tracks)] {
            let shown = &ranked[..ranked.len().min(PROFILE_TOP)];
            let names = self.names_of(kind, shown.iter().map(|r| r.0)).await?;
            let lines = shown.iter().map(|(id, n)| format!("**{}** · {}", crate::draw::clip(&names[id], 130), count(*n, "play"))).collect();
            e = e.field(top_field(kind, &label, lines, "No listens in this period."));
        }
        if let Some(url) = avatar.and_then(|url| ImageSource::url(url).ok()) {
            e = e.thumbnail(url);
        }
        let menu = profile_menu(ctx.discord_id, &target_id.map_or_else(String::new, |id| format!("<@{id}>")), days);
        Ok(Out { embed: with_note(e.build(), user.indexing_note()), components: vec![menu], below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None }
            .with_reexport(ctx.discord_id, target_guild.is_none(), &user))
    }

    /// A Discord user's avatar (ListenBrainz has no profile pictures), or their default one. `None` when Discord
    /// doesn't answer in time: the card goes out without it.
    async fn avatar(&self, discord_id: i64) -> Option<String> {
        let id = discord_id as u64;
        let user = async { anyhow::Ok(self.http.user(Id::new(id)).await?.model().await?) };
        let user = tokio::time::timeout(std::time::Duration::from_secs(2), user).await.ok()?
            .inspect_err(|e| tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "avatar skipped")).ok()?;
        Some(avatar_url(id, user.avatar))
    }

    /// `,profile rob` for someone who isn't on the bot: their ListenBrainz count, top artists and top tracks.
    async fn profile_live(&self, ctx: &Ctx, lb_name: &str, days: Option<i64>) -> Result<Out> {
        let (range, label) = lb_range(days);
        let (total, artists, tracks, pin) = tokio::join!(
            self.outsider(lb_name),
            self.ingest.lb.top_stats(lb_name, "artists", range, PROFILE_TOP as i64),
            self.ingest.lb.top_stats(lb_name, "recordings", range, PROFILE_TOP as i64),
            self.ingest.lb.current_pin(lb_name),
        );
        let total = match total? {
            Ok(n) => n,
            Err(e) => return Ok(e.into()),
        };
        let mut lines = vec![bold_count(total, "play")];
        if let Ok(Some(pin)) = pin {
            lines.push(self.format_resolved_pin(&pin).await);
        }
        let mut e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Profile · {lb_name}"))
            .url(crate::lb::profile_url(lb_name))
            .description(lines.join("\n"))
            .footer(EmbedFooterBuilder::new(format!("ListenBrainz: {lb_name}")));
        for (kind, top) in [(Kind::Artist, artists), (Kind::Track, tracks)] {
            let top = top.inspect_err(|e| tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "outsider top list skipped")).unwrap_or_default();
            let lines = top.iter().map(|(title, artist, n)| {
                let name = if kind == Kind::Artist { artist.clone() } else { format!("{artist} - {title}") };
                format!("**{}** · {}", list_name(&escape(&name)), count(*n, "play"))
            }).collect();
            e = e.field(top_field(kind, label, lines, "No ListenBrainz stats for this period right now."));
        }
        let menu = profile_menu(ctx.discord_id, lb_name, days);
        Ok(Out { embed: with_note(e.build(), Some(OUTSIDER_STATS_NOTE)), components: vec![menu], below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None })
    }

    /// Resolves missing metadata on a single pinned recording (e.g. merged recording, LB-1461) before formatting.
    async fn format_resolved_pin(&self, pin: &crate::lb::PinnedRecording) -> String {
        let titles = if pin.track_name.is_none() || pin.artist_name.is_none() {
            resolve_missing_titles(&self.ingest.lb, pin.recording_mbid.as_deref()).await
        } else {
            HashMap::new()
        };
        let (track, artist) = resolved_labels(pin.track_name.as_deref(), pin.artist_name.as_deref(), pin.recording_mbid.as_deref(), &titles);
        let blurb = pin.blurb.as_deref()
            .map(|b| format!("\n> {}", escape(&crate::draw::clip(&b.replace(['\n', '\r'], " "), 160))))
            .unwrap_or_default();
        format!("\n📌 **Pinned:** **{}** — {}{blurb}", escape(&track), escape(&artist))
    }

    /// `,loved` / `,hated` — public ListenBrainz love/hate recording feedback.
    pub(crate) async fn feedback_cmd(&self, ctx: &Ctx, caller: &User, score: i8, arg: &str) -> Result<Out> {
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let items = match self.ingest.lb.user_feedback(&lb_name, Some(score), 15, 0).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        let (icon, word) = if score > 0 { ("❤️", "Loved tracks") } else { ("💔", "Hated tracks") };
        if items.is_empty() {
            return Ok(reply(format!("No {} on ListenBrainz for **{}**.", word.to_lowercase(), escape(&display))).into());
        }
        // Merged recordings can arrive with `track_metadata: null` even when `metadata=true` (LB-1461).
        let titles = resolve_missing_titles(&self.ingest.lb, items.iter().filter_map(|f| {
            (f.track_name.is_none() || f.artist_name.is_none()).then_some(f.recording_mbid.as_deref()).flatten()
        })).await;
        let lines = items.iter().map(|f| {
            let (track, artist) = resolved_labels(f.track_name.as_deref(), f.artist_name.as_deref(), f.recording_mbid.as_deref(), &titles);
            let title = match f.recording_mbid.as_deref() {
                Some(mbid) => format!("[{}]({})", link_text(&track), crate::lb::page_url("track", mbid)),
                None => escape(&track),
            };
            format!("**{title}** — {} · {}", escape(&artist), ago(f.created))
        });
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("{icon} {word} · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} shown · ListenBrainz loves & hates", count(items.len(), "track"))))
            .build();
        Ok(e.into())
    }

    /// `,pins` — active pinned recording (with personal blurb) and pin history from ListenBrainz.
    pub(crate) async fn pins_cmd(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let pins = match self.ingest.lb.user_pins(&lb_name, 10).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if pins.is_empty() {
            return Ok(reply(format!("**{}** hasn't pinned any recordings on ListenBrainz yet.", escape(&display))).into());
        }
        let current_ts = now();
        let titles = resolve_missing_titles(&self.ingest.lb, pins.iter().filter_map(|p| {
            (p.track_name.is_none() || p.artist_name.is_none()).then_some(p.recording_mbid.as_deref()).flatten()
        })).await;
        let lines = pins.iter().map(|p| {
            let (track, artist) = resolved_labels(p.track_name.as_deref(), p.artist_name.as_deref(), p.recording_mbid.as_deref(), &titles);
            let timing = if p.pinned_until > current_ts {
                format!("Pinned now · expires {}", ago(p.pinned_until))
            } else {
                format!("Pinned {}", ago(p.created))
            };
            let track = match p.recording_mbid.as_deref() {
                Some(id) => format!("[{}]({})", link_text(&track), crate::lb::page_url("track", id)),
                None => escape(&track),
            };
            let blurb = p.blurb.as_deref()
                .map(|b| format!("\n> {}", escape(&crate::draw::clip(&b.replace(['\n', '\r'], " "), 140))))
                .unwrap_or_default();
            format!("**{track}** — {} · {timing}{blurb}", escape(&artist))
        });
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("📌 Pinned tracks · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new("ListenBrainz pinned tracks"))
            .build();
        Ok(e.into())
    }

    /// A ListenBrainz user who may not be on the bot (`,np rob`): their listen count, or the reply when no such
    /// user exists. Other failures stay errors.
    pub(crate) async fn outsider(&self, lb_name: &str) -> Result<Result<i64, Embed>> {
        match self.ingest.lb.displayed_count(lb_name).await {
            Ok(n) => Ok(Ok(n)),
            Err(e) if crate::lb::not_found(&e) => Ok(Err(reply(format!("There's no ListenBrainz user named **{}**.", escape(lb_name))))),
            Err(e) => Err(e),
        }
    }

    /// `,crowns` — paginated list of a user's crowns in this server.
    pub(crate) async fn crowns(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Crowns only work in servers.").into());
        };
        let (target_id, _) = extract_mention(arg);
        let (user, name, _) = match self.resolve_target(ctx, caller, target_id).await? {
            Ok(r) => r,
            Err(e) => return Ok(e.into()),
        };
        self.render_crowns_page(ctx.discord_id, guild, user.id, &name, 0).await
    }

    pub(crate) async fn crowns_turn(&self, ctx: &Ctx, target_user_id: i32, page: usize) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Crowns only work in servers.").into());
        };
        let Some(name) = self.roster_read(Some(guild), self.db().member_name(guild, target_user_id)).await? else {
            return Ok(roster_pending().into());
        };
        let Some(name) = name else {
            return Ok(member_missing().into());
        };
        self.render_crowns_page(ctx.discord_id, guild, target_user_id, &name, page).await
    }

    async fn render_crowns_page(&self, owner: i64, guild: i64, user_id: i32, name: &str, page: usize) -> Result<Out> {
        if !self.db().guild_settings(guild).await?.crowns_enabled {
            return Ok(reply("Crowns are disabled in this server.").into());
        }
        let offset = (page * PAGE_SIZE) as i64;
        let Some((rows, total)) = self
            .roster_read(Some(guild), self.db().user_crowns(guild, user_id, offset, PAGE_SIZE as i64))
            .await?
        else {
            return Ok(roster_pending().into());
        };
        let pages = (total as usize).div_ceil(PAGE_SIZE).max(1);
        let page = page.min(pages - 1);
        let start = page * PAGE_SIZE;
        let lines: Vec<String> = rows
            .iter()
            .enumerate()
            .map(|(i, (_, artist, plays))| format!("{}\\. **{}** · {}", start + i + 1, escape(artist), count(*plays, "play")))
            .collect();
        let desc = if lines.is_empty() {
            format!("No crowns in this server yet. Run {} on artists you lead to claim them!", self.cmd_mention("wk"))
        } else {
            lines.join("\n")
        };
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("👑 Crowns for {name}"))
            .description(desc)
            .footer(EmbedFooterBuilder::new(format!("Page {}/{pages} · {} in total", page + 1, count(total, "crown"))))
            .build();
        let components = if pages > 1 {
            vec![pager_row(&format!("crp:{owner}:{user_id}"), page, pages)]
        } else {
            Vec::new()
        };
        Ok(Out { embed: e, components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None })
    }

    /// `,crownleaderboard` / `,clb` — server members ranked by crown count.
    pub(crate) async fn crown_leaderboard(&self, ctx: &Ctx) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Crown leaderboard only works in servers.").into());
        };
        if !self.db().guild_settings(guild).await?.crowns_enabled {
            return Ok(reply("Crowns are disabled in this server.").into());
        }
        let Some(rows) = self.roster_read(Some(guild), self.db().crown_leaderboard(guild, 15)).await? else {
            return Ok(roster_pending().into());
        };
        let lines = rows.iter().map(|(_, name, lb_name, crowns)| {
            format!("[{}]({}) · 👑 **{}**", link_text(name), crate::lb::profile_url(lb_name), num(*crowns))
        });
        let server = self.guild_names.read().unwrap().get(&guild).cloned().unwrap_or_else(|| "this server".into());
        let footer = if rows.is_empty() {
            "Claim a lead with /wk".to_owned()
        } else {
            format!("{} among the top {} · Claim a lead with /wk", count(rows.iter().map(|r| r.3).sum::<i64>(), "crown"), rows.len())
        };
        let e = embed(format!("👑 Crown leaderboard in {server}"), numbered(lines))
            .footer(EmbedFooterBuilder::new(footer))
            .build();
        let row = Component::ActionRow(ActionRow {
            components: vec![
                crate::bot::action_button("cr:me", "My crowns", ButtonStyle::Secondary),
                crate::bot::action_button("clb:refresh", "Refresh", ButtonStyle::Secondary),
            ],
            id: None,
        });
        Ok(Out::with_row(e, row))
    }

    /// `,serverartists` / `,serveralbums` / `,servertracks` — all-time or windowed period server leaderboards.
    pub(crate) async fn server_top(&self, ctx: &Ctx, kind: Kind, arg: &str) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Server leaderboards only work in servers.").into());
        };
        if self.roster_ticket(guild).is_none() {
            return Ok(roster_pending().into());
        }
        let (sort, rest) = parse_server_sort(arg);
        let o = opts(&rest);
        let period_days = o.period.as_ref().and_then(|p| p.0);
        let (from, label) = since(&o, None, "all time");
        let server = self.guild_names.read().unwrap().get(&guild).cloned().unwrap_or_else(|| "this server".into());
        let sort_suffix = match sort {
            crate::db::ServerSort::Plays => "",
            crate::db::ServerSort::Listeners => " · by listeners",
            crate::db::ServerSort::Avg => " · by avg/listener",
        };
        let buttons = vec![server_sort_row(ctx.discord_id, kind, period_days, sort)];

        if from == i64::MIN {
            if self.roster_ticket(guild).is_none() {
                return Ok(roster_pending().into());
            }
            let Some(rows) = self.roster_read(Some(guild), self.db().server_top_alltime(guild, kind, sort, 15)).await? else {
                return Ok(roster_pending().into());
            };
            let lines = rows.iter().map(|(_, name, plays, listeners)| {
                let avg = if *listeners > 1 {
                    format!(" · `{:.0}/listener`", *plays as f64 / *listeners as f64)
                } else {
                    String::new()
                };
                format!("**{}** · {} · {}{avg}", escape(name), count(*plays, "play"), count(*listeners, "listener"))
            });
            let e = embed(format!("Top {} in {server} (all time{sort_suffix})", kind_word(kind)), numbered(lines))
                .footer(EmbedFooterBuilder::new("Average plays per listener shown when 2+ people listened")).build();
            let components = if rows.is_empty() { Vec::new() } else { buttons };
            return Ok(Out { embed: e, components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None });
        }

        // Windowed period: decode recent chunks per active member, then resolve metadata ONCE for the whole server.
        let Some(ticket) = self.roster_ticket(guild) else {
            return Ok(roster_pending().into());
        };
        let members = self.db().guild_active_members(guild, from).await?;
        let db = self.db().clone();
        let futs: Vec<_> = members.iter().map(|(member, _)| {
            let db = db.clone();
            let member = member.clone();
            async move { Ok::<_, anyhow::Error>(db.history_since(&member, Some(guild), from).await?.map(|(e, _)| e)) }
        }).collect();
        let loaded: Vec<Vec<crate::history::Entry>> = futures_util::stream::iter(futs)
            .buffer_unordered(3)
            .try_filter_map(|opt| async move { Ok(opt.filter(|e| !e.is_empty())) })
            .try_collect()
            .await?;
        let mut all_tracks = foldhash::HashSet::default();
        let mut all_recordings = foldhash::HashSet::default();
        let mut all_artists = foldhash::HashSet::default();
        for slice in &loaded {
            for e in slice {
                if kind == Kind::Artist {
                    all_tracks.insert(e.track);
                    if e.artist != 0 {
                        all_artists.insert(e.artist);
                    }
                }
                if e.recording != 0 {
                    all_recordings.insert(e.recording);
                }
            }
        }
        let member_entries = loaded;
        if self.roster_ticket(guild) != Some(ticket) {
            return Ok(roster_pending().into());
        }
        let recordings: Vec<i32> = all_recordings.into_iter().collect();
        let (track_artists, credits, artist_keys, recording_keys) = match kind {
            Kind::Artist => {
                let tracks: Vec<i32> = all_tracks.into_iter().collect();
                let (ta, cr) = tokio::try_join!(self.db().track_artists(&tracks), self.db().track_credits(&recordings))?;
                all_artists.extend(cr.values().flatten().map(|c| c.1));
                let artists: Vec<i32> = all_artists.into_iter().collect();
                let mut ak = self.db().history_identities(Kind::Artist, &artists).await?;
                let mut resolve_ids: foldhash::HashSet<i32> = ta.values().copied().collect();
                resolve_ids.extend(ak.values().copied());
                resolve_ids.extend(artists.iter().copied());
                let resolve_vec: Vec<i32> = resolve_ids.into_iter().collect();
                let canonical = self.db().artist_canonical_ids(&resolve_vec).await?;
                for v in ak.values_mut() {
                    if let Some(&c) = canonical.get(v) {
                        *v = c;
                    }
                }
                for (id, c) in canonical {
                    ak.entry(id).or_insert(c);
                }
                (ta, cr, ak, HashMap::new())
            }
            Kind::Track => (
                HashMap::new(),
                HashMap::new(),
                HashMap::new(),
                self.db().history_identities(Kind::Track, &recordings).await?,
            ),
            Kind::Album => (HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new()),
        };
        let mut totals: foldhash::HashMap<i32, (i64, usize)> = foldhash::HashMap::default();
        let mut per_member: foldhash::HashMap<i32, i64> = foldhash::HashMap::default();
        for slice in &member_entries {
            per_member.clear();
            for e in slice {
                match kind {
                    Kind::Artist => {
                        let main = if e.artist != 0 { Some(e.artist) } else { track_artists.get(&e.track).copied() };
                        if let Some(id) = main {
                            let k = artist_keys.get(&id).copied().unwrap_or(id);
                            *per_member.entry(k).or_default() += 1;
                        }
                        if let Some(list) = credits.get(&e.recording) {
                            for &(_, cid) in list {
                                let k = artist_keys.get(&cid).copied().unwrap_or(cid);
                                *per_member.entry(k).or_default() += 1;
                            }
                        }
                    }
                    Kind::Album => {
                        if e.album != 0 {
                            *per_member.entry(e.album).or_default() += 1;
                        }
                    }
                    Kind::Track => {
                        let rk = e.recording_key();
                        let k = recording_keys.get(&rk).copied().unwrap_or(rk);
                        *per_member.entry(k).or_default() += 1;
                    }
                }
            }
            for (&entity_id, &plays) in &per_member {
                let entry = totals.entry(entity_id).or_insert((0, 0));
                entry.0 += plays;
                entry.1 += 1;
            }
        }
        let mut ranked: Vec<(i32, i64, usize)> = totals.into_iter().map(|(k, (p, l))| (k, p, l)).collect();
        match sort {
            crate::db::ServerSort::Plays => ranked.sort_unstable_by_key(|&(k, p, l)| (std::cmp::Reverse(p), std::cmp::Reverse(l), k)),
            crate::db::ServerSort::Listeners => ranked.sort_unstable_by_key(|&(k, p, l)| (std::cmp::Reverse(l), std::cmp::Reverse(p), k)),
            crate::db::ServerSort::Avg => ranked.sort_unstable_by(|a, b| {
                let avg_a = a.1 as f64 / a.2.max(1) as f64;
                let avg_b = b.1 as f64 / b.2.max(1) as f64;
                avg_b.total_cmp(&avg_a).then_with(|| b.1.cmp(&a.1)).then_with(|| a.0.cmp(&b.0))
            }),
        }
        let shown = &ranked[..ranked.len().min(15)];
        let names = self.names_of(kind, shown.iter().map(|r| r.0)).await?;
        let lines = shown.iter().map(|(id, plays, listeners)| {
            let avg = if *listeners > 1 {
                format!(" · `{:.0}/listener`", *plays as f64 / *listeners as f64)
            } else {
                String::new()
            };
            format!("**{}** · {} · {}{avg}", names[id], count(*plays, "play"), count(*listeners, "listener"))
        });
        let e = embed(format!("Top {} in {server} ({label}{sort_suffix})", kind_word(kind)), numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} active members · Avg shown when 2+ people listened", members.len())))
            .build();
        let components = if shown.is_empty() { Vec::new() } else { buttons };
        Ok(Out { embed: e, components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None })
    }

    /// `,members` — server members ranked by total listens (or plays in a period).
    pub(crate) async fn server_members_cmd(&self, ctx: &Ctx, arg: &str) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Server members leaderboard only works in servers.").into());
        };
        if self.roster_ticket(guild).is_none() {
            return Ok(roster_pending().into());
        }
        let o = opts(arg);
        let (from, label) = since(&o, None, "all time");
        let server = self.guild_names.read().unwrap().get(&guild).cloned().unwrap_or_else(|| "this server".into());

        if from == i64::MIN {
            let Some(rows) = self.roster_read(Some(guild), self.db().server_members(guild, 15)).await? else {
                return Ok(roster_pending().into());
            };
            let lines = rows.iter().map(|(_, name, lb_name, listens)| {
                format!("[{}]({}) · {}", link_text(name), crate::lb::profile_url(lb_name), bold_count(*listens, "play"))
            });
            let total: i64 = rows.iter().map(|r| i64::from(r.3)).sum();
            let e = embed(format!("Top listeners in {server} (all time)"), numbered(lines))
                .footer(EmbedFooterBuilder::new(format!("{} among the {} shown", count(total, "play"), count(rows.len(), "listener")))).build();
            return Ok(e.into());
        }

        let Some(ticket) = self.roster_ticket(guild) else {
            return Ok(roster_pending().into());
        };
        let members = self.db().guild_active_members(guild, from).await?;
        let db = self.db().clone();
        let futs: Vec<_> = members.into_iter().map(|(member, name)| {
            let db = db.clone();
            async move {
                let Some((entries, _)) = db.history_since(&member, Some(guild), from).await? else {
                    return Ok::<_, anyhow::Error>(None);
                };
                let plays = stats::range(&entries, from, i64::MAX).len();
                Ok((plays > 0).then_some((plays, name, member.lb_name)))
            }
        }).collect();
        let mut scored: Vec<(usize, String, String)> = futures_util::stream::iter(futs)
            .buffer_unordered(3)
            .try_filter_map(|opt| async move { Ok(opt) })
            .try_collect()
            .await?;
        if self.roster_ticket(guild) != Some(ticket) {
            return Ok(roster_pending().into());
        }
        scored.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let lines = scored.iter().take(15).map(|(plays, name, lb_name)| {
            format!("[{}]({}) · {}", link_text(name), crate::lb::profile_url(lb_name), bold_count(*plays, "play"))
        });
        let total: usize = scored.iter().map(|r| r.0).sum();
        let e = embed(format!("Top listeners in {server} ({label})"), numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} across {}", count(total, "play"), count(scored.len(), "active listener")))).build();
        Ok(e.into())
    }

    /// `/block`, `/unblock`, `/selfblock`, `/selfunblock` — exclude users from server WhoKnows, leaderboards, and crowns.
    pub(crate) async fn block_user(&self, ctx: &Ctx, target_discord: i64, unblock: bool) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Blocking only works in servers.").into());
        };
        let Some(target) = self.db().user_by_discord(target_discord).await? else {
            return Ok(member_missing().into());
        };
        if unblock {
            let removed = self.db().unblock_member(guild, target.id, false).await?;
            Ok(reply(if removed {
                format!("**{}** is no longer blocked from this server's WhoKnows and crowns.", escape(&target.lb_name))
            } else {
                format!("**{}** was not blocked in this server.", escape(&target.lb_name))
            }).into())
        } else {
            self.db().block_member(guild, target.id, false).await?;
            Ok(reply(format!("**{}** is now hidden from this server's WhoKnows, leaderboards, and crowns.", escape(&target.lb_name))).into())
        }
    }

    pub(crate) async fn self_block(&self, ctx: &Ctx, user: &User, unblock: bool) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Self-blocking only works in servers.").into());
        };
        if unblock {
            let removed = self.db().unblock_member(guild, user.id, true).await?;
            Ok(reply(if removed {
                "You are visible in this server's WhoKnows and crowns again."
            } else {
                "You are not self-blocked here (if a server moderator blocked you, ask them to `/unblock`)."
            }).into())
        } else {
            self.db().block_member(guild, user.id, true).await?;
            Ok(reply("You are now hidden from this server's WhoKnows, leaderboards, and crowns. Use `/selfunblock` to undo.").into())
        }
    }

    pub(crate) async fn crown_settings(&self, ctx: &Ctx, min_plays: Option<i32>, enabled: Option<bool>) -> Result<Out> {
        self.crown_settings_panel(ctx, min_plays, enabled, None).await
    }

    pub(crate) async fn crown_settings_panel(
        &self, ctx: &Ctx, min_plays: Option<i32>, enabled: Option<bool>, notice: Option<&str>,
    ) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Crown settings only work in servers.").into());
        };
        let settings = if min_plays.is_some() || enabled.is_some() {
            self.db().set_crown_settings(guild, min_plays, enabled).await?
        } else {
            self.db().guild_settings(guild).await?
        };
        let (blocked, total) = tokio::try_join!(
            self.db().blocked_members(guild),
            self.db().guild_crown_count(guild),
        )?;
        let state = if settings.crowns_enabled { "Enabled" } else { "Disabled" };
        let mut text = format!(
            "**Status:** {state}\n\
             **Minimum plays to claim:** **{}** *(requires 2+ listeners)*\n\
             **Active crowns:** {}",
            num(settings.crown_min_plays),
            bold_count(total, "crown"),
        );
        if !blocked.is_empty() {
            let names: Vec<String> = blocked
                .iter()
                .take(15)
                .map(|(_, n, self_b)| if *self_b { format!("{} (self)", escape(n)) } else { escape(n) })
                .collect();
            text.push_str(&format!("\n\n**Blocked from server lists ({})**: {}", blocked.len(), names.join(", ")));
        }
        if let Some(note) = notice {
            text.push_str(&format!("\n\n{note}"));
        }
        let owner = ctx.discord_id;
        let (toggle_label, toggle_style) = if settings.crowns_enabled {
            ("Disable crowns", ButtonStyle::Secondary)
        } else {
            ("Enable crowns", ButtonStyle::Success)
        };
        let mut seed_btn = crate::bot::action_button(format!("cs:seed:{owner}"), "Run crownseeder", ButtonStyle::Primary);
        if let Component::Button(b) = &mut seed_btn {
            b.disabled = !settings.crowns_enabled;
        }
        let mut reset_btn = crate::bot::action_button(format!("cs:reset:{owner}"), "Reset crowns", ButtonStyle::Danger);
        if let Component::Button(b) = &mut reset_btn {
            b.disabled = total == 0;
        }
        let row = Component::ActionRow(ActionRow {
            components: vec![
                crate::bot::action_button(format!("cs:toggle:{owner}"), toggle_label, toggle_style),
                crate::bot::action_button(format!("cs:min:{owner}"), "Set min plays", ButtonStyle::Secondary),
                seed_btn,
                reset_btn,
            ],
            id: None,
        });
        let e = embed("👑 Server crown settings".into(), text).color(COLOR).build();
        Ok(Out::with_row(e, row))
    }

    /// `/admin crownseeder` — seed and update all qualifying server crowns at once.
    pub(crate) async fn crown_seeder(&self, ctx: &Ctx) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Crownseeder only works in servers.").into());
        };
        if self.roster_ticket(guild).is_none() {
            return Ok(roster_pending().into());
        }
        let Some(seeded) = self.db().seed_crowns(guild).await? else {
            let e = reply(format!(
                "Crowns are disabled in this server. Enable them in {} first.",
                self.cmd_mention("admin crownsettings")
            ));
            let row = Component::ActionRow(ActionRow {
                components: vec![crate::bot::action_button("cs:open", "Crown settings", ButtonStyle::Primary)],
                id: None,
            });
            return Ok(Out::with_row(e, row));
        };
        let text = Self::seed_summary(&seeded);
        let e = embed("👑 Crownseeder".into(), text)
            .footer(EmbedFooterBuilder::new(format!(
                "Minimum {} · requires 2+ listeners per artist",
                count(seeded.min_plays, "play"),
            )))
            .build();
        let row = Component::ActionRow(ActionRow {
            components: vec![
                crate::bot::action_button(format!("cs:run:{}", ctx.discord_id), "Seed again", ButtonStyle::Primary),
                crate::bot::action_button("clb:show", "Crown leaderboard", ButtonStyle::Secondary),
                crate::bot::action_button("cr:me", "My crowns", ButtonStyle::Secondary),
                crate::bot::action_button("cs:open", "Crown settings", ButtonStyle::Secondary),
            ],
            id: None,
        });
        Ok(Out::with_row(e, row))
    }

    pub(crate) fn seed_summary(seeded: &crate::db::CrownSeedResult) -> String {
        match (seeded.created, seeded.updated) {
            (0, 0) => format!("All crowns are already up to date ({} total).", bold_count(seeded.total, "crown")),
            (c, 0) => format!("Seeded {} ({} total).", bold_count(c, "crown"), bold_count(seeded.total, "crown")),
            (0, u) => format!("Updated {} ({} total).", bold_count(u, "crown"), bold_count(seeded.total, "crown")),
            (c, u) => format!(
                "Seeded {} and updated {} ({} total).",
                bold_count(c, "crown"),
                bold_count(u, "crown"),
                bold_count(seeded.total, "crown"),
            ),
        }
    }

    /// `/admin resetcrowns` — remove all crowns in this server (with confirmation).
    pub(crate) async fn reset_crowns(&self, ctx: &Ctx, confirm: bool, from_panel: bool) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Resetting crowns only works in servers.").into());
        };
        let owner = ctx.discord_id;
        if !confirm {
            let total = self.db().guild_crown_count(guild).await?;
            if total == 0 {
                return if from_panel {
                    self.crown_settings_panel(ctx, None, None, Some("This server doesn't have any crowns.")).await
                } else {
                    Ok(reply("This server doesn't have any crowns.").into())
                };
            }
            let e = EmbedBuilder::new()
                .color(crate::bot::ERROR_COLOR)
                .title("Reset all server crowns?")
                .description(format!(
                    "This will permanently remove all {} from this server. You can re-seed them later with {}.",
                    bold_count(total, "crown"),
                    self.cmd_mention("admin crownseeder"),
                ))
                .build();
            let (confirm_id, cancel_id, cancel_label) = if from_panel {
                (format!("rc:panel:{owner}"), format!("cs:back:{owner}"), "Back")
            } else {
                (format!("rc:confirm:{owner}"), format!("rc:cancel:{owner}"), "Cancel")
            };
            let row = Component::ActionRow(ActionRow {
                components: vec![
                    crate::bot::action_button(confirm_id, "Reset all crowns", ButtonStyle::Danger),
                    crate::bot::action_button(cancel_id, cancel_label, ButtonStyle::Secondary),
                ],
                id: None,
            });
            return Ok(Out::with_row(e, row));
        }
        let removed = self.db().reset_crowns(guild).await?;
        let text = if removed == 0 {
            "This server didn't have any crowns to remove.".to_owned()
        } else {
            format!("Removed {} from this server.", bold_count(removed, "crown"))
        };
        if from_panel {
            return self.crown_settings_panel(ctx, None, None, Some(&text)).await;
        }
        let row = Component::ActionRow(ActionRow {
            components: vec![
                crate::bot::action_button(format!("cs:seed:{owner}"), "Run crownseeder", ButtonStyle::Primary),
                crate::bot::action_button(format!("cs:back:{owner}"), "Crown settings", ButtonStyle::Secondary),
            ],
            id: None,
        });
        Ok(Out::with_row(reply(text), row))
    }

    /// `/sources` (`,sources`, `,src`, `,platforms`, `,players`, `,apps`): share of plays by music service / player.
    /// Uses stored `history` (format 4) when populated for the requested period, falling back to the user's
    /// last 1,000 listens on ListenBrainz for unindexed/pre-v4 histories and `lb-user` outsiders.
    pub(crate) async fn sources(&self, ctx: &Ctx, caller: Option<&User>, arg: &str) -> Result<Out> {
        let (target_id, rest) = crate::hist::extract_mention(arg);
        let o = crate::hist::opts(&rest);
        let (from, period_label) = crate::hist::since(&o, None, "all time");
        let lb_arg = if target_id.is_none() { crate::hist::lb_user(&rest) } else { None };

        if let Some(lb_name) = lb_arg {
            let Some((counts, untagged, scanned)) = self.fetch_sources_live(&lb_name, from).await? else {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            };
            return Ok(render_sources_card(
                &lb_name,
                &period_label,
                counts,
                untagged,
                SourcesOrigin::LiveOutsider { scanned },
                &self.platform_emojis,
            ));
        }
        let Some(caller) = caller else {
            return Ok(crate::bot::login_first());
        };
        let (user, display, guild_scope) = match self.resolve_target(ctx, caller, target_id).await? {
            Ok(v) => v,
            Err(e) => return Ok(e.into()),
        };
        if let Err(e) = self.ingest.refresh_for_command(&user).await {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "refresh before sources failed");
        }
        let Some((entries, _)) = self.db().history_since(&user, guild_scope, from).await? else {
            return Ok(if guild_scope.is_some() {
                crate::hist::member_missing().into()
            } else {
                crate::hist::account_changed().into()
            });
        };
        let mut by_id: HashMap<i32, usize> = HashMap::new();
        let mut untagged = 0usize;
        for e in &entries {
            if e.service != 0 {
                *by_id.entry(e.service).or_default() += 1;
            } else {
                untagged += 1;
            }
        }
        let tagged: usize = by_id.values().sum();
        let total = tagged + untagged;
        // Before a full re-export, older chunks have `service = 0`. When stored source coverage is missing or
        // sparse (and below what a single 1,000-listen LB fetch can return), check LB live and prefer it only
        // if LB actually has more tagged listens than DB (avoiding an infinite re-export prompt for histories
        // whose older Last.fm imports legitimately lack source metadata).
        if tagged == 0 || (tagged < 1000 && total >= 20 && tagged * 10 < total) {
            let live = self.fetch_sources_live(&user.lb_name, from).await?;
            if let Some((live_counts, live_untagged, scanned)) = live {
                let live_tagged: usize = live_counts.iter().map(|(_, n)| *n).sum();
                if live_tagged > tagged || tagged == 0 {
                    return Ok(render_sources_card(
                        &display,
                        &period_label,
                        live_counts,
                        live_untagged,
                        SourcesOrigin::LiveFallback { scanned },
                        &self.platform_emojis,
                    ));
                }
            }
        }
        let ids: Vec<i32> = by_id.keys().copied().collect();
        let names = self.db().service_names(&ids).await?;
        let mut counts: Vec<(String, usize)> = Vec::with_capacity(by_id.len());
        for (id, n) in by_id {
            if let Some(name) = names.get(&id) {
                counts.push((name.clone(), n));
            } else {
                untagged += n;
            }
        }
        let out = render_sources_card(&display, &period_label, counts, untagged, SourcesOrigin::Stored, &self.platform_emojis);
        Ok(out.with_reexport(ctx.discord_id, target_id.is_none(), &user))
    }

    /// Fetches up to the newest 1,000 listens from ListenBrainz and counts their sources (`None` if LB returns 404).
    async fn fetch_sources_live(&self, lb_name: &str, from: i64) -> Result<Option<(Vec<(String, usize)>, usize, usize)>> {
        let listens = match self.ingest.lb.recent_listens(lb_name, 1000).await {
            Ok(list) => list,
            Err(e) if crate::lb::not_found(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut by_name: HashMap<String, usize> = HashMap::new();
        let mut untagged = 0usize;
        let mut scanned = 0usize;
        for (meta, ts) in listens {
            if ts < from || meta.skipped() {
                continue;
            }
            scanned += 1;
            if let Some(service) = meta.service.as_deref() {
                *by_name.entry(service.to_owned()).or_default() += 1;
            } else {
                untagged += 1;
            }
        }
        Ok(Some((by_name.into_iter().collect(), untagged, scanned)))
    }
}

#[derive(Clone, Copy)]
enum SourcesOrigin {
    Stored,
    LiveFallback { scanned: usize },
    LiveOutsider { scanned: usize },
}

fn render_sources_card(
    display: &str,
    period_label: &str,
    mut counts: Vec<(String, usize)>,
    untagged: usize,
    origin: SourcesOrigin,
    emojis: &HashMap<crate::platforms::Platform, EmojiReactionType>,
) -> Out {
    let tagged: usize = counts.iter().map(|(_, n)| *n).sum();
    if tagged == 0 {
        return reply(format!(
            "No source or player information found in **{}**'s listens ({period_label}). Older imports (such as Last.fm) often don't report a player or service.",
            escape(display),
        )).into();
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase())));
    let source_count = counts.len();
    if counts.len() > 10 {
        let extra = counts.len() - 10;
        let other: usize = counts.drain(10..).map(|(_, n)| n).sum();
        if other > 0 {
            counts.push((format!("Other ({extra} more)"), other));
        }
    }
    const BAR_WIDTH: usize = 16;
    let lines: Vec<String> = counts
        .into_iter()
        .map(|(name, n)| {
            let pct = 100.0 * n as f64 / tagged as f64;
            let filled = ((pct / 100.0) * BAR_WIDTH as f64).round().clamp(1.0, BAR_WIDTH as f64) as usize;
            let bar = format!("{}{}", "█".repeat(filled), "░".repeat(BAR_WIDTH - filled));
            let icon = crate::platforms::Platform::from_service_name(&name)
                .and_then(|p| emojis.get(&p))
                .map(|e| format!("{} ", crate::platforms::format_inline_emoji(e)))
                .unwrap_or_else(|| "💿 ".to_owned());
            format!("{icon}**{}** — **{pct:.1}%** ({})\n`{bar}`", escape(&name), count(n, "play"))
        })
        .collect();
    let untagged_note = if untagged > 0 {
        format!(" · {} without source info", num(untagged))
    } else {
        String::new()
    };
    let footer = match origin {
        SourcesOrigin::Stored => format!(
            "{} across {}{untagged_note}",
            count(tagged, "play"),
            count(source_count, "source"),
        ),
        SourcesOrigin::LiveFallback { scanned } => format!(
            "From last {} on ListenBrainz{untagged_note} · run /update full:true to index all-time sources",
            count(scanned, "listen"),
        ),
        SourcesOrigin::LiveOutsider { scanned } => format!(
            "Based on last {} on ListenBrainz{untagged_note}",
            count(scanned, "listen"),
        ),
    };
    let title: String = format!("Listening sources · {display} ({period_label})").chars().take(256).collect();
    EmbedBuilder::new()
        .color(crate::bot::ARCHIVE_COLOR)
        .title(title)
        .description(lines.join("\n"))
        .footer(EmbedFooterBuilder::new(footer))
        .build()
        .into()
}

/// Parses optional pagination for live `/top` (`top_live`):
/// - `page:N` (1..=50) anywhere in the arguments
/// - trailing `pN` (2..=50) only when at least one other word is present (so `,ta p2` looks up user `p2`)
fn parse_live_page(words: &[&str]) -> (usize, String) {
    let mut page = 0usize;
    let mut kept: Vec<&str> = Vec::with_capacity(words.len());
    for (idx, &w) in words.iter().enumerate() {
        let low = w.to_ascii_lowercase();
        if let Some(n) = low.strip_prefix("page:").and_then(|s| s.parse::<usize>().ok())
            && (1..=50).contains(&n)
        {
            page = n - 1;
            continue;
        }
        let is_last = idx + 1 == words.len();
        if is_last
            && words.len() >= 2
            && let Some(n) = low.strip_prefix('p').and_then(|s| s.parse::<usize>().ok())
            && (2..=50).contains(&n)
        {
            page = n - 1;
            continue;
        }
        kept.push(w);
    }
    (page, kept.join(" "))
}

/// Resolves `(track, artist)` for feedback/pin items whose `track_metadata` was `null` (e.g. merged recordings, LB-1461).
async fn resolve_missing_titles<'a>(
    lb: &crate::lb::Lb,
    mbids: impl IntoIterator<Item = &'a str>,
) -> HashMap<String, (String, String)> {
    let mut seen = std::collections::HashSet::new();
    let unique: Vec<&str> = mbids.into_iter().filter(|id| seen.insert(*id)).take(100).collect();
    if unique.is_empty() {
        return HashMap::new();
    }
    lb.recording_titles(&unique).await.unwrap_or_default()
}

fn resolved_labels(
    track: Option<&str>,
    artist: Option<&str>,
    mbid: Option<&str>,
    titles: &HashMap<String, (String, String)>,
) -> (String, String) {
    let resolved = mbid.and_then(|id| titles.get(id));
    let track = track
        .or_else(|| resolved.map(|(t, _)| t.as_str()).filter(|t| !t.is_empty()))
        .unwrap_or("Unknown track");
    let artist = artist
        .or_else(|| resolved.map(|(_, a)| a.as_str()).filter(|a| !a.is_empty() && *a != "?"))
        .unwrap_or("Unknown artist");
    (crate::draw::clip(track, 90), crate::draw::clip(artist, 70))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_period_word_has_its_listenbrainz_range() {
        let range = |word: &str| lb_range(stats::period(word).unwrap().0).0;
        assert_eq!(["week", "month", "quarter", "half", "year", "all"].map(range), ["week", "month", "quarter", "half_yearly", "year", "all_time"]);
    }

    #[test]
    fn avatar_urls() {
        let hash = |s: &str| Some(ImageHash::parse(s.as_bytes()).unwrap());
        assert_eq!(avatar_url(7, hash("b0e09d6697b11e9c79a89e5e3756ddee")), "https://cdn.discordapp.com/avatars/7/b0e09d6697b11e9c79a89e5e3756ddee.png?size=256");
        assert_eq!(avatar_url(7, hash("a_b0e09d6697b11e9c79a89e5e3756ddee")), "https://cdn.discordapp.com/avatars/7/a_b0e09d6697b11e9c79a89e5e3756ddee.gif?size=256");
        assert_eq!(avatar_url(8 << 22, None), "https://cdn.discordapp.com/embed/avatars/2.png");
    }

    #[test]
    fn custom_ids_roundtrip() {
        assert_eq!(parse_np_wk("npwk:42"), Some(42));
        assert_eq!(parse_np_wk("other:42"), None);
        let rec = "9f24c0f7-a644-4074-8fbd-a1dba03de129";
        assert_eq!(parse_np_feedback(&format!("npfb:l:42:{rec}")), Some((1, 42, rec)));
        assert_eq!(parse_np_feedback(&format!("npfb:h:0:{rec}")), Some((-1, 0, rec)));
        assert_eq!(parse_np_feedback(&format!("npfb:x:42:{rec}")), None);
        assert_eq!(parse_np_feedback("npfb:l:42:not-a-uuid"), None);
        assert_eq!(parse_np_feedback("other:l:42:9f24c0f7-a644-4074-8fbd-a1dba03de129"), None);
        let Component::ActionRow(row) = np_feedback_row(42, rec, Some(1)) else { panic!("expected row") };
        assert_eq!(row.components.len(), 2);
        let Component::Button(love) = &row.components[0] else { panic!("expected love button") };
        let Component::Button(hate) = &row.components[1] else { panic!("expected hate button") };
        assert_eq!(love.style, ButtonStyle::Success);
        assert_eq!(hate.style, ButtonStyle::Secondary);
        assert!(love.custom_id.as_deref().unwrap().len() <= 100);
        assert!(hate.custom_id.as_deref().unwrap().len() <= 100);

        // Single link with platform emoji renders a textless Link button beside Love/Hate.
        let sp = crate::platforms::TrackLink { platform: crate::platforms::Platform::Spotify, url: "https://open.spotify.com/track/abc".into() };
        let am = crate::platforms::TrackLink { platform: crate::platforms::Platform::AppleMusic, url: "https://music.apple.com/us/song/1".into() };
        let mut emojis = std::collections::HashMap::new();
        emojis.insert(
            crate::platforms::Platform::Spotify,
            EmojiReactionType::Custom { animated: false, id: twilight_model::id::Id::new(999), name: Some("spotify".into()) },
        );
        let (below_one, overflow_one) = np_below(42, Some(rec), None, std::slice::from_ref(&sp), &emojis);
        assert!(overflow_one.is_none());
        twilight_validate::message::components(&below_one, true).unwrap();
        let Component::ActionRow(r) = &below_one[0] else { panic!() };
        assert_eq!(r.components.len(), 3);
        let Component::Button(link_btn) = &r.components[2] else { panic!() };
        assert_eq!(link_btn.style, ButtonStyle::Link);
        assert_eq!(link_btn.label, None, "single platform link button is textless when emoji is present");
        assert!(link_btn.emoji.is_some());
        assert_eq!(link_btn.url.as_deref(), Some("https://open.spotify.com/track/abc"));

        // Two or more links produce an Overflow Menu Group Structure.
        let (below_many, overflow_many) = np_below(42, Some(rec), None, &[sp, am], &emojis);
        twilight_validate::message::components(&below_many, true).unwrap();
        let menu = overflow_many.expect("expected overflow menu for 2+ platforms");
        assert_eq!(menu.kind, crate::card::OVERFLOW_MENU_TYPE);
        assert_eq!(menu.groups.len(), 1);
        assert_eq!(menu.groups[0].components.len(), 2);
        assert_eq!(menu.groups[0].components[0].label, "Spotify");
        assert_eq!(menu.groups[0].components[0].emoji.as_ref().and_then(|e| e.id.as_deref()), Some("999"));
        assert_eq!(menu.groups[0].components[1].label, "Apple Music");
        assert_eq!(parse_wk_button("wkp:99:a:0:123:2:1"), Some((99, Kind::Artist, false, 123, 2)));
        assert_eq!(parse_wk_button("wkp:99:t:1:55:0:0"), Some((99, Kind::Track, true, 55, 0)));
        assert_eq!(parse_top_button("top:99:7:l:30:3:2"), Some((99, 7, Kind::Album, 30, 3)));
        assert_eq!(parse_crowns_button("crp:99:7:1:2"), Some((99, 7, 1)));
        assert_eq!(parse_namesake_select("ns:99:a:0"), Some((99, Kind::Artist, false)));
        assert_eq!(parse_server_sort("month listeners"), (crate::db::ServerSort::Listeners, "month".into()));
        assert_eq!(parse_server_sort("avg 7d"), (crate::db::ServerSort::Avg, "7d".into()));
        assert_eq!(parse_server_sort("week"), (crate::db::ServerSort::Plays, "week".into()));
        assert_eq!(parse_server_sort("a"), (crate::db::ServerSort::Plays, "a".into()));
        for s in [crate::db::ServerSort::Plays, crate::db::ServerSort::Listeners, crate::db::ServerSort::Avg] {
            assert_eq!(parse_server_sort(s.arg()), (s, String::new()));
            assert_eq!(parse_server_sort(&format!("30d {}", s.arg())), (s, "30d".into()));
        }
        assert_eq!(parse_server_sort_button("srv:99:a:30:l"), Some((99, Kind::Artist, Some(30), crate::db::ServerSort::Listeners)));
        assert_eq!(parse_server_sort_button("srv:99:l:0:a"), Some((99, Kind::Album, None, crate::db::ServerSort::Avg)));
        assert_eq!(parse_server_sort_button("srv:99:t:0:x"), None);

        // Sources card renders percentages, platform emoji, bars, and fallback hint cleanly.
        let mut emojis = HashMap::new();
        emojis.insert(
            crate::platforms::Platform::Spotify,
            EmojiReactionType::Custom { animated: false, id: twilight_model::id::Id::new(111), name: Some("spotify".into()) },
        );
        let card = render_sources_card(
            "zoltirik",
            "all time",
            vec![("Navidrome".into(), 30), ("Spotify".into(), 70)],
            15,
            SourcesOrigin::LiveFallback { scanned: 115 },
            &emojis,
        );
        let desc = card.embed.description.unwrap();
        assert!(desc.starts_with("<:spotify:111> **Spotify** — **70.0%** (70 plays)\n`"), "{desc}");
        assert!(desc.contains("💿 **Navidrome** — **30.0%** (30 plays)"), "{desc}");
        let foot = card.embed.footer.unwrap().text;
        assert!(foot.contains("15 without source info") && foot.contains("/update full:true"), "{foot}");
        let empty = render_sources_card("zoltirik", "week", vec![], 50, SourcesOrigin::Stored, &emojis);
        assert!(empty.embed.description.unwrap().contains("No source or player information"));
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn library_limits_and_missing_album_shares() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        let ctx = Ctx { received: std::time::Instant::now(), discord_id: 5982141, guild: None, name: "Listener".into() };
        let id = db.upsert_user(ctx.discord_id, "library-limits", "tok").await?;
        let artist = "Library limits fixture";
        let listens: Vec<_> = (0..16).map(|i| crate::lb::Listen {
            listened_at: (now() - (i + 1) * 3600) as f64, recording_msid: None,
            track_metadata: crate::lb::TrackMetadata {
                artist_name: artist.into(), track_name: format!("Song {i} {}", "x".repeat(400)),
                release_name: (i % 2 == 0).then(|| "Album".into()), ..Default::default()
            },
        }).collect();
        db.store(id, db.intern(&listens).await?, true).await?;
        db.finish_index(id).await?;
        bot.ingest.mark_recent(id);
        let user = db.user(id).await?;
        let list = |kind| bot.plays_cmd(&ctx, &user, Kind::Artist, Some(kind), Some(artist.into()), "week");
        let tracks = list(Kind::Track).await?.embed.description.unwrap();
        assert!(tracks.contains("Top 15 of 16 tracks"));
        assert_eq!(tracks.matches("(6.2%)").count(), 15);
        let albums = list(Kind::Album).await?.embed.description.unwrap();
        assert!(albums.contains("50.0%") && albums.contains("8 plays without album metadata"), "{albums}");
        for n in [99, 100, 101] {
            let result = bot.library_search(&ctx, &user, &"x".repeat(n)).await?.embed.description.unwrap();
            if n <= 100 {
                assert_eq!(result.matches("1 play").count(), 5);
            } else {
                assert!(result.contains("1–100"));
            }
        }
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn handlers_crowns_permissions_and_creative_smoke() -> Result<()> {
        use std::sync::Arc;
        use std::time::Instant;
        use crate::lb::{Listen, TrackMetadata};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();
        let guild = 990_000 + i64::from(tag);
        let d1 = 990_001 + i64::from(tag);
        let d2 = 990_002 + i64::from(tag);
        let u1_id = db.upsert_user(d1, &format!("smoke-a-{tag}"), "tok").await?;
        let u2_id = db.upsert_user(d2, &format!("smoke-b-{tag}"), "tok").await?;
        db.add_members(guild, &[(d1, "Alice".into()), (d2, "Bob".into())]).await?;

        let now_ts = now();
        let make = |ts: i64, artist: &str, track: &str| Listen {
            listened_at: ts as f64,
            recording_msid: None,
            track_metadata: TrackMetadata { artist_name: artist.into(), track_name: track.into(), release_name: Some("LP".into()), ..Default::default() },
        };
        let a_name = format!("Smoke Artist {tag}");
        let mut l1 = Vec::new();
        for i in 0..35 {
            l1.push(make(now_ts - 3600 * (i + 1) - 60, &a_name, "Hit Song"));
        }
        let mut l2 = Vec::new();
        for i in 0..31 {
            l2.push(make(now_ts - 3600 * (i + 1), &a_name, "Other Song"));
        }
        db.store(u1_id, db.intern(&l1).await?, true).await?;
        db.store(u2_id, db.intern(&l2).await?, true).await?;
        let u1 = db.user(u1_id).await?;

        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        bot.roster_gate.lock().unwrap().mark_ready(guild);
        let ctx = Ctx { received: Instant::now(), discord_id: d1, guild: Some(guild), name: "Alice".into() };
        let artist_id = db.find(Kind::Artist, &a_name, None).await?.unwrap().0;

        // An unfinished import must not claim a crown.
        assert!(bot.checked_crown(guild, artist_id).await?.1.is_none());
        assert_eq!(db.user_crown_count(guild, u1_id).await?, 0);
        for id in [u1_id, u2_id] {
            db.finish_index(id).await?;
            bot.ingest.mark_recent(id);
        }
        for (kind, list, query, expected) in [
            (Kind::Artist, Some(Kind::Album), a_name.clone(), "LP"),
            (Kind::Artist, Some(Kind::Track), a_name.clone(), "Hit Song"),
            (Kind::Album, Some(Kind::Track), format!("{a_name} - LP"), "Hit Song"),
            (Kind::Track, None, format!("{a_name} - Hit Song"), "week"),
        ] {
            let text = bot.plays_cmd(&ctx, &u1, kind, list, Some(query), "week").await?.embed.description.unwrap();
            assert!(text.contains(expected) && text.contains("35") && !text.contains("Other Song"), "{text}");
        }
        for period in ["week", "all"] {
            let missing = bot.plays_cmd(&ctx, &u1, Kind::Track, None, Some(format!("{a_name} - Missing")), period).await?;
            assert!(missing.embed.description.unwrap().contains("**0** plays"));
        }
        let bounded = bot.plays_cmd(&ctx, &u1, Kind::Track, None, Some(format!("{a_name} - Hit Song")), "1d").await?;
        assert!(bounded.embed.description.unwrap().contains("**23** plays"));
        let search = bot.library_search(&ctx, &u1, "hit SMOKE").await?.embed.description.unwrap();
        assert!(search.contains("Hit Song") && !search.contains("Other Song"), "{search}");
        for query in ["Other Song", "%", "_"] {
            assert!(bot.library_search(&ctx, &u1, query).await?.embed.description.unwrap().contains("No matches"));
        }
        let key = (Kind::Album, a_name.to_lowercase(), "lp".to_owned());
        for cover in [None, Some("https://example.org/cover.jpg".to_owned())] {
            bot.art_cache.insert(key.clone(), crate::art::Art { cover: cover.clone(), ..Default::default() });
            let result = bot.album_cover(&u1, Some(format!("{a_name} - LP"))).await?.embed;
            assert_eq!(result.image.map(|image| image.url), cover);
            assert_eq!(result.description.is_some(), cover.is_none());
        }
        let total = bot.hist(&ctx, &u1, crate::bot::Hc::Total, Kind::Artist, "1d").await?.embed;
        let text = total.description.unwrap();
        assert!(text.contains("23") && text.contains("active day"), "{text}");
        let days = bot.hist(&ctx, &u1, crate::bot::Hc::TopDays, Kind::Artist, "week").await?.embed;
        assert!(days.description.unwrap().contains("plays"));
        assert!(days.footer.unwrap().text.contains("UTC"));
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 20, r#"{"payload":{"listens":[{"track_metadata":{"artist_name":"A","track_name":"Now"}}]}}"#)]).await;
        let recent_bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        recent_bot.ingest.mark_recent(u1_id);
        let recent = recent_bot.recent(&ctx, &u1, "").await?.embed.description.unwrap();
        assert_eq!(recent.matches("Hit Song").count(), 1);
        assert!(recent.contains("10×") && recent.contains("now playing"), "{recent}");
        server.await?;
        let profile_for_neighbors = std::sync::Arc::new(crate::lb::TasteProfile {
            genres: [("jazz".into(), 8)].into(), countries: [("TUR".into(), 2)].into(),
        });
        for id in [u1_id, u2_id] {
            bot.ingest.lb.profiles.insert(db.user(id).await?.lb_name, profile_for_neighbors.clone()).await;
        }
        let neighbors = bot.hist(&ctx, &u1, crate::bot::Hc::Affinity, Kind::Artist, "").await?;
        twilight_validate::message::components(&neighbors.card(), true)?;
        let text = neighbors.embed.description.unwrap();
        for part in ["[Bob]", "100%` artists", "100%` genres", "100%` countries", "1 shared", &a_name] {
            assert!(text.contains(part), "{text}");
        }
        db.block_member(guild, u2_id, false).await?;
        assert!(bot.affinity_turn(&ctx, 1).await?.embed.description.unwrap().contains("No other ranked"));
        db.unblock_member(guild, u2_id, false).await?;
        // Enabled crowns: Alice claims the crown and sees 👑.
        let wk_on = bot.wk_by_id(&ctx, &u1, Kind::Artist, false, artist_id, 0).await?;
        assert!(wk_on.embed.description.as_deref().unwrap_or_default().contains("👑"));
        assert_eq!(db.user_crown_count(guild, u1_id).await?, 1);
        // Buttons of a longer, older list still show what is left.
        assert!(bot.crowns_turn(&ctx, u1_id, 3).await?.embed.description.unwrap().contains(&a_name));
        let past_end = bot.wk_by_id(&ctx, &u1, Kind::Artist, false, artist_id, 3).await?.embed;
        assert!(past_end.description.unwrap().contains("Alice"));

        // Disabling crowns removes the stale crown, suppresses 👑, and gates ,crowns / ,clb.
        db.set_crown_settings(guild, None, Some(false)).await?;
        let wk_off = bot.wk_by_id(&ctx, &u1, Kind::Artist, false, artist_id, 0).await?;
        assert!(!wk_off.embed.description.as_deref().unwrap_or_default().contains("👑"));
        assert_eq!(db.user_crown_count(guild, u1_id).await?, 0);
        assert!(bot.crowns(&ctx, &u1, "").await?.embed.description.unwrap().contains("disabled"));
        assert!(bot.crown_leaderboard(&ctx).await?.embed.description.unwrap().contains("disabled"));
        assert!(bot.crown_seeder(&ctx).await?.embed.description.unwrap().contains("disabled"));
        db.set_crown_settings(guild, None, Some(true)).await?;

        // Crownseeder seeds the cleared crown, reset_crowns prompts with a valid V2 card, and confirming clears it.
        let panel = bot.crown_settings(&ctx, None, None).await?;
        twilight_validate::message::components(&panel.card(), true)?;
        let seeded = bot.crown_seeder(&ctx).await?;
        twilight_validate::message::components(&seeded.card(), true)?;
        assert!(seeded.embed.description.unwrap().contains("**1** crown"));
        assert_eq!(db.user_crown_count(guild, u1_id).await?, 1);
        let lb = bot.crown_leaderboard(&ctx).await?;
        twilight_validate::message::components(&lb.card(), true)?;
        let confirm_card = bot.reset_crowns(&ctx, false, false).await?;
        twilight_validate::message::components(&confirm_card.card(), true)?;
        assert!(confirm_card.embed.description.unwrap().contains("**1** crown"));
        let panel_confirm = bot.reset_crowns(&ctx, false, true).await?;
        twilight_validate::message::components(&panel_confirm.card(), true)?;
        let panel_cleared = bot.reset_crowns(&ctx, true, true).await?;
        twilight_validate::message::components(&panel_cleared.card(), true)?;
        assert!(panel_cleared.embed.description.unwrap().contains("Removed **1** crown"));
        assert_eq!(db.user_crown_count(guild, u1_id).await?, 0);
        assert!(bot.reset_crowns(&ctx, false, false).await?.embed.description.unwrap().contains("doesn't have any crowns"));
        let disabled_panel = bot.crown_settings(&ctx, None, Some(false)).await?;
        twilight_validate::message::components(&disabled_panel.card(), true)?;
        if let Component::ActionRow(row) = &disabled_panel.components[0] {
            let seed_disabled = row.components.iter().any(|c| matches!(c, Component::Button(b) if b.label.as_deref() == Some("Run crownseeder") && b.disabled));
            assert!(seed_disabled, "Run crownseeder button must be disabled when crowns are off");
        }
        db.set_crown_settings(guild, None, Some(true)).await?;

        // Departed user on crowns_turn returns member_missing instead of caller's name (Bug #6).
        db.remove_member(guild, d2).await?;
        let departed = bot.crowns_turn(&ctx, u2_id, 0).await?;
        assert!(departed.embed.description.as_deref().unwrap_or_default().contains("haven't connected"));
        db.add_members(guild, &[(d2, "Bob".into())]).await?;

        // Windowed server top, top list, profile, and creative commands all succeed.
        assert!(bot.top_list(&ctx, &u1, Kind::Artist, "week").await?.embed.description.is_some());
        assert!(bot.server_top(&ctx, Kind::Artist, "week").await?.embed.description.unwrap().contains(&a_name));
        let profile = bot.profile(&ctx, &u1, "").await?.embed;
        assert!(profile.description.unwrap().contains("35"));
        assert_eq!(profile.fields.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Top artists (all time)", "Top albums (all time)", "Top tracks (all time)"]);
        assert!(profile.fields[1].value.contains("LP"));
        assert!(profile.fields[2].value.contains("Hit Song") && profile.fields[2].value.contains("35"));
        // A period narrows the lists, not the summary; the menu carries the target for its rerun.
        let day = bot.profile(&ctx, &u1, &format!("<@{d2}> 1d")).await?;
        assert!(day.embed.description.as_ref().unwrap().starts_with("All time · **31**"));
        let tracks = &day.embed.fields[2].value;
        assert!(tracks.contains("Other Song") && !tracks.contains("31 plays"), "{tracks}");
        twilight_validate::message::components(&day.card(), true)?;
        let [Component::ActionRow(row)] = day.components.as_slice() else { panic!() };
        let Component::SelectMenu(menu) = &row.components[0] else { panic!() };
        assert_eq!(parse_profile_select(&menu.custom_id), Some((d1, format!("<@{d2}>").as_str())));
        assert!(bot.persona_cmd(&ctx, &u1, "").await?.embed.description.unwrap().contains("Night Owl"));
        assert!(bot.sessions_cmd(&ctx, &u1, "").await?.embed.description.unwrap().contains("total sessions"));
        assert!(bot.loyalty_cmd(&ctx, &u1, "").await?.embed.description.unwrap().contains("Ride-or-die"));
        assert!(bot.roast_cmd(&ctx, &u1, "").await?.embed.description.is_some());
        assert!(bot.roulette_cmd(&ctx, &u1, "server").await?.embed.description.unwrap().contains("Other Song"));
        assert!(bot.server_awards(&ctx).await?.embed.description.unwrap().contains("Biggest Addict"));

        // Even with no matching artist counters, genre/country neighbors must reach page two.
        let mut extra = Vec::new();
        for i in 1..=10 {
            let discord = d2 + i;
            let account = format!("neighbor-{tag}-{i}");
            let id = db.upsert_user(discord, &account, "tok").await?;
            extra.push(id);
            db.add_members(guild, &[(discord, format!("Peer {i}"))]).await?;
            db.store(id, db.intern(&[make(now_ts - i, "Unrelated", "Elsewhere")]).await?, true).await?;
            db.finish_index(id).await?;
            bot.ingest.lb.profiles.insert(account, profile_for_neighbors.clone()).await;
        }
        let page = bot.affinity_turn(&ctx, 99).await?;
        twilight_validate::message::components(&page.card(), true)?;
        assert_eq!(page.components.len(), 1);
        assert!(page.embed.footer.unwrap().text.contains("Page 2/2"));
        let text = page.embed.description.unwrap();
        assert!(text.contains("40%") && text.contains("0 shared artists") && text.contains("Peer 10"), "{text}");
        for id in extra { db.delete_user(id).await?; }
        db.forget_guild(guild).await?;
        db.delete_user(u1_id).await?;
        db.delete_user(u2_id).await?;
        Ok(())
    }

    #[test]
    fn parse_live_page_does_not_hijack_username() {
        assert_eq!(parse_live_page(&["p2"]), (0, "p2".to_owned()));
        assert_eq!(parse_live_page(&["rob", "p2"]), (1, "rob".to_owned()));
        assert_eq!(parse_live_page(&["rob", "week", "p3"]), (2, "rob week".to_owned()));
        assert_eq!(parse_live_page(&["page:4"]), (3, String::new()));
        assert_eq!(parse_live_page(&["page:2", "rob"]), (1, "rob".to_owned()));
        assert_eq!(parse_live_page(&["rob", "p1"]), (0, "rob p1".to_owned()));
    }

    #[tokio::test]
    async fn resolve_missing_titles_recovers_merged_feedback_metadata() -> Result<()> {
        let mbid = "df83a1f6-a893-45be-9e23-2beb888ab247";
        let blank = "df83a1f6-a893-45be-9e23-2beb888ab248";
        const BODY: &str = r#"{"df83a1f6-a893-45be-9e23-2beb888ab247":{"recording":{"name":"Merged Song"},"artist":{"name":"Merged Artist"}},"df83a1f6-a893-45be-9e23-2beb888ab248":{"recording":{"name":"  "},"artist":{"name":"?"}}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 20, BODY)]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        // Empty input issues zero requests.
        assert!(resolve_missing_titles(&lb, std::iter::empty::<&str>()).await.is_empty());
        // Duplicate MBIDs are deduplicated into one request; empty titles are dropped.
        let titles = resolve_missing_titles(&lb, [mbid, mbid, blank]).await;
        assert_eq!(resolved_labels(None, None, Some(mbid), &titles), ("Merged Song".into(), "Merged Artist".into()));
        assert_eq!(resolved_labels(None, None, Some(blank), &titles), ("Unknown track".into(), "Unknown artist".into()));
        assert_eq!(server.await?.len(), 1);
        Ok(())
    }
}
