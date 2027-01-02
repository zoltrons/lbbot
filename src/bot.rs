//! Discord side: prefix and slash commands are parsed into the same `Cmd` and run by `run`.

use std::{collections::{HashMap, HashSet}, sync::{Arc, RwLock}, time::Instant};

use anyhow::{Context as _, Result};
use serde_json::Value;
use twilight_gateway::{Event, MessageSender};
use twilight_http::Client;
use twilight_model::{
    application::{
        command::{Command, CommandOptionType, CommandType},
        interaction::{
            Interaction, InteractionContextType, InteractionData, InteractionType,
            application_command::{CommandData, CommandOptionValue},
            modal::ModalInteractionComponent,
        },
    },
    channel::{
        Message,
        message::{
            Component, Embed, MessageFlags,
            component::{ActionRow, Button, ButtonStyle, Checkbox, Label, SelectMenu, SelectMenuOption, SelectMenuType, TextDisplay, TextInput, TextInputStyle},
        },
    },
    guild::Permissions,
    http::interaction::{InteractionResponse, InteractionResponseData, InteractionResponseType},
    id::{AnonymizableId, Id, marker::{ApplicationMarker, ChannelMarker}},
    oauth::ApplicationIntegrationType,
    user::User,
};
use twilight_util::builder::{
    interaction_response::{ChannelMessageBuilder, ModalBuilder},
    command::{BooleanBuilder, CommandBuilder, IntegerBuilder, StringBuilder, SubCommandBuilder, UserBuilder},
    embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFooterBuilder},
};

use crate::{art::{Art, ArtKey, with_art}, roster::{MemberState, Repair, RosterGate}, card::{V2, card, card_with_reexport}, db::{Db, IdentityMatch, Kind}, ingest::Ingest};

const DEFAULT_PREFIX: &str = ",";
const SETTINGS: &str = "[listenbrainz.org/settings](https://listenbrainz.org/settings/)";
/// Ember Orange (ListenBrainz orange warmed with 20% LB purple): live/now-playing/social/default accent.
/// Passes WCAG UI contrast on all four Discord themes (Ash 3.90, Dark 5.38, Onyx 6.51, Light 3.12).
pub(crate) const COLOR: u32 = 0xEC6544;
/// Electric LB Violet (ListenBrainz purple lifted for Discord): stats, charts, history, and profile accent.
/// Passes WCAG UI contrast on all four Discord themes (Ash 3.85, Dark 5.30, Onyx 6.42, Light 3.16).
pub(crate) const ARCHIVE_COLOR: u32 = 0x937DEF;
/// Errors get Discord's red, so they don't look like answers.
pub(crate) const ERROR_COLOR: u32 = 0xED4245;

pub struct Bot {
    /// This bot, for work that must outlive the command that started it (see `art`). Empty in most tests.
    pub me: std::sync::Weak<Bot>,
    pub http: Arc<Client>,
    pub app_id: Id<ApplicationMarker>,
    pub ingest: Arc<Ingest>,
    pub prefixes: RwLock<HashMap<i64, String>>,
    /// For the WhoKnows title; filled by GUILD_CREATE.
    pub guild_names: RwLock<HashMap<i64, String>>,
    /// Card image/tag cache, so popular artists don't fill the MusicBrainz queue.
    pub art_cache: crate::art::TtlCache<ArtKey, Art>,
    /// Public streaming links per recording MBID from ListenBrainz metadata.
    pub links_cache: crate::art::TtlCache<String, Vec<crate::platforms::TrackLink>>,
    /// Most recent Overflow Menu per `(card_owner, recording_mbid)` so Love/Hate edits keep the exact menu.
    pub np_overflow_cache: crate::art::TtlCache<(i64, String), crate::card::OverflowMenu>,
    /// Discord application emojis for public streaming platforms, synced at startup.
    pub platform_emojis: HashMap<crate::platforms::Platform, twilight_model::channel::message::EmojiReactionType>,
    /// LB popularity by (entity, mbid): `None` = LB has no stats for it yet (see `meta`).
    pub popularity_cache: PopularityCache,
    pub featured: Arc<crate::featured::Featured>,
    /// Discord id of the application owner, for owner-only commands.
    pub owner: Option<i64>,
    /// Charts per Discord id in the current window (see `chart::allow`).
    pub chart_uses: std::sync::Mutex<HashMap<i64, (std::time::Instant, u8)>>,
    /// Autocomplete lists per Discord id (see `suggest`).
    pub suggest_cache: crate::suggest::Cache,
    pub members: std::sync::Mutex<HashMap<i64, Arc<tokio::sync::Mutex<MemberState>>>>,
    pub chart_cache: crate::chart::ChartCache,
    pub chart_slots: tokio::sync::Semaphore,
    pub chart_slot_waits: crate::telemetry::WaitCounter,
    pub roster_gate: std::sync::Mutex<RosterGate>,
    pub index_notifications: Arc<std::sync::Mutex<HashSet<i64>>>,
    /// Registered global slash command IDs by top-level name, for clickable `</name:id>` mentions.
    pub slash_ids: RwLock<HashMap<String, u64>>,
}

struct IndexNotification {
    pending: Arc<std::sync::Mutex<HashSet<i64>>>,
    discord_hash: i64,
}

impl Drop for IndexNotification {
    fn drop(&mut self) {
        self.pending.lock().unwrap().remove(&self.discord_hash);
    }
}

/// (artist, album or track name, (playing track name, its mapping))
pub(crate) type Subject = (String, Option<String>, (Option<String>, Value));

/// The time is when LB was asked, for the minute-long recheck of counts below the user's own.
pub type PopularityCache = crate::art::TtlCache<(&'static str, String), (std::time::Instant, CachedPopularity)>;

#[derive(Clone, Copy)]
pub struct CachedPopularity {
    pub counts: Option<(i64, i64)>,
    pub checked_below_minimum: bool,
}



#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UpdateKind {
    Normal,
    Full,
    Fresh,
}

#[derive(Clone, Debug, PartialEq)]
enum Cmd {
    Login,
    Update(UpdateKind),
    /// `lb`: a ListenBrainz username for someone who isn't on the bot.
    Np { target: Option<i64>, lb: Option<String> },
    Wk { kind: Kind, global: bool, query: Option<String> },
    Recent { arg: String },
    Search(String),
    Cover(Option<String>),
    Top { kind: Kind, arg: String },
    Info { kind: Kind, query: Option<String> },
    Plays { kind: Kind, list: Option<Kind>, query: Option<String>, period: String },
    Profile { arg: String },
    Sources { arg: String },
    Feedback { score: i8, arg: String },
    Pins { arg: String },
    Explore(crate::explore::ExploreCmd),
    Crowns { arg: String },
    CrownLeaderboard,
    ServerTop { kind: Kind, arg: String },
    Members { arg: String },
    Block { target: Option<i64>, unblock: bool },
    SelfBlock { unblock: bool },
    CrownSettings { min_plays: Option<i32>, enabled: Option<bool> },
    CrownSeeder,
    ResetCrowns { confirm: bool },
    Persona { arg: String },
    Sessions { arg: String },
    Loyalty { arg: String },
    Roast { arg: String },
    Roulette { arg: String },
    Awards,
    Prefix(Option<String>),
    Privacy { set: Option<bool>, delete_token: bool, interactive: bool },
    Remove { confirm: bool, interactive: bool },
    Help { category: Option<String> },
    RefreshMembers,
    /// Show (`None`) or set the time zone the history commands use.
    Timezone(Option<String>),
    /// Currently featured album (and the bot's avatar).
    Featured,
    /// Featured history for a user, server members, or globally.
    FeaturedLog { view: crate::featured::FeaturedView, target: Option<i64> },
    /// Owner only, text only: ban the current avatar's album and pick another one.
    FeaturedBlock,
    /// Commands computed from the stored history; `arg` is the rest of the text, parsed by each command.
    Hist { cmd: Hc, kind: Kind, arg: String },
    /// An image chart; `artist` is a name still to look up, `private` the slash option.
    Chart { chart: crate::chart::Chart, artist: Option<String>, private: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hc {
    Total,
    TopDays,
    Collabs,
    Overview,
    Streak,
    Streaks,
    Gaps,
    Discoveries,
    DiscoveryDate,
    LastListened,
    Pace,
    ArtistPace,
    Milestone,
    Year,
    Recap,
    Taste,
    Affinity,
    Iceberg,
    Receipt,
    Overdue,
    Comebacks,
    OnThisDay,
    Movers,
    Growth,
    Obsessions,
    Hidden,
    Obscurity,
    ServerIceberg,
    Decades,
    ListeningTime,
    Clock,
    Unlinked,
}

#[derive(Clone)]
pub(crate) struct Ctx {
    pub received: Instant,
    pub discord_id: i64,
    pub guild: Option<i64>,
    pub name: String,
}

/// How long a slash command may take and still answer in the interaction's single callback instead of deferring.
/// Leave 2.5 seconds for Discord to acknowledge the callback.
const DIRECT_WAIT: std::time::Duration = std::time::Duration::from_millis(500);

/// A reply: one embed, plus buttons and files for the commands that have them.
pub(crate) struct Out {
    pub embed: Embed,
    pub components: Vec<Component>,
    /// Top-level Components V2 rows placed directly below the card `Container`.
    pub below: Vec<Component>,
    /// Optional Overflow Menu (`type: 25`) injected into the last top-level Action Row by `card::send_with_overflow`.
    pub overflow: Option<crate::card::OverflowMenu>,
    pub files: Vec<twilight_model::http::attachment::Attachment>,
    /// Discord id of the caller when this card shows their own `REEXPORT_NOTE`, enabling a one-click Re-sync button.
    pub reexport_owner: Option<i64>,
}

impl From<Embed> for Out {
    fn from(embed: Embed) -> Self {
        Self { embed, components: Vec::new(), below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None }
    }
}

impl Out {
    pub(crate) fn with_row(embed: Embed, row: Component) -> Self {
        Self { embed, components: vec![row], below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None }
    }

    pub(crate) fn card(&self) -> Vec<Component> {
        let mut out = card_with_reexport(&self.embed, &self.components, self.reexport_owner);
        out.extend(self.below.iter().cloned());
        out
    }

    /// Marks this card as showing the caller's own drifted history so `card()` renders the drift note as an
    /// interactive Components V2 `Section` with a one-click Re-sync button.
    pub(crate) fn with_reexport(mut self, owner_discord: i64, is_self: bool, user: &crate::db::User) -> Self {
        if is_self && user.indexed && user.reexport_needed {
            self.reexport_owner = Some(owner_discord);
        }
        self
    }
}

fn failed(e: anyhow::Error) -> Out {
    error_reply(e).into()
}

pub(crate) fn action_button(custom_id: impl Into<String>, label: impl Into<String>, style: ButtonStyle) -> Component {
    Component::Button(Button {
        custom_id: Some(custom_id.into()),
        disabled: false,
        emoji: None,
        id: None,
        label: Some(label.into()),
        sku_id: None,
        style,
        url: None,
    })
}

/// Link button to ListenBrainz's settings page where users copy their User token.
fn get_token_button() -> Component {
    Component::Button(Button {
        custom_id: None,
        disabled: false,
        emoji: None,
        id: None,
        label: Some("Get your token".into()),
        sku_id: None,
        style: ButtonStyle::Link,
        url: Some("https://listenbrainz.org/settings/".into()),
    })
}

/// Interactive onboarding card for users who haven't connected ListenBrainz yet.
pub(crate) fn login_first() -> Out {
    let embed = EmbedBuilder::new()
        .color(COLOR)
        .title("Connect ListenBrainz")
        .description(
            "1. Click **Get your token** and copy your **User token**.\n\
             2. Click **Connect account** and paste it in (private popup).",
        )
        .build();
    Out::with_row(embed, Component::ActionRow(ActionRow {
        components: vec![get_token_button(), action_button(LOGIN_BUTTON, "Connect account", ButtonStyle::Primary)],
        id: None,
    }))
}

/// Interactive card for `,login` / `,connect`: reassures connected users they don't need to re-login and gives 1-click actions.
fn login_card(owner: i64, user: Option<&crate::db::User>) -> Out {
    let Some(user) = user else {
        return login_first();
    };
    if user.lb_token.is_some() {
        let embed = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("Connected as {} ✅", escape(&user.lb_name)))
            .description("Your account and token are already saved. Click **Refresh history** to sync everything.")
            .build();
        let row = Component::ActionRow(ActionRow {
            components: vec![
                action_button(format!("reexp:u:{owner}"), "Refresh history", ButtonStyle::Primary),
                action_button(TOKEN_RENEW_BUTTON, "Update token", ButtonStyle::Secondary),
                action_button(LOGIN_BUTTON, "Switch account", ButtonStyle::Secondary),
            ],
            id: None,
        });
        return Out::with_row(embed, row);
    }
    let embed = EmbedBuilder::new()
        .color(COLOR)
        .title(format!("Connected as {}", escape(&user.lb_name)))
        .description("Your account is linked! Save your **User token** once to unlock 1-click history refreshes and ❤️/💔 buttons (your history stays untouched).")
        .build();
    let row = Component::ActionRow(ActionRow {
        components: vec![
            get_token_button(),
            action_button(TOKEN_BUTTON, "Save token", ButtonStyle::Primary),
            action_button(LOGIN_BUTTON, "Switch account", ButtonStyle::Secondary),
        ],
        id: None,
    });
    Out::with_row(embed, row)
}

/// Ephemeral prompt when a user presses Love/Hate without a valid stored ListenBrainz token.
fn token_needed_for_feedback(revoked: bool) -> Out {
    let (title, text, btn_id, btn_label) = if revoked {
        (
            "Token stopped working",
            "Your saved token was reset on ListenBrainz. Save a fresh **User token** once (your history stays untouched).",
            TOKEN_RENEW_BUTTON,
            "Update token",
        )
    } else {
        (
            "Save your token once",
            "Save your **User token** once to ❤️/💔 tracks and get 1-click updates (encrypted; delete anytime in `/privacy`).",
            TOKEN_BUTTON,
            "Save token",
        )
    };
    let embed = EmbedBuilder::new().color(COLOR).title(title).description(text).build();
    Out::with_row(embed, Component::ActionRow(ActionRow {
        components: vec![get_token_button(), action_button(btn_id, btn_label, ButtonStyle::Primary)],
        id: None,
    }))
}

/// One-click Refresh button placed as a Components V2 `Section` accessory on the owner's own drifted cards.
pub(crate) fn reexport_card_button(owner: i64) -> Component {
    action_button(format!("reexp:c:{owner}"), "Refresh history", ButtonStyle::Secondary)
}

/// Interactive action row on `/update` / `,update` replies when a full refresh or token paste helps.
fn update_action_row(owner: i64, no_token: bool, fresh: bool, label: &str, primary: bool) -> Component {
    let mut buttons = Vec::new();
    if no_token {
        buttons.push(get_token_button());
    }
    let kind = if fresh { "f" } else { "u" };
    let style = if primary { ButtonStyle::Primary } else { ButtonStyle::Secondary };
    buttons.push(action_button(format!("reexp:{kind}:{owner}"), label, style));
    Component::ActionRow(ActionRow { components: buttons, id: None })
}

/// Default full-history refresh button row for `/update` / `,update`.
fn reexport_update_row(owner: i64, no_token: bool) -> Component {
    let label = if no_token { "Save token & refresh" } else { "Refresh full history" };
    update_action_row(owner, no_token, false, label, true)
}

/// One-click button to check live import progress in place.
fn progress_row(owner: i64) -> Component {
    Component::ActionRow(ActionRow {
        components: vec![action_button(format!("upd:prog:{owner}"), "Check progress", ButtonStyle::Secondary)],
        id: None,
    })
}

/// One-click button to re-run `/update` when ListenBrainz's total couldn't be verified.
fn retry_update_row(owner: i64) -> Component {
    Component::ActionRow(ActionRow {
        components: vec![action_button(format!("upd:retry:{owner}"), "Try again", ButtonStyle::Secondary)],
        id: None,
    })
}

const LOGIN_BUTTON: &str = "login";
const LOGIN_FRESH_BUTTON: &str = "login:fresh";
const TOKEN_BUTTON: &str = "token";
const TOKEN_RENEW_BUTTON: &str = "token:renew";
/// See `Bot::redraw`.
const TURN_PAGES: &str = "turn its pages";

pub(crate) fn reply(text: impl Into<String>) -> Embed {
    EmbedBuilder::new().color(COLOR).description(text).build()
}

/// fmbot's text aliases.
fn parse_text(word: &str, rest: &str) -> Option<Cmd> {
    let query = (!rest.is_empty()).then(|| rest.to_owned());
    let breakdown = |kind, list: Option<Kind>| {
        // Prefix periods are explicit so names such as "Week" remain searchable.
        let (first, tail) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let (period, name) = first.strip_prefix("period:").filter(|p| crate::stats::period(p).is_some())
            .map_or(("all", rest), |p| (p, tail.trim()));
        let query = (!name.is_empty()).then(|| name.to_owned());
        Some(Cmd::Plays { kind, list, query, period: period.into() })
    };
    let wk = |kind, global| Some(Cmd::Wk { kind, global, query: query.clone() });
    let hist = |cmd, kind| Some(Cmd::Hist { cmd, kind, arg: rest.to_owned() });
    let chart = |kind, arg: &str| {
        let (chart, artist) = crate::chart::parse(kind, arg);
        Some(Cmd::Chart { chart, artist, private: false })
    };
    match word {
        "chart" | "c" | "topster" | "topsters" => chart(Kind::Album, rest),
        "aoty" | "albumsoftheyear" | "albumoftheyear" => chart(Kind::Album, &format!("aoty {rest}")),
        "aotd" | "albumsofthedecade" | "albumofthedecade" => chart(Kind::Album, &format!("aotd {rest}")),
        "artistchart" | "ac" | "top" | "ca" | "chartartist" | "chartartists" | "artistcharts" => chart(Kind::Artist, rest),
        "trackchart" | "tc" | "charttrack" | "charttracks" | "trackcharts" => chart(Kind::Track, rest),
        "total" | "totalplays" => hist(Hc::Total, Kind::Artist),
        "collabs" | "collaborations" | "topcollaborations" => hist(Hc::Collabs, Kind::Artist),
        "topdays" | "bestdays" => hist(Hc::TopDays, Kind::Artist),
        "overview" | "o" | "ov" => hist(Hc::Overview, Kind::Artist),
        "streak" | "str" | "combo" | "cb" => hist(Hc::Streak, Kind::Artist),
        "streaks" | "combos" | "streakhistory" => hist(Hc::Streaks, Kind::Artist),
        "albumgaps" | "trackgaps" => Some(Cmd::Hist {
            cmd: Hc::Gaps, kind: Kind::Artist,
            arg: format!("{} {rest}", if word == "albumgaps" { "albums" } else { "tracks" }),
        }),
        "gaps" | "gap" => hist(Hc::Gaps, Kind::Artist),
        "discoveries" | "discovered" | "discovery" => hist(Hc::Discoveries, Kind::Artist),
        "discoverydate" | "dd" | "firstlistened" => hist(Hc::DiscoveryDate, Kind::Artist),
        "albumdiscoverydate" | "dda" => hist(Hc::DiscoveryDate, Kind::Album),
        "trackdiscoverydate" | "ddt" => hist(Hc::DiscoveryDate, Kind::Track),
        "lastlistened" | "ll" | "lastplayed" => hist(Hc::LastListened, Kind::Artist),
        "albumlastlistened" | "lla" => hist(Hc::LastListened, Kind::Album),
        "tracklastlistened" | "llt" => hist(Hc::LastListened, Kind::Track),
        "pace" | "pc" => hist(Hc::Pace, Kind::Artist),
        "artistpace" | "apc" | "apace" => hist(Hc::ArtistPace, Kind::Artist),
        "milestone" | "ms" | "mls" => hist(Hc::Milestone, Kind::Artist),
        "year" | "yr" | "yearoverview" => hist(Hc::Year, Kind::Artist),
        "recap" | "rc" => hist(Hc::Recap, Kind::Artist),
        "taste" | "t" | "tst" => hist(Hc::Taste, Kind::Artist),
        "affinity" | "aff" | "neighbors" | "n" => hist(Hc::Affinity, Kind::Artist),
        "iceberg" | "ice" | "icebergify" | "berg" => hist(Hc::Iceberg, Kind::Artist),
        "receipt" | "rcpt" | "receiptify" => hist(Hc::Receipt, Kind::Artist),
        "overdue" | "od" | "missed" => hist(Hc::Overdue, Kind::Track),
        "comebacks" | "comeback" | "returns" => hist(Hc::Comebacks, Kind::Artist),
        "onthisday" | "otd" | "today" => hist(Hc::OnThisDay, Kind::Artist),
        "movers" | "climbers" | "mv" => hist(Hc::Movers, Kind::Artist),
        "growth" | "gr" | "listenchart" => hist(Hc::Growth, Kind::Artist),
        "obsessions" | "obsession" | "binges" => hist(Hc::Obsessions, Kind::Track),
        "hidden" | "gems" | "underrated" => hist(Hc::Hidden, Kind::Track),
        "obscurity" | "underground" | "ug" => hist(Hc::Obscurity, Kind::Artist),
        "servericeberg" | "sice" | "serverberg" => hist(Hc::ServerIceberg, Kind::Artist),
        "decades" | "decade" | "eras" => hist(Hc::Decades, Kind::Track),
        "listeningtime" | "lt" | "playtime" => hist(Hc::ListeningTime, Kind::Artist),
        "clock" | "hours" | "when" => hist(Hc::Clock, Kind::Artist),
        "unlinked" | "unmapped" => hist(Hc::Unlinked, Kind::Track),
        "timezone" | "tz" | "settimezone" => Some(Cmd::Timezone(query.clone())),
        "login" | "set" | "setusername" | "connect" => Some(Cmd::Login),
        "update" | "u" => {
            let arg = rest.trim();
            let kind = if arg.eq_ignore_ascii_case("fresh") {
                UpdateKind::Fresh
            } else if arg.eq_ignore_ascii_case("full") {
                UpdateKind::Full
            } else {
                UpdateKind::Normal
            };
            Some(Cmd::Update(kind))
        }
        "np" | "nowplaying" => {
            let (target, rest) = crate::hist::extract_mention(rest);
            Some(Cmd::Np { target, lb: crate::hist::lb_user(&rest) })
        }
        "cover" | "co" => Some(Cmd::Cover(query)),
        "search" | "sr" | "find" => Some(Cmd::Search(rest.to_owned())),
        "recent" | "r" | "recents" => Some(Cmd::Recent { arg: rest.to_owned() }),
        "topartists" | "ta" => Some(Cmd::Top { kind: Kind::Artist, arg: rest.to_owned() }),
        "topalbums" | "tab" | "talb" => Some(Cmd::Top { kind: Kind::Album, arg: rest.to_owned() }),
        "toptracks" | "tt" => Some(Cmd::Top { kind: Kind::Track, arg: rest.to_owned() }),
        "artisttracks" | "at" => breakdown(Kind::Artist, Some(Kind::Track)),
        "artistalbums" | "aa" => breakdown(Kind::Artist, Some(Kind::Album)),
        "albumtracks" | "abt" => breakdown(Kind::Album, Some(Kind::Track)),
        "artist" | "a" | "artistoverview" | "ao" => Some(Cmd::Info { kind: Kind::Artist, query }),
        "album" | "al" | "ab" => Some(Cmd::Info { kind: Kind::Album, query }),
        "track" | "tr" => Some(Cmd::Info { kind: Kind::Track, query }),
        "plays" | "p" | "trackplays" | "tp" => breakdown(Kind::Track, None),
        "artistplays" | "ap" => breakdown(Kind::Artist, None),
        "albumplays" | "alp" | "abp" => breakdown(Kind::Album, None),
        "profile" | "user" | "stats" => Some(Cmd::Profile { arg: rest.to_owned() }),
        "loved" | "love" | "likes" => Some(Cmd::Feedback { score: 1, arg: rest.to_owned() }),
        "hated" | "hate" | "dislikes" => Some(Cmd::Feedback { score: -1, arg: rest.to_owned() }),
        "pins" | "pin" | "pinned" => Some(Cmd::Pins { arg: rest.to_owned() }),
        "fresh" | "freshreleases" | "releases" => Some(Cmd::Explore(crate::explore::ExploreCmd::Fresh { days: None, arg: rest.to_owned() })),
        "map" | "artistmap" | "countries" => Some(Cmd::Explore(crate::explore::ExploreCmd::Map { arg: rest.to_owned() })),
        "recs" | "recommendations" | "recommend" => Some(Cmd::Explore(crate::explore::ExploreCmd::Recs { arg: rest.to_owned() })),
        "jams" | "weeklyjams" | "playlists" => Some(Cmd::Explore(crate::explore::ExploreCmd::Playlists { arg: rest.to_owned() })),
        "radio" | "lbradio" => Some(Cmd::Explore(crate::explore::ExploreCmd::Radio { prompt: rest.to_owned(), mode: "easy".into() })),
        "color" | "colour" | "hex" => Some(Cmd::Explore(crate::explore::ExploreCmd::Color { hex: rest.to_owned() })),
        "yim" | "yearinmusic" => Some(Cmd::Explore(crate::explore::ExploreCmd::Yim { year: None, arg: rest.to_owned() })),
        "trending" | "sitewide" => {
            let (kind, period) = crate::explore::parse_trending_arg(rest);
            Some(Cmd::Explore(crate::explore::ExploreCmd::Trending { kind, period }))
        }
        "listeners" | "lblisteners" | "toplisteners" => {
            let kind = if rest.contains(" - ") { Kind::Album } else { Kind::Artist };
            Some(Cmd::Explore(crate::explore::ExploreCmd::Listeners { kind, query, period: String::new() }))
        }
        "genres" | "lbgenres" => Some(Cmd::Explore(crate::explore::ExploreCmd::Genres { arg: rest.to_owned() })),
        "lberas" | "lbdecades" => Some(Cmd::Explore(crate::explore::ExploreCmd::Eras { arg: rest.to_owned() })),
        "crowns" | "cw" => Some(Cmd::Crowns { arg: rest.to_owned() }),
        "crownleaderboard" | "clb" | "crownlb" => Some(Cmd::CrownLeaderboard),
        "serverartists" | "sa" => Some(Cmd::ServerTop { kind: Kind::Artist, arg: rest.to_owned() }),
        "serveralbums" | "sab" | "sal" => Some(Cmd::ServerTop { kind: Kind::Album, arg: rest.to_owned() }),
        "servertracks" | "st" => Some(Cmd::ServerTop { kind: Kind::Track, arg: rest.to_owned() }),
        "members" | "servermembers" | "scrobbleleaderboard" => Some(Cmd::Members { arg: rest.to_owned() }),
        "selfblock" => Some(Cmd::SelfBlock { unblock: false }),
        "selfunblock" => Some(Cmd::SelfBlock { unblock: true }),
        "crownsettings" | "wksettings" => Some(Cmd::CrownSettings { min_plays: None, enabled: None }),
        "crownseeder" | "crownseed" | "seedcrowns" => Some(Cmd::CrownSeeder),
        "killallcrowns" | "removeallcrowns" | "resetcrowns" | "clearcrowns" => Some(Cmd::ResetCrowns { confirm: false }),
        "persona" | "vibe" | "personality" => Some(Cmd::Persona { arg: rest.to_owned() }),
        "sources" | "src" | "platforms" | "players" | "apps" => Some(Cmd::Sources { arg: rest.to_owned() }),
        "sessions" | "marathon" | "marathons" => Some(Cmd::Sessions { arg: rest.to_owned() }),
        "loyalty" | "loyal" | "ghosted" => Some(Cmd::Loyalty { arg: rest.to_owned() }),
        "roast" | "judge" => Some(Cmd::Roast { arg: rest.to_owned() }),
        "roulette" | "spin" => Some(Cmd::Roulette { arg: rest.to_owned() }),
        "awards" | "superlatives" => Some(Cmd::Awards),
        "whoknows" | "w" | "wk" | "thosewhoknow" => wk(Kind::Artist, false),
        "whoknowsalbum" | "wa" | "wka" | "wkab" | "wab" | "wkal" | "wkalbum" => wk(Kind::Album, false),
        "whoknowstrack" | "wt" | "wkt" | "wktr" | "wtr" | "wktrack" => wk(Kind::Track, false),
        "globalwhoknows" | "gw" | "gwk" | "globalwk" => wk(Kind::Artist, true),
        "globalwhoknowsalbum" | "gwkalbum" | "gwa" | "gwka" | "gwab" | "gwkab" | "globalwka" | "globalwkalbum" => wk(Kind::Album, true),
        "globalwhoknowstrack" | "gwktrack" | "gwt" | "gwkt" | "gwtr" | "gwktr" | "globalwkt" | "globalwktrack" => wk(Kind::Track, true),
        "prefix" => Some(Cmd::Prefix(None)),
        "privacy" if rest.eq_ignore_ascii_case("deletetoken") || rest.eq_ignore_ascii_case("forgettoken") || rest.eq_ignore_ascii_case("removetoken") => {
            Some(Cmd::Privacy { set: None, delete_token: true, interactive: false })
        }
        "privacy" => Some(Cmd::Privacy { set: None, delete_token: false, interactive: false }),
        "deletetoken" | "forgettoken" | "removetoken" => Some(Cmd::Privacy { set: None, delete_token: true, interactive: false }),
        "remove" | "delete" | "removedata" | "deletedata" | "logout" => Some(Cmd::Remove { confirm: rest == "confirm", interactive: false }),
        "help" => Some(Cmd::Help { category: None }),
        "refreshmembers" => Some(Cmd::RefreshMembers),
        "featured" if rest == "block" => Some(Cmd::FeaturedBlock),
        "featured" if rest.is_empty() => Some(Cmd::Featured),
        "featuredlog" | "featuredhistory" | "recentfeatured" | "rf" | "recentlyfeatured" | "fl" | "flog" => {
            let (view, target) = crate::featured::parse_log_arg(rest);
            Some(Cmd::FeaturedLog { view, target })
        }
        _ => None,
    }
}

const SLASH_DESC_PREFIX: &str = "🎵 ";

/// Slash and User context commands that depend on a server's member list or custom settings and are hidden in DMs.
const SERVER_ONLY_SLASH: [&str; 14] = [
    "wk", "wkalbum", "wktrack", "taste", "affinity",
    "crowns", "crownleaderboard", "selfblock", "selfunblock",
    "server", "admin",
    "Now Playing", "Listening Profile", "Compare Taste",
];

pub fn slash_commands(user_install: bool) -> Vec<Command> {
    let cmd = |name: &str, desc: &str| CommandBuilder::new(name, desc, CommandType::ChatInput);
    let query = |desc: &str| StringBuilder::new("query", desc).required(false).autocomplete(true);
    let period = || StringBuilder::new("time-period", "Time period").required(false).choices(PERIOD_CHOICES);
    let bounded_period = || StringBuilder::new("time-period", "Time period").required(false).choices(BOUNDED_PERIOD_CHOICES);
    let kind = || StringBuilder::new("type", "Artists, albums or tracks (default: artists)").required(false).choices(KIND_CHOICES);
    let target_user = || UserBuilder::new("user", "Server member (default: you)").required(false);
    let lb_user = || StringBuilder::new("lb-user", "Any ListenBrainz username").required(false);
    let server_sort = || StringBuilder::new("sort", "Sort by plays, listeners, or average per listener")
        .required(false)
        .choices([("Plays", "plays"), ("Listeners", "listeners"), ("Average per listener", "avg")]);
    let mut out = vec![
        cmd("login", "Connect your ListenBrainz account or update your token").build(),
        cmd("update", "Sync your latest listens from ListenBrainz")
            .option(BooleanBuilder::new("full", "Refresh your whole history (reuses your latest export if ready)").required(false))
            .option(BooleanBuilder::new("fresh", "Ask ListenBrainz for a brand-new full copy (fixes older edits or deletions)").required(false))
            .build(),
        cmd("np", "Current or last played track").option(target_user()).option(lb_user()).build(),
        cmd("cover", "Album cover (default: now playing)").option(query("Artist - Album")).build(),
        cmd("search", "Search your library by name")
            .option(StringBuilder::new("query", "Artist, album or track name").min_length(1).max_length(100).required(true)).build(),
        cmd("recent", "Most recent tracks").option(target_user()).option(lb_user()).build(),
        cmd("top", "Your top artists, albums, tracks or collaborations")
            .option(SubCommandBuilder::new("collaborations", "Most played combinations of credited artists").option(period()).option(target_user()))
            .option(SubCommandBuilder::new("artists", "Top artists").option(period()).option(target_user()).option(lb_user()))
            .option(SubCommandBuilder::new("albums", "Top albums").option(period()).option(target_user()).option(lb_user()))
            .option(SubCommandBuilder::new("tracks", "Top tracks").option(period()).option(target_user()).option(lb_user()))
            .build(),
        cmd("artist", "Stats for an artist").option(query("Artist")).build(),
        cmd("album", "Stats for an album").option(query("Artist - Album")).build(),
        cmd("track", "Stats for a track").option(query("Artist - Track")).build(),
        cmd("artisttracks", "Your top tracks by an artist").option(query("Artist")).option(period()).build(),
        cmd("artistalbums", "Your top albums by an artist").option(query("Artist")).option(period()).build(),
        cmd("albumtracks", "Your top tracks on an album").option(query("Artist - Album")).option(period()).build(),
        cmd("plays", "Play counts for your library, an artist, album or track")
            .option(SubCommandBuilder::new("total", "Total plays and active days").option(period()).option(target_user()))
            .option(SubCommandBuilder::new("track", "Your plays for a track").option(query("Artist - Track")).option(period()))
            .option(SubCommandBuilder::new("artist", "Your plays for an artist").option(query("Artist")).option(period()))
            .option(SubCommandBuilder::new("album", "Your plays for an album").option(query("Artist - Album")).option(period()))
            .build(),
        cmd("profile", "Listening profile with top artists, albums and tracks").option(period()).option(target_user()).option(lb_user()).build(),
        cmd("feedback", "Loved or hated tracks")
            .option(StringBuilder::new("kind", "Loved or hated").required(false).choices([("Loved ❤️", "loved"), ("Hated 💔", "hated")]))
            .option(target_user())
            .option(lb_user())
            .build(),
        cmd("pins", "Pinned track and pin history").option(target_user()).option(lb_user()).build(),
        cmd("explore", "Discover new releases, map, recs, playlists, radio & cover colors")
            .option(
                SubCommandBuilder::new("fresh", "New and upcoming releases from your artists")
                    .option(IntegerBuilder::new("days", "Days back/ahead (1-90, default 14)").min_value(1).max_value(90).required(false))
                    .option(target_user())
                    .option(lb_user()),
            )
            .option(
                SubCommandBuilder::new("map", "Countries your artists are from")
                    .option(period())
                    .option(target_user())
                    .option(lb_user()),
            )
            .option(SubCommandBuilder::new("recs", "Personalized track recommendations").option(target_user()).option(lb_user()))
            .option(SubCommandBuilder::new("playlists", "Weekly Jams, Exploration & Daily Jams").option(target_user()).option(lb_user()))
            .option(
                SubCommandBuilder::new("radio", "Build a radio playlist from a prompt")
                    .option(StringBuilder::new("prompt", "e.g. artist:Radiohead or tag:shoegaze").required(true))
                    .option(StringBuilder::new("mode", "How adventurous the picks are").required(false).choices([("Easy", "easy"), ("Medium", "medium"), ("Hard", "hard")])),
            )
            .option(
                SubCommandBuilder::new("color", "Find albums matching a cover color")
                    .option(StringBuilder::new("hex", "Optional hex color, e.g. #ec6544 (leave empty for color picker)").required(false)),
            )
            .option(
                SubCommandBuilder::new("yim", "ListenBrainz Year in Music highlights")
                    .option(IntegerBuilder::new("year", "Year (default: latest)").min_value(2015).max_value(2100).required(false))
                    .option(target_user())
                    .option(lb_user()),
            )
            .option(
                SubCommandBuilder::new("trending", "Sitewide top artists, albums, or tracks on ListenBrainz")
                    .option(StringBuilder::new("kind", "What to rank (default: artists)").required(false).choices([("Artists", "artists"), ("Albums", "albums"), ("Tracks", "tracks")]))
                    .option(period()),
            )
            .option(
                SubCommandBuilder::new("listeners", "Top ListenBrainz listeners for an artist or album")
                    .option(StringBuilder::new("kind", "Artist or album (default: artist)").required(false).choices([("Artist", "artist"), ("Album", "album")]))
                    .option(StringBuilder::new("query", "Artist, Artist - Album, or MBID (default: playing)").required(false))
                    .option(period()),
            )
            .option(
                SubCommandBuilder::new("genres", "Your top ListenBrainz genres")
                    .option(period())
                    .option(target_user())
                    .option(lb_user()),
            )
            .option(
                SubCommandBuilder::new("eras", "Your ListenBrainz listening by release decade")
                    .option(period())
                    .option(target_user())
                    .option(lb_user()),
            )
            .build(),
        cmd("wk", "Who listens to an artist in this server").option(query("Artist")).build(),
        cmd("wkalbum", "Who listens to an album in this server").option(query("Artist - Album")).build(),
        cmd("wktrack", "Who listens to a track in this server").option(query("Artist - Track")).build(),
        cmd("gwk", "Who listens to an artist across LBbot").option(query("Artist")).build(),
        cmd("gwkalbum", "Who listens to an album across LBbot").option(query("Artist - Album")).build(),
        cmd("gwktrack", "Who listens to a track across LBbot").option(query("Artist - Track")).build(),
        cmd("crowns", "Artist crowns held in this server").option(target_user()).build(),
        cmd("crownleaderboard", "Members with the most crowns in this server").build(),
        cmd("server", "Server leaderboards, iceberg and awards")
            .option(SubCommandBuilder::new("artists", "Top artists in this server").option(period()).option(server_sort()))
            .option(SubCommandBuilder::new("albums", "Top albums in this server").option(period()).option(server_sort()))
            .option(SubCommandBuilder::new("tracks", "Top tracks in this server").option(period()).option(server_sort()))
            .option(SubCommandBuilder::new("members", "Top listeners in this server").option(period()))
            .option(SubCommandBuilder::new("iceberg", "Server's top artists from mainstream to niche"))
            .option(SubCommandBuilder::new("awards", "Fun server listening awards"))
            .build(),
        cmd("admin", "Server settings, prefix and crown rules")
            .option(
                SubCommandBuilder::new("block", "Hide a member from server lists and crowns")
                    .option(UserBuilder::new("user", "Member to block").required(true)),
            )
            .option(
                SubCommandBuilder::new("unblock", "Show a blocked member in server lists again")
                    .option(UserBuilder::new("user", "Member to unblock").required(true)),
            )
            .option(
                SubCommandBuilder::new("crownsettings", "View or change server crown rules")
                    .option(IntegerBuilder::new("min-plays", "Minimum plays needed for a crown").min_value(1).max_value(10_000).required(false))
                    .option(BooleanBuilder::new("enabled", "Turn crowns on or off").required(false)),
            )
            .option(SubCommandBuilder::new("crownseeder", "Automatically seed or update all server crowns"))
            .option(SubCommandBuilder::new("resetcrowns", "Remove all crowns from this server"))
            .option(
                SubCommandBuilder::new("prefix", "Change this server's text prefix")
                    .option(StringBuilder::new("prefix", "New prefix (1 to 5 characters)").min_length(1).max_length(5).required(true)),
            )
            .option(SubCommandBuilder::new("refreshmembers", "Reload this server's member list"))
            .default_member_permissions(Permissions::MANAGE_GUILD)
            .build(),
        cmd("selfblock", "Hide yourself from this server's lists and crowns").build(),
        cmd("selfunblock", "Show yourself in this server's lists and crowns again").build(),
        cmd("persona", "Your listening personality and traits").option(target_user()).build(),
        cmd("sources", "Where your listens come from (Spotify, Navidrome, etc.)")
            .option(period())
            .option(target_user())
            .option(lb_user())
            .build(),
        cmd("sessions", "Listening sessions, marathons and streaks").option(target_user()).build(),
        cmd("loyalty", "Most loyal artists and dropped favorites").option(target_user()).build(),
        cmd("roast", "Roast a listening history").option(target_user()).build(),
        cmd("roulette", "Pick a random forgotten track or server favorite")
            .option(StringBuilder::new("mode", "Personal vault or server pick").required(false).choices([("My vault", "vault"), ("Server pick", "server")]))
            .build(),
        cmd("privacy", "Control leaderboard visibility and your saved ListenBrainz token")
            .option(StringBuilder::new("visibility", "Show or hide in global WhoKnows").required(false).choices([
                ("Visible", "visible"),
                ("Hidden", "hidden"),
            ]))
            .option(StringBuilder::new("token", "Remove your saved ListenBrainz token").required(false).choices([
                ("Delete saved token", "delete"),
            ]))
            .build(),
        cmd("remove", "Delete your account and all data").build(),
        cmd("help", "List of commands").build(),
        cmd("featured", "Shows what is currently featured (and the bot's avatar)").build(),
        cmd("featuredlog", "Shows you or someone else's featured history")
            .option(StringBuilder::new("view", "Type of log you want to view").required(false).choices([
                ("User", "user"),
                ("Members", "server"),
                ("Global", "global"),
            ]))
            .option(target_user())
            .build(),
        cmd("timezone", "Set your time zone for daily stats")
            .option(StringBuilder::new("zone", "City or time zone, e.g. Istanbul").required(false).autocomplete(true))
            .build(),
    ];
    for (name, desc) in HIST_SLASH {
        let mut c = cmd(name, desc);
        match name {
            "streaks" | "gaps" | "overdue" => c = c.option(kind()).option(target_user()),
            "discoveries" => c = c.option(period()).option(kind()).option(target_user()),
            "comebacks" | "movers" => c = c.option(bounded_period()).option(kind()).option(target_user()),
            "discoverydate" | "lastlistened" => {
                c = c.option(kind()).option(StringBuilder::new("query", "Artist, or Artist - Name (default: what you're playing)").required(false).autocomplete(true))
            }
            "pace" => c = c.option(IntegerBuilder::new("goal", "Play count to reach (default: the next round number)").min_value(1).required(false).autocomplete(true)).option(period()).option(target_user()),
            "artistpace" => {
                c = c
                    .option(StringBuilder::new("artist", "Artist (default: what you're playing)").required(false).autocomplete(true))
                    .option(IntegerBuilder::new("goal", "Play count to reach (default: the next round number)").min_value(1).required(false).autocomplete(true))
            }
            "milestone" => c = c.option(IntegerBuilder::new("number", "Listen number (default: your last round milestone)").min_value(1).required(false).autocomplete(true)).option(target_user()),
            "year" => c = c.option(IntegerBuilder::new("year", "Year (default: this year)").min_value(1970).required(false).autocomplete(true)).option(target_user()),
            "taste" => c = c.option(UserBuilder::new("user", "Who to compare with").required(true)).option(period()).option(kind()),
            "topdays" | "recap" | "iceberg" | "receipt" | "hidden" | "obscurity" | "decades" | "listeningtime" | "clock" => c = c.option(period()).option(target_user()),
            "overview" | "streak" | "onthisday" | "obsessions" | "unlinked" => c = c.option(target_user()),
            "growth" => {
                c = c
                    .option(IntegerBuilder::new("year", "Plays per month of this year (default: plays per year)").min_value(1970).required(false).autocomplete(true))
                    .option(StringBuilder::new("artist", "Only this artist").required(false).autocomplete(true))
            }
            _ => {}
        }
        out.push(c.build());
    }
    out.push(crate::chart::slash_command());
    // User context menu commands (separate 15-command quota in Discord).
    for name in ["Now Playing", "Listening Profile", "Compare Taste"] {
        out.push(CommandBuilder::new(name, "", CommandType::User).build());
    }
    let dm_contexts = if user_install {
        vec![InteractionContextType::Guild, InteractionContextType::BotDm, InteractionContextType::PrivateChannel]
    } else {
        vec![InteractionContextType::Guild, InteractionContextType::BotDm]
    };
    let dm_integrations = if user_install {
        vec![ApplicationIntegrationType::GuildInstall, ApplicationIntegrationType::UserInstall]
    } else {
        vec![ApplicationIntegrationType::GuildInstall]
    };
    for command in &mut out {
        if command.kind == CommandType::ChatInput {
            command.description.insert_str(0, SLASH_DESC_PREFIX);
            for opt in &mut command.options {
                if opt.kind == CommandOptionType::SubCommand {
                    opt.description.insert_str(0, SLASH_DESC_PREFIX);
                }
            }
        }
        if SERVER_ONLY_SLASH.contains(&command.name.as_str()) {
            command.contexts = Some(vec![InteractionContextType::Guild]);
            command.integration_types = Some(vec![ApplicationIntegrationType::GuildInstall]);
        } else {
            command.contexts = Some(dm_contexts.clone());
            command.integration_types = Some(dm_integrations.clone());
        }
    }
    out
}

/// Slash values are words the text parser (`stats::period`) reads.
pub(crate) const PERIOD_CHOICES: [(&str, &str); 6] =
    [("Weekly", "week"), ("Monthly", "month"), ("Quarterly", "quarter"), ("Half-yearly", "half"), ("Yearly", "year"), ("All time", "all")];
/// Period choices for comparison commands (`/comebacks`, `/movers`) that require a bounded window.
const BOUNDED_PERIOD_CHOICES: [(&str, &str); 5] =
    [("Weekly", "week"), ("Monthly", "month"), ("Quarterly", "quarter"), ("Half-yearly", "half"), ("Yearly", "year")];
const KIND_CHOICES: [(&str, &str); 3] = [("Artists", "artist"), ("Albums", "album"), ("Tracks", "track")];

/// Slash versions of the history commands: (name, description).
const HIST_SLASH: [(&str, &str); 29] = [
    ("topdays", "Your busiest listening days"),
    ("overview", "Recent days: plays, genres and top picks"),
    ("streak", "Your current artist, album and track streak"),
    ("streaks", "Your longest streaks"),
    ("gaps", "Longest breaks before returning to an artist, album or track"),
    ("discoveries", "Artists, albums or tracks you found recently"),
    ("discoverydate", "When you first listened to something"),
    ("lastlistened", "When you last listened to something"),
    ("pace", "When you'll hit a play-count goal"),
    ("artistpace", "When you'll hit a play-count goal for an artist"),
    ("milestone", "Find your nth listen"),
    ("year", "Your year in music"),
    ("recap", "Summary of a period"),
    ("taste", "Compare your taste with someone"),
    ("affinity", "Compare server neighbors by artists, genres and artist countries"),
    ("iceberg", "Your artists from mainstream to niche"),
    ("receipt", "Your top tracks as a receipt"),
    ("overdue", "Favorites you haven't played in a while"),
    ("comebacks", "What you came back to after a break"),
    ("onthisday", "This day in past years and songs released today"),
    ("movers", "What climbed your all-time top"),
    ("growth", "Your plays per year or per month"),
    ("obsessions", "Biggest single-song days and one-song artists"),
    ("hidden", "Tracks you play that few others on ListenBrainz do"),
    ("obscurity", "How niche your artists are vs. the server"),
    ("decades", "When the music you play was released"),
    ("listeningtime", "Total listening time from track lengths"),
    ("clock", "When you listen by weekday and hour"),
    ("unlinked", "Your top tracks ListenBrainz couldn't match"),
];

fn parse_slash(data: &CommandData) -> Option<Cmd> {
    if data.kind == CommandType::User {
        let target = data.target_id?.get() as i64;
        return match data.name.as_str() {
            "Now Playing" => Some(Cmd::Np { target: Some(target), lb: None }),
            "Listening Profile" => Some(Cmd::Profile { arg: format!("<@{target}>") }),
            "Compare Taste" => Some(Cmd::Hist { cmd: Hc::Taste, kind: Kind::Artist, arg: format!("<@{target}>") }),
            _ => None,
        };
    }
    let string_in = |opts: &[twilight_model::application::interaction::application_command::CommandDataOption], name: &str| {
        opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
            CommandOptionValue::String(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
            _ => None,
        })
    };
    let user_in = |opts: &[twilight_model::application::interaction::application_command::CommandDataOption], name: &str| {
        opts.iter().find(|o| o.name == name).and_then(|o| match o.value {
            CommandOptionValue::User(id) => Some(id.get() as i64),
            _ => None,
        })
    };
    let int_in = |opts: &[twilight_model::application::interaction::application_command::CommandDataOption], name: &str| {
        opts.iter().find(|o| o.name == name).and_then(|o| match o.value {
            CommandOptionValue::Integer(n) => Some(n),
            _ => None,
        })
    };
    let bool_in = |opts: &[twilight_model::application::interaction::application_command::CommandDataOption], name: &str| {
        opts.iter().find(|o| o.name == name).and_then(|o| match o.value {
            CommandOptionValue::Boolean(b) => Some(b),
            _ => None,
        })
    };
    let string = |name: &str| string_in(&data.options, name);
    let user_opt = |name: &str| user_in(&data.options, name);
    // A ListenBrainz username in the arg, where the commands read it (`lb_user`); a member wins over it.
    let user_and_lb = |opts: &[twilight_model::application::interaction::application_command::CommandDataOption]| {
        match (user_in(opts, "user"), string_in(opts, "lb-user")) {
            (Some(u), _) => format!("<@{u}>"),
            (None, lb) => lb.unwrap_or_default(),
        }
    };
    let period_and_user_in = |opts: &[twilight_model::application::interaction::application_command::CommandDataOption]| {
        let mut parts = vec![user_and_lb(opts)];
        if let Some(p) = string_in(opts, "time-period") {
            parts.push(p);
        }
        parts.join(" ").trim().to_owned()
    };
    let subcmd = || {
        let sub = data.options.first()?;
        let CommandOptionValue::SubCommand(options) = &sub.value else { return None };
        Some((sub.name.as_str(), options.as_slice()))
    };
    let wk = |kind, global| Some(Cmd::Wk { kind, global, query: string("query") });
    match data.name.as_str() {
        "login" => Some(Cmd::Login),
        "update" => Some(Cmd::Update(if bool_in(&data.options, "fresh") == Some(true) {
            UpdateKind::Fresh
        } else if bool_in(&data.options, "full") == Some(true) {
            UpdateKind::Full
        } else {
            UpdateKind::Normal
        })),
        "np" => Some(Cmd::Np { target: user_opt("user"), lb: string("lb-user") }),
        "cover" => Some(Cmd::Cover(string("query"))),
        "search" => Some(Cmd::Search(string("query").unwrap_or_default())),
        "recent" => Some(Cmd::Recent { arg: user_and_lb(&data.options) }),
        "top" => {
            let (sub, opts) = subcmd()?;
            if sub == "collaborations" {
                return Some(Cmd::Hist { cmd: Hc::Collabs, kind: Kind::Artist, arg: period_and_user_in(opts) });
            }
            let kind = match sub {
                "artists" => Kind::Artist,
                "albums" => Kind::Album,
                "tracks" => Kind::Track,
                _ => return None,
            };
            Some(Cmd::Top { kind, arg: period_and_user_in(opts) })
        }
        "artist" => Some(Cmd::Info { kind: Kind::Artist, query: string("query") }),
        "album" => Some(Cmd::Info { kind: Kind::Album, query: string("query") }),
        "track" => Some(Cmd::Info { kind: Kind::Track, query: string("query") }),
        "artisttracks" | "artistalbums" | "albumtracks" => Some(Cmd::Plays {
            kind: if data.name == "albumtracks" { Kind::Album } else { Kind::Artist },
            list: Some(if data.name == "artistalbums" { Kind::Album } else { Kind::Track }),
            query: string("query"),
            period: string("time-period").unwrap_or_else(|| "all".into()),
        }),
        "plays" => {
            let (sub, opts) = subcmd()?;
            let kind = match sub {
                "total" => return Some(Cmd::Hist { cmd: Hc::Total, kind: Kind::Artist, arg: period_and_user_in(opts) }),
                "track" => Kind::Track,
                "artist" => Kind::Artist,
                "album" => Kind::Album,
                _ => return None,
            };
            let query = string_in(opts, "query");
            let period = string_in(opts, "time-period").unwrap_or_else(|| "all".into());
            Some(Cmd::Plays { kind, list: None, query, period })
        }
        "profile" => Some(Cmd::Profile { arg: period_and_user_in(&data.options) }),
        "feedback" => Some(Cmd::Feedback {
            score: if string("kind").as_deref() == Some("hated") { -1 } else { 1 },
            arg: user_and_lb(&data.options),
        }),
        "pins" => Some(Cmd::Pins { arg: user_and_lb(&data.options) }),
        "explore" => {
            let (sub, opts) = subcmd()?;
            use crate::explore::ExploreCmd;
            Some(Cmd::Explore(match sub {
                "fresh" => ExploreCmd::Fresh { days: int_in(opts, "days"), arg: user_and_lb(opts) },
                "map" => ExploreCmd::Map { arg: period_and_user_in(opts) },
                "recs" => ExploreCmd::Recs { arg: user_and_lb(opts) },
                "playlists" => ExploreCmd::Playlists { arg: user_and_lb(opts) },
                "radio" => ExploreCmd::Radio {
                    prompt: string_in(opts, "prompt").unwrap_or_default(),
                    mode: string_in(opts, "mode").unwrap_or_else(|| "easy".into()),
                },
                "color" => ExploreCmd::Color { hex: string_in(opts, "hex").unwrap_or_default() },
                "yim" => ExploreCmd::Yim { year: int_in(opts, "year").map(|y| y as i32), arg: user_and_lb(opts) },
                "trending" => ExploreCmd::Trending {
                    kind: match string_in(opts, "kind").as_deref() {
                        Some("albums") => Kind::Album,
                        Some("tracks") => Kind::Track,
                        _ => Kind::Artist,
                    },
                    period: string_in(opts, "period").unwrap_or_default(),
                },
                "listeners" => ExploreCmd::Listeners {
                    kind: match string_in(opts, "kind").as_deref() {
                        Some("album") => Kind::Album,
                        _ => Kind::Artist,
                    },
                    query: string_in(opts, "query").filter(|s| !s.trim().is_empty()),
                    period: string_in(opts, "period").unwrap_or_default(),
                },
                "genres" => ExploreCmd::Genres { arg: period_and_user_in(opts) },
                "eras" => ExploreCmd::Eras { arg: period_and_user_in(opts) },
                _ => return None,
            }))
        }
        "crowns" => Some(Cmd::Crowns { arg: user_opt("user").map_or_default(|u| format!("<@{u}>")) }),
        "crownleaderboard" => Some(Cmd::CrownLeaderboard),
        "server" => {
            let (sub, opts) = subcmd()?;
            let top_arg = || {
                let mut parts = Vec::new();
                if let Some(p) = string_in(opts, "time-period") { parts.push(p); }
                if let Some(s) = string_in(opts, "sort") { parts.push(s); }
                parts.join(" ")
            };
            match sub {
                "artists" => Some(Cmd::ServerTop { kind: Kind::Artist, arg: top_arg() }),
                "albums" => Some(Cmd::ServerTop { kind: Kind::Album, arg: top_arg() }),
                "tracks" => Some(Cmd::ServerTop { kind: Kind::Track, arg: top_arg() }),
                "members" => Some(Cmd::Members { arg: string_in(opts, "time-period").unwrap_or_default() }),
                "iceberg" => Some(Cmd::Hist { cmd: Hc::ServerIceberg, kind: Kind::Artist, arg: String::new() }),
                "awards" => Some(Cmd::Awards),
                _ => None,
            }
        }
        "admin" => {
            let (sub, opts) = subcmd()?;
            match sub {
                "block" => Some(Cmd::Block { target: user_in(opts, "user"), unblock: false }),
                "unblock" => Some(Cmd::Block { target: user_in(opts, "user"), unblock: true }),
                "crownsettings" => Some(Cmd::CrownSettings {
                    min_plays: int_in(opts, "min-plays").map(|n| n as i32),
                    enabled: bool_in(opts, "enabled"),
                }),
                "crownseeder" => Some(Cmd::CrownSeeder),
                "resetcrowns" => Some(Cmd::ResetCrowns { confirm: false }),
                "prefix" => Some(Cmd::Prefix(string_in(opts, "prefix"))),
                "refreshmembers" => Some(Cmd::RefreshMembers),
                _ => None,
            }
        }
        "selfblock" => Some(Cmd::SelfBlock { unblock: false }),
        "selfunblock" => Some(Cmd::SelfBlock { unblock: true }),
        "persona" => Some(Cmd::Persona { arg: user_opt("user").map_or_default(|u| format!("<@{u}>")) }),
        "sources" => Some(Cmd::Sources { arg: period_and_user_in(&data.options) }),
        "sessions" => Some(Cmd::Sessions { arg: user_opt("user").map_or_default(|u| format!("<@{u}>")) }),
        "loyalty" => Some(Cmd::Loyalty { arg: user_opt("user").map_or_default(|u| format!("<@{u}>")) }),
        "roast" => Some(Cmd::Roast { arg: user_opt("user").map_or_default(|u| format!("<@{u}>")) }),
        "roulette" => Some(Cmd::Roulette { arg: string("mode").unwrap_or_default() }),
        "wk" => wk(Kind::Artist, false),
        "wkalbum" => wk(Kind::Album, false),
        "wktrack" => wk(Kind::Track, false),
        "gwk" => wk(Kind::Artist, true),
        "gwkalbum" => wk(Kind::Album, true),
        "gwktrack" => wk(Kind::Track, true),
        "privacy" => {
            let set = match string("visibility").as_deref() {
                Some("hidden") => Some(true),
                Some("visible") => Some(false),
                _ => None,
            };
            let delete_token = string("token").as_deref() == Some("delete");
            Some(Cmd::Privacy { set, delete_token, interactive: true })
        }
        "remove" => Some(Cmd::Remove { confirm: false, interactive: true }),
        "help" => Some(Cmd::Help { category: None }),
        "featured" => Some(Cmd::Featured),
        "featuredlog" => {
            let view = string("view")
                .and_then(|v| crate::featured::FeaturedView::from_code(&v))
                .unwrap_or(crate::featured::FeaturedView::User);
            let target = if view == crate::featured::FeaturedView::User { user_opt("user") } else { None };
            Some(Cmd::FeaturedLog { view, target })
        }
        "timezone" => Some(Cmd::Timezone(string("zone"))),
        "chart" => {
            let (sub, options) = subcmd()?;
            let (chart, artist, private) = crate::chart::from_slash(sub, options);
            Some(Cmd::Chart { chart, artist, private })
        }
        name if HIST_SLASH.iter().any(|(n, ..)| *n == name) => {
            let alias = match (name, string("type").as_deref()) {
                ("discoverydate", Some("album")) => "dda",
                ("discoverydate", Some("track")) => "ddt",
                ("lastlistened", Some("album")) => "lla",
                ("lastlistened", Some("track")) => "llt",
                _ => name,
            };
            if matches!(name, "artistpace" | "growth") {
                // Always "goal/year artist", untrimmed: 0 is "unset" (so "1975" / "50 Cent" stay the artist),
                // and an empty artist is what's playing.
                let key = if name == "growth" { "year" } else { "goal" };
                let num = data.options.iter().find_map(|o| match (o.name.as_str(), &o.value) {
                    (k, CommandOptionValue::Integer(n)) if k == key => Some(*n),
                    _ => None,
                });
                return parse_text(alias, &format!("{} {}", num.unwrap_or(0), string("artist").unwrap_or_default()));
            }
            // Rebuilt as the text command's words; taste reads a leading mention.
            let mut words: Vec<String> = Vec::new();
            for o in &data.options {
                match (o.name.as_str(), &o.value) {
                    ("user", CommandOptionValue::User(id)) => words.insert(0, format!("<@{id}>")),
                    ("type", _) if matches!(name, "discoverydate" | "lastlistened") => {}
                    (_, CommandOptionValue::Integer(n)) => words.push(n.to_string()),
                    (_, CommandOptionValue::String(s)) if !s.trim().is_empty() => words.push(s.trim().to_owned()),
                    _ => {}
                }
            }
            parse_text(alias, words.join(" ").trim())
        }
        _ => None,
    }
}

pub(crate) fn display_name(user: &User, nick: Option<&str>) -> String {
    nick.or(user.global_name.as_deref()).unwrap_or(&user.name).to_owned()
}

/// What an interaction is, for telemetry: the slash command or the custom id's prefix (ids after `:` stay out).
fn interaction_label(i: &Interaction) -> String {
    match &i.data {
        Some(InteractionData::ApplicationCommand(d)) if i.kind == InteractionType::ApplicationCommandAutocomplete => format!("autocomplete:{}", d.name),
        Some(InteractionData::ApplicationCommand(d)) => d.name.clone(),
        Some(InteractionData::MessageComponent(d)) => format!("button:{}", d.custom_id.split(':').next().unwrap_or_default()),
        Some(InteractionData::ModalSubmit(d)) => format!("modal:{}", d.custom_id.split(':').next().unwrap_or_default()),
        _ => format!("{:?}", i.kind),
    }
}

/// An error for the logs. twilight-http puts Discord's whole answer in its error text, and that can echo the
/// request (an interaction token in a webhook path); keep only the status and Discord's error code from it.
pub(crate) fn redacted(error: &(dyn std::error::Error + 'static)) -> String {
    use twilight_http::{api_error::ApiError, error::ErrorType};
    // A twilight error's source parsed Discord's answer, so the chain stops there.
    std::iter::successors(Some(error), |e| if e.is::<twilight_http::Error>() { None } else { e.source() }).map(|cause| match cause.downcast_ref::<twilight_http::Error>().map(twilight_http::Error::kind) {
        Some(ErrorType::Response { status, error, .. }) => match error {
            ApiError::General(general) => format!("discord answered {status} (code {})", general.code),
            _ => format!("discord answered {status}"),
        },
        Some(ErrorType::Parsing { .. }) => "discord's answer couldn't be read".to_owned(),
        _ => cause.to_string(),
    }).collect::<Vec<_>>().join(": ")
}

/// Runs a command's handler in its span and logs a failure there, so telemetry counts it against the command.
async fn traced(span: tracing::Span, handler: impl std::future::Future<Output = Result<()>>) -> Result<()> {
    use tracing::Instrument as _;
    if let Err(e) = handler.instrument(span.clone()).await {
        span.in_scope(|| tracing::error!(error = %redacted(e.as_ref()), "command reply failed"));
    }
    Ok(())
}

/// The server id only when the bot itself is installed there; a user-installed interaction in another server has no roster.
fn interaction_guild(i: &Interaction) -> Option<i64> {
    let guild = i.guild_id?;
    match i.authorizing_integration_owners.guild {
        Some(AnonymizableId::Id(owner)) if owner == guild => Some(guild.get() as i64),
        _ => None,
    }
}

impl Cmd {
    /// Whether this command requires a connected ListenBrainz account before it can do work.
    fn requires_account(&self) -> bool {
        if let Cmd::Sources { arg } = self {
            let (target_id, rest) = crate::hist::extract_mention(arg);
            if target_id.is_none() && crate::hist::lb_user(&rest).is_some() {
                return false;
            }
        }
        !matches!(
            self,
            Cmd::Login | Cmd::Help { .. } | Cmd::Prefix(_) | Cmd::RefreshMembers
                | Cmd::CrownLeaderboard | Cmd::ServerTop { .. } | Cmd::Members { .. }
                | Cmd::Block { .. } | Cmd::CrownSettings { .. } | Cmd::CrownSeeder | Cmd::ResetCrowns { .. } | Cmd::Awards | Cmd::FeaturedBlock
                | Cmd::Featured
                | Cmd::FeaturedLog { view: crate::featured::FeaturedView::Server | crate::featured::FeaturedView::Global, .. }
                | Cmd::Explore(
                    crate::explore::ExploreCmd::Radio { .. }
                    | crate::explore::ExploreCmd::Color { .. }
                    | crate::explore::ExploreCmd::Trending { .. }
                    | crate::explore::ExploreCmd::Listeners { query: Some(_), .. },
                )
        )
    }

    /// Whether this command requires Manage Server when invoked via slash command.
    fn requires_manage_guild(&self) -> bool {
        matches!(self, Cmd::Block { .. } | Cmd::CrownSettings { .. } | Cmd::CrownSeeder | Cmd::ResetCrowns { .. } | Cmd::Prefix(_) | Cmd::RefreshMembers)
    }
}

fn has_manage_guild(i: &Interaction) -> bool {
    i.member
        .as_ref()
        .and_then(|m| m.permissions)
        .is_some_and(|p| p.contains(Permissions::MANAGE_GUILD))
}

impl Bot {
    pub(crate) fn db(&self) -> &Db {
        &self.ingest.db
    }

    /// Clickable Discord slash command mention (`</name:id>`) when the command ID is known, else `/name`.
    pub(crate) fn cmd_mention(&self, name: &str) -> String {
        let top = name.split(' ').next().unwrap_or(name);
        match self.slash_ids.read().unwrap().get(top) {
            Some(&id) => format!("</{name}:{id}>"),
            None => format!("/{name}"),
        }
    }

    fn reserve_index_notification(&self, discord_hash: i64) -> Option<IndexNotification> {
        self.index_notifications.lock().unwrap().insert(discord_hash).then(|| IndexNotification {
            pending: self.index_notifications.clone(), discord_hash,
        })
    }

    pub(crate) fn reserve_login(&self, event: &Event) -> Option<crate::ingest::BusyGuard> {
        let Event::InteractionCreate(interaction) = event else { return None };
        let Some(InteractionData::ModalSubmit(data)) = &interaction.data else { return None };
        if !matches!(data.custom_id.as_str(), "login" | "login:fresh") {
            return None;
        }
        self.ingest.claim(self.db().1.id(interaction.author_id()?.get() as i64))
    }

    pub async fn handle(
        self: Arc<Self>,
        event: Event,
        sender: MessageSender,
        received: Instant,
        login_guard: Option<crate::ingest::BusyGuard>,
        color_values: HashMap<String, Option<u32>>,
    ) {
        if matches!(&event, Event::GuildCreate(_) | Event::GuildDelete(_))
            && let Some(guild) = event.guild_id().map(|id| id.get() as i64)
        {
            let mut gate = self.roster_gate.lock().unwrap();
            if gate.coalescing(guild) {
                gate.recover_event(guild, &event, received);
                return;
            }
        }
        let roster = match &event {
            Event::GuildCreate(_) | Event::GuildDelete(_) | Event::MemberChunk(_) | Event::MemberAdd(_) | Event::MemberRemove(_) => event.guild_id(),
            _ => None,
        };
        let leaves = matches!(&event, Event::GuildDelete(g) if !g.unavailable.unwrap_or(false));
        if let Err(e) = self.handle_event(event, &sender, received, login_guard, color_values).await {
            if let Some(guild) = roster {
                self.roster_gate.lock().unwrap().retry(guild.get() as i64, if leaves { Repair::Leave } else { Repair::Refresh }, leaves);
            }
            tracing::error!(error = %redacted(e.as_ref()), "event handler failed");
        }
    }

    async fn handle_event(
        &self,
        event: Event,
        sender: &MessageSender,
        received: Instant,
        login_guard: Option<crate::ingest::BusyGuard>,
        color_values: HashMap<String, Option<u32>>,
    ) -> Result<()> {
        match event {
            Event::MessageCreate(msg) => self.on_message(&msg, received).await,
            Event::InteractionCreate(i) => {
                let span = self.command_span(interaction_label(&i), "interaction", i.author_id().map(|u| u.get() as i64), received);
                traced(span, self.on_interaction_with_colors(&i, sender, received, login_guard, &color_values)).await
            }
            event => self.on_roster_event(event, sender).await,
        }
    }

    fn prefix(&self, guild: Option<i64>) -> String {
        guild
            .and_then(|g| self.prefixes.read().unwrap().get(&g).cloned())
            .unwrap_or_else(|| DEFAULT_PREFIX.to_owned())
    }

    async fn on_message(&self, msg: &Message, received: Instant) -> Result<()> {
        if msg.author.bot {
            return Ok(());
        }
        let guild = msg.guild_id.map(|g| g.get() as i64);
        let prefix = self.prefix(guild);
        let Some(body) = msg.content.strip_prefix(prefix.as_str()) else { return Ok(()) };
        let (word, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
        let Some(cmd) = parse_text(&word.to_lowercase(), rest.trim()) else { return Ok(()) };
        // No command text or ids in logs: the command name and a keyed hash are enough to follow a problem.
        let name = match &cmd {
            Cmd::Hist { cmd, .. } => format!("{cmd:?}"),
            cmd => format!("{cmd:?}"),
        };
        let name = name.split([' ', '(', '{']).next().unwrap_or_default();
        tracing::info!(user = %self.db().1.log_id(msg.author.id.get() as i64), cmd = name, "text command");
        let span = self.command_span(name.to_owned(), "text", Some(msg.author.id.get() as i64), received);
        traced(span, self.reply_text(msg, guild, &prefix, cmd, name, received)).await
    }

    /// One span per command, so telemetry times it and groups its Discord, HTTP and database work under it.
    fn command_span(&self, cmd: String, via: &'static str, user: Option<i64>, received: Instant) -> tracing::Span {
        let user = user.map(|u| self.db().1.log_id(u)).unwrap_or_default();
        tracing::info_span!("command", cmd = %cmd, via, user = %user, queued_ms = received.elapsed().as_millis() as u64)
    }

    /// For the MCP server: runs a text command (no prefix) as the bot owner and posts the reply in `channel`.
    /// Returns the command's trace id. Commands that change the owner's account or settings are refused (text commands can't set a prefix).
    pub(crate) async fn run_as_owner(&self, channel: Id<ChannelMarker>, text: &str) -> Result<Option<u64>> {
        let owner = self.owner.context("the application owner is unknown")?;
        let text = text.trim();
        let (word, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        let cmd = parse_text(&word.to_lowercase(), rest.trim()).with_context(|| format!("unknown command {word:?}"))?;
        anyhow::ensure!(
            !matches!(
                cmd,
                Cmd::Login | Cmd::Remove { .. } | Cmd::Privacy { .. } | Cmd::FeaturedBlock | Cmd::Timezone(Some(_))
                    | Cmd::Block { .. } | Cmd::SelfBlock { .. } | Cmd::CrownSettings { .. } | Cmd::CrownSeeder | Cmd::ResetCrowns { .. }
            ),
            "{word:?} changes the owner's account or settings; run it in Discord"
        );
        let guild = self.http.channel(channel).await?.model().await?.guild_id.map(|g| g.get() as i64);
        let user = self.http.user(Id::new(owner as u64)).await?.model().await?;
        let received = Instant::now();
        let ctx = Ctx { received, discord_id: owner, guild, name: display_name(&user, None) };
        let span = self.command_span(word.to_lowercase(), "mcp", Some(owner), received);
        let trace = crate::telemetry::trace_id(&span);
        let prefix = self.prefix(guild);
        use tracing::Instrument as _;
        async {
            let out = self.run_text_with_member_tracking(&ctx, &prefix, cmd, false).await;
            let bytes: usize = out.files.iter().map(|f| f.file.len()).sum();
            let sent = crate::card::send_with_overflow::<twilight_model::channel::Message>(
                &self.http,
                self.http.create_message(channel).flags(V2).components(&out.card()).attachments(&out.files),
                out.overflow.as_ref(),
            ).instrument(tracing::info_span!("phase", label = "discord_send", files = out.files.len(), bytes)).await;
            // Logged inside the span, so telemetry counts the failure against the command.
            sent.inspect_err(|e| tracing::error!(error = %redacted(e), "command reply failed"))?;
            anyhow::Ok(())
        }.instrument(span).await?;
        Ok(trace)
    }

    async fn reply_text(&self, msg: &Message, guild: Option<i64>, prefix: &str, cmd: Cmd, name: &str, received: Instant) -> Result<()> {
        let ctx = Ctx {
            received,
            discord_id: msg.author.id.get() as i64,
            guild,
            name: display_name(&msg.author, msg.member.as_ref().and_then(|m| m.nick.as_deref())),
        };
        let typing = self.http.create_typing_trigger(msg.channel_id);
        let response = self.run_text(&ctx, prefix, cmd);
        tokio::pin!(response);
        let out = tokio::select! {
            out = &mut response => out,
            _ = typing => response.await,
        };
        let sending = Instant::now();
        let bytes: usize = out.files.iter().map(|f| f.file.len()).sum();
        use tracing::Instrument as _;
        crate::card::send_with_overflow::<twilight_model::channel::Message>(
            &self.http,
            self.http
                .create_message(msg.channel_id)
                .flags(V2)
                .components(&out.card())
                .attachments(&out.files)
                .reply(msg.id),
            out.overflow.as_ref(),
        )
        .instrument(tracing::info_span!("phase", label = "discord_send", files = out.files.len(), bytes))
        .await?;
        tracing::debug!(cmd = name, elapsed_ms = received.elapsed().as_millis(), discord_ms = sending.elapsed().as_millis(), "text reply delivered");
        Ok(())
    }

    async fn run_text(&self, ctx: &Ctx, prefix: &str, cmd: Cmd) -> Out {
        self.run_text_with_member_tracking(ctx, prefix, cmd, true).await
    }

    async fn run_text_with_member_tracking(&self, ctx: &Ctx, prefix: &str, cmd: Cmd, remember_member: bool) -> Out {
        let _ = self.db().touch_command(ctx.discord_id, crate::hist::now()).await;
        match cmd {
            Cmd::Login => match self.db().user_by_discord(ctx.discord_id).await {
                Ok(user) => login_card(ctx.discord_id, user.as_ref()),
                Err(e) => failed(e),
            },
            Cmd::Prefix(_) if ctx.guild.is_none() => reply(format!("Prefix: `{prefix}`. Custom prefixes only work in servers.")).into(),
            Cmd::Prefix(_) => reply(format!("Prefix: `{prefix}`. Use {} to change it (needs Manage Server).", self.cmd_mention("admin prefix"))).into(),
            Cmd::RefreshMembers if ctx.guild.is_none() => reply("This command only works in servers.").into(),
            Cmd::RefreshMembers => reply(format!("Use {} to reload the member list (needs Manage Server).", self.cmd_mention("admin refreshmembers"))).into(),
            Cmd::CrownSettings { .. } if ctx.guild.is_none() => reply("This command only works in servers.").into(),
            Cmd::CrownSettings { .. } => reply(format!("Use {} to view or change crown settings (needs Manage Server).", self.cmd_mention("admin crownsettings"))).into(),
            Cmd::CrownSeeder if ctx.guild.is_none() => reply("This command only works in servers.").into(),
            Cmd::CrownSeeder => reply(format!("Use {} to seed or update server crowns (needs Manage Server).", self.cmd_mention("admin crownseeder"))).into(),
            Cmd::ResetCrowns { .. } if ctx.guild.is_none() => reply("This command only works in servers.").into(),
            Cmd::ResetCrowns { .. } => reply(format!("Use {} to remove all crowns from this server (needs Manage Server).", self.cmd_mention("admin resetcrowns"))).into(),
            Cmd::FeaturedBlock => self.featured_block(ctx).await.unwrap_or_else(error_reply).into(),
            cmd => self.run_with_member_tracking(ctx, cmd, remember_member).await.unwrap_or_else(failed),
        }
    }

    #[cfg(all(test, feature = "db-tests"))]
    async fn on_interaction(&self, i: &Interaction, sender: &MessageSender, received: Instant, login_guard: Option<crate::ingest::BusyGuard>) -> Result<()> {
        self.on_interaction_with_colors(i, sender, received, login_guard, &HashMap::new()).await
    }

    async fn on_interaction_with_colors(
        &self,
        i: &Interaction,
        sender: &MessageSender,
        received: Instant,
        login_guard: Option<crate::ingest::BusyGuard>,
        color_values: &HashMap<String, Option<u32>>,
    ) -> Result<()> {
        let Some(user) = i.author() else { return Ok(()) };
        let ctx = Ctx {
            received,
            discord_id: user.id.get() as i64,
            guild: interaction_guild(i),
            name: display_name(user, i.member.as_ref().and_then(|m| m.nick.as_deref())),
        };
        if i.kind != InteractionType::ApplicationCommandAutocomplete {
            let _ = self.db().touch_command(ctx.discord_id, crate::hist::now()).await;
        }
        match &i.data {
            Some(InteractionData::ApplicationCommand(data)) if i.kind == InteractionType::ApplicationCommandAutocomplete => {
                self.autocomplete(i, data, received).await
            }
            Some(InteractionData::ApplicationCommand(data)) => {
                Box::pin(self.on_slash(i, data, sender, &ctx, received)).await
            }
            Some(InteractionData::MessageComponent(data)) => {
                Box::pin(self.on_component(i, data, &ctx)).await
            }
            Some(InteractionData::ModalSubmit(data)) => {
                Box::pin(self.on_modal(i, data, &ctx, received, login_guard, color_values)).await
            }
            _ => self.ephemeral(i, "This interaction is no longer supported. Please run the command again.").await,
        }
    }

    async fn on_slash(&self, i: &Interaction, data: &CommandData, sender: &MessageSender, ctx: &Ctx, received: Instant) -> Result<()> {
        let client = self.http.interaction(self.app_id);
        let Some(cmd) = parse_slash(data) else {
            return self.ephemeral(i, "This command is outdated. Try reloading Discord.").await;
        };
        // Enforce Manage Server in code as well as Discord's default command permissions.
        if cmd.requires_manage_guild() && !has_manage_guild(i) {
            return self.ephemeral(i, "You need the **Manage Server** permission to run this command.").await;
        }
        if cmd == Cmd::RefreshMembers {
            // Acknowledge before waiting for any roster write already in progress.
            self.defer(i.id, &i.token, true).await?;
            let text = match ctx.guild.map(|g| Id::new(g as u64)) {
                Some(g) => match self.request_members(g, sender).await {
                    Ok(()) => "Reloading the member list. WhoKnows will reflect it once the list is complete.",
                    Err(e) => {
                        tracing::warn!(error = %redacted(e.as_ref()), "couldn't request server membership");
                        "Couldn't request the member list. Please try again."
                    }
                },
                None => "This command only works in servers.",
            };
            client.update_response(&i.token).flags(V2).components(Some(&card(&reply(text), &[]))).await?;
            return Ok(());
        }
        if cmd == Cmd::Login {
            let mode = if self.db().is_registered(ctx.discord_id) {
                LoginModalMode::Reconnect
            } else {
                LoginModalMode::Connect
            };
            client.create_response(i.id, &i.token, &login_modal(mode)).await?;
            return Ok(());
        }
        if let Cmd::Explore(crate::explore::ExploreCmd::Color { ref hex }) = cmd
            && hex.trim().is_empty()
        {
            let modal = crate::card::color_picker_modal_json(crate::explore::COLOR_MODAL_ID, "Albums by Color", COLOR);
            crate::card::send_raw_interaction_callback(&self.http, self.app_id, i.id, &i.token, &modal).await?;
            return Ok(());
        }
        // Fast O(1) in-memory registration check before deferring: avoids public channel spam for unregistered users.
        if cmd.requires_account() && !self.db().is_registered(ctx.discord_id) {
            return self.ephemeral_out(i, &login_first()).await;
        }
        let ephemeral = matches!(
            cmd,
            Cmd::Privacy { .. } | Cmd::Remove { .. } | Cmd::Prefix(_) | Cmd::Chart { private: true, .. }
                | Cmd::Block { .. } | Cmd::SelfBlock { .. } | Cmd::CrownSettings { .. } | Cmd::ResetCrowns { .. }
        );
        let sending = Instant::now();
        self.respond(i.id, &i.token, ephemeral, received, self.run(ctx, cmd)).await?;
        tracing::debug!(cmd = %data.name, elapsed_ms = received.elapsed().as_millis(), discord_ms = sending.elapsed().as_millis(), "slash reply delivered");
        Ok(())
    }

    async fn on_component(
        &self, i: &Interaction, data: &twilight_model::application::interaction::message_component::MessageComponentInteractionData, ctx: &Ctx,
    ) -> Result<()> {
        let client = self.http.interaction(self.app_id);
        if let Some((owner, chart)) = crate::chart::from_button(&data.custom_id) {
            if owner != ctx.discord_id {
                return self.ephemeral(i, "Only the person who ran the command can edit this chart.").await;
            }
            client.create_response(i.id, &i.token, &crate::chart::modal(owner, &chart)).await?;
            return Ok(());
        }
        if data.custom_id == LOGIN_BUTTON {
            let mode = if self.db().is_registered(ctx.discord_id) {
                LoginModalMode::Reconnect
            } else {
                LoginModalMode::Connect
            };
            client.create_response(i.id, &i.token, &login_modal(mode)).await?;
            return Ok(());
        }
        if data.custom_id == LOGIN_FRESH_BUTTON {
            client.create_response(i.id, &i.token, &login_modal(LoginModalMode::Resync { fresh: true })).await?;
            return Ok(());
        }
        if data.custom_id == TOKEN_BUTTON || data.custom_id == TOKEN_RENEW_BUTTON {
            if !self.db().is_registered(ctx.discord_id) {
                return self.ephemeral_out(i, &login_first()).await;
            }
            client.create_response(i.id, &i.token, &token_modal(data.custom_id == TOKEN_RENEW_BUTTON)).await?;
            return Ok(());
        }
        if let Some(default_rgb) = crate::explore::parse_color_button(&data.custom_id) {
            let modal = crate::card::color_picker_modal_json(crate::explore::COLOR_MODAL_ID, "Albums by Color", default_rgb);
            crate::card::send_raw_interaction_callback(&self.http, self.app_id, i.id, &i.token, &modal).await?;
            return Ok(());
        }
        if let Some((source, owner)) = parse_reexport_button(&data.custom_id) {
            return Box::pin(self.reexport_press(i, ctx, source, owner)).await;
        }
        if let Some((action, owner)) = parse_update_button(&data.custom_id) {
            let what = if action == "prog" { "check this progress" } else { "retry this update" };
            return self.redraw(i, ctx, owner, what, Box::pin(async move {
                if action == "retry" {
                    return self.run(ctx, Cmd::Update(UpdateKind::Normal)).await;
                }
                let Some(user) = self.db().user_by_discord(ctx.discord_id).await? else {
                    return Ok(login_first());
                };
                Ok(self.import_progress_card(ctx.discord_id, &user))
            })).await;
        }
        if let Some((action, owner)) = parse_confirm_button(&data.custom_id, "rm:") {
            return self.redraw(i, ctx, owner, "confirm this", Box::pin(async {
                if action == "confirm" {
                    self.run(ctx, Cmd::Remove { confirm: true, interactive: false }).await
                } else {
                    Ok(reply("Cancelled. Your account and data were kept.").into())
                }
            })).await;
        }
        if let Some((action, owner)) = parse_confirm_button(&data.custom_id, "rc:") {
            if !has_manage_guild(i) {
                return self.ephemeral(i, "You need the **Manage Server** permission to run this command.").await;
            }
            return self.redraw(i, ctx, owner, "confirm this", Box::pin(async {
                if action == "confirm" {
                    self.run(ctx, Cmd::ResetCrowns { confirm: true }).await
                } else {
                    Ok(reply("Cancelled. All server crowns were kept.").into())
                }
            })).await;
        }
        if let Some(owner) = data.custom_id.strip_prefix("rc:panel:").and_then(|s| s.parse::<i64>().ok()) {
            if !has_manage_guild(i) {
                return self.ephemeral(i, "You need the **Manage Server** permission to run this command.").await;
            }
            return self.redraw(i, ctx, owner, "confirm this", Box::pin(async {
                self.reset_crowns(ctx, true, true).await
            })).await;
        }
        if data.custom_id == "cs:open" {
            if !has_manage_guild(i) {
                return self.ephemeral(i, "You need the **Manage Server** permission to manage crown settings.").await;
            }
            self.respond(i.id, &i.token, true, ctx.received, self.crown_settings_panel(ctx, None, None, None)).await?;
            return Ok(());
        }
        if data.custom_id == "clb:show" {
            self.respond(i.id, &i.token, true, ctx.received, self.crown_leaderboard(ctx)).await?;
            return Ok(());
        }
        if data.custom_id == "clb:refresh" {
            let resp = InteractionResponse { kind: InteractionResponseType::DeferredUpdateMessage, data: None };
            client.create_response(i.id, &i.token, &resp).await?;
            let out = self.crown_leaderboard(ctx).await.unwrap_or_else(failed);
            crate::card::send_with_overflow::<twilight_model::channel::Message>(
                &self.http,
                client.update_response(&i.token).flags(V2).embeds(Some(&[])).components(Some(&out.card())),
                out.overflow.as_ref(),
            ).await?;
            return Ok(());
        }
        if data.custom_id == "cr:me" {
            if !self.db().is_registered(ctx.discord_id) {
                return self.ephemeral_out(i, &login_first()).await;
            }
            self.respond(i.id, &i.token, true, ctx.received, self.run(ctx, Cmd::Crowns { arg: String::new() })).await?;
            return Ok(());
        }
        if let Some((action, owner)) = parse_crown_settings_button(&data.custom_id) {
            if !has_manage_guild(i) {
                return self.ephemeral(i, "You need the **Manage Server** permission to manage crowns.").await;
            }
            if action == "min" {
                if owner != ctx.discord_id {
                    return self.ephemeral(i, "Only the person who opened this panel can edit it.").await;
                }
                let current = match ctx.guild {
                    Some(g) => self.db().guild_settings(g).await?.crown_min_plays,
                    None => return self.ephemeral(i, "Crown settings only work in servers.").await,
                };
                client.create_response(i.id, &i.token, &crown_min_plays_modal(owner, current)).await?;
                return Ok(());
            }
            return self.redraw(i, ctx, owner, "use this button", Box::pin(async move {
                let Some(guild) = ctx.guild else {
                    return Ok(reply("Crown settings only work in servers.").into());
                };
                match action {
                    "toggle" => {
                        let cur = self.db().guild_settings(guild).await?;
                        let next = !cur.crowns_enabled;
                        let note = if next { "Crowns are now **enabled**." } else { "Crowns are now **disabled**." };
                        self.crown_settings_panel(ctx, None, Some(next), Some(note)).await
                    }
                    "seed" => {
                        if self.roster_ticket(guild).is_none() {
                            return self.crown_settings_panel(ctx, None, None, Some("Still loading this server's member list — try again in a few seconds.")).await;
                        }
                        let note = match self.db().seed_crowns(guild).await? {
                            Some(seeded) => Self::seed_summary(&seeded),
                            None => "Crowns are disabled in this server.".to_owned(),
                        };
                        self.crown_settings_panel(ctx, None, None, Some(&note)).await
                    }
                    "reset" => self.reset_crowns(ctx, false, true).await,
                    "back" => self.crown_settings_panel(ctx, None, None, None).await,
                    "run" => self.crown_seeder(ctx).await,
                    _ => Ok(reply("This button is no longer supported.").into()),
                }
            })).await;
        }
        if let Some(owner) = parse_privacy_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, "change this setting", Box::pin(async {
                let Some(user) = self.registered(ctx).await? else { return Ok(login_first()) };
                let hidden = self.db().toggle_private(user.id).await?;
                Ok(self.privacy_card(ctx.discord_id, hidden, &user, None))
            })).await;
        }
        if let Some(owner) = parse_delete_token_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, "change this setting", Box::pin(async {
                let Some(user) = self.registered(ctx).await? else { return Ok(login_first()) };
                let notice = self.delete_stored_token(&user).await?;
                let (hidden, fresh) = (self.db().is_private(user.id).await?, self.db().user(user.id).await?);
                Ok(self.privacy_card(ctx.discord_id, hidden, &fresh, Some(notice)))
            })).await;
        }
        if let Some(owner) = parse_help_select(&data.custom_id) {
            if owner != ctx.discord_id {
                return self.ephemeral(i, "Only the person who ran the command can browse this help menu.").await;
            }
            let category = data.values.first().map(String::as_str);
            let out = self.help_card(ctx.discord_id, category);
            let resp = InteractionResponse {
                kind: InteractionResponseType::UpdateMessage,
                data: Some(InteractionResponseData {
                    components: Some(out.card()),
                    embeds: Some(Vec::new()),
                    flags: Some(V2),
                    ..Default::default()
                }),
            };
            client.create_response(i.id, &i.token, &resp).await?;
            return Ok(());
        }
        if let Some(artist_id) = crate::social::parse_np_wk(&data.custom_id) {
            // Anyone may press this one; the answer is a new message.
            if !self.db().is_registered(ctx.discord_id) {
                return self.ephemeral_out(i, &login_first()).await;
            }
            self.defer(i.id, &i.token, false).await?;
            let out = Box::pin(self.wk_press(ctx, Kind::Artist, false, artist_id, 0)).await.unwrap_or_else(failed);
            crate::card::send::<twilight_model::channel::Message>(
                &self.http,
                client.update_response(&i.token).flags(V2).components(Some(&out.card())),
            ).await?;
            return Ok(());
        }
        if let Some((score, owner, recording)) = crate::social::parse_np_feedback(&data.custom_id) {
            return Box::pin(self.np_feedback_press(i, ctx, score, owner, recording)).await;
        }
        if let Some((owner, kind, global, entity_id, page)) = crate::social::parse_wk_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, TURN_PAGES, Box::pin(self.wk_press(ctx, kind, global, entity_id, page))).await;
        }
        if let Some((owner, target_user_id, kind, days, page)) = crate::social::parse_top_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, TURN_PAGES, Box::pin(self.top_turn(ctx, target_user_id, kind, days, page))).await;
        }
        if let Some((owner, kind, days, sort)) = crate::social::parse_server_sort_button(&data.custom_id) {
            let arg = match days {
                Some(d) => format!("{d}d {}", sort.arg()),
                None => sort.arg().to_owned(),
            };
            return self.redraw(i, ctx, owner, "change the sort", Box::pin(self.server_top(ctx, kind, &arg))).await;
        }
        if let Some((owner, target)) = crate::social::parse_profile_select(&data.custom_id) {
            let Some(period) = data.values.first().filter(|v| crate::stats::period(v).is_some()) else {
                return self.ephemeral(i, "Invalid selection. Please run the command again.").await;
            };
            let cmd = Cmd::Profile { arg: format!("{target} {period}") };
            return self.redraw(i, ctx, owner, "change the period", Box::pin(self.run(ctx, cmd))).await;
        }
        if let Some((owner, target_user_id, page)) = crate::social::parse_crowns_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, TURN_PAGES, Box::pin(self.crowns_turn(ctx, target_user_id, page))).await;
        }
        if let Some((owner, kind, global)) = crate::social::parse_namesake_select(&data.custom_id) {
            let Some(entity_id) = data.values.first().and_then(|v| v.parse::<i32>().ok()) else {
                return self.ephemeral(i, "Invalid selection. Please run the command again.").await;
            };
            return self.redraw(i, ctx, owner, "pick a match", Box::pin(self.wk_press(ctx, kind, global, entity_id, 0))).await;
        }
        if let Some((owner, target_uid)) = crate::featured::parse_log_select(&data.custom_id) {
            let Some(view) = data.values.first().and_then(|v| crate::featured::FeaturedView::from_code(v)) else {
                return self.ephemeral(i, "Invalid selection. Please run the command again.").await;
            };
            return self.redraw(i, ctx, owner, "switch this view", Box::pin(self.featuredlog_turn(ctx, view, target_uid, 0))).await;
        }
        if let Some((owner, view, target_uid, page)) = crate::featured::parse_log_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, TURN_PAGES, Box::pin(self.featuredlog_turn(ctx, view, target_uid, page))).await;
        }
        if let Some((owner, page)) = crate::hist::affinity_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, TURN_PAGES, Box::pin(self.affinity_turn(ctx, page))).await;
        }
        if let Some((owner, today, page, target_uid)) = crate::hist::overview_button(&data.custom_id) {
            return self.redraw(i, ctx, owner, TURN_PAGES, Box::pin(self.overview_turn(ctx, today, page, target_uid))).await;
        }
        self.ephemeral(i, "This button or menu is outdated. Please run the command again.").await
    }

    async fn np_feedback_press(&self, i: &Interaction, ctx: &Ctx, clicked_score: i8, owner: i64, recording: &str) -> Result<()> {
        let Some(user) = self.db().user_by_discord(ctx.discord_id).await? else {
            return self.ephemeral_out(i, &login_first()).await;
        };
        let token = match self.db().token_for_discord(&user, ctx.discord_id) {
            Ok(Some(tok)) => tok,
            Ok(None) => return self.ephemeral_out(i, &token_needed_for_feedback(false)).await,
            Err(e) => {
                tracing::warn!(user_id = user.id, error = %redacted(e.as_ref()), "couldn't decrypt stored user token");
                return self.ephemeral_out(i, &token_needed_for_feedback(false)).await;
            }
        };
        let client = self.http.interaction(self.app_id);
        let is_own_card = owner != 0 && owner == ctx.discord_id && i.message.is_some();
        if is_own_card {
            let resp = InteractionResponse { kind: InteractionResponseType::DeferredUpdateMessage, data: None };
            client.create_response(i.id, &i.token, &resp).await?;
        } else {
            self.defer(i.id, &i.token, true).await?;
        }
        let current = self.db().stored_feedback(user.id, recording).await.ok().flatten();
        let new_score = if current == Some(i16::from(clicked_score)) { 0 } else { clicked_score };
        let send_ephemeral = |out: &Out| {
            let cards = out.card();
            async move {
                let client = self.http.interaction(self.app_id);
                if is_own_card {
                    crate::card::send::<twilight_model::channel::Message>(
                        &self.http,
                        client.create_followup(&i.token).flags(MessageFlags::EPHEMERAL | V2).components(&cards),
                    ).await?;
                } else {
                    crate::card::send::<twilight_model::channel::Message>(
                        &self.http,
                        client.update_response(&i.token).flags(V2).components(Some(&cards)),
                    ).await?;
                }
                Ok::<_, anyhow::Error>(())
            }
        };
        let expected_encrypted = user.lb_token.as_deref().unwrap_or_default();
        match self.ingest.lb.submit_feedback(&token, recording, new_score).await {
            Ok(true) => {}
            Ok(false) => {
                tracing::info!(user_id = user.id, "clearing revoked ListenBrainz user token after 401 on feedback");
                let defer = self.ingest.is_importing(user.id);
                if let Err(e) = self.db().clear_stored_token_if_matches(user.id, expected_encrypted, defer).await {
                    tracing::warn!(user_id = user.id, error = %redacted(e.as_ref()), "couldn't clear revoked user token");
                } else if defer && !self.ingest.is_importing(user.id) {
                    let _ = self.db().clear_stored_token_if_matches(user.id, expected_encrypted, false).await;
                }
                return send_ephemeral(&token_needed_for_feedback(true)).await;
            }
            Err(e) => return send_ephemeral(&failed(e)).await,
        }
        if let Err(e) = self.db().set_feedback(user.id, &user.lb_name, recording, i16::from(new_score), crate::hist::now()).await {
            tracing::warn!(user_id = user.id, error = %redacted(e.as_ref()), "couldn't cache submitted feedback");
        }
        if is_own_card {
            let mut updated = i.message.as_ref().unwrap().components.clone();
            let had_overflow = update_np_card_feedback(&mut updated, owner, recording, new_score);
            let overflow = if had_overflow {
                match self.np_overflow_cache.get(&(owner, recording.to_owned())) {
                    Some(menu) => Some(menu),
                    None => {
                        let links = self.recording_links(recording, None).await;
                        crate::social::np_overflow_menu(&links, &self.platform_emojis)
                    }
                }
            } else {
                None
            };
            crate::card::send_with_overflow::<twilight_model::channel::Message>(
                &self.http,
                client.update_response(&i.token).flags(V2).components(Some(&updated)),
                overflow.as_ref(),
            ).await?;
        } else {
            let msg = match new_score {
                1 => "❤️ Loved this track on ListenBrainz.",
                -1 => "💔 Hated this track on ListenBrainz.",
                _ => "Removed your feedback for this track on ListenBrainz.",
            };
            send_ephemeral(&reply(msg).into()).await?;
        }
        Ok(())
    }

    async fn reexport_press(&self, i: &Interaction, ctx: &Ctx, source: &str, owner: i64) -> Result<()> {
        if owner != ctx.discord_id {
            let what = if source == "c" { "refresh this history" } else { "start this refresh" };
            return self.ephemeral(i, &format!("Only the person who ran the command can {what}.")).await;
        }
        let Some(user) = self.db().user_by_discord(ctx.discord_id).await? else {
            return self.ephemeral_out(i, &login_first()).await;
        };
        if source == "c" && user.indexed && !user.reexport_needed {
            let no_token = user.lb_token.is_none();
            let label = if no_token { "Save token & re-sync" } else { "Fresh history sync" };
            let out = Out::with_row(
                reply("Your history is already up to date! ✨ Still want a brand-new copy from ListenBrainz? Click below."),
                update_action_row(ctx.discord_id, no_token, true, label, false),
            );
            return self.ephemeral_out(i, &out).await;
        }
        let fresh = source == "f";
        let client = self.http.interaction(self.app_id);
        match self.plan_full_export(&user, true, fresh) {
            ReexportPlan::NeedsToken => {
                client.create_response(i.id, &i.token, &login_modal(LoginModalMode::Resync { fresh })).await?;
                Ok(())
            }
            ReexportPlan::AlreadyRunning(msg) => {
                self.ephemeral_out(i, &Out::with_row(reply(msg), progress_row(ctx.discord_id))).await
            }
            ReexportPlan::Ready { message, guard, notification, mode } => {
                let out = Out::with_row(reply(message), progress_row(ctx.discord_id));
                if source == "u" || source == "f" {
                    let resp = InteractionResponse {
                        kind: InteractionResponseType::UpdateMessage,
                        data: Some(InteractionResponseData {
                            components: Some(out.card()),
                            embeds: Some(Vec::new()),
                            flags: Some(V2),
                            ..Default::default()
                        }),
                    };
                    client.create_response(i.id, &i.token, &resp).await?;
                } else {
                    self.ephemeral_out(i, &out).await?;
                }
                self.notify_when_indexed(user.id, ctx.discord_id, IndexNotify::Followup(i.token.clone(), ctx.received), guard, notification, mode);
                Ok(())
            }
        }
    }

    async fn on_modal(
        &self, i: &Interaction, data: &twilight_model::application::interaction::modal::ModalInteractionData,
        ctx: &Ctx, received: Instant, login_guard: Option<crate::ingest::BusyGuard>,
        color_values: &HashMap<String, Option<u32>>,
    ) -> Result<()> {
        let client = self.http.interaction(self.app_id);
        if data.custom_id == crate::explore::COLOR_MODAL_ID {
            let Some(Some(rgb)) = color_values.get("color").copied() else {
                return self.ephemeral(i, "Pick a color and try again.").await;
            };
            let hex = format!("{rgb:06x}");
            let cmd = Cmd::Explore(crate::explore::ExploreCmd::Color { hex });
            self.respond(i.id, &i.token, false, received, self.run(ctx, cmd)).await?;
            return Ok(());
        }
        if data.custom_id.starts_with("chm:") {
            let value = |id: &str| data.components.iter().find_map(|c| modal_values(c, id)).unwrap_or_default();
            let Some((owner, chart)) = crate::chart::from_modal(&data.custom_id, value) else {
                return self.ephemeral(i, "This form is outdated. Please run the chart command again.").await;
            };
            if owner != ctx.discord_id {
                return self.ephemeral(i, "Only the person who ran the command can edit this chart.").await;
            }
            let resp = InteractionResponse { kind: InteractionResponseType::DeferredUpdateMessage, data: None };
            client.create_response(i.id, &i.token, &resp).await?;
            // An error keeps the Edit button, so a hiccup doesn't end the chart.
            let out = self.chart(ctx, &chart).await.unwrap_or_else(|e| Out { components: vec![crate::chart::edit_button(owner, &chart)], ..failed(e) });
            // Keeping no old attachments drops the previous picture, also when the new reply has none.
            let card = out.card();
            let update = client.update_response(&i.token).flags(V2).embeds(Some(&[])).components(Some(&card));
            let sending = Instant::now();
            update.keep_attachment_ids(&[]).attachments(&out.files).await?;
            tracing::debug!(elapsed_ms = received.elapsed().as_millis(), discord_ms = sending.elapsed().as_millis(), "chart edit delivered");
            return Ok(());
        }
        if let Some(owner) = data.custom_id.strip_prefix("csm:").and_then(|s| s.parse::<i64>().ok()) {
            if !has_manage_guild(i) {
                return self.ephemeral(i, "You need the **Manage Server** permission to change crown settings.").await;
            }
            if owner != ctx.discord_id {
                return self.ephemeral(i, "Only the person who opened this panel can edit it.").await;
            }
            let raw = data.components.iter()
                .find_map(|c| modal_values(c, "min_plays"))
                .and_then(|v| v.into_iter().next())
                .unwrap_or_default();
            let Ok(min_plays) = raw.trim().replace(',', "").parse::<i32>() else {
                return self.ephemeral(i, "Enter a whole number between **1** and **10,000**.").await;
            };
            if !(1..=10_000).contains(&min_plays) {
                return self.ephemeral(i, "Minimum plays must be between **1** and **10,000**.").await;
            }
            return self.redraw(i, ctx, owner, "edit this panel", Box::pin(async move {
                let note = format!("Minimum plays updated to **{}**.", num(min_plays));
                self.crown_settings_panel(ctx, Some(min_plays), None, Some(&note)).await
            })).await;
        }
        if data.custom_id == "login" || data.custom_id == "login:fresh" {
            let fresh = data.custom_id == "login:fresh";
            let guard = Self::acknowledge_login(login_guard, self.defer(i.id, &i.token, true)).await?;
            let out = if let Some(guard) = guard {
                let token = data.components.iter().find_map(|c| modal_values(c, "token")).and_then(|v| v.into_iter().next()).unwrap_or_default();
                let keep_token = data.components.iter().find_map(|c| modal_bool(c, "keep_token")).unwrap_or(true);
                self.login(ctx, token.trim(), keep_token, fresh, &i.token, guard).await.unwrap_or_else(failed)
            } else {
                Out::with_row(
                    reply("Your history is already connecting or updating right now. Check progress below."),
                    progress_row(ctx.discord_id),
                )
            };
            client.update_response(&i.token).flags(V2).components(Some(&out.card())).await?;
            return Ok(());
        }
        if data.custom_id == TOKEN_BUTTON {
            self.defer(i.id, &i.token, true).await?;
            let token = data.components.iter().find_map(|c| modal_values(c, "token")).and_then(|v| v.into_iter().next()).unwrap_or_default();
            let out = self.save_token(ctx, token.trim(), &i.token).await.unwrap_or_else(failed);
            client.update_response(&i.token).flags(V2).components(Some(&out.card())).await?;
            return Ok(());
        }
        self.ephemeral(i, "This interaction is no longer supported. Please run the command again.").await
    }

    /// A press that only `owner` may make ("Only the person who ran the command can `what`."): replaces the card with
    /// the one `run` gives. `run` doesn't start for anyone else.
    async fn redraw(
        &self, i: &Interaction, ctx: &Ctx, owner: i64, what: &str,
        run: std::pin::Pin<Box<dyn std::future::Future<Output = Result<Out>> + Send + '_>>,
    ) -> Result<()> {
        if owner != ctx.discord_id {
            return self.ephemeral(i, &format!("Only the person who ran the command can {what}.")).await;
        }
        let client = self.http.interaction(self.app_id);
        let resp = InteractionResponse { kind: InteractionResponseType::DeferredUpdateMessage, data: None };
        client.create_response(i.id, &i.token, &resp).await?;
        let out = run.await.unwrap_or_else(failed);
        // `embeds: []` clears the embed of a page sent before the cards.
        crate::card::send_with_overflow::<twilight_model::channel::Message>(
            &self.http,
            client.update_response(&i.token).flags(V2).embeds(Some(&[])).components(Some(&out.card())),
            out.overflow.as_ref(),
        ).await?;
        Ok(())
    }

    /// A WhoKnows page for whoever pressed the button.
    async fn wk_press(&self, ctx: &Ctx, kind: Kind, global: bool, entity_id: i32, page: usize) -> Result<Out> {
        match self.registered(ctx).await? {
            Some(user) => self.wk_by_id(ctx, &user, kind, global, entity_id, page).await,
            None => Ok(login_first()),
        }
    }

    /// A reply only the person who pressed or typed sees.
    async fn ephemeral(&self, i: &Interaction, text: &str) -> Result<()> {
        let resp = ChannelMessageBuilder::new().components(card(&reply(text), &[])).flags(MessageFlags::EPHEMERAL | V2).build();
        self.http.interaction(self.app_id).create_response(i.id, &i.token, &resp).await?;
        Ok(())
    }

    /// An ephemeral card reply with its interactive components (e.g. `login_first()`).
    async fn ephemeral_out(&self, i: &Interaction, out: &Out) -> Result<()> {
        let resp = ChannelMessageBuilder::new().components(out.card()).flags(MessageFlags::EPHEMERAL | V2).build();
        crate::card::send_with_overflow::<twilight_http::response::marker::EmptyBody>(
            &self.http,
            self.http.interaction(self.app_id).create_response(i.id, &i.token, &resp),
            out.overflow.as_ref(),
        ).await?;
        Ok(())
    }

    async fn defer(&self, id: Id<twilight_model::id::marker::InteractionMarker>, token: &str, ephemeral: bool) -> Result<()> {
        let data = ephemeral.then(|| InteractionResponseData { flags: Some(MessageFlags::EPHEMERAL), ..Default::default() });
        let resp = InteractionResponse { kind: InteractionResponseType::DeferredChannelMessageWithSource, data };
        use tracing::Instrument as _;
        self.http.interaction(self.app_id).create_response(id, token, &resp)
            .into_future().instrument(tracing::info_span!("phase", label = "discord_defer")).await?;
        Ok(())
    }

    /// Sends a slash command's card: a card ready within `DIRECT_WAIT` (and without files) goes out as the
    /// interaction's one callback; a slower one is deferred first and sent with a second request, since Discord
    /// drops an interaction whose first callback is later than 3 s.
    async fn respond(
        &self, id: Id<twilight_model::id::marker::InteractionMarker>, token: &str, ephemeral: bool, received: Instant,
        run: impl std::future::Future<Output = Result<Out>>,
    ) -> Result<()> {
        let client = self.http.interaction(self.app_id);
        tokio::pin!(run);
        let ready = tokio::time::timeout(DIRECT_WAIT.saturating_sub(received.elapsed()), &mut run).await.ok();
        match ready {
            Some(out) if out.as_ref().map_or(true, |o| o.files.is_empty()) => {
                let out = out.unwrap_or_else(failed);
                let flags = if ephemeral { MessageFlags::EPHEMERAL | V2 } else { V2 };
                // Unlike update_response, a callback doesn't get the client's no-ping default: names and titles in
                // the card (a track called "<@id>") must not ping anyone.
                let none = twilight_model::channel::message::AllowedMentions::default();
                let resp = ChannelMessageBuilder::new().components(out.card()).flags(flags).allowed_mentions(none).build();
                use tracing::Instrument as _;
                crate::card::send_with_overflow::<twilight_http::response::marker::EmptyBody>(
                    &self.http,
                    client.create_response(id, token, &resp),
                    out.overflow.as_ref(),
                )
                .instrument(tracing::info_span!("phase", label = "discord_send", files = 0usize, bytes = 0usize))
                .await?;
            }
            ready => {
                self.defer(id, token, ephemeral).await?;
                let out = match ready {
                    Some(done) => done,
                    None => run.await,
                };
                let out = out.unwrap_or_else(failed);
                let bytes: usize = out.files.iter().map(|f| f.file.len()).sum();
                use tracing::Instrument as _;
                crate::card::send_with_overflow::<twilight_model::channel::Message>(
                    &self.http,
                    client.update_response(token).flags(V2).components(Some(&out.card())).attachments(&out.files),
                    out.overflow.as_ref(),
                )
                .instrument(tracing::info_span!("phase", label = "discord_send", files = out.files.len(), bytes))
                .await?;
            }
        }
        Ok(())
    }

    async fn acknowledge_login(
        guard: Option<crate::ingest::BusyGuard>,
        acknowledge: impl std::future::Future<Output = Result<()>>,
    ) -> Result<Option<crate::ingest::BusyGuard>> {
        acknowledge.await?;
        Ok(guard)
    }

    fn invalid_token_card(retry_id: &str) -> Out {
        let embed = EmbedBuilder::new()
            .color(ERROR_COLOR)
            .title("That token didn't work")
            .description(format!(
                "Copy your **User token** (not your username or password) from {SETTINGS} and try again."
            ))
            .build();
        Out::with_row(embed, Component::ActionRow(ActionRow {
            components: vec![get_token_button(), action_button(retry_id, "Try again", ButtonStyle::Primary)],
            id: None,
        }))
    }

    async fn login(&self, ctx: &Ctx, token: &str, keep_token: bool, fresh: bool, interaction_token: &str, guard: crate::ingest::BusyGuard) -> Result<Out> {
        let retry_id = if fresh { LOGIN_FRESH_BUTTON } else { LOGIN_BUTTON };
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
            return Ok(Self::invalid_token_card(retry_id));
        }
        let Some(notification) = self.reserve_index_notification(self.db().1.id(ctx.discord_id)) else {
            return Ok(Out::with_row(
                reply("Your download is already finishing up. Click **Check progress** in a moment."),
                progress_row(ctx.discord_id),
            ));
        };
        let Some(lb_name) = self.ingest.lb.validate_token(token).await? else {
            return Ok(Self::invalid_token_card(retry_id));
        };
        let user_id = match self.db().upsert_user_opt(ctx.discord_id, &lb_name, token, keep_token).await {
            Err(e) if e.is::<crate::db::AlreadyLinked>() => {
                return Ok(reply("That ListenBrainz account is already linked to another Discord account. Run `/remove` on that account first to move it here.").into());
            }
            result => result?,
        };
        self.forget_suggestions(user_id);
        self.forget_member_cache(ctx.discord_id).await;
        if let Some(g) = ctx.guild
            && let Err(e) = self.remember_member(ctx, g).await
        {
            tracing::warn!(error = %redacted(e.as_ref()), "couldn't register server membership during login");
        }
        let mode = if fresh { crate::ingest::IndexMode::FullFresh } else { crate::ingest::IndexMode::Initial };
        self.notify_when_indexed(user_id, ctx.discord_id, IndexNotify::Followup(interaction_token.to_owned(), ctx.received), Some(guard), notification, mode);
        let retention = if keep_token {
            "Your token is saved & encrypted so future refreshes and ❤️/💔 buttons work in 1 click (delete anytime in `/privacy`)."
        } else {
            "Your account stays linked, and your token will be deleted once the download finishes."
        };
        let mut text = format!(
            "Connected as **{}**! 🎉\nDownloading your history now (usually a few minutes). We'll message you when it's ready.\n{retention}\n\n`/np`, `/recent`, and `/top` already work while you wait.",
            escape(&lb_name),
        );
        if ctx.guild.is_none() {
            // Users who connect in a DM join server lists with their first command there, or via /refreshmembers.
            text.push_str("\n-# Run any command in a server to appear in its WhoKnows.");
        }
        Ok(Out::with_row(reply(text), progress_row(ctx.discord_id)))
    }

    /// Saves or refreshes a user's encrypted ListenBrainz token in place without resetting their synced history.
    async fn save_token(&self, ctx: &Ctx, token: &str, interaction_token: &str) -> Result<Out> {
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
            return Ok(Self::invalid_token_card(TOKEN_RENEW_BUTTON));
        }
        let Some(lb_name) = self.ingest.lb.validate_token(token).await? else {
            return Ok(Self::invalid_token_card(TOKEN_RENEW_BUTTON));
        };
        let Some(user) = self.db().user_by_discord(ctx.discord_id).await? else {
            return Ok(login_first());
        };
        if !user.lb_name.eq_ignore_ascii_case(&lb_name) {
            let embed = EmbedBuilder::new()
                .color(COLOR)
                .title("Different ListenBrainz account")
                .description(format!(
                    "That token belongs to **{}**, but you're linked to **{}**. Want to switch accounts?",
                    escape(&lb_name),
                    escape(&user.lb_name),
                ))
                .build();
            let row = Component::ActionRow(ActionRow {
                components: vec![action_button(LOGIN_BUTTON, "Switch account", ButtonStyle::Primary)],
                id: None,
            });
            return Ok(Out::with_row(embed, row));
        }
        let Some(updated) = self.db().save_user_token(ctx.discord_id, &lb_name, token).await? else {
            return Ok(login_first());
        };
        if !updated.indexed {
            if let ReexportPlan::Ready { guard, notification, mode, .. } = self.plan_full_export(&updated, true, false) {
                self.notify_when_indexed(updated.id, ctx.discord_id, IndexNotify::Followup(interaction_token.to_owned(), ctx.received), guard, notification, mode);
                return Ok(Out::with_row(
                    reply(format!(
                        "Token saved for **{}**! 🎉 Downloading your history now. We'll message you when it's ready.",
                        escape(&lb_name),
                    )),
                    progress_row(ctx.discord_id),
                ));
            }
            return Ok(Out::with_row(
                reply(format!("Token saved for **{}**! 🎉 Your history is already downloading.", escape(&lb_name))),
                progress_row(ctx.discord_id),
            ));
        }
        if updated.needs_history_backfill() || updated.reexport_needed {
            let reason = if updated.reexport_needed {
                "Your history looks out of sync with ListenBrainz. Refresh it now?"
            } else {
                "Older listens are missing app info (like Spotify or Apple Music). Fill them in now?"
            };
            let btn_label = if updated.reexport_needed { "Refresh history now" } else { "Fill in older listens" };
            return Ok(Out::with_row(
                reply(format!("Token saved for **{}**! 🎉\n\n{reason}", escape(&lb_name))),
                update_action_row(ctx.discord_id, false, false, btn_label, true),
            ));
        }
        Ok(reply(format!(
            "Token saved for **{}**! 🎉\nFuture history refreshes and ❤️/💔 buttons now work in 1 click. Delete anytime in `/privacy`.",
            escape(&lb_name),
        )).into())
    }

    /// Live status card for the `Check progress` button.
    fn import_progress_card(&self, owner: i64, user: &crate::db::User) -> Out {
        if let Some(status) = self.ingest.import_status(user.id) {
            return Out::with_row(reply(format!("Still working on your history!\n{status}")), progress_row(owner));
        }
        if self.ingest.is_busy(user.discord_hash) {
            return Out::with_row(reply("Updating your history right now. Check again in a few seconds!"), progress_row(owner));
        }
        if user.indexed {
            let note = format_uncounted_subtext(&user.uncounted_note());
            return reply(format!("All done! 🎉 Your history is ready (**{}** listens).{note}", num(user.listens))).into();
        }
        let no_token = user.lb_token.is_none();
        let text = if no_token {
            "Your download isn't running and no token is saved. Paste your **User token** below to start."
        } else {
            "Your download isn't running right now. Click below to start it again."
        };
        let label = if no_token { "Paste token & download" } else { "Download my history" };
        Out::with_row(reply(text), update_action_row(owner, no_token, false, label, true))
    }

    /// Goes on with an import that a restart cut off, now that its owner's Discord id can decrypt the token.
    fn resume_import(&self, ctx: &Ctx, user: &crate::db::User) {
        if user.indexed || user.lb_token.is_none() || !self.ingest.take_interrupted(user.id) {
            return;
        }
        if let Some(notification) = self.reserve_index_notification(user.discord_hash)
            && let Some(guard) = self.ingest.claim(user.discord_hash)
        {
            self.notify_when_indexed(user.id, ctx.discord_id, IndexNotify::Dm, Some(guard), notification, crate::ingest::IndexMode::Initial);
        }
    }

    /// Indexes in the background and notifies the user according to `notify` (interaction followup, DM, or silent).
    /// The raw Discord id lives only in this task, never in the database.
    fn notify_when_indexed(
        &self, user_id: i32, discord_id: i64, notify: IndexNotify,
        guard: Option<crate::ingest::BusyGuard>, notification: IndexNotification, mode: crate::ingest::IndexMode,
    ) {
        use crate::ingest::IndexMode;
        let (ingest, http, app_id) = (self.ingest.clone(), self.http.clone(), self.app_id);
        tokio::spawn(async move {
            let _notification = notification;
            let result = match (guard, mode) {
                (Some(guard), IndexMode::Initial) => ingest.index_now(user_id, Some(discord_id), guard).await,
                (Some(guard), IndexMode::FullReuse) => ingest.index_full(user_id, Some(discord_id), guard, false).await,
                (Some(guard), IndexMode::FullFresh) => ingest.index_full(user_id, Some(discord_id), guard, true).await,
                (None, _) => ingest.wait_for_index(user_id).await,
            };
            if matches!(notify, IndexNotify::Silent) {
                return;
            }
            let (note, kept_token, stored_token) = match ingest.db.user(user_id).await {
                Ok(user) => (format_uncounted_subtext(&user.uncounted_note()), user.keep_token && user.lb_token.is_some(), Some(user.lb_token.is_some())),
                // Unknown: don't tell anyone their token is gone, or still there.
                Err(_) => (String::new(), false, None),
            };
            let fresh = matches!(mode, IndexMode::FullFresh);
            let out: Out = match result {
                Ok(Some(n)) if kept_token => reply(format!(
                    "All done! 🎉 Downloaded **{}** listens.{note}\nYou're all set! Future refreshes and ❤️/💔 buttons work in 1 click (encrypted; delete anytime in `/privacy`).",
                    num(n),
                )).into(),
                Ok(Some(n)) => reply(format!(
                    "All done! 🎉 Downloaded **{}** listens.{note}\nYour account stays linked, and your token has been deleted. The bot now only reads your public listens.",
                    num(n),
                )).into(),
                Ok(None) => return,
                Err(e) => {
                    let why = crate::ingest::failure_reason(&e).map(|w| format!(" {w}")).unwrap_or_default();
                    let (hint, row) = match stored_token {
                        Some(false) => (
                            "Copy a fresh **User token** and paste it below to try again.",
                            update_action_row(discord_id, true, fresh, "Paste new token", true),
                        ),
                        Some(true) => (
                            "Your token is still saved. Click **Try again** when ready.",
                            update_action_row(discord_id, false, fresh, "Try again", true),
                        ),
                        None => (
                            "Click **Try again** when ready.",
                            update_action_row(discord_id, false, fresh, "Try again", true),
                        ),
                    };
                    Out::with_row(
                        reply(format!("Couldn't finish downloading your history.{why}\n{hint}\n-# Want to start over? Run `/remove`.")),
                        row,
                    )
                }
            };
            let card = out.card();
            let sent = match notify {
                IndexNotify::Followup(token, received) if received.elapsed() < std::time::Duration::from_secs(14 * 60) => {
                    match http.interaction(app_id).create_followup(&token).flags(MessageFlags::EPHEMERAL | V2).components(&card).await {
                        Ok(_) => Ok(()),
                        Err(error) => {
                            tracing::warn!(user_id, error = %redacted(&error), "login followup failed, falling back to DM");
                            dm_card(&http, discord_id, &card).await
                        }
                    }
                }
                IndexNotify::Followup(..) | IndexNotify::Dm => dm_card(&http, discord_id, &card).await,
                IndexNotify::Silent => unreachable!("returned above"),
            };
            if let Err(e) = sent {
                tracing::warn!(user_id, error = %redacted(e.as_ref()), "couldn't tell the user their index finished");
            }
        });
    }

    async fn featured_block(&self, ctx: &Ctx) -> Result<Embed> {
        if self.owner != Some(ctx.discord_id) {
            return Ok(reply("Only the bot owner can do this."));
        }
        Ok(reply(escape(&self.featured.block(&self.http, &self.ingest).await?)))
    }

    async fn run(&self, ctx: &Ctx, cmd: Cmd) -> Result<Out> {
        self.run_with_member_tracking(ctx, cmd, true).await
    }

    async fn run_with_member_tracking(&self, ctx: &Ctx, cmd: Cmd, remember_member: bool) -> Result<Out> {
        let caller = self.db().user_by_discord(ctx.discord_id).await?;
        if remember_member
            && let (Some(_), Some(g)) = (&caller, ctx.guild)
            && !matches!(cmd, Cmd::Remove { .. })
        {
            self.remember_member(ctx, g).await?;
        }
        // Not before deleting the account or the token: a running import would block the first and use the second.
        if let Some(user) = &caller
            && !matches!(cmd, Cmd::Remove { .. } | Cmd::Privacy { .. })
        {
            self.resume_import(ctx, user);
        }
        let user_token = match caller.as_ref() {
            Some(user) if user.keep_token => match user.lb_token.as_deref() {
                Some(enc) => match self.db().token_for_discord(user, ctx.discord_id) {
                    Ok(Some(tok)) => Some((tok, enc.to_owned())),
                    Ok(None) => None,
                    Err(e) => {
                        tracing::warn!(user_id = user.id, error = %redacted(e.as_ref()), "couldn't decrypt stored user token");
                        None
                    }
                },
                None => None,
            },
            _ => None,
        };
        let caller_id = caller.as_ref().map(|u| u.id);
        let fut = Box::pin(self.run_inner(ctx, caller, cmd));
        match user_token {
            Some((tok, expected_encrypted)) => {
                let (out, rejected) = crate::lb::with_user_token(tok, fut).await;
                if rejected && let Some(uid) = caller_id {
                    tracing::info!(user_id = uid, "clearing revoked ListenBrainz user token after 401");
                    let defer = self.ingest.is_importing(uid);
                    if let Err(e) = self.db().clear_stored_token_if_matches(uid, &expected_encrypted, defer).await {
                        tracing::warn!(user_id = uid, error = %redacted(e.as_ref()), "couldn't clear revoked user token");
                    } else if defer && !self.ingest.is_importing(uid) {
                        let _ = self.db().clear_stored_token_if_matches(uid, &expected_encrypted, false).await;
                    }
                }
                out
            }
            None => fut.await,
        }
    }

    async fn run_inner(&self, ctx: &Ctx, caller: Option<crate::db::User>, cmd: Cmd) -> Result<Out> {
        match cmd {
            Cmd::Hist { cmd, kind, arg } => match caller {
                Some(user) => self.hist(ctx, &user, cmd, kind, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Chart { mut chart, artist, .. } => {
                if let Some(name) = artist {
                    match self.db().find(Kind::Artist, &name, None).await? {
                        Some((id, _)) => chart.artist = Some(id),
                        None => return Ok(reply(format!("No one on the bot has listened to **{}**.", escape(&name))).into()),
                    }
                }
                self.chart(ctx, &chart).await
            }
            Cmd::Np { target, lb } => match caller {
                Some(user) => self.np(ctx, &user, target, lb).await,
                None => Ok(login_first()),
            },
            Cmd::Wk { kind, global, query } => match caller {
                Some(user) => self.wk_cmd(ctx, &user, kind, global, query).await,
                None => Ok(login_first()),
            },
            Cmd::Recent { arg } => match caller {
                Some(user) => self.recent(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Top { kind, arg } => match caller {
                Some(user) => self.top_list(ctx, &user, kind, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Info { kind, query } => match caller {
                Some(user) => self.entity_info(ctx, &user, kind, query).await,
                None => Ok(login_first()),
            },
            Cmd::Cover(query) => match caller {
                Some(user) => self.album_cover(&user, query).await,
                None => Ok(login_first()),
            },
            Cmd::Search(query) => match caller {
                Some(user) => self.library_search(ctx, &user, &query).await,
                None => Ok(login_first()),
            },
            Cmd::Plays { kind, list, query, period } => match caller {
                Some(user) => self.plays_cmd(ctx, &user, kind, list, query, &period).await,
                None => Ok(login_first()),
            },
            Cmd::Profile { arg } => match caller {
                Some(user) => self.profile(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Sources { arg } => self.sources(ctx, caller.as_ref(), &arg).await,
            Cmd::Feedback { score, arg } => match caller {
                Some(user) => self.feedback_cmd(ctx, &user, score, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Pins { arg } => match caller {
                Some(user) => self.pins_cmd(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Explore(cmd) => self.explore(ctx, caller.as_ref(), cmd).await,
            Cmd::Crowns { arg } => match caller {
                Some(user) => self.crowns(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::CrownLeaderboard => self.crown_leaderboard(ctx).await,
            Cmd::ServerTop { kind, arg } => self.server_top(ctx, kind, &arg).await,
            Cmd::Members { arg } => self.server_members_cmd(ctx, &arg).await,
            Cmd::Block { target, unblock } => match target {
                Some(id) => self.block_user(ctx, id, unblock).await,
                None => Ok(reply(format!("Mention a user to block or unblock, or use {} / {}.", self.cmd_mention("admin block"), self.cmd_mention("admin unblock"))).into()),
            },
            Cmd::SelfBlock { unblock } => match caller {
                Some(user) => self.self_block(ctx, &user, unblock).await,
                None => Ok(login_first()),
            },
            Cmd::CrownSettings { min_plays, enabled } => self.crown_settings(ctx, min_plays, enabled).await,
            Cmd::CrownSeeder => self.crown_seeder(ctx).await,
            Cmd::ResetCrowns { confirm } => self.reset_crowns(ctx, confirm, false).await,
            Cmd::Persona { arg } => match caller {
                Some(user) => self.persona_cmd(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Sessions { arg } => match caller {
                Some(user) => self.sessions_cmd(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Loyalty { arg } => match caller {
                Some(user) => self.loyalty_cmd(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Roast { arg } => match caller {
                Some(user) => self.roast_cmd(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Roulette { arg } => match caller {
                Some(user) => self.roulette_cmd(ctx, &user, &arg).await,
                None => Ok(login_first()),
            },
            Cmd::Awards => self.server_awards(ctx).await,
            Cmd::Featured => self.featured_cmd(ctx, caller.as_ref()).await,
            Cmd::FeaturedLog { view, target } => self.featuredlog_cmd(ctx, caller.as_ref(), view, target).await,
            Cmd::Help { category } => Ok(self.help_card(ctx.discord_id, category.as_deref())),
            Cmd::Prefix(p) => Ok(self.set_prefix(ctx, p.as_deref().unwrap_or_default()).await?.into()),
            Cmd::Privacy { set, delete_token, interactive } => match caller {
                Some(user) => {
                    if delete_token && !interactive {
                        let msg = self.delete_stored_token(&user).await?;
                        return Ok(reply(msg).into());
                    }
                    let notice = if delete_token { Some(self.delete_stored_token(&user).await?) } else { None };
                    let hidden = match (set, interactive) {
                        (Some(h), _) => self.db().set_private(user.id, h).await?,
                        (None, true) => self.db().is_private(user.id).await?,
                        (None, false) => self.db().toggle_private(user.id).await?,
                    };
                    if interactive {
                        let fresh = if delete_token { self.db().user(user.id).await? } else { user };
                        Ok(self.privacy_card(ctx.discord_id, hidden, &fresh, notice))
                    } else {
                        Ok(reply(if hidden {
                            "You are now hidden from global WhoKnows."
                        } else {
                            "You are now visible in global WhoKnows."
                        }).into())
                    }
                }
                None => Ok(login_first()),
            },
            Cmd::Update(kind) => match caller {
                Some(user) => self.update_cmd(ctx, &user, kind).await,
                None => Ok(login_first()),
            },
            Cmd::Remove { confirm: false, interactive: true } => match caller {
                Some(_) => Ok(remove_confirm_card(ctx.discord_id)),
                None => Ok(login_first()),
            },
            Cmd::Remove { confirm: true, .. } => match caller {
                Some(user) => Ok(self.run_embed(ctx, user, Cmd::Remove { confirm: true, interactive: false }).await?.into()),
                None => Ok(login_first()),
            },
            cmd => match caller {
                Some(user) => Ok(self.run_embed(ctx, user, cmd).await?.into()),
                None => Ok(login_first()),
            },
        }
    }

    /// The caller's account, after adding them to this server's member list. `None` = not logged in.
    pub(crate) async fn registered(&self, ctx: &Ctx) -> Result<Option<crate::db::User>> {
        let user = self.db().user_by_discord(ctx.discord_id).await?;
        if let (Some(_), Some(g)) = (&user, ctx.guild) {
            self.remember_member(ctx, g).await?;
        }
        Ok(user)
    }

    /// fmbot's `fm`: the track beside its cover in the cover's colour, and the artist, album and track plays.
    /// `lb` is a ListenBrainz username for someone who isn't on the bot: their card has no play counts.
    async fn np(&self, ctx: &Ctx, caller: &crate::db::User, target: Option<i64>, lb: Option<String>) -> Result<Out> {
        let (user, name) = match (target, lb) {
            (None, Some(lb)) => (None, lb),
            (target, _) => match self.resolve_target(ctx, caller, target).await? {
                Ok((user, name, _)) => (Some(user), name),
                Err(e) => return Ok(e.into()),
            },
        };
        let lb_name = user.as_ref().map_or(name.as_str(), |u| u.lb_name.as_str());
        let updated = async {
            match &user {
                Some(u) => self.ingest.refresh_for_command(u).await.map(|_| None),
                None => self.outsider(lb_name).await.map(Some),
            }
        };
        let (now, updated) = tokio::join!(self.ingest.lb.now_or_last(lb_name), updated);
        // The outsider's listen count, which is also how a missing user is noticed.
        let total = match updated {
            Ok(None) => None,
            Ok(Some(Ok(n))) => Some(n),
            Ok(Some(Err(missing))) => return Ok(missing.into()),
            Err(e) if user.is_none() => return Err(e),
            Err(e) => {
                tracing::warn!(error = %redacted(e.as_ref()), "update during np failed");
                None
            }
        };
        let Some((t, played_at, mapping)) = now? else { return Ok(reply("No listens yet.").into()) };
        let album = t.release_name.as_deref().filter(|a| !a.is_empty());
        let mut mapping = Self::with_spotify(mapping, &t);
        if user.is_some()
            && (!has_mapping_mbid(Kind::Artist, &mapping) || !has_mapping_mbid(Kind::Track, &mapping))
            && let Ok(Some((artist_id, _))) = self.db().find(Kind::Artist, &t.artist_name, None).await
            && matches!(self.db().ambiguous_name(Kind::Artist, artist_id).await, Ok(true))
        {
            // Check track first so a player tag carrying only artist_mbid still triggers a lookup for an ambiguous track.
            let resolve_kind = if !has_mapping_mbid(Kind::Track, &mapping)
                && matches!(
                    self.db().find(Kind::Track, &t.artist_name, Some(&t.track_name)).await,
                    Ok(Some((track_id, _))) if matches!(self.db().ambiguous_name(Kind::Track, track_id).await, Ok(true))
                )
            {
                Some(Kind::Track)
            } else if !has_mapping_mbid(Kind::Artist, &mapping) {
                Some(Kind::Artist)
            } else {
                None
            };
            if let Some(kind) = resolve_kind {
                self.resolve_ambiguous_mapping(
                    kind, t.artist_mbid.as_deref(), t.recording_mbid.as_deref(),
                    &t.artist_name, &t.track_name, album, &mut mapping,
                ).await;
            }
        }
        let plays = async {
            let Some(user) = &user else { return Ok([None; 3]) };
            // Like fmbot's default footer: the artist, album and track plays.
            let plays = |kind, name| self.np_plays(user.id, kind, &t.artist_name, name, &mapping);
            let (a, b, c) = tokio::try_join!(plays(Kind::Artist, None), plays(Kind::Album, album), plays(Kind::Track, Some(&t.track_name)))?;
            Ok::<_, anyhow::Error>([a, b, c])
        };
        let artist_id_fut = async {
            if ctx.guild.is_none() {
                return Ok::<_, anyhow::Error>(None);
            }
            Ok(match self.db().find_mapped(Kind::Artist, &t.artist_name, None, &mapping).await? {
                IdentityMatch::Found(id, _) => Some(id),
                _ => None,
            })
        };
        let initial_recording = crate::names::uuid(&mapping["recording_mbid"]).or_else(|| t.recording_mbid.clone());
        let art = async {
            let art = self.art(Kind::Track, &t.artist_name, Some(&t.track_name), t.release_name.as_deref(), mapping.clone()).await;
            let accent = self.accent_color(&art);
            (art, accent)
        };
        let links_fut = async {
            if mapping["url_rels"].is_array() {
                let links = crate::platforms::extract_recording_links(&mapping);
                if let Some(rec) = initial_recording.as_deref() {
                    self.links_cache.insert(rec.to_owned(), links.clone());
                }
                return Some(links);
            }
            match initial_recording.as_deref() {
                Some(rec) => self.recording_links_lb(rec).await,
                None => None,
            }
        };
        let (plays, artist_id, (art, accent), lb_links) = tokio::join!(plays, artist_id_fut, art, links_fut);
        // `playing-now` from Spotify/YouTube Music often omits `recording_mbid`, while `self.art` already
        // resolves it via DB or `/1/metadata/lookup/` and puts it in `art.url`.
        let recording = initial_recording.clone().or_else(|| track_url_mbid(art.url.as_deref()));
        let rec_links = match lb_links {
            Some(links) => links,
            None => match recording.as_deref() {
                Some(rec) => {
                    let release_hint = t.release_mbid.as_deref().or_else(|| caa_release_mbid(art.cover.as_deref()));
                    if initial_recording.is_none() {
                        self.recording_links(rec, release_hint).await
                    } else {
                        // LB already returned `{}` in `links_fut`; check `links_cache` (which `art` may have
                        // seeded from `mb_release`) before querying MusicBrainz.
                        self.recording_links_mb(rec, release_hint).await
                    }
                }
                None => Vec::new(),
            },
        };
        let feedback = match (&user, recording.as_deref()) {
            (Some(u), Some(rec)) => self.db().stored_feedback(u.id, rec).await.ok().flatten(),
            _ => None,
        };
        let badge = match feedback {
            Some(1) => " ❤️",
            Some(-1) => " 💔",
            _ => "",
        };
        // A relink reuses the user ID. Validate after reading counts and feedback.
        let current = match &user {
            Some(u) => match self.db().current_account(u).await? {
                Some(current) => Some(current),
                None => return Ok(crate::hist::account_changed().into()),
            },
            None => None,
        };
        let mut desc = np_text(&t.track_name, &t.artist_name, album, np_track_url(art.url.as_deref(), t.origin_url.as_deref()));
        if !badge.is_empty() {
            if let Some(pos) = desc.find('\n') {
                desc.insert_str(pos, badge);
            } else {
                desc.push_str(badge);
            }
        }
        desc.push_str(&np_details(&t, recording.as_deref(), played_at));
        let author = format!("{} · {name}", if played_at.is_none() { "Now playing" } else { "Last played" });
        let embed = EmbedBuilder::new()
            .color(accent)
            .author(EmbedAuthorBuilder::new(author).url(crate::lb::profile_url(lb_name)))
            .description(desc)
            .footer(EmbedFooterBuilder::new(match (current, total) {
                (None, total) => format!("{} on ListenBrainz · not on the bot", count(total.unwrap_or(0), "listen")),
                (Some(user), _) if !user.indexed && user.stored_rows() == 0 => "Play counts appear once the history import finishes.".to_owned(),
                (Some(u), _) => {
                    let mut footer = np_footer(plays?);
                    if u.indexed {
                        footer.push_str(&format!(" · {} in library", count(u.listens, "listen")));
                    }
                    footer
                }
            }));
        let components = artist_id.ok().flatten().map(|id| vec![crate::social::np_wk_button(id)]).unwrap_or_default();
        let card_owner = if user.is_some() { target.unwrap_or(ctx.discord_id) } else { 0 };
        let links = crate::platforms::merge_track_links(&t, &rec_links);
        let (below, overflow) = crate::social::np_below(card_owner, recording.as_deref(), feedback, &links, &self.platform_emojis);
        if card_owner != 0
            && let (Some(rec), Some(menu)) = (recording.as_deref(), overflow.as_ref())
        {
            self.np_overflow_cache.insert((card_owner, rec.to_owned()), menu.clone());
        }
        Ok(Out { embed: with_art(embed, art), components, below, overflow, files: Vec::new(), reexport_owner: None })
    }

    /// Public streaming links for a recording from ListenBrainz metadata (falling back to MusicBrainz
    /// when ListenBrainz has no metadata for the recording), cached in memory for 24h.
    async fn recording_links(&self, recording_mbid: &str, release_mbid: Option<&str>) -> Vec<crate::platforms::TrackLink> {
        match self.recording_links_lb(recording_mbid).await {
            Some(links) => links,
            None => self.recording_links_mb(recording_mbid, release_mbid).await,
        }
    }

    /// Checks `links_cache` then ListenBrainz `/1/metadata/recording/`. Returns `None` only when
    /// ListenBrainz returned `{}` (unknown recording, e.g. Bootleg) so the caller can fall back to MusicBrainz.
    async fn recording_links_lb(&self, recording_mbid: &str) -> Option<Vec<crate::platforms::TrackLink>> {
        let key = recording_mbid.to_owned();
        if let Some(cached) = self.links_cache.get(&key) {
            return Some(cached);
        }
        let fetched = tokio::time::timeout(
            std::time::Duration::from_millis(1500),
            self.ingest.lb.recording_meta(recording_mbid),
        )
        .await;
        match fetched {
            Ok(Ok(meta)) if !meta.is_null() => {
                let links = crate::platforms::extract_recording_links(&meta);
                self.links_cache.insert(key, links.clone());
                Some(links)
            }
            Ok(Ok(_)) => None,
            Ok(Err(e)) => {
                tracing::debug!(error = %redacted(e.as_ref()), "recording links lookup failed");
                Some(Vec::new())
            }
            Err(_) => {
                tracing::debug!("recording links lookup timed out");
                Some(Vec::new())
            }
        }
    }

    /// MusicBrainz fallback for streaming links when ListenBrainz returned `{}`: checks `links_cache` first,
    /// then MusicBrainz release/recording `url-rels` (reusing any `mb_release` cached by `art`).
    async fn recording_links_mb(&self, recording_mbid: &str, release_mbid: Option<&str>) -> Vec<crate::platforms::TrackLink> {
        let key = recording_mbid.to_owned();
        if let Some(cached) = self.links_cache.get(&key) {
            return cached;
        }
        let fetched = tokio::time::timeout(
            std::time::Duration::from_secs(3),
            mb_recording_links(&self.ingest.lb, recording_mbid, release_mbid),
        )
        .await;
        match fetched {
            Ok(Ok(links)) => {
                self.links_cache.insert(key, links.clone());
                links
            }
            Ok(Err(e)) => {
                tracing::debug!(error = %redacted(e.as_ref()), "musicbrainz recording links lookup failed");
                Vec::new()
            }
            Err(_) => {
                tracing::debug!("musicbrainz recording links lookup timed out");
                Vec::new()
            }
        }
    }

    /// The card's accent: its cover's colour when a chart already holds that image, else `COLOR`. Never
    /// downloads: cards embed the cover URL and Discord fetches it.
    pub(crate) fn accent_color(&self, art: &Art) -> u32 {
        art.cover.as_deref().and_then(|url| self.chart_cache.cached_accent(url)).unwrap_or(COLOR)
    }

    /// The user's plays of the artist, album or track; `None` without a name or an unambiguous identity.
    async fn np_plays(&self, user_id: i32, kind: Kind, artist: &str, name: Option<&str>, mapping: &Value) -> Result<Option<i32>> {
        if kind != Kind::Artist && name.is_none() {
            return Ok(None);
        }
        Ok(match self.db().find_mapped(kind, artist, name, mapping).await? {
            IdentityMatch::Found(id, _) => Some(self.db().plays(kind, id, user_id, false).await?),
            IdentityMatch::Missing | IdentityMatch::Unresolved => None,
        })
    }

    async fn set_prefix(&self, ctx: &Ctx, p: &str) -> Result<Embed> {
        let Some(g) = ctx.guild else { return Ok(reply("This command only works in servers.")) };
        if p.is_empty() || p.chars().count() > 5 || p.contains('`') {
            return Ok(reply("The prefix must be 1 to 5 characters and can't contain `."));
        }
        self.db().set_prefix(g, p).await?;
        self.prefixes.write().unwrap().insert(g, p.to_owned());
        Ok(reply(format!("The prefix is now `{p}`.")))
    }

    async fn run_embed(&self, ctx: &Ctx, user: crate::db::User, cmd: Cmd) -> Result<Embed> {
        match cmd {
            Cmd::Timezone(None) => {
                let current = crate::tz::Tz::new(user.tz.as_deref());
                let (title, text) = if current.is_set() {
                    (
                        format!("Time zone · {}", crate::tz::label(current.name())),
                        "Your daily stats and charts use this time zone. Change it anytime with `/timezone`.".to_owned(),
                    )
                } else {
                    (
                        "Time zone · UTC".to_owned(),
                        "Your daily stats and charts currently use **UTC**. Set your local time zone with `/timezone` (e.g. `,timezone Istanbul`).".to_owned(),
                    )
                };
                Ok(EmbedBuilder::new().color(COLOR).title(title).description(text).build())
            }
            Cmd::Timezone(Some(query)) => match crate::tz::find(&query) {
                Some(zone) => {
                    // UTC is the default, so it is stored as nothing.
                    self.db().set_tz(user.id, (zone != "UTC").then_some(zone.as_str())).await?;
                    Ok(reply(format!("Your time zone is now **{}**.", crate::tz::label(&zone))))
                }
                None => {
                    let close: Vec<String> = crate::tz::suggest(&query, &[]).into_iter().take(5).map(|z| format!("`{z}`")).collect();
                    let hint = if close.is_empty() { "Try a city, e.g. `Istanbul` or `New York`.".to_owned() } else { format!("Did you mean {}?", close.join(", ")) };
                    Ok(reply(format!("I don't know that time zone. {hint}")))
                }
            },
            Cmd::Remove { confirm: false, .. } => {
                Ok(reply(format!("All your data will be deleted. To confirm, run {} or `,remove confirm`.", self.cmd_mention("remove"))))
            }
            Cmd::Remove { confirm: true, .. } => {
                let Some(_guard) = self.ingest.claim(user.discord_hash) else {
                    return Ok(reply("Your data can't be deleted while your account is being linked or updated. Try again shortly."));
                };
                self.db().delete_user(user.id).await?;
                self.ingest.lb.profiles.invalidate(&user.lb_name).await;
                self.forget_suggestions(user.id);
                self.forget_member_cache(ctx.discord_id).await;
                Ok(reply("Your account and all your data were deleted."))
            }
            Cmd::Wk { .. } | Cmd::Np { .. } | Cmd::Recent { .. } | Cmd::Top { .. } | Cmd::Info { .. } | Cmd::Plays { .. } | Cmd::Search(_) | Cmd::Cover(_)
            | Cmd::Profile { .. } | Cmd::Sources { .. } | Cmd::Feedback { .. } | Cmd::Pins { .. } | Cmd::Explore(_) | Cmd::Crowns { .. } | Cmd::CrownLeaderboard | Cmd::ServerTop { .. } | Cmd::Members { .. }
            | Cmd::Block { .. } | Cmd::SelfBlock { .. } | Cmd::CrownSettings { .. } | Cmd::CrownSeeder | Cmd::ResetCrowns { .. }
            | Cmd::Persona { .. } | Cmd::Sessions { .. } | Cmd::Loyalty { .. } | Cmd::Roast { .. } | Cmd::Roulette { .. } | Cmd::Awards
            | Cmd::Login | Cmd::Update(_) | Cmd::Help { .. } | Cmd::Privacy { .. } | Cmd::Prefix(_) | Cmd::RefreshMembers | Cmd::Featured | Cmd::FeaturedLog { .. } | Cmd::FeaturedBlock | Cmd::Hist { .. } | Cmd::Chart { .. } => {
                unreachable!("handled above")
            }
        }
    }

    /// Reserves notification + busy guard for a full export (or restarted incomplete import) without spawning yet,
    /// so interaction handlers can acknowledge Discord before the background task can emit a followup.
    fn plan_full_export(&self, user: &crate::db::User, has_interaction: bool, fresh: bool) -> ReexportPlan {
        use crate::ingest::IndexMode;
        let delivery = if has_interaction { "message" } else { "DM" };
        if !user.indexed {
            if user.lb_token.is_none() {
                return ReexportPlan::NeedsToken;
            }
            let status = self.ingest.import_status(user.id).map(|s| format!("\n{s}")).unwrap_or_default();
            let Some(notification) = self.reserve_index_notification(user.discord_hash) else {
                return ReexportPlan::AlreadyRunning(format!("Still downloading your history. We'll message you when it's ready.{status}"));
            };
            let guard = self.ingest.claim(user.discord_hash);
            let mode = if fresh { IndexMode::FullFresh } else { IndexMode::Initial };
            let message = if guard.is_some() {
                if fresh {
                    format!("Asked ListenBrainz for a fresh copy of your history. You'll get a {delivery} when it's ready.")
                } else {
                    format!("Restarted your download! You'll get a {delivery} when it's ready.")
                }
            } else {
                format!("Downloading your history now. You'll get a {delivery} when it's ready.{status}")
            };
            return ReexportPlan::Ready { message, guard, notification, mode };
        }
        if user.lb_token.is_none() {
            return ReexportPlan::NeedsToken;
        }
        if self.ingest.is_busy(user.discord_hash) {
            let status = self.ingest.import_status(user.id).map(|s| format!("\n{s}")).unwrap_or_default();
            return ReexportPlan::AlreadyRunning(format!("Your history is already downloading. Check back soon!{status}"));
        }
        let Some(notification) = self.reserve_index_notification(user.discord_hash) else {
            return ReexportPlan::AlreadyRunning(format!("A full refresh is already running. You'll get a {delivery} when it finishes."));
        };
        let Some(guard) = self.ingest.claim(user.discord_hash) else {
            return ReexportPlan::AlreadyRunning("Your history is updating right now. Try again in a few seconds.".into());
        };
        let (mode, message) = if fresh {
            (
                IndexMode::FullFresh,
                format!("Asked ListenBrainz for a fresh copy of your history. Your stats stay usable while it downloads, and you'll get a {delivery} when it's ready."),
            )
        } else {
            (
                IndexMode::FullReuse,
                format!("Refreshing your full history now. Your stats stay usable while it runs, and you'll get a {delivery} when it's done."),
            )
        };
        ReexportPlan::Ready { message, guard: Some(guard), notification, mode }
    }

    async fn update_cmd(&self, ctx: &Ctx, user: &crate::db::User, kind: UpdateKind) -> Result<Out> {
        let fresh = kind == UpdateKind::Fresh;
        if !user.indexed || kind != UpdateKind::Normal {
            return Ok(match self.plan_full_export(user, false, fresh) {
                ReexportPlan::NeedsToken => {
                    let (text, btn_label) = if !user.indexed {
                        (
                            "Your history isn't downloaded yet. Copy your **User token** and paste it below to start.",
                            "Paste token & download",
                        )
                    } else {
                        (
                            "Save your **User token** once to refresh. Leave **Keep token saved** checked so future refreshes are 1 click.",
                            if fresh { "Save token & re-sync" } else { "Save token & refresh" },
                        )
                    };
                    Out::with_row(reply(text), update_action_row(ctx.discord_id, true, fresh, btn_label, true))
                }
                ReexportPlan::AlreadyRunning(msg) => Out::with_row(reply(msg), progress_row(ctx.discord_id)),
                ReexportPlan::Ready { message, guard, notification, mode } => {
                    self.notify_when_indexed(user.id, ctx.discord_id, IndexNotify::Dm, guard, notification, mode);
                    Out::with_row(reply(message), progress_row(ctx.discord_id))
                }
            });
        }
        if self.ingest.is_busy(user.discord_hash) {
            let status = self.ingest.import_status(user.id).map(|s| format!("\n{s}")).unwrap_or_default();
            return Ok(Out::with_row(
                reply(format!("Your history is already downloading. Check back soon!{status}")),
                progress_row(ctx.discord_id),
            ));
        }
        use crate::ingest::{SyncStatus, drastic_drift};
        let (n, status) = self.ingest.sync(user).await?;
        let stored = self.db().user(user.id).await?;
        let no_token = stored.lb_token.is_none();
        let missing_metadata = stored.needs_history_backfill();
        let upstream_rows = match status {
            SyncStatus::MissingRows(diff) => stored.stored_rows().saturating_add(diff),
            SyncStatus::DeletedRows(diff) => stored.stored_rows().saturating_sub(diff),
            _ => stored.stored_rows(),
        };
        let drifted = match status {
            SyncStatus::Reconciled | SyncStatus::Current | SyncStatus::Unverified => false,
            SyncStatus::NeedsExport => true,
            SyncStatus::MissingRows(_) | SyncStatus::DeletedRows(_) => {
                stored.reexport_needed || drastic_drift(stored.stored_rows(), upstream_rows).is_some()
            }
        };
        let summary = format!("{} · **{}** total", count(n, "new listen"), num(stored.listens));
        let uncounted = format_uncounted_subtext(&stored.uncounted_note());
        if (missing_metadata || drifted) && !no_token && !matches!(status, SyncStatus::Unverified) {
            let existing_export = match self.db().token_for_discord(&stored, ctx.discord_id) {
                Ok(Some(tok)) => match self.ingest.lb.has_reusable_export(&tok, crate::lb::Prio::Command).await {
                    Ok(found) => found,
                    Err(e) => {
                        tracing::warn!(user_id = stored.id, error = %redacted(e.as_ref()), "reusable export check failed during /update");
                        false
                    }
                },
                _ => false,
            };
            if existing_export
                && let ReexportPlan::Ready { guard, notification, mode, .. } = self.plan_full_export(&stored, false, false)
            {
                self.notify_when_indexed(stored.id, ctx.discord_id, IndexNotify::Silent, guard, notification, mode);
                let detail = if drifted {
                    "Your history changed a lot, so we're refreshing it in the background using your existing ListenBrainz export."
                } else {
                    "Filling in app info for older listens in the background using your existing ListenBrainz export."
                };
                return Ok(Out::with_row(
                    reply(format!("{summary}\n{detail}{uncounted}")),
                    progress_row(ctx.discord_id),
                ));
            }
        }
        let mut components: Vec<Component> = Vec::new();
        let status_text = match status {
            SyncStatus::Reconciled => "All caught up! ✨ Synced your recent edits.".to_owned(),
            SyncStatus::Current => {
                if missing_metadata {
                    if no_token {
                        components.push(update_action_row(ctx.discord_id, true, false, "Save token & fill in", true));
                        "You're all caught up! ✨\n\nOlder listens are missing app info (like Spotify or Apple Music). Save your token once to fill it in (future refreshes will be 1 click).".to_owned()
                    } else {
                        components.push(update_action_row(ctx.discord_id, false, false, "Fill in older listens", true));
                        "You're all caught up! ✨\n\nOlder listens are missing app info (like Spotify or Apple Music). Click below to fill it in.".to_owned()
                    }
                } else {
                    "You're all caught up! ✨\n-# Edited or deleted old listens? Run `,update fresh`.".to_owned()
                }
            }
            SyncStatus::MissingRows(diff) => {
                let big = drastic_drift(stored.stored_rows(), stored.stored_rows() + diff).is_some();
                let why = if big { "looks like a big import" } else { "usually older imported plays" };
                components.push(reexport_update_row(ctx.discord_id, no_token));
                if no_token {
                    format!("ListenBrainz has **{}** more listens ({why}). Save your token once to pull them in (future updates will be 1 click).", num(diff))
                } else {
                    format!("ListenBrainz has **{}** more listens ({why}). Click below to pull them in.", num(diff))
                }
            }
            SyncStatus::DeletedRows(diff) => {
                let big = drastic_drift(stored.stored_rows(), stored.stored_rows().saturating_sub(diff)).is_some();
                let label = if no_token { "Save token & re-sync" } else { "Fresh history sync" };
                components.push(update_action_row(ctx.discord_id, no_token, true, label, big));
                if big {
                    if no_token {
                        format!("ListenBrainz has **{}** fewer listens (looks like deleted plays). Save your token once to re-sync (future updates will be 1 click).", num(diff))
                    } else {
                        format!("ListenBrainz has **{}** fewer listens (looks like deleted plays). Click below for a fresh sync.", num(diff))
                    }
                } else {
                    format!("ListenBrainz shows **{}** fewer listens (usually a small delay, or older deleted plays).", num(diff))
                }
            }
            SyncStatus::NeedsExport => {
                components.push(reexport_update_row(ctx.discord_id, no_token));
                if no_token {
                    "Your history needs a full refresh to match ListenBrainz. Save your token once to update (future updates will be 1 click).".to_owned()
                } else {
                    "Your history needs a full refresh to match ListenBrainz. Click below to update.".to_owned()
                }
            }
            SyncStatus::Unverified => {
                components.push(retry_update_row(ctx.discord_id));
                "ListenBrainz couldn't be reached right now to check your total. The bot is fine, try again in a minute.".to_owned()
            }
        };
        let embed = reply(format!("{summary}\n{status_text}{uncounted}"));
        Ok(Out { embed, components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None })
    }

    async fn wk_cmd(&self, ctx: &Ctx, user: &crate::db::User, kind: Kind, global: bool, query: Option<String>) -> Result<Out> {
        let indexing_note = user.indexing_note();
        let guild = if global { None } else { ctx.guild };
        if !global && guild.is_none() {
            return Ok(reply(format!("Server WhoKnows only works in servers. Use {} for global.", self.cmd_mention("gwk"))).into());
        }
        if guild.is_some_and(|guild| self.roster_ticket(guild).is_none()) {
            return Ok(crate::hist::roster_pending().into());
        }
        // If the user typed an ambiguous namesake, show an interactive select menu instead of failing.
        if let Some(q) = query.as_deref() {
            let parsed = match kind {
                Kind::Artist => Some((q.to_owned(), None)),
                _ => q.split_once(" - ").map(|(a, n)| (a.trim().to_owned(), Some(n.trim().to_owned()))),
            };
            if let Some((a, n)) = parsed
                && let Some((base_id, display)) = self.db().find(kind, &a, n.as_deref()).await?
                && self.db().ambiguous_name(kind, base_id).await?
            {
                return self.namesake_prompt(ctx, kind, global, base_id, &display).await;
            }
        }
        // The refresh only adds listens, so it runs beside the LB call that names the subject.
        let (subject, refreshed) = tokio::join!(self.subject(user, kind, query), self.ingest.refresh_for_command(user));
        let ready = matches!(refreshed, Ok(Some(_)));
        if let Err(e) = refreshed {
            tracing::warn!(error = %redacted(e.as_ref()), "update during wk failed");
        }
        let (artist, name, now) = match subject? {
            Ok(s) => s,
            Err(e) => return Ok(e.into()),
        };
        let (track, album) = match kind {
            Kind::Artist => (now.0.clone(), None),
            Kind::Album => (now.0.clone(), name.as_deref()),
            Kind::Track => (name.clone(), None),
        };
        // The card image needs only the names; it loads while the identity is read.
        let (art, found) = tokio::join!(
            self.art(kind, &artist, track.as_deref(), album, now.1.clone()),
            self.db().find_mapped(kind, &artist, name.as_deref(), &now.1),
        );
        let (id, title) = match found? {
            IdentityMatch::Found(id, title) => (id, title),
            IdentityMatch::Unresolved => return Ok(crate::hist::identity_unresolved().into()),
            IdentityMatch::Missing => {
                let mut text = format!("No one on the bot has listened to **{}**.", escape(name.as_deref().unwrap_or(&artist)));
                if let Some(note) = indexing_note {
                    text = format!("{text} {note}");
                }
                return Ok(reply(text).into());
            }
        };
        if guild.is_some_and(|guild| self.roster_ticket(guild).is_none()) {
            return Ok(crate::hist::roster_pending().into());
        }
        let indexing_note = indexing_note.or_else(|| (!ready).then_some("Showing cached counts while the refresh is incomplete."));
        let mut art = art;
        if kind == Kind::Artist && art.cover.is_none() {
            art.cover = crate::lb::cover_url(&now.1);
        }
        let counts = async {
            if ready && kind == Kind::Artist && !global && let Some(g) = guild {
                let ((rows, crown), own) = tokio::try_join!(
                    self.checked_crown(g, id),
                    self.db().plays_in_scope(kind, id, user.id, guild, global),
                )?;
                Ok::<_, anyhow::Error>((rows, own, crown))
            } else {
                let (rows, own) = tokio::try_join!(
                    self.db().who_knows_page(kind, id, guild, 0, crate::social::PAGE_SIZE as i64),
                    self.db().plays_in_scope(kind, id, user.id, guild, global),
                )?;
                Ok((rows, own, None))
            }
        };
        let (read, accent) = (self.roster_read(guild, counts).await, self.accent_color(&art));
        let Some((rows, own, crown)) = read? else {
            return Ok(crate::hist::roster_pending().into());
        };
        let tags = art.tags.take();
        let listeners = rows.first().map_or(0, |r| r.listeners) as usize;
        let pages = listeners.div_ceil(crate::social::PAGE_SIZE).max(1);
        let embed = self
            .who_knows_embed_paged(user, kind, own, global, ctx, &title, &rows, tags, indexing_note, 0, pages, crown.as_ref())
            .color(accent);
        let components = if pages > 1 {
            let kind_char = match kind { Kind::Artist => 'a', Kind::Album => 'l', Kind::Track => 't' };
            vec![crate::social::pager_row(&format!("wkp:{}:{kind_char}:{}:{id}", ctx.discord_id, i32::from(global)), 0, pages)]
        } else {
            Vec::new()
        };
        Ok(Out { embed: with_art(embed, art), components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None }
            .with_reexport(ctx.discord_id, true, user))
    }

/// The listen's mapping with the Spotify ids its player sent (`spotify_album`, `spotify_track`, `spotify_artist`)
/// and the release it said it played (`played_release`: the mapping's own `release_mbid` is the recording's canonical one), for the art.
pub(crate) fn with_spotify(mut mapping: Value, t: &crate::lb::TrackMetadata) -> Value {
    for (key, id) in [
        ("spotify_album", &t.spotify_album),
        ("spotify_track", &t.spotify_track),
        ("spotify_artist", &t.spotify_artist),
        ("played_release", &t.release_mbid),
    ] {
        let Some(id) = id.as_deref().filter(|s| !s.is_empty()) else { continue };
        set_mapping_field(&mut mapping, key, Value::String(id.to_owned()));
    }
    mapping
}

    /// Fills missing MBIDs for an ambiguous listen: player-supplied `additional_info` IDs first, then
    /// ListenBrainz's `/1/metadata/lookup` when still missing (e.g. `playing-now` without tags).
    #[allow(clippy::too_many_arguments)]
    async fn resolve_ambiguous_mapping(
        &self,
        kind: Kind,
        player_artist_mbid: Option<&str>,
        player_recording_mbid: Option<&str>,
        artist: &str,
        track: &str,
        release: Option<&str>,
        mapping: &mut Value,
    ) {
        if !has_mapping_mbid(Kind::Artist, mapping)
            && let Some(id) = player_artist_mbid
        {
            set_mapping_field(mapping, "artist_mbids", serde_json::json!([id]));
        }
        if !has_mapping_mbid(Kind::Track, mapping)
            && let Some(id) = player_recording_mbid
        {
            set_mapping_field(mapping, "recording_mbid", Value::String(id.to_owned()));
        }
        if !has_mapping_mbid(kind, mapping) {
            match self.ingest.lb.lookup(artist, track, release).await {
                Ok(looked) => merge_lookup_mapping(mapping, &looked),
                Err(e) => tracing::warn!(error = %redacted(e.as_ref()), "metadata lookup failed"),
            }
        }
    }

    /// What a command is about: the typed `Artist` or `Artist - Name`, else the playing track's artist, album or track.
    /// Also the playing track's name and mapping, for the cover (empty for a typed query). `Err` is a reply for the user.
    pub(crate) async fn subject(&self, user: &crate::db::User, kind: Kind, query: Option<String>) -> Result<Result<Subject, Embed>> {
        let typed = query.is_some();
        let (mut subject, release, player_ids) = match query {
            Some(q) => match kind {
                Kind::Artist => ((q, None, (None, Value::Null)), None, (None, None)),
                _ => match q.split_once(" - ") {
                    Some((a, n)) => ((a.trim().to_owned(), Some(n.trim().to_owned()), (None, Value::Null)), None, (None, None)),
                    None => return Ok(Err(reply("Format: `Artist - Name`"))),
                },
            },
            None => {
                let Some((t, _, mapping)) = self.ingest.lb.now_or_last(&user.lb_name).await? else {
                    return Ok(Err(reply("No listens yet.")));
                };
                let mapping = Self::with_spotify(mapping, &t);
                let release = t.release_name.clone().filter(|a| !a.is_empty());
                let player_ids = (t.artist_mbid, t.recording_mbid);
                let name = match kind {
                    Kind::Artist => None,
                    Kind::Album => match release.clone() {
                        Some(a) => Some(a),
                        None => return Ok(Err(reply("The playing track has no album."))),
                    },
                    Kind::Track => Some(t.track_name.clone()),
                };
                ((t.artist_name, name, (Some(t.track_name), mapping)), release, player_ids)
            }
        };
        if let Some((id, _)) = self.db().find(kind, &subject.0, subject.1.as_deref()).await?
            && self.db().ambiguous_name(kind, id).await?
        {
            if typed {
                return Ok(Err(reply("That name matches more than one entry. Run the command without a name while playing the one you mean.")));
            }
            if !has_mapping_mbid(kind, &subject.2.1)
                && let Some(track) = subject.2.0.as_deref()
            {
                self.resolve_ambiguous_mapping(
                    kind, player_ids.0.as_deref(), player_ids.1.as_deref(),
                    &subject.0, track, release.as_deref(), &mut subject.2.1,
                ).await;
            }
            if !matches!(self.db().find_mapped(kind, &subject.0, subject.1.as_deref(), &subject.2.1).await?, IdentityMatch::Found(..)) {
                return Ok(Err(reply("ListenBrainz has not identified which of the matching artists or recordings this listen belongs to. Try again with a linked listen.")));
            }
        }
        Ok(Ok(subject))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn who_knows_embed_paged(
        &self,
        user: &crate::db::User,
        kind: Kind,
        own: i32,
        global: bool,
        ctx: &Ctx,
        title: &str,
        rows: &[crate::db::WkRow],
        tags: Option<String>,
        note: Option<&str>,
        page: usize,
        pages: usize,
        crown: Option<&crate::db::CrownStatus>,
    ) -> EmbedBuilder {
        let row = |rank: String, name: &str, lb_name: &str, plays: i32, me: bool| {
            let link = format!("[{}]({})", link_text(name), crate::lb::profile_url(lb_name));
            let mut label = bold_count(plays, "play");
            if let Some(first) = rows.first().filter(|r| r.listeners > 1 && r.total > 0) {
                label.push_str(&format!(" · `{:.1}%`", crate::fun::percent(f64::from(plays), first.total as f64)));
            }
            if me { format!("**{rank} {link}** · {label}") } else { format!("{rank} {link} · {label}") }
        };
        let start = page * crate::social::PAGE_SIZE;
        let mut lines: Vec<String> = rows
            .iter()
            .enumerate()
            .map(|(n, r)| {
                let is_holder = crown.is_some_and(|c| c.holder_id == r.user_id);
                // `1.` at the start of a line is a Markdown list item, which Discord draws as its own block.
                let rank = if is_holder { "👑".to_owned() } else { format!("{}\\.", start + n + 1) };
                row(rank, &r.name, &r.lb_name, r.plays, r.discord_hash == user.discord_hash)
            })
            .collect();
        if page == 0 && own > 0 && !rows.iter().any(|r| r.discord_hash == user.discord_hash) {
            // Rows use the server nickname in a server and the LB name globally.
            let name = if global { &user.lb_name } else { &ctx.name };
            lines.push(row("…".into(), name, &user.lb_name, own, true));
        }
        if lines.is_empty() {
            lines.push("No one has listened yet.".into());
        }
        if let Some(msg) = crown.and_then(|c| c.note.as_deref()) {
            lines.push(format!("\n-# {}", escape(msg)));
        }
        let (listeners, total) = rows.first().map_or((0, 0), |r| (r.listeners, r.total));
        let kind_name = match kind { Kind::Artist => "Artist", Kind::Album => "Album", Kind::Track => "Track" };
        let mut footer = format!("{kind_name} · {} · {}", count(listeners, "listener"), count(total, "play"));
        // An average of one listener is just their plays again.
        if listeners > 1 {
            footer.push_str(&format!(" · {} avg/listener", num(total / listeners)));
        }
        if pages > 1 {
            footer.push_str(&format!(" · Page {}/{pages}", page + 1));
        }
        if let Some(t) = tags {
            footer = format!("{t}\n{footer}");
        }
        if let Some(n) = note {
            footer = format!("{footer}\n{n}");
        }
        // The subject leads; where the listeners are counted is the small line above it.
        let scope = match ctx.guild.filter(|_| !global) {
            Some(g) => match self.guild_names.read().unwrap().get(&g) {
                Some(server) => format!("Listeners in {server}"),
                None => "Listeners in this server".to_owned(),
            },
            None => "Listeners across the bot".to_owned(),
        };
        EmbedBuilder::new()
            .color(COLOR)
            // Discord allows at most 256 characters in an embed title or author; longer ones stop the message from sending.
            .author(EmbedAuthorBuilder::new(scope.chars().take(256).collect::<String>()))
            .title(title.chars().take(256).collect::<String>())
            .description(lines.join("\n"))
            .footer(EmbedFooterBuilder::new(footer))
    }
}

fn has_mapping_mbid(kind: Kind, mapping: &Value) -> bool {
    match kind {
        Kind::Artist => crate::names::uuid(&mapping["artist_mbids"][0]).is_some()
            || crate::names::uuid(&mapping["artists"][0]["artist_mbid"]).is_some(),
        Kind::Track => crate::names::uuid(&mapping["recording_mbid"]).is_some(),
        Kind::Album => true,
    }
}

fn set_mapping_field(mapping: &mut Value, key: &str, value: Value) {
    if mapping.is_null() {
        *mapping = serde_json::json!({});
    }
    if let Some(dst) = mapping.as_object_mut() {
        dst.insert(key.into(), value);
    }
}

fn merge_lookup_mapping(mapping: &mut Value, looked: &Value) {
    let Some(src) = looked.as_object() else { return };
    if src.is_empty() {
        return;
    }
    if mapping.is_null() {
        *mapping = serde_json::json!({});
    }
    let Some(dst) = mapping.as_object_mut() else { return };
    for (k, v) in src {
        let missing = dst.get(k).is_none_or(|cur| {
            cur.is_null()
                || cur.as_str().is_some_and(str::is_empty)
                || cur.as_array().is_some_and(Vec::is_empty)
        });
        if !v.is_null() && missing {
            dst.insert(k.clone(), v.clone());
        }
    }
}

async fn dm_card(http: &Client, discord_id: i64, components: &[Component]) -> Result<()> {
    let channel = http.create_private_channel(Id::new(discord_id as u64)).await?.model().await?;
    http.create_message(channel.id).flags(V2).components(components).await?;
    Ok(())
}


/// Context for the `/login` modal so titles and guidance match why the user opened it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoginModalMode {
    Connect,
    Reconnect,
    Resync { fresh: bool },
}

/// Formats `User::uncounted_note()` as a subtle Discord subtext line (`-# ...`), or empty when none.
fn format_uncounted_subtext(note: &str) -> String {
    let trimmed = note.trim();
    if trimmed.is_empty() { String::new() } else { format!("\n-# {trimmed}") }
}

/// Shared User token input wrapped in a Discord `Label` for both login and token-refresh modals.
fn token_input_label() -> Component {
    #[allow(deprecated)] // `label` now lives on the Label component
    let input = TextInput {
        custom_id: "token".into(),
        id: None,
        label: None,
        max_length: Some(100),
        min_length: Some(10),
        placeholder: Some("Paste your User token here...".into()),
        required: Some(true),
        style: TextInputStyle::Short,
        value: None,
    };
    Component::Label(Label {
        component: Box::new(Component::TextInput(input)),
        description: Some("The secret code from Settings (not your username or password).".into()),
        id: None,
        label: "ListenBrainz User token".into(),
    })
}

/// `/login`'s form, also opened by onboarding and tokenless refresh buttons.
fn login_modal(mode: LoginModalMode) -> InteractionResponse {
    let (custom_id, title, intro) = match mode {
        LoginModalMode::Connect => (
            "login",
            "Connect ListenBrainz",
            format!(
                "1. Open {SETTINGS} and sign in.\n\
                 2. Copy your **User token**.\n\
                 3. Paste it below (only you can see this)."
            ),
        ),
        LoginModalMode::Reconnect => (
            "login",
            "Reconnect ListenBrainz",
            format!(
                "Paste your **User token** from {SETTINGS} to refresh your history or switch accounts (only you can see this)."
            ),
        ),
        LoginModalMode::Resync { fresh } => (
            if fresh { "login:fresh" } else { "login" },
            "Refresh ListenBrainz History",
            format!("Paste your **User token** from {SETTINGS} to refresh your history. Leave **Keep token saved** checked so future refreshes are 1 click."),
        ),
    };
    let help = Component::TextDisplay(TextDisplay { content: intro, id: None });
    let retention = Checkbox {
        custom_id: "keep_token".into(),
        default: Some(true),
        id: None,
    };
    let retention_label = Component::Label(Label {
        component: Box::new(Component::Checkbox(retention)),
        description: Some("Lets you refresh history & ❤️/💔 tracks in 1 click. Encrypted; delete anytime in /privacy.".into()),
        id: None,
        label: "Keep token saved (recommended)".into(),
    });
    ModalBuilder::new(custom_id, title, [help, token_input_label(), retention_label]).build()
}

/// Instant token-save / token-renewal modal (used by `/privacy` and ❤️/💔 prompts) that never resets history.
fn token_modal(renew: bool) -> InteractionResponse {
    let title = if renew { "Update ListenBrainz Token" } else { "Save ListenBrainz Token" };
    let help = Component::TextDisplay(TextDisplay {
        content: format!(
            "1. Open {SETTINGS} and copy your **User token**.\n\
             2. Paste it below for 1-click refreshes & ❤️/💔 buttons (encrypted; your history stays untouched)."
        ),
        id: None,
    });
    ModalBuilder::new(TOKEN_BUTTON, title, [help, token_input_label()]).build()
}

/// Modal opened from the Crown Settings panel to update `crown_min_plays`.
fn crown_min_plays_modal(owner: i64, current: i32) -> InteractionResponse {
    #[allow(deprecated)] // `label` now lives on the Label component
    let input = TextInput {
        custom_id: "min_plays".into(),
        id: None,
        label: None,
        max_length: Some(6),
        min_length: Some(1),
        placeholder: Some("e.g. 30".into()),
        required: Some(true),
        style: TextInputStyle::Short,
        value: Some(current.to_string()),
    };
    let field = Component::Label(Label {
        component: Box::new(Component::TextInput(input)),
        description: Some("Whole number from 1 to 10,000. Crowns below the new threshold are cleared.".into()),
        id: None,
        label: "Minimum plays to claim a crown".into(),
    });
    ModalBuilder::new(format!("csm:{owner}"), "Crown Minimum Plays", [field]).build()
}

/// The answer of the form field `id`: a text, or the picked options.
fn modal_values(c: &ModalInteractionComponent, id: &str) -> Option<Vec<String>> {
    match c {
        ModalInteractionComponent::TextInput(t) if t.custom_id == id => Some(vec![t.value.clone()]),
        ModalInteractionComponent::StringSelect(s) if s.custom_id == id => Some(s.values.clone()),
        ModalInteractionComponent::CheckboxGroup(g) if g.custom_id == id => Some(g.values.clone()),
        ModalInteractionComponent::Label(l) => modal_values(&l.component, id),
        ModalInteractionComponent::ActionRow(r) => r.components.iter().find_map(|c| modal_values(c, id)),
        _ => None,
    }
}

/// Boolean answer from a Checkbox modal field `id`, with backward-compatible fallback for legacy `keep`/`delete` selects.
fn modal_bool(c: &ModalInteractionComponent, id: &str) -> Option<bool> {
    match c {
        ModalInteractionComponent::Checkbox(cb) if cb.custom_id == id => Some(cb.value),
        ModalInteractionComponent::StringSelect(s) if s.custom_id == id => {
            Some(s.values.first().map(String::as_str) != Some("delete"))
        }
        ModalInteractionComponent::Label(l) => modal_bool(&l.component, id),
        ModalInteractionComponent::ActionRow(r) => r.components.iter().find_map(|c| modal_bool(c, id)),
        _ => None,
    }
}

/// Text of a `[text](url)` link. Discord shows backslash escapes there as they are ("Vignette \(Live\)"),
/// so nothing is escaped; square brackets, which would end the link early, become round ones.
pub(crate) fn link_text(s: &str) -> String {
    s.replace('[', "(").replace(']', ")")
}

pub(crate) fn escape(s: &str) -> String {
    s.chars().fold(String::with_capacity(s.len()), |mut out, c| {
        if "*_`~|>[]()\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
        out
    })
}

fn error_reply(e: anyhow::Error) -> Embed {
    tracing::error!(error = %redacted(e.as_ref()), "command failed");
    let text = if e.chain().any(|c| c.is::<crate::lb::Busy>()) {
        "ListenBrainz is taking too long to respond right now. The bot is fine and nothing was lost. Please try again in a few seconds."
    } else {
        match crate::lb::outage(&e) {
            Some(crate::lb::Outage::ListenBrainz) => {
                "ListenBrainz can't be reached right now (it may be busy or down). The bot is fine and nothing was lost. Please try again in a minute."
            }
            Some(crate::lb::Outage::MusicBrainz) => {
                "MusicBrainz can't be reached right now (it may be busy or down). The bot is fine and nothing was lost. Please try again in a minute."
            }
            None => "Something went wrong. Try again in a bit.",
        }
    };
    EmbedBuilder::new().color(ERROR_COLOR).description(text).build()
}

/// np's text: the track (linked when its page is known), the artist and album, and when a past listen was played.
/// Title link for `/np`: the resolved ListenBrainz track page first, else the listen's `origin_url`,
/// else ListenBrainz's search fallback.
fn np_track_url<'a>(art_url: Option<&'a str>, origin_url: Option<&'a str>) -> Option<&'a str> {
    match art_url {
        Some(u) if !u.starts_with("https://listenbrainz.org/search/") => Some(u),
        fallback => origin_url.or(fallback),
    }
}

/// Extracts a canonical recording MBID from a ListenBrainz track URL (`https://listenbrainz.org/track/{mbid}/`).
fn track_url_mbid(url: Option<&str>) -> Option<String> {
    let id = url?.strip_prefix("https://listenbrainz.org/track/")?.trim_end_matches('/');
    crate::names::uuid(&Value::String(id.to_owned()))
}

async fn mb_recording_links(lb: &crate::lb::Lb, recording_mbid: &str, release_mbid: Option<&str>) -> Result<Vec<crate::platforms::TrackLink>> {
    let mut release_links = Vec::new();
    let mut fetched_release = false;
    if let Some(rel) = release_mbid {
        fetched_release = true;
        if let Some(mb_rel) = lb.mb_release(rel).await? {
            release_links = crate::platforms::extract_recording_links(&mb_rel);
            // A 1-track release's streaming URLs are the track's own links; skip a second MB call.
            if crate::platforms::is_single_track_release(&mb_rel) && !release_links.is_empty() {
                return Ok(release_links);
            }
        }
    }
    let Some(mb_rec) = lb.mb_recording(recording_mbid).await? else {
        return Ok(release_links);
    };
    let rec_links = crate::platforms::extract_recording_links(&mb_rec);
    if !rec_links.is_empty() {
        return Ok(crate::platforms::combine_links(rec_links, release_links));
    }
    if !fetched_release
        && let Some(rel) = mb_first_release(&mb_rec)
        && let Some(mb_rel) = lb.mb_release(rel).await?
    {
        return Ok(crate::platforms::extract_recording_links(&mb_rel));
    }
    Ok(release_links)
}

fn caa_release_mbid(cover: Option<&str>) -> Option<&str> {
    let id = cover?.strip_prefix("https://coverartarchive.org/release/")?.split('/').next()?;
    uuid::Uuid::try_parse(id).ok().map(|_| id)
}

fn mb_first_release(recording: &Value) -> Option<&str> {
    recording["releases"]
        .as_array()?
        .iter()
        .filter_map(|r| {
            let id = r["id"].as_str().filter(|id| uuid::Uuid::try_parse(id).is_ok())?;
            Some((r["status"].as_str() != Some("Official"), id))
        })
        .min_by_key(|&(not_official, _)| not_official)
        .map(|(_, id)| id)
}

fn np_details(t: &crate::lb::TrackMetadata, recording: Option<&str>, played_at: Option<i64>) -> String {
    let mut out = String::new();
    if !t.credits.is_empty() {
        let names = t.credits.iter().take(3).map(|(n, _)| escape(&crate::draw::clip(n, 45))).collect::<Vec<_>>();
        out.push_str(&format!("\nWith **{}**", names.join("**, **")));
        if t.credits.len() > 3 { out.push_str(&format!(" +{}", t.credits.len() - 3)); }
    }
    let past = played_at.is_some();
    let has_ts = played_at.filter(|&at| at > 0);
    let mut parts = Vec::new();
    if let Some(at) = has_ts { parts.push(format!("Played <t:{at}:R>")); }
    if let Some(service) = t.service.as_deref() { parts.push(escape(&crate::draw::clip(service, 40))); }
    let time = |ms: i32| format!("{}:{:02}", ms / 60000, ms / 1000 % 60);
    if let Some(length) = t.length_ms {
        parts.push(match t.played_ms.filter(|&ms| past && ms >= 0 && ms < length) {
            Some(ms) if has_ts.is_some() => format!("{} of {}", time(ms), time(length)),
            Some(ms) => format!("Played {} of {}", time(ms), time(length)),
            None => time(length),
        });
    }
    if let Some(id) = recording { parts.push(format!("[MusicBrainz](https://musicbrainz.org/recording/{id})")); }
    if !parts.is_empty() { out.push_str(&format!("\n-# {}", parts.join(" · "))); }
    out
}

fn np_text(track: &str, artist: &str, album: Option<&str>, url: Option<&str>) -> String {
    let track = match url {
        Some(url) => format!("[{}]({url})", link_text(track)),
        None => escape(track),
    };
    let mut desc = format!("**{track}**\n**{}**", escape(artist));
    if let Some(album) = album {
        desc.push_str(&format!(" · *{}*", escape(album)));
    }
    desc
}

/// np's footer: artist, album and track plays, each shown only when its identity is unambiguous.
fn np_footer(plays: [Option<i32>; 3]) -> String {
    let parts: Vec<String> = plays.iter().zip(["artist", "album", "track"]).filter_map(|(n, what)| n.map(|n| count(n, &format!("{what} play")))).collect();
    if parts.is_empty() { "Plays unavailable: no unambiguous identity".into() } else { parts.join(" · ") }
}

/// `n` with thousands separators, as fmbot writes counts: 48211 → 48,211.
pub(crate) fn num(n: impl TryInto<i64>) -> String {
    let n: i64 = n.try_into().unwrap_or(i64::MAX);
    let digits = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// A count with its noun, grouped and in the right number: `count(1, "play")` = "1 play", 48211 → "48,211 plays".
pub(crate) fn count(n: impl TryInto<i64>, noun: &str) -> String {
    let n: i64 = n.try_into().unwrap_or(i64::MAX);
    format!("{} {noun}{}", num(n), if n == 1 { "" } else { "s" })
}

/// `count` with the number in bold, for a figure that leads a line.
pub(crate) fn bold_count(n: impl TryInto<i64>, noun: &str) -> String {
    let n: i64 = n.try_into().unwrap_or(i64::MAX);
    format!("**{}** {noun}{}", num(n), if n == 1 { "" } else { "s" })
}

/// Ephemeral confirmation card for `/remove` with Danger / Secondary buttons.
fn remove_confirm_card(owner: i64) -> Out {
    let embed = EmbedBuilder::new()
        .color(ERROR_COLOR)
        .title("Delete your account and data?")
        .description("This permanently removes your ListenBrainz link, stored listen history, crowns, and settings from this bot. Your ListenBrainz account itself is not affected.")
        .build();
    let confirm = Component::Button(Button {
        custom_id: Some(format!("rm:confirm:{owner}")),
        disabled: false,
        emoji: None,
        id: None,
        label: Some("Delete all my data".into()),
        sku_id: None,
        style: ButtonStyle::Danger,
        url: None,
    });
    let cancel = Component::Button(Button {
        custom_id: Some(format!("rm:cancel:{owner}")),
        disabled: false,
        emoji: None,
        id: None,
        label: Some("Cancel".into()),
        sku_id: None,
        style: ButtonStyle::Secondary,
        url: None,
    });
    Out {
        embed,
        components: vec![Component::ActionRow(ActionRow { components: vec![confirm, cancel], id: None })],
        below: Vec::new(),
        overflow: None,
        files: Vec::new(),
        reexport_owner: None,
    }
}

/// Parses `reexp:{u|f|c}:{owner}`.
fn parse_reexport_button(id: &str) -> Option<(&str, i64)> {
    let mut parts = id.strip_prefix("reexp:")?.split(':');
    let source = parts.next()?;
    if !matches!(source, "u" | "f" | "c") {
        return None;
    }
    let owner = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((source, owner))
}

/// Parses `upd:{prog|retry}:{owner}`.
fn parse_update_button(id: &str) -> Option<(&str, i64)> {
    let mut parts = id.strip_prefix("upd:")?.split(':');
    let action = parts.next()?;
    if !matches!(action, "prog" | "retry") {
        return None;
    }
    let owner = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((action, owner))
}

enum IndexNotify {
    Followup(String, Instant),
    Dm,
    Silent,
}

enum ReexportPlan {
    NeedsToken,
    AlreadyRunning(String),
    Ready {
        message: String,
        guard: Option<crate::ingest::BusyGuard>,
        notification: IndexNotification,
        mode: crate::ingest::IndexMode,
    },
}

/// Parses `rm:confirm:{owner}` or `rm:cancel:{owner}`.
/// Parses `{prefix}{confirm|cancel}:{owner}` for confirmation buttons (`rm:`, `rc:`).
fn parse_confirm_button<'a>(id: &'a str, prefix: &str) -> Option<(&'a str, i64)> {
    let mut parts = id.strip_prefix(prefix)?.split(':');
    let action = parts.next()?;
    if !matches!(action, "confirm" | "cancel") {
        return None;
    }
    let owner = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((action, owner))
}

/// Parses `cs:{toggle|min|seed|reset|back|run}:{owner}` for interactive crown panel buttons.
fn parse_crown_settings_button(id: &str) -> Option<(&str, i64)> {
    let mut parts = id.strip_prefix("cs:")?.split(':');
    let action = parts.next()?;
    if !matches!(action, "toggle" | "min" | "seed" | "reset" | "back" | "run") {
        return None;
    }
    let owner = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((action, owner))
}

/// Parses `priv:{owner}`.
fn parse_privacy_button(id: &str) -> Option<i64> {
    id.strip_prefix("priv:")?.parse().ok()
}

/// Parses `deltok:{owner}`.
fn parse_delete_token_button(id: &str) -> Option<i64> {
    id.strip_prefix("deltok:")?.parse().ok()
}

/// Parses `help:{owner}`.
fn parse_help_select(id: &str) -> Option<i64> {
    id.strip_prefix("help:")?.parse().ok()
}

impl Bot {
    /// Deletes the caller's stored ListenBrainz token without touching their account or listening history.
    async fn delete_stored_token(&self, user: &crate::db::User) -> Result<&'static str> {
        if !self.ingest.is_importing(user.id) {
            let had = self.db().clear_stored_token(user.id, false).await?;
            return Ok(if had {
                "Your saved ListenBrainz token has been deleted. Your listening history is untouched!"
            } else {
                "No ListenBrainz token is saved right now."
            });
        }
        // A full import is running: clear keep_token so the import (`run_index`) drops lb_token when it ends.
        let changed = self.db().clear_stored_token(user.id, true).await?;
        // Pairs with run_index removing progress before drop_unkept_token, closing the completion race.
        if !self.ingest.is_importing(user.id) {
            let had = self.db().clear_stored_token(user.id, false).await?;
            return Ok(if had || changed {
                "Your saved ListenBrainz token has been deleted. Your listening history is untouched!"
            } else {
                "No ListenBrainz token is saved right now."
            });
        }
        Ok(if changed {
            "A download is running. Your token will be deleted as soon as it finishes."
        } else if user.lb_token.is_some() {
            "A download is running. Your token is already set to be deleted when it finishes (if it fails, `/privacy` can remove it)."
        } else {
            "No ListenBrainz token is saved right now."
        })
    }

    /// Interactive `/privacy` card showing global WhoKnows visibility and saved-token controls.
    fn privacy_card(&self, owner: i64, hidden: bool, user: &crate::db::User, notice: Option<&str>) -> Out {
        let has_token = user.lb_token.is_some();
        let importing = self.ingest.is_importing(user.id);
        let (status, button_label) = if hidden {
            ("**Global leaderboards:** Hidden *(only you & your servers)*", "Show in global leaderboards")
        } else {
            ("**Global leaderboards:** Visible *(shown in `/gwk`)*", "Hide from global leaderboards")
        };
        let token_status = if has_token && user.keep_token {
            "**Saved token:** Saved & encrypted *(enables 1-click refreshes & ❤️/💔)*"
        } else if has_token && importing {
            "**Saved token:** Deleting after current download *(your account stays linked)*"
        } else if has_token {
            "**Saved token:** Saved temporarily for current download"
        } else {
            "**Saved token:** Not saved *(your account stays linked; save once for 1-click refreshes & ❤️/💔)*"
        };
        let mut desc = format!("{status}\n{token_status}");
        if let Some(note) = notice {
            desc.push_str(&format!("\n\n{note}"));
        }
        let embed = EmbedBuilder::new()
            .color(COLOR)
            .title("Privacy & Token Settings")
            .description(desc)
            .footer(EmbedFooterBuilder::new("Use /selfblock or /selfunblock for this server only"))
            .build();
        let mut buttons = vec![action_button(format!("priv:{owner}"), button_label, ButtonStyle::Secondary)];
        if has_token && (user.keep_token || !importing) {
            buttons.push(action_button(TOKEN_RENEW_BUTTON, "Update token", ButtonStyle::Secondary));
            buttons.push(action_button(format!("deltok:{owner}"), "Delete token", ButtonStyle::Danger));
        } else if !has_token {
            buttons.push(get_token_button());
            buttons.push(action_button(TOKEN_BUTTON, "Save token", ButtonStyle::Primary));
        }
        Out::with_row(embed, Component::ActionRow(ActionRow { components: buttons, id: None }))
    }

    /// Interactive `/help` card with clickable slash command mentions and a category selector.
    fn help_card(&self, owner: i64, category: Option<&str>) -> Out {
        let cat = category.unwrap_or("overview");
        let m = |name: &str| self.cmd_mention(name);
        let (title, desc, footer_text) = match cat {
            "stats" => (
                "Now Playing & Stats",
                format!(
                    "{} · {} · {}: now playing, recent tracks & profile\n\
                     {} · {} · {} · {}: top lists · {}: search your library\n\
                     {} · {} · {}: artist / album / track info · {}: album art\n\
                     {} · {} · {}: tracks and albums by artist or album\n\
                     {} · {} · {} · {}: play counts",
                    m("np"), m("recent"), m("profile"),
                    m("top artists"), m("top albums"), m("top tracks"), m("top collaborations"), m("search"),
                    m("artist"), m("album"), m("track"), m("cover"),
                    m("artisttracks"), m("artistalbums"), m("albumtracks"),
                    m("plays total"), m("plays track"), m("plays artist"), m("plays album"),
                ),
                "Most commands accept @user in servers · Right-click any member → Apps for quick actions",
            ),
            "social" => (
                "WhoKnows, Crowns & Server",
                format!(
                    "{} · {} · {}: server WhoKnows (`Artist - Name`)\n\
                     {} · {} · {}: global WhoKnows across the bot\n\
                     {} · {}: server artist crowns & leaderboard\n\
                     {} · {} · {} · {}: server leaderboards\n\
                     {} · {}: server iceberg & awards\n\
                     {} · {}: compare libraries & find neighbors by artists, genres and countries\n\
                     {} · {}: hourly featured album & history",
                    m("wk"), m("wkalbum"), m("wktrack"),
                    m("gwk"), m("gwkalbum"), m("gwktrack"),
                    m("crowns"), m("crownleaderboard"),
                    m("server artists"), m("server albums"), m("server tracks"), m("server members"),
                    m("server iceberg"), m("server awards"),
                    m("taste"), m("affinity"),
                    m("featured"), m("featuredlog"),
                ),
                "Pick another category below for more commands",
            ),
            "history" => (
                "History, Charts & Fun",
                format!(
                    "{} · {} · {} · {} · {}: overview, busiest days, streaks & longest breaks\n\
                     {} · {} · {}: recent discoveries, first & last listen\n\
                     {} · {} · {}: play count pace & nth listen milestone\n\
                     {} · {} · {} · {}: year summary, recap, receipt & iceberg\n\
                     {} · {} · {} · {} · {}: overdue, comebacks, movers, on this day & obsessions\n\
                     {} · {} · {} · {} · {} · {} · {} · {}: growth, decades, clock, listening time, sources, hidden gems, obscurity & unlinked\n\
                     {} · {} · {} · {} · {}: persona, sessions, loyalty, roast & roulette\n\
                     {} · {} · {}: loved/hated tracks, pins & discovery (fresh, map, recs, playlists, radio, color, YIM, trending, listeners, genres, eras)\n\
                     {} · {} · {}: image charts (with Edit button)",
                    m("overview"), m("topdays"), m("streak"), m("streaks"), m("gaps"),
                    m("discoveries"), m("discoverydate"), m("lastlistened"),
                    m("pace"), m("artistpace"), m("milestone"),
                    m("year"), m("recap"), m("receipt"), m("iceberg"),
                    m("overdue"), m("comebacks"), m("movers"), m("onthisday"), m("obsessions"),
                    m("growth"), m("decades"), m("clock"), m("listeningtime"), m("sources"), m("hidden"), m("obscurity"), m("unlinked"),
                    m("persona"), m("sessions"), m("loyalty"), m("roast"), m("roulette"),
                    m("feedback"), m("pins"), m("explore fresh"),
                    m("chart albums"), m("chart artists"), m("chart tracks"),
                ),
                "Pick another category below for more commands",
            ),
            "settings" => (
                "Account & Server Settings",
                format!(
                    "{}: connect your ListenBrainz account\n\
                     {}: sync latest listens · {}: set your time zone\n\
                     {}: global visibility & saved token · {} / {}: server visibility\n\
                     {}: delete your account and data\n\
                     {} · {} · {} · {} · {} · {} · {}: server settings (Manage Server)",
                    m("login"),
                    m("update"), m("timezone"),
                    m("privacy"), m("selfblock"), m("selfunblock"),
                    m("remove"),
                    m("admin block"), m("admin unblock"), m("admin crownsettings"), m("admin crownseeder"), m("admin resetcrowns"), m("admin prefix"), m("admin refreshmembers"),
                ),
                "Pick another category below for more commands",
            ),
            _ => (
                "Commands",
                format!(
                    "{} — connect your ListenBrainz account\n\
                     {} · {} · {} — now playing, recent tracks & profile\n\
                     {} · {} · {} — top lists, WhoKnows & global WhoKnows\n\
                     {} · {} · {} — image charts, yearly summary & persona\n\
                     {} · {} — server leaderboards & awards\n\
                     {} · {} · {} — sync, privacy & account deletion",
                    m("login"),
                    m("np"), m("recent"), m("profile"),
                    m("top artists"), m("wk"), m("gwk"),
                    m("chart albums"), m("year"), m("persona"),
                    m("server artists"), m("server awards"),
                    m("update"), m("privacy"), m("remove"),
                ),
                "Text shortcuts also work (e.g. ,np, ,w, ,ta, ,c 4x4 month)",
            ),
        };
        let options = [
            ("overview", "Overview", "Quick-start highlights"),
            ("stats", "Now Playing & Stats", "np, recent, profile, top, artist/album/track, plays"),
            ("social", "WhoKnows, Crowns & Server", "wk, gwk, crowns, server leaderboards, taste"),
            ("history", "History, Charts & Fun", "overview, streaks, charts, persona, roast, roulette"),
            ("settings", "Account & Server Settings", "login, update, timezone, privacy, remove, admin"),
        ]
        .into_iter()
        .map(|(value, label, description)| SelectMenuOption {
            default: value == cat,
            description: Some(description.into()),
            emoji: None,
            label: label.into(),
            value: value.into(),
        })
        .collect();
        let menu = Component::SelectMenu(SelectMenu {
            channel_types: None,
            custom_id: format!("help:{owner}"),
            default_values: None,
            disabled: false,
            id: None,
            kind: SelectMenuType::Text,
            max_values: Some(1),
            min_values: Some(1),
            options: Some(options),
            placeholder: Some("Browse command categories…".into()),
            required: None,
        });
        let embed = EmbedBuilder::new()
            .color(COLOR)
            .title(title)
            .description(desc)
            .footer(EmbedFooterBuilder::new(footer_text))
            .build();
        Out {
            embed,
            components: vec![Component::ActionRow(ActionRow { components: vec![menu], id: None })],
            below: Vec::new(),
            overflow: None,
            files: Vec::new(),
            reexport_owner: None,
        }
    }
}

/// Updates an existing `,np` message's Components V2 payload in place after the card owner toggles Love/Hate:
/// updates the `❤️`/`💔` badge on the track line inside the `Container` and the active button style below it,
/// while preserving any sibling link button and returning whether an Overflow Menu (`Component::Unknown(25)`)
/// was stripped so the caller can re-inject it via `card::send_with_overflow`.
fn update_np_card_feedback(components: &mut [Component], owner: i64, recording: &str, new_score: i8) -> bool {
    let badge = match new_score {
        1 => " ❤️",
        -1 => " 💔",
        _ => "",
    };
    if let Some(Component::Container(container)) = components.first_mut() {
        let mut updated_badge = false;
        let patch_text = |td: &mut TextDisplay, done: &mut bool| {
            if *done {
                return;
            }
            let mut lines: Vec<String> = td.content.lines().map(str::to_owned).collect();
            if let Some(line) = lines.iter_mut().find(|l| !l.starts_with("-# ") && !l.trim().is_empty()) {
                let stripped = line.strip_suffix(" ❤️").or_else(|| line.strip_suffix(" 💔")).unwrap_or(line.as_str());
                *line = format!("{stripped}{badge}");
                td.content = lines.join("\n");
                *done = true;
            }
        };
        for child in &mut container.components {
            match child {
                Component::Section(sec) => {
                    for td in &mut sec.components {
                        if let Component::TextDisplay(t) = td {
                            patch_text(t, &mut updated_badge);
                        }
                    }
                }
                Component::TextDisplay(t) => patch_text(t, &mut updated_badge),
                _ => {}
            }
            if updated_badge {
                break;
            }
        }
    }
    let active = (new_score != 0).then_some(i16::from(new_score));
    let mut had_overflow = false;
    if let Some(Component::ActionRow(row)) = components.iter_mut().skip(1).find(|c| {
        matches!(
            c,
            Component::ActionRow(r) if r.components.iter().any(|b| matches!(b, Component::Button(btn) if btn.custom_id.as_deref().is_some_and(|id| id.starts_with("npfb:"))))
        )
    }) {
        let mut next = crate::social::np_feedback_buttons(owner, recording, active);
        for existing in row.components.drain(..) {
            match existing {
                Component::Button(ref btn) if btn.custom_id.as_deref().is_some_and(|id| id.starts_with("npfb:")) => {}
                Component::Unknown(crate::card::OVERFLOW_MENU_TYPE) => {
                    had_overflow = true;
                }
                Component::Unknown(_) => {}
                other => next.push(other),
            }
        }
        row.components = next;
    }
    had_overflow
}

#[cfg(test)]
pub(crate) mod tests {
    #[cfg(feature = "db-tests")]
    use std::time::Duration;

    use super::*;

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn slash_reply_uses_one_callback_when_quick_and_defers_when_slow() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        // Each case: whether the card is late, and the requests Discord must see (path, interaction response type).
        for (late, expected) in [
            (false, vec![("POST /api/v10/interactions/7/tok/callback", Some(4))]),
            (true, vec![("POST /api/v10/interactions/7/tok/callback", Some(5)), ("PATCH /api/v10/webhooks/1/tok/messages/@original", None)]),
        ] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
            let address = listener.local_addr()?.to_string();
            let mut bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{address}"), String::new()));
            bot.http = Arc::new(Client::builder().proxy(address, true).ratelimiter(None).build());
            let server = tokio::spawn(async move {
                let mut seen = Vec::new();
                for _ in 0..expected.len() {
                    let (mut socket, _) = listener.accept().await?;
                    let mut request = Vec::new();
                    let mut buf = [0; 4096];
                    // Read the headers and the whole body before answering.
                    loop {
                        let n = socket.read(&mut buf).await?;
                        request.extend_from_slice(&buf[..n]);
                        let text = String::from_utf8_lossy(&request);
                        if let Some((head, body)) = text.split_once("\r\n\r\n") {
                            let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length: ").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
                            if body.len() >= len {
                                break;
                            }
                        }
                        anyhow::ensure!(n > 0, "connection closed mid-request");
                    }
                    let text = String::from_utf8_lossy(&request).into_owned();
                    socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}").await?;
                    seen.push(text);
                }
                anyhow::Ok((seen, expected))
            });
            let run = async move {
                if late {
                    tokio::time::sleep(DIRECT_WAIT + Duration::from_millis(200)).await;
                }
                Ok(Out::from(reply("card")))
            };
            bot.respond(Id::new(7), "tok", true, Instant::now(), run).await?;
            let (seen, expected) = tokio::time::timeout(Duration::from_secs(5), server).await???;
            for (request, (path, kind)) in seen.iter().zip(&expected) {
                assert!(request.starts_with(path), "expected {path}, got {}", request.lines().next().unwrap_or_default());
                let body: Value = serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1)?;
                if let Some(kind) = kind {
                    assert_eq!(body["type"], *kind, "{body}");
                    // Ephemeral must survive both paths: a private card must never be posted publicly.
                    let flags = body["data"]["flags"].as_u64().unwrap_or(0);
                    assert!(flags & MessageFlags::EPHEMERAL.bits() != 0, "not ephemeral: {body}");
                    if *kind == 4 {
                        assert!(flags & V2.bits() != 0, "card without Components V2: {body}");
                        assert_eq!(body["data"]["allowed_mentions"], serde_json::json!({"parse": []}), "a card could ping: {body}");
                    }
                }
            }
        }
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn update_during_login_keeps_the_original_notification() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?.to_string();
        let lb = crate::lb::Lb::with_base(&format!("http://{address}"), String::new());
        let mut bot = crate::meta::tests::bot(db.clone(), lb);
        bot.http = Arc::new(Client::builder().proxy(address, true).ratelimiter(None).build());
        let (release, mut released) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            for (path, status, body) in [
                ("GET /1/validate-token ", "200 OK", r#"{"valid":true,"user_name":"login-notification"}"#),
                ("GET /1/export/list ", "401 Unauthorized", r#"{"error":"export unavailable"}"#),
                ("POST /api/v10/webhooks/1/login-token?with_components=true ", "200 OK", "{}"),
            ] {
                if path.contains("export/list") { (&mut released).await?; }
                let (mut socket, _) = listener.accept().await?;
                let mut request = [0; 4096];
                let n = socket.read(&mut request).await?;
                assert!(request[..n].starts_with(path.as_bytes()), "unexpected request: {}", String::from_utf8_lossy(&request[..n]));
                let response = format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n{body}", body.len());
                socket.write_all(response.as_bytes()).await?;
            }
            assert!(tokio::time::timeout(Duration::from_millis(100), listener.accept()).await.is_err(), "duplicate notification request");
            anyhow::Ok(())
        });
        let ctx = Ctx { received: Instant::now(), discord_id: 9142, guild: None, name: "Login caller".into() };
        let guard = bot.ingest.claim(db.1.id(ctx.discord_id)).unwrap();
        let out = bot.login(&ctx, "token", false, false, "login-token", guard).await?;
        assert!(out.embed.description.unwrap().contains("Connected as"));
        assert_eq!(out.components.len(), 1, "login reply includes Check progress button");
        let user = db.user_by_discord(ctx.discord_id).await?.unwrap();
        for _ in 0..3 {
            let out = bot.update_cmd(&ctx, &user, UpdateKind::Normal).await?.embed;
            assert!(out.description.unwrap().contains("We'll message you"));
        }
        release.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(5), server).await???;
        assert!(bot.index_notifications.lock().unwrap().is_empty());
        db.delete_user(user.id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn update_import_notifies_the_caller_on_success_and_failure() -> Result<()> {
        use std::io::Write;
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        for (success, already_running, delivery_allowed) in [(true, false, true), (false, false, true), (true, true, true), (false, true, true), (true, false, false)] {
            let id = db.upsert_user(9140, "update-notification", "token").await?;
            db.set_export_id(id, Some(42)).await?;
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
            let address = listener.local_addr()?.to_string();
            let lb = crate::lb::Lb::with_base(&format!("http://{address}"), String::new());
            let mut bot = crate::meta::tests::bot(db.clone(), lb);
            bot.http = Arc::new(Client::builder().proxy(address, true).ratelimiter(None).build());
            let (release, released) = tokio::sync::oneshot::channel();
            let server = tokio::spawn(async move {
                released.await?;
                let status = if success { "completed" } else { "failed" };
                let mut replies = vec![("GET /1/export/42 ", "application/json",
                    format!(r#"{{"export_id":42,"status":"{status}"}}"#).into_bytes())];
                if success {
                    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
                    zip.start_file("listens/2024/1.jsonl", zip::write::SimpleFileOptions::default())?;
                    writeln!(zip, r#"{{"listened_at":100,"track_metadata":{{"artist_name":"A","track_name":"T"}}}}"#)?;
                    replies.extend([
                        ("GET /1/export/42/download ", "application/zip", zip.finish()?.into_inner()),
                        ("GET /1/user/update-notification/listen-count ", "application/json", br#"{"payload":{"count":1}}"#.to_vec()),
                        ("GET /1/user/update-notification/listens?count=1000&min_ts=99 ", "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                        ("GET /1/user/update-notification/listen-count ", "application/json", br#"{"payload":{"count":1}}"#.to_vec()),
                    ]);
                }
                replies.extend([
                    ("POST /api/v10/users/@me/channels ", "application/json", br#"{"id":"9141","type":1}"#.to_vec()),
                    ("POST /api/v10/channels/9141/messages ", "application/json", b"{}".to_vec()),
                ]);
                for (path, mime, body) in replies {
                    let (mut socket, _) = listener.accept().await?;
                    let mut request = Vec::new();
                    loop {
                        let mut buffer = [0; 4096];
                        let n = socket.read(&mut buffer).await?;
                        anyhow::ensure!(n > 0, "request closed early");
                        request.extend_from_slice(&buffer[..n]);
                        if let Some(end) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                            let headers = String::from_utf8_lossy(&request[..end]);
                            let length = headers.lines().find_map(|line| line.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                            if request.len() >= end + 4 + length { break; }
                        }
                    }
                    let request = String::from_utf8_lossy(&request);
                    assert!(request.starts_with(path), "unexpected request: {request}");
                    if path.contains("users/@me") {
                        assert!(request.contains(r#""recipient_id":"9140""#));
                    } else if path.contains("/messages") {
                        assert!(request.contains(if success { "All done!" } else { "Couldn't finish downloading" }));
                    }
                    let status = if !delivery_allowed && path.contains("/messages") { "403 Forbidden" } else { "200 OK" };
                    let header = format!("HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n", body.len());
                    socket.write_all(header.as_bytes()).await?;
                    socket.write_all(&body).await?;
                }
                assert!(tokio::time::timeout(Duration::from_millis(100), listener.accept()).await.is_err(), "duplicate notification request");
                anyhow::Ok(())
            });
            let ctx = Ctx { received: Instant::now(), discord_id: 9140, guild: None, name: "Update caller".into() };
            let user = db.user(id).await?;
            let existing = already_running.then(|| bot.ingest.claim(user.discord_hash).unwrap());
            let out = bot.update_cmd(&ctx, &user, UpdateKind::Normal).await?.embed;
            assert!(out.description.unwrap().contains("get a DM"));
            for _ in 0..3 {
                let out = bot.update_cmd(&ctx, &db.user(id).await?, UpdateKind::Normal).await?.embed;
                assert!(out.description.unwrap().contains("We'll message you"));
            }
            release.send(()).unwrap();
            let running = existing.map(|guard| {
                let ingest = bot.ingest.clone();
                tokio::spawn(async move { ingest.index_now(id, Some(9140), guard).await })
            });
            tokio::time::timeout(std::time::Duration::from_secs(5), server).await???;
            if let Some(running) = running {
                assert_eq!(running.await?.is_ok(), success);
            }
            let user = db.user(id).await?;
            assert_eq!(user.indexed, success);
            assert_eq!(user.lb_token.is_none(), success);
            assert!(bot.index_notifications.lock().unwrap().is_empty());
            db.delete_user(id).await?;
        }
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn mapped_current_listen_does_not_hide_unresolved_legacy_counts() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(9012, "legacy-counts-regression", "token").await?;
        let entry = db.intern(&[crate::lb::Listen { listened_at: 100.0, recording_msid: None,
            track_metadata: crate::lb::TrackMetadata { artist_name: "Legacy Count Artist".into(),
                track_name: "Legacy song".into(), ..Default::default() } }]).await?[0];
        let plays = (0..10).map(|i| crate::history::Entry { ts: entry.ts + 600 * i, ..entry }).collect();
        db.store(id, plays, true).await?;
        let artist = db.find(Kind::Artist, "Legacy Count Artist", None).await?.unwrap().0;
        assert_eq!(db.plays(Kind::Artist, artist, id, false).await?, 10);
        assert_eq!(db.find_mapped(Kind::Artist, "No Such Legacy Artist", None, &Value::Null).await?, IdentityMatch::Missing);
        const NOW: &str = r#"{"payload":{"listens":[{"track_metadata":{
            "artist_name":"Legacy Count Artist","track_name":"Legacy song",
            "mbid_mapping":{"artist_mbids":["5da64f24-f9a1-4800-aaee-000000000112"]}
        }}]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 10, NOW)]).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let user = db.user(id).await?;
        let ctx = Ctx { received: Instant::now(), discord_id: 9012, guild: None, name: "Legacy".into() };
        let out = bot.wk_cmd(&ctx, &user, Kind::Artist, true, None).await?;
        let text = out.embed.description.unwrap();
        assert!(text.contains("cannot be verified"), "{text}");
        assert!(!text.contains("No one"), "{text}");
        assert_eq!(server.await?.len(), 1);
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn playing_now_resolves_multi_recording_tracks_and_ambiguous_namesakes() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id();

        // 1) One artist with two recording MBIDs of the same song: playing-now (no mbid_mapping)
        // resolves straight to the shared track in /gwktrack and /np without a lookup call.
        let u1 = db.upsert_user(9_990_021_000 + i64::from(tag), &format!("pn-u1-{tag}"), "tok").await?;
        let u2 = db.upsert_user(9_990_021_500 + i64::from(tag), &format!("pn-u2-{tag}"), "tok").await?;
        let artist = format!("Floyd Single {tag}");
        let track = format!("Numb Test {tag}");
        let artist_mbid = format!("83d91898-1111-4000-8000-{tag:012x}");
        let rec_a = format!("9ffabbe4-1111-4000-8000-{tag:012x}");
        let rec_b = format!("d3528f95-1111-4000-8000-{tag:012x}");
        let mk = |ts: f64, a: &str, t: &str, am: &str, rm: &str| crate::lb::Listen {
            listened_at: ts,
            recording_msid: Some(format!("msid-{ts}-{rm}")),
            track_metadata: crate::lb::TrackMetadata {
                artist_name: a.into(),
                track_name: t.into(),
                release_name: Some("The Wall".into()),
                artist_mbid: Some(am.into()),
                recording_mbid: Some(rm.into()),
                ..Default::default()
            },
        };
        let e1 = db.intern(&[mk(100.0, &artist, &track, &artist_mbid, &rec_a)]).await?;
        let e2 = db.intern(&[mk(200.0, &artist, &track, &artist_mbid, &rec_b)]).await?;
        db.store(u1, vec![e1[0]], true).await?;
        db.store(u2, vec![e2[0]], true).await?;
        db.finish_index(u1).await?;
        db.finish_index(u2).await?;

        let make_server = |playing: String, lookup: String| async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let seen = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
            let seen_bg = seen.clone();
            let handle = tokio::spawn(async move {
                while let Ok((mut sock, _)) = listener.accept().await {
                    let mut buf = vec![0u8; 4096];
                    let Ok(n) = sock.read(&mut buf).await else { continue };
                    let path = String::from_utf8_lossy(&buf[..n]).split_whitespace().nth(1).unwrap_or("").to_owned();
                    seen_bg.lock().unwrap().push(path.clone());
                    let body = if path.contains("/playing-now") {
                        playing.as_str()
                    } else if path.contains("/metadata/lookup/") {
                        lookup.as_str()
                    } else if path.contains("/listens") {
                        r#"{"payload":{"listens":[]}}"#
                    } else {
                        "{}"
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 20\r\nx-ratelimit-reset-in: 1\r\n\
                         content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                }
            });
            (addr, seen, handle)
        };

        let playing_now = format!(
            r#"{{"payload":{{"listens":[{{"playing_now":true,"track_metadata":{{"artist_name":"{artist}","track_name":"{track}","release_name":"The Wall"}}}}]}}}}"#
        );
        let (addr, _seen, srv) = make_server(playing_now.clone(), "{}".into()).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into()));
        let user1 = db.user(u1).await?;
        let ctx = Ctx { received: Instant::now(), discord_id: 9_990_021_000 + i64::from(tag), guild: None, name: "Zoltron".into() };
        let gwk = bot.wk_cmd(&ctx, &user1, Kind::Track, true, None).await?;
        let desc = gwk.embed.description.unwrap();
        assert!(desc.contains(&format!("pn-u1-{tag}")), "{desc}");
        assert!(desc.contains(&format!("pn-u2-{tag}")), "{desc}");
        let np = bot.np(&ctx, &user1, None, None).await?;
        let footer = np.embed.footer.unwrap().text;
        assert!(footer.contains("1 track play"), "np footer should include track plays: {footer}");
        srv.abort();

        // 2) True namesake artists sharing a name and track title: playing-now without mbid_mapping
        // resolves via /1/metadata/lookup in both /gwktrack and /np, and player-supplied MBIDs resolve directly.
        let ns_artist = format!("True Namesakes {tag}");
        let ns_track = format!("Shared Song {tag}");
        let am1 = format!("11111111-2222-4000-8000-{tag:012x}");
        let am2 = format!("22222222-2222-4000-8000-{tag:012x}");
        let rm1 = format!("33333333-2222-4000-8000-{tag:012x}");
        let rm2 = format!("44444444-2222-4000-8000-{tag:012x}");
        let n1 = db.intern(&[mk(300.0, &ns_artist, &ns_track, &am1, &rm1)]).await?;
        let n2 = db.intern(&[mk(400.0, &ns_artist, &ns_track, &am2, &rm2)]).await?;
        db.append_listens(u1, vec![n1[0]]).await?;
        db.append_listens(u2, vec![n2[0]]).await?;

        let ns_playing = format!(
            r#"{{"payload":{{"listens":[{{"playing_now":true,"track_metadata":{{"artist_name":"{ns_artist}","track_name":"{ns_track}","release_name":"The Wall"}}}}]}}}}"#
        );
        let lookup_body = format!(
            r#"{{"artist_credit_name":"{ns_artist}","artist_mbids":["{am2}"],"recording_mbid":"{rm2}","recording_name":"{ns_track}"}}"#
        );
        let (addr, seen, srv) = make_server(ns_playing, lookup_body).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into()));
        let user1 = db.user(u1).await?;
        let user2 = db.user(u2).await?;
        let gwk_ns = bot.wk_cmd(&ctx, &user1, Kind::Track, true, None).await?;
        let desc = gwk_ns.embed.description.unwrap();
        assert!(desc.contains(&format!("pn-u2-{tag}")), "lookup should select namesake #2: {desc}");
        assert!(!desc.contains(&format!("pn-u1-{tag}")), "namesake #1 must stay isolated: {desc}");
        assert!(seen.lock().unwrap().iter().any(|p| p.contains("/metadata/lookup/")), "expected lookup for unmapped namesake");

        seen.lock().unwrap().clear();
        let ctx2 = Ctx { received: Instant::now(), discord_id: 9_990_021_500 + i64::from(tag), guild: None, name: "User2".into() };
        let np_ns = bot.np(&ctx2, &user2, None, None).await?;
        let np_footer = np_ns.embed.footer.unwrap().text;
        assert!(np_footer.contains("1 artist play"), "np should resolve namesake artist via lookup: {np_footer}");
        assert!(np_footer.contains("1 track play"), "np should resolve namesake track via lookup: {np_footer}");
        assert!(seen.lock().unwrap().iter().any(|p| p.contains("/metadata/lookup/")), "expected np lookup for unmapped namesake");
        srv.abort();

        // Player-supplied additional_info MBIDs resolve directly without a lookup request.
        let tagged_playing = format!(
            r#"{{"payload":{{"listens":[{{"playing_now":true,"track_metadata":{{"artist_name":"{ns_artist}","track_name":"{ns_track}","additional_info":{{"artist_names":["{ns_artist}"],"artist_mbids":["{am1}"],"recording_mbid":"{rm1}"}}}}}}]}}}}"#
        );
        let (addr, seen, srv) = make_server(tagged_playing, "{}".into()).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into()));
        let gwk_tagged = bot.wk_cmd(&ctx, &user1, Kind::Track, true, None).await?;
        let desc = gwk_tagged.embed.description.unwrap();
        assert!(desc.contains(&format!("pn-u1-{tag}")), "tagged playing-now should select namesake #1: {desc}");
        assert!(!desc.contains(&format!("pn-u2-{tag}")), "namesake #2 must stay isolated: {desc}");
        assert!(!seen.lock().unwrap().iter().any(|p| p.contains("/metadata/lookup/")), "tagged playing-now must not need lookup");
        srv.abort();

        // 3) Unambiguous artist stored without MBIDs still resolves on playing-now even when the player sends file tags.
        let legacy_artist = format!("Unmapped File Tags {tag}");
        let legacy_track = format!("Tagged Song {tag}");
        let legacy_entry = db.intern(&[crate::lb::Listen {
            listened_at: 500.0,
            recording_msid: Some(format!("msid-legacy-{tag}")),
            track_metadata: crate::lb::TrackMetadata {
                artist_name: legacy_artist.clone(),
                track_name: legacy_track.clone(),
                ..Default::default()
            },
        }]).await?;
        db.append_listens(u1, vec![legacy_entry[0]]).await?;
        let tagged_legacy = format!(
            r#"{{"payload":{{"listens":[{{"playing_now":true,"track_metadata":{{"artist_name":"{legacy_artist}","track_name":"{legacy_track}","additional_info":{{"artist_names":["{legacy_artist}"],"artist_mbids":["55555555-2222-4000-8000-{tag:012x}"],"recording_mbid":"66666666-2222-4000-8000-{tag:012x}"}}}}}}]}}}}"#
        );
        let (addr, _seen, srv) = make_server(tagged_legacy, "{}".into()).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into()));
        let user1 = db.user(u1).await?;
        let gwk_legacy = bot.wk_cmd(&ctx, &user1, Kind::Artist, true, None).await?;
        assert!(gwk_legacy.embed.description.unwrap().contains(&format!("pn-u1-{tag}")));
        let np_legacy = bot.np(&ctx, &user1, None, None).await?;
        let legacy_footer = np_legacy.embed.footer.unwrap().text;
        assert!(legacy_footer.contains("1 artist play"), "{legacy_footer}");
        assert!(legacy_footer.contains("1 track play"), "{legacy_footer}");
        srv.abort();

        db.delete_user(u1).await?;
        db.delete_user(u2).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn artistpace_prefers_the_complete_numeric_artist_name() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, std::sync::Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(409, "numeric-artist-pace", "token").await?;
        let listens = [crate::lb::Listen { listened_at: (crate::hist::now() - 100) as f64, recording_msid: None,
            track_metadata: crate::lb::TrackMetadata { artist_name: "50 Cent".into(), track_name: "Pace probe".into(), ..Default::default() } }];
        db.store(id, db.intern(&listens).await?, true).await?;
        let user = db.user(id).await?;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        let ctx = Ctx { received: std::time::Instant::now(), discord_id: 409, guild: None, name: "Test".into() };
        for arg in ["50 Cent", "0 50 Cent", "1000 50 Cent"] {
            let out = bot.hist(&ctx, &user, Hc::ArtistPace, Kind::Artist, arg).await?;
            assert_eq!(out.embed.title.as_deref(), Some("50 Cent"));
            assert_eq!(out.embed.author.as_ref().map(|a| a.name.as_str()), Some("Artist pace"));
        }
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn small_filtered_chart_does_not_fetch_a_second_metadata_batch() -> Result<()> {
        use crate::lb::{Listen, TrackMetadata};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let ctx = Ctx { received: Instant::now(), discord_id: 376, guild: None, name: "Filtered chart".into() };
        let id = db.upsert_user(ctx.discord_id, "filtered-chart-test", "token").await?;
        let listens: Vec<_> = (0..60).map(|i| Listen {
            listened_at: 100.0 + f64::from(i), recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: "Filtered Chart Test".into(), track_name: format!("Track {i}"),
                release_name: Some(format!("Album {i}")), ..Default::default()
            },
        }).collect();
        db.store(id, db.intern(&listens).await?, true).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            let (mut first, _) = listener.accept().await?;
            let mut request = [0; 1024];
            let n = first.read(&mut request).await?;
            assert!(request[..n].starts_with(b"POST /1/metadata/lookup/ "));
            let extra = tokio::time::timeout(Duration::from_millis(250), listener.accept()).await.is_ok();
            let body = serde_json::json!((0..50).map(|index| serde_json::json!({"index": index})).collect::<Vec<_>>()).to_string();
            first.write_all(format!("HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 20\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).await?;
            anyhow::Ok(extra)
        });
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let (chart, _) = crate::chart::parse(Kind::Album, "3x3 alltime ns");
        let out = bot.chart(&ctx, &chart).await;
        db.delete_user(id).await?;
        assert_eq!(out?.files.len(), 1);
        assert!(!tokio::time::timeout(Duration::from_secs(1), server).await???, "an extra batch was sent before the first returned");
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn filtered_chart_renders_when_only_rank_201_matches() -> Result<()> {
        use crate::lb::{Listen, TrackMetadata};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let ctx = Ctx { received: Instant::now(), discord_id: 92376, guild: None, name: "Deep chart".into() };
        let id = db.upsert_user(ctx.discord_id, "deep-chart-test", "token").await?;
        // Two plays for every album except the last, independent of database ID order.
        let listens: Vec<_> = (0..401).map(|i| Listen {
            listened_at: 100.0 + 240.0 * f64::from(i), recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: "D201".into(), track_name: format!("T{i}"),
                release_name: Some(format!("A{}", i / 2)), ..Default::default()
            },
        }).collect();
        db.store(id, db.intern(&listens).await?, true).await?;
        let misses = serde_json::json!((0..50).map(|index| serde_json::json!({"index":index})).collect::<Vec<_>>()).to_string();
        let mut responses = vec![(200, 20, misses.leak() as &str); 4];
        responses.push((200, 20, r#"[{"index":0,"artist_mbids":["artist"],"release_name":"A200","release_group_mbid":"last"}]"#));
        responses.push((200, 20, r#"{"last":{"release_group":{"date":"2020-03-01"}}}"#));
        let (addr, server) = crate::lb::tests::fake_lb(responses.leak()).await;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        bot.chart_cache.fallback_covers.insert("it:d201:a200".into(), None);
        let (chart, _) = crate::chart::parse(Kind::Album, "1x1 alltime r:2020");
        let out = bot.chart(&ctx, &chart).await;
        db.delete_user(id).await?;
        let out = out?;
        let requests = tokio::time::timeout(Duration::from_secs(1), server).await;
        assert_eq!(out.files.len(), 1, "{:?} {requests:?}", out.embed.description);
        assert_eq!(requests??.len(), 6);
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn empty_weekly_chart_waits_for_the_current_refresh() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let ctx = Ctx { received: Instant::now(), discord_id: 397, guild: None, name: "Weekly chart".into() };
        let id = db.upsert_user(ctx.discord_id, "weekly-chart", "token").await?;
        db.finish_index(id).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let listens = serde_json::json!({"payload":{"listens":[{
            "listened_at": crate::hist::now() - 60,
            "track_metadata": {"artist_name":"Weekly Chart Test","track_name":"Fresh Track"}
        }]}}).to_string();
        let server = tokio::spawn(async move {
            for (path, body) in [("GET /1/user/weekly-chart/listens?", listens.as_str()), ("POST /1/metadata/lookup/ ", r#"[{"index":0}]"#)] {
                let (mut socket, _) = listener.accept().await?;
                let mut request = [0; 4096];
                let size = socket.read(&mut request).await?;
                assert!(request[..size].starts_with(path.as_bytes()));
                if path.starts_with("GET") {
                    tokio::time::sleep(Duration::from_millis(150)).await;
                }
                let response = format!("HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 20\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                socket.write_all(response.as_bytes()).await?;
            }
            anyhow::Ok(())
        });
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let (chart, _) = crate::chart::parse(Kind::Track, "2x2 weekly");
        let out = tokio::time::timeout(Duration::from_secs(5), bot.chart(&ctx, &chart)).await;
        db.delete_user(id).await?;
        let out = out??;
        assert_eq!(out.files.len(), 1);
        assert!(out.embed.footer.unwrap().text.contains("showing 1 of 4"));
        tokio::time::timeout(Duration::from_secs(1), server).await???;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn chart_labels_saved_history_when_refresh_is_pending() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use crate::lb::{Listen, TrackMetadata};

        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let ctx = Ctx { received: Instant::now(), discord_id: 91377, guild: None, name: "Saved chart".into() };
        let id = db.upsert_user(ctx.discord_id, "saved-chart", "token").await?;
        let entries = db.intern(&[Listen {
            listened_at: 100.0,
            recording_msid: None,
            track_metadata: TrackMetadata { artist_name: "Saved".into(), track_name: "Track".into(), ..Default::default() },
        }]).await?;
        db.store(id, entries, true).await?;
        db.finish_index(id).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let (unblock, wait) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let mut refresh = None;
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().await?;
                let mut request = [0; 2048];
                let n = socket.read(&mut request).await?;
                if request[..n].starts_with(b"GET /1/user/saved-chart/listens?") {
                    refresh = Some(socket);
                } else {
                    assert!(request[..n].starts_with(b"POST /1/metadata/lookup/ "));
                    socket.write_all(b"HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 20\r\nContent-Length: 13\r\nConnection: close\r\n\r\n[{\"index\":0}]").await?;
                }
            }
            wait.await?;
            let body = r#"{"payload":{"listens":[]}}"#;
            let header = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            refresh.unwrap().write_all(header.as_bytes()).await?;
            anyhow::Ok(())
        });
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let (chart, _) = crate::chart::parse(Kind::Track, "1x1 alltime");
        let out = tokio::time::timeout(Duration::from_secs(5), bot.chart(&ctx, &chart)).await??;
        assert_eq!(out.files.len(), 1);
        assert!(out.embed.footer.unwrap().text.contains("Using saved history"));
        unblock.send(()).unwrap();
        server.await??;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_short_chart_renders_even_when_recording_metadata_times_out() -> Result<()> {
        use anyhow::Context as _;
        use crate::lb::{Listen, TrackMetadata};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let ctx = Ctx { received: Instant::now(), discord_id: 396, guild: None, name: "Short chart".into() };
        let id = db.upsert_user(ctx.discord_id, "short-chart", "token").await?;
        let listens: Vec<_> = (0..49).map(|i| Listen {
            listened_at: 100.0 + f64::from(i),
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: "Short Chart Test".into(), track_name: format!("Track {i}"),
                recording_mbid: Some(format!("e97f805a-ab48-4c52-855e-{i:012x}")), ..Default::default()
            },
        }).collect();
        db.store(id, db.intern(&listens).await?, true).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let server = tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let (mut socket, _) = listener.accept().await?;
            let mut request = [0; 4096];
            let n = socket.read(&mut request).await?;
            assert!(request[..n].starts_with(b"GET /1/metadata/recording/"));
            socket.write_all(b"HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 20\r\nContent-Length: 2\r\nConnection: close\r\n\r\n").await?;
            let (mut fallback, _) = listener.accept().await?;
            let n = fallback.read(&mut request).await?;
            assert!(request[..n].starts_with(b"POST /1/metadata/lookup/ "));
            fallback.write_all(b"HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 20\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[]").await?;
            anyhow::Ok(())
        });
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let (chart, _) = crate::chart::parse(Kind::Track, "10x10 alltime");
        let out = tokio::time::timeout(Duration::from_secs(12), bot.chart(&ctx, &chart)).await.context("chart did not render")??;
        tokio::time::timeout(Duration::from_secs(1), server).await.context("fallback lookup did not reach the mock server")???;
        db.delete_user(id).await?;
        let footer = out.embed.footer.unwrap().text;
        assert!(footer.contains("showing 49 of 100"));
        assert!(footer.contains("some chart data could not be loaded"));
        let mut jpeg = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(&out.files[0].file));
        jpeg.decode_headers()?;
        let (width, height) = jpeg.dimensions().context("no JPEG size")?;
        assert_eq!(width / height, 2);
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    pub(crate) async fn reply_after(
        listener: tokio::net::TcpListener,
        action: impl std::future::Future<Output = Result<()>>,
        body: &str,
    ) -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let (mut socket, _) = listener.accept().await?;
        let mut request = [0; 1024];
        assert_ne!(socket.read(&mut request).await?, 0);
        action.await?;
        let response = format!(
            "HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 10\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len(),
        );
        socket.write_all(response.as_bytes()).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn an_import_cut_off_by_a_restart_goes_on_at_the_next_command() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let ctx = Ctx { received: Instant::now(), discord_id: 91378, guild: None, name: "Restarted".into() };
        let id = db.upsert_user_opt(ctx.discord_id, "cut-off-import", "tok", true).await?;
        let hash = db.user(id).await?.discord_hash;
        // An export that failed before the restart is gone, and ListenBrainz isn't asked for another one unasked.
        bot.ingest.spawn_index(id);
        tokio::time::sleep(Duration::from_millis(200)).await;
        bot.run(&ctx, Cmd::Help { category: None }).await?;
        assert!(!bot.ingest.is_busy(hash));

        db.set_export_id(id, Some(42)).await?;
        bot.ingest.spawn_index(id);
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(!bot.ingest.is_busy(hash), "a v3 token can't be read without its owner");

        // Privacy commands leave it alone, so a token can be deleted before it is used.
        bot.run(&ctx, Cmd::Privacy { set: None, delete_token: false, interactive: true }).await?;
        assert!(!bot.ingest.is_busy(hash));
        bot.run(&ctx, Cmd::Help { category: None }).await?;
        assert!(bot.ingest.is_busy(hash));
        let (mut socket, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept()).await??;
        let mut request = [0; 1024];
        let n = tokio::io::AsyncReadExt::read(&mut socket, &mut request).await?;
        assert!(request[..n].starts_with(b"GET /1/export/42 "), "{}", String::from_utf8_lossy(&request[..n]));
        assert!(!bot.ingest.take_interrupted(id), "only one command starts it");
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn removal_cannot_succeed_after_gateway_reserves_login() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let ctx = Ctx { received: Instant::now(), discord_id: 103, guild: None, name: "Login test".into() };
        let id = db.upsert_user(ctx.discord_id, "login-test", "token").await?;
        let user = db.user(id).await?;
        let removal = || async {
            let response = bot.run_embed(&ctx, user.clone(), Cmd::Remove { confirm: true, interactive: false }).await?;
            assert!(response.description.unwrap().contains("can't be deleted"));
            assert!(db.user_by_discord(ctx.discord_id).await?.is_some());
            Ok(())
        };
        let interaction: Interaction = serde_json::from_value(serde_json::json!({
            "id": "1", "application_id": "2", "type": 5, "token": "fixture",
            "attachment_size_limit": 0, "authorizing_integration_owners": {}, "entitlements": [],
            "data": {"custom_id": "login", "components": []},
            "user": {"id": ctx.discord_id.to_string(), "username": "tester", "discriminator": "0"},
        }))?;
        let event = Event::InteractionCreate(Box::new(twilight_model::gateway::payload::incoming::InteractionCreate(interaction)));
        let failed = bot.reserve_login(&event).expect("login owns the account before dispatch");
        assert!(Bot::acknowledge_login(Some(failed), async { anyhow::bail!("Discord acknowledgement failed") }).await.is_err());
        let guard = bot.reserve_login(&event).expect("failed acknowledgement released the account");
        removal().await?;
        let guard = Bot::acknowledge_login(Some(guard), removal()).await?.expect("login owns the account");
        let (login, fake) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(bot.login(&ctx, "invalid", false, false, "", guard), reply_after(listener, removal(), r#"{"valid":false}"#))
        }).await?;
        fake?;
        let login = login?;
        assert!(login.embed.title.as_deref().unwrap_or_default().contains("didn't work"));
        assert_eq!(login.components.len(), 1, "invalid token offers Get your token + Try again buttons");
        assert!(bot.index_notifications.lock().unwrap().is_empty());
        let fresh_interaction: Interaction = serde_json::from_value(serde_json::json!({
            "id": "2", "application_id": "2", "type": 5, "token": "fixture",
            "attachment_size_limit": 0, "authorizing_integration_owners": {}, "entitlements": [],
            "data": {"custom_id": "login:fresh", "components": []},
            "user": {"id": ctx.discord_id.to_string(), "username": "tester", "discriminator": "0"},
        }))?;
        let fresh_event = Event::InteractionCreate(Box::new(twilight_model::gateway::payload::incoming::InteractionCreate(fresh_interaction)));
        assert!(bot.reserve_login(&fresh_event).is_some(), "login:fresh must also reserve the account");

        bot.run_embed(&ctx, user, Cmd::Remove { confirm: true, interactive: false }).await?;
        assert!(db.user_by_discord(ctx.discord_id).await?.is_none());
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn save_token_updates_in_place_without_resetting_indexed_history() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let owner_id = 9157_i64;
        let id = db.upsert_user_opt(owner_id, "save-tok-user", "old-tok", false).await?;
        db.finish_index(id).await?;
        assert!(db.user(id).await?.lb_token.is_none());

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?.to_string();
        let server = tokio::spawn(async move {
            for body in [
                r#"{"valid":true,"user_name":"someone-else"}"#,
                r#"{"valid":true,"user_name":"save-tok-user"}"#,
            ] {
                let (mut socket, _) = listener.accept().await?;
                let mut buf = [0u8; 4096];
                let _ = socket.read(&mut buf).await?;
                let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n{body}", body.len());
                socket.write_all(resp.as_bytes()).await?;
            }
            anyhow::Ok(())
        });

        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{address}"), String::new()));
        let ctx = Ctx { received: Instant::now(), discord_id: owner_id, guild: None, name: "Alice".into() };

        // Different ListenBrainz account refuses to overwrite and offers Switch account.
        let wrong = bot.save_token(&ctx, "other-user-token", "tok").await?;
        assert_eq!(wrong.embed.title.as_deref(), Some("Different ListenBrainz account"));
        assert!(db.user(id).await?.lb_token.is_none());

        // Same ListenBrainz account saves encrypted token in place without resetting `indexed`.
        let ok = bot.save_token(&ctx, "new-valid-token", "tok").await?;
        assert!(ok.embed.description.unwrap().contains("Token saved for **save-tok-user**"));
        let stored = db.user(id).await?;
        assert!(stored.indexed && stored.keep_token && stored.lb_token.is_some());
        assert_eq!(db.token_for_discord(&stored, owner_id)?.as_deref().map(String::as_str), Some("new-valid-token"));

        // import_progress_card reports ready for an idle indexed user.
        let progress = bot.import_progress_card(owner_id, &stored);
        assert!(progress.embed.description.unwrap().contains("All done!"));

        tokio::time::timeout(Duration::from_secs(5), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn server_ranking_reads_members_after_artwork() -> Result<()> {
        use crate::lb::{Listen, TrackMetadata};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = crate::meta::tests::bot(db.clone(), lb);
        let guild = 104;
        let ctx = Ctx { received: Instant::now(), discord_id: 104, guild: Some(guild), name: "Ranking Caller".into() };
        let caller = db.upsert_user(ctx.discord_id, "ranking-caller", "token").await?;
        let departed = db.upsert_user(105, "ranking-departed", "token").await?;
        let history = db.intern(&[Listen {
            listened_at: 100.0,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: "Ranking Test Artist".into(),
                track_name: "Ranking Test Track".into(),
                recording_mbid: Some("e97f805a-ab48-4c52-855e-07049142113d".into()),
                ..Default::default()
            },
        }]).await?;
        db.store(caller, history.clone(), true).await?;
        db.store(departed, history, true).await?;
        db.add_members(guild, &[(104, ctx.name.clone()), (105, "Departed Listener".into())]).await?;
        let user = db.user(caller).await?;
        let command = || bot.wk_cmd(&ctx, &user, Kind::Track, false, Some("Ranking Test Artist - Ranking Test Track".into()));
        let stale = tokio::select! {
            response = command() => response?.embed,
            _ = listener.accept() => panic!("WhoKnows tried to fetch artwork with a stale roster"),
        };
        assert_eq!(stale.description, crate::hist::roster_pending().description);

        bot.roster_gate.lock().unwrap().mark_ready(guild);
        let departure = async {
            bot.roster_gate.lock().unwrap().enqueue(guild, false);
            db.remove_member(guild, 105).await?;
            bot.roster_gate.lock().unwrap().complete(guild);
            Ok(())
        };
        let (ranking, fake) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(command(), reply_after(listener, departure, "{}"))
        }).await?;
        fake?;
        let description = ranking?.embed.description.unwrap();
        assert!(description.contains("Ranking Caller"));
        assert!(!description.contains("Departed Listener"));
        db.delete_user(departed).await?;
        db.delete_user(caller).await?;
        Ok(())
    }

    #[test]
    fn np_details_only_shows_reported_playback_for_past_listens() {
        let track = |info: serde_json::Value| serde_json::from_value(serde_json::json!({
            "artist_name": "Artist", "track_name": "Song", "additional_info": info
        })).unwrap();
        let t = track(serde_json::json!({"music_service": "spotify.com", "duration_ms": 251000, "duration_played_ms": 134000}));
        assert_eq!(np_details(&t, None, None), "\n-# Spotify · 4:11");
        assert_eq!(np_details(&t, None, Some(1764288000)), "\n-# Played <t:1764288000:R> · Spotify · 2:14 of 4:11");
        assert_eq!(np_details(&t, None, Some(0)), "\n-# Spotify · Played 2:14 of 4:11");
        let navidrome = track(serde_json::json!({"music_service_name": "navidrome", "submission_client": "multi-scrobbler", "duration": 223}));
        assert_eq!(np_details(&navidrome, None, None), "\n-# Navidrome · 3:43");
        let custom = track(serde_json::json!({"media_player": "feishin", "duration": 223}));
        assert_eq!(np_details(&custom, None, None), "\n-# Feishin · 3:43");
        let raw_url = track(serde_json::json!({"music_service": "https://music.example.com", "duration_ms": 251000}));
        assert_eq!(np_details(&raw_url, None, None), "\n-# 4:11");
    }

    #[test]
    fn error_reply_explains_lb_and_mb_outages_plainly() {
        let busy = error_reply(anyhow::Error::new(crate::lb::Busy)).description.unwrap();
        assert!(busy.contains("ListenBrainz") && busy.contains("The bot is fine"), "{busy}");
        let lb = error_reply(anyhow::anyhow!("listenbrainz 500 Internal Server Error: err")).description.unwrap();
        assert!(lb.contains("ListenBrainz can't be reached") && lb.contains("The bot is fine"), "{lb}");
        let mb = error_reply(anyhow::anyhow!("musicbrainz 503 Service Unavailable")).description.unwrap();
        assert!(mb.contains("MusicBrainz can't be reached") && mb.contains("The bot is fine"), "{mb}");
        let other = error_reply(anyhow::anyhow!("unexpected parse failure")).description.unwrap();
        assert_eq!(other, "Something went wrong. Try again in a bit.");
    }

    #[test]
    fn np_text_and_footer() {
        assert_eq!(
            np_text("Song_1", "A*B", Some("LP"), Some("https://x.org/t")),
            "**[Song_1](https://x.org/t)**\n**A\\*B** · *LP*"
        );
        assert_eq!(np_text("a_b", "C", None, None), "**a\\_b**\n**C**");
        assert_eq!(np_footer([Some(1204), Some(402), Some(77)]), "1,204 artist plays · 402 album plays · 77 track plays");
        assert_eq!(np_footer([Some(5), None, Some(1)]), "5 artist plays · 1 track play");
        assert_eq!(np_footer([None; 3]), "Plays unavailable: no unambiguous identity");
        assert_eq!(
            np_track_url(Some("https://listenbrainz.org/track/abc/"), Some("https://youtu.be/x")),
            Some("https://listenbrainz.org/track/abc/"),
        );
        assert_eq!(
            track_url_mbid(Some("https://listenbrainz.org/track/b895769a-59f5-49c1-b4a1-efedc2257146/")).as_deref(),
            Some("b895769a-59f5-49c1-b4a1-efedc2257146"),
        );
        assert_eq!(track_url_mbid(Some("https://listenbrainz.org/search/?search_term=foo")), None);
        assert_eq!(
            np_track_url(Some("https://listenbrainz.org/search/?search_term=a"), Some("https://youtu.be/x")),
            Some("https://youtu.be/x"),
        );
        assert_eq!(
            np_track_url(Some("https://listenbrainz.org/search/?search_term=a"), None),
            Some("https://listenbrainz.org/search/?search_term=a"),
        );
    }

    #[test]
    fn numbers_are_grouped() {
        assert_eq!([num(0), num(999), num(1000), num(48211), num(-1234567)], ["0", "999", "1,000", "48,211", "-1,234,567"]);
        assert_eq!([count(1, "play"), count(0, "play"), count(48211usize, "listener")], ["1 play", "0 plays", "48,211 listeners"]);
        assert_eq!(bold_count(1, "track"), "**1** track");
    }

    #[test]
    fn text_aliases() {
        assert_eq!(parse_text("gwkalbum", "a - b"), parse_text("gwa", "a - b"));
        assert_eq!(parse_text("gwktrack", "a - b"), parse_text("gwt", "a - b"));
        assert!(matches!(parse_text("wa", ""), Some(Cmd::Wk { kind: Kind::Album, global: false, query: None })));
        assert!(matches!(parse_text("gwt", "a - b"), Some(Cmd::Wk { kind: Kind::Track, global: true, query: Some(q) }) if q == "a - b"));
        assert_eq!(parse_text("remove", "confirm"), Some(Cmd::Remove { confirm: true, interactive: false }));
        assert_eq!(parse_text("remove", ""), Some(Cmd::Remove { confirm: false, interactive: false }));
        assert_eq!(parse_text("hello", ""), None);
        assert_eq!(parse_text("featured", "block"), Some(Cmd::FeaturedBlock));
        assert_eq!(parse_text("featured", ""), Some(Cmd::Featured));
        assert_eq!(parse_text("featured", "other"), None);
        assert_eq!(parse_text("fl", ""), Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::User, target: None }));
        assert_eq!(parse_text("fl", "global"), Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::Global, target: None }));
        assert_eq!(parse_text("featuredlog", "members"), Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::Server, target: None }));
        assert_eq!(parse_text("rf", "<@42>"), Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::User, target: Some(42) }));
        assert_eq!(parse_text("fm", ""), None, "renamed to np");
        assert_eq!(parse_text("np", ""), Some(Cmd::Np { target: None, lb: None }));
        assert_eq!(parse_text("np", "<@42>"), Some(Cmd::Np { target: Some(42), lb: None }));
        assert_eq!(parse_text("np", "zoltirik"), Some(Cmd::Np { target: None, lb: Some("zoltirik".into()) }));
        assert_eq!(parse_text("r", ""), Some(Cmd::Recent { arg: String::new() }));
        assert_eq!(parse_text("ta", "month"), Some(Cmd::Top { kind: Kind::Artist, arg: "month".into() }));
        assert_eq!(parse_text("tab", ""), Some(Cmd::Top { kind: Kind::Album, arg: String::new() }));
        assert_eq!(parse_text("tt", ""), Some(Cmd::Top { kind: Kind::Track, arg: String::new() }));
        assert_eq!(parse_text("a", "Björk"), Some(Cmd::Info { kind: Kind::Artist, query: Some("Björk".into()) }));
        assert_eq!(parse_text("al", ""), Some(Cmd::Info { kind: Kind::Album, query: None }));
        assert_eq!(parse_text("tr", ""), Some(Cmd::Info { kind: Kind::Track, query: None }));
        assert_eq!(parse_text("ap", "Radiohead"), Some(Cmd::Plays { kind: Kind::Artist, list: None, period: "all".into(), query: Some("Radiohead".into()) }));
        assert_eq!(parse_text("profile", "<@7>"), Some(Cmd::Profile { arg: "<@7>".into() }));
        assert_eq!(parse_text("crowns", ""), Some(Cmd::Crowns { arg: String::new() }));
        assert_eq!(parse_text("clb", ""), Some(Cmd::CrownLeaderboard));
        assert_eq!(parse_text("sa", "week"), Some(Cmd::ServerTop { kind: Kind::Artist, arg: "week".into() }));
        assert_eq!(parse_text("members", ""), Some(Cmd::Members { arg: String::new() }));
        assert_eq!(parse_text("selfblock", ""), Some(Cmd::SelfBlock { unblock: false }));
        assert_eq!(parse_text("selfunblock", ""), Some(Cmd::SelfBlock { unblock: true }));
        assert_eq!(parse_text("persona", ""), Some(Cmd::Persona { arg: String::new() }));
        assert_eq!(parse_text("marathon", "<@9>"), Some(Cmd::Sessions { arg: "<@9>".into() }));
        assert_eq!(parse_text("ghosted", ""), Some(Cmd::Loyalty { arg: String::new() }));
        assert_eq!(parse_text("roast", "<@9>"), Some(Cmd::Roast { arg: "<@9>".into() }));
        assert_eq!(parse_text("spin", "server"), Some(Cmd::Roulette { arg: "server".into() }));
        assert_eq!(parse_text("awards", ""), Some(Cmd::Awards));
        assert_eq!(parse_text("dda", "a - b"), Some(Cmd::Hist { cmd: Hc::DiscoveryDate, kind: Kind::Album, arg: "a - b".into() }));
        assert!(matches!(parse_text("o", "3"), Some(Cmd::Hist { cmd: Hc::Overview, .. })));
        assert_eq!(parse_text("tz", "New York"), Some(Cmd::Timezone(Some("New York".into()))));
        assert_eq!(parse_text("timezone", ""), Some(Cmd::Timezone(None)));
        assert!(matches!(parse_text("od", ""), Some(Cmd::Hist { cmd: Hc::Overdue, kind: Kind::Track, .. })));
        assert!(matches!(parse_text("sice", ""), Some(Cmd::Hist { cmd: Hc::ServerIceberg, .. })));
        assert!(matches!(parse_text("c", "4x4 Radiohead"), Some(Cmd::Chart { chart, artist: Some(a), private: false }) if chart.cols == 4 && a == "Radiohead"));
        assert!(matches!(parse_text("ac", ""), Some(Cmd::Chart { chart, artist: None, .. }) if chart.kind == Kind::Artist));
        assert!(matches!(parse_text("tc", ""), Some(Cmd::Chart { chart, .. }) if chart.kind == Kind::Track));
        assert!(matches!(parse_text("aoty", "2020"), Some(Cmd::Chart { chart, artist: None, .. }) if chart.year == Some(2020)));
    }

    #[test]
    fn slash_options_become_text_words() {
        use twilight_model::application::interaction::application_command::CommandDataOption;
        let data = |name: &str, options: Vec<(&str, CommandOptionValue)>| CommandData {
            guild_id: None,
            id: Id::new(1),
            name: name.into(),
            kind: CommandType::ChatInput,
            options: options.into_iter().map(|(n, value)| CommandDataOption { name: n.into(), value }).collect(),
            resolved: None,
            target_id: None,
        };
        assert!(matches!(parse_text("update", "full"), Some(Cmd::Update(UpdateKind::Full))));
        assert!(matches!(parse_text("update", "fresh"), Some(Cmd::Update(UpdateKind::Fresh))));
        assert!(matches!(parse_text("u", ""), Some(Cmd::Update(UpdateKind::Normal))));
        assert!(matches!(parse_slash(&data("update", vec![("full", CommandOptionValue::Boolean(true))])), Some(Cmd::Update(UpdateKind::Full))));
        assert!(matches!(parse_slash(&data("update", vec![("fresh", CommandOptionValue::Boolean(true))])), Some(Cmd::Update(UpdateKind::Fresh))));
        assert!(matches!(parse_slash(&data("update", vec![])), Some(Cmd::Update(UpdateKind::Normal))));
        // Every registered command reaches a handler; a command added to the list but not to the parser would do nothing.
        for command in slash_commands(true) {
            if command.kind == CommandType::User {
                let mut d = data(&command.name, Vec::new());
                d.kind = CommandType::User;
                d.target_id = Some(Id::new(42));
                assert!(parse_slash(&d).is_some(), "User command '{}' is registered but not parsed", command.name);
                continue;
            }
            let mut subcommands = command.options.iter().filter(|o| o.kind == twilight_model::application::command::CommandOptionType::SubCommand).peekable();
            if subcommands.peek().is_none() {
                assert!(parse_slash(&data(&command.name, vec![])).is_some(), "/{} is registered but not parsed", command.name);
            }
            for sub in subcommands {
                let options = vec![(sub.name.as_str(), CommandOptionValue::SubCommand(Vec::new()))];
                assert!(parse_slash(&data(&command.name, options)).is_some(), "/{} {} not parsed", command.name, sub.name);
            }
        }
        let s = |v: &str| CommandOptionValue::String(v.into());
        let total = CommandOptionValue::SubCommand(vec![
            CommandDataOption { name: "time-period".into(), value: s("month") },
            CommandDataOption { name: "user".into(), value: CommandOptionValue::User(Id::new(42)) },
        ]);
        assert_eq!(parse_slash(&data("plays", vec![("total", total)])), parse_text("total", "<@42> month"));
        assert_eq!(parse_slash(&data("profile", vec![("time-period", s("month")), ("lb-user", s("rob"))])), parse_text("profile", "rob month"));
        assert_eq!(parse_text("ap", "period:week"), Some(Cmd::Plays {
            kind: Kind::Artist, list: None, query: None, period: "week".into(),
        }));
        for (command, alias) in [("artisttracks", "at"), ("artistalbums", "aa"), ("albumtracks", "abt")] {
            assert_eq!(parse_slash(&data(command, vec![("query", s("1975")), ("time-period", s("week"))])),
                parse_text(alias, "period:week 1975"));
        }
        let hist = |d| match parse_slash(&d) { Some(Cmd::Hist { arg, .. }) => arg, c => panic!("{c:?}") };
        assert_eq!(hist(data("artistpace", vec![("artist", s("Radiohead")), ("goal", CommandOptionValue::Integer(1000))])), "1000 Radiohead");
        assert_eq!(hist(data("artistpace", vec![("artist", s("50 Cent"))])), "0 50 Cent");
        assert_eq!(hist(data("artistpace", vec![("goal", CommandOptionValue::Integer(500))])), "500 ");
        assert_eq!(hist(data("growth", vec![("artist", s("Radiohead")), ("year", CommandOptionValue::Integer(2025))])), "2025 Radiohead");
        assert_eq!(hist(data("growth", vec![("artist", s("1975"))])), "0 1975");
        assert_eq!(hist(data("growth", vec![("artist", s("2020 Vision"))])), "0 2020 Vision");
        assert_eq!(hist(data("growth", vec![("artist", s("2002"))])), "0 2002");
        assert_eq!(
            parse_slash(&data("admin", vec![("prefix", CommandOptionValue::SubCommand(vec![CommandDataOption { name: "prefix".into(), value: s("   ") }]))])),
            Some(Cmd::Prefix(None))
        );
        assert_eq!(
            parse_slash(&data("top", vec![("tracks", CommandOptionValue::SubCommand(vec![CommandDataOption { name: "time-period".into(), value: s("week") }]))])),
            Some(Cmd::Top { kind: Kind::Track, arg: "week".into() })
        );
        assert_eq!(
            parse_slash(&data("top", vec![("collaborations", CommandOptionValue::SubCommand(vec![CommandDataOption { name: "time-period".into(), value: s("week") }]))])),
            parse_text("collabs", "week")
        );
        let lb_and_week = vec![
            CommandDataOption { name: "time-period".into(), value: s("week") },
            CommandDataOption { name: "lb-user".into(), value: s(" rob ") },
        ];
        assert_eq!(
            parse_slash(&data("top", vec![("tracks", CommandOptionValue::SubCommand(lb_and_week))])),
            Some(Cmd::Top { kind: Kind::Track, arg: "rob week".into() })
        );
        assert_eq!(parse_slash(&data("np", vec![("lb-user", s("rob"))])), Some(Cmd::Np { target: None, lb: Some("rob".into()) }));
        assert_eq!(parse_slash(&data("recent", vec![("lb-user", s("rob"))])), Some(Cmd::Recent { arg: "rob".into() }));
        // A member picked as well wins over the typed name.
        let both = vec![("user", CommandOptionValue::User(Id::new(5))), ("lb-user", s("rob"))];
        assert_eq!(parse_slash(&data("profile", both)), Some(Cmd::Profile { arg: "<@5>".into() }));
        assert_eq!(
            parse_slash(&data("plays", vec![("album", CommandOptionValue::SubCommand(vec![CommandDataOption { name: "query".into(), value: s("A - B") }]))])),
            Some(Cmd::Plays { kind: Kind::Album, list: None, period: "all".into(), query: Some("A - B".into()) })
        );
        assert_eq!(
            parse_slash(&data("server", vec![("awards", CommandOptionValue::SubCommand(Vec::new()))])),
            Some(Cmd::Awards)
        );
        assert_eq!(
            parse_slash(&data("admin", vec![("crownseeder", CommandOptionValue::SubCommand(Vec::new()))])),
            Some(Cmd::CrownSeeder)
        );
        assert_eq!(
            parse_slash(&data("admin", vec![("resetcrowns", CommandOptionValue::SubCommand(Vec::new()))])),
            Some(Cmd::ResetCrowns { confirm: false })
        );
        assert_eq!(parse_slash(&data("privacy", vec![("visibility", s("hidden"))])), Some(Cmd::Privacy { set: Some(true), delete_token: false, interactive: true }));
        assert_eq!(parse_slash(&data("privacy", vec![("token", s("delete"))])), Some(Cmd::Privacy { set: None, delete_token: true, interactive: true }));
        assert_eq!(parse_slash(&data("privacy", Vec::new())), Some(Cmd::Privacy { set: None, delete_token: false, interactive: true }));
        assert_eq!(parse_text("deletetoken", ""), Some(Cmd::Privacy { set: None, delete_token: true, interactive: false }));
        assert_eq!(parse_text("forgettoken", ""), Some(Cmd::Privacy { set: None, delete_token: true, interactive: false }));
        assert_eq!(parse_text("privacy", "DeleteToken"), Some(Cmd::Privacy { set: None, delete_token: true, interactive: false }));
        assert_eq!(parse_slash(&data("featured", Vec::new())), Some(Cmd::Featured));
        assert_eq!(
            parse_slash(&data("featuredlog", Vec::new())),
            Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::User, target: None })
        );
        assert_eq!(
            parse_slash(&data("featuredlog", vec![("view", s("global")), ("user", CommandOptionValue::User(Id::new(5)))])),
            Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::Global, target: None })
        );
        assert_eq!(
            parse_slash(&data("featuredlog", vec![("view", s("server"))])),
            Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::Server, target: None })
        );
        assert_eq!(
            parse_slash(&data("featuredlog", vec![("user", CommandOptionValue::User(Id::new(5)))])),
            Some(Cmd::FeaturedLog { view: crate::featured::FeaturedView::User, target: Some(5) })
        );
        assert_eq!(parse_slash(&data("remove", Vec::new())), Some(Cmd::Remove { confirm: false, interactive: true }));
        assert_eq!(parse_confirm_button("rm:confirm:42", "rm:"), Some(("confirm", 42)));
        assert_eq!(parse_confirm_button("rm:cancel:42", "rm:"), Some(("cancel", 42)));
        assert_eq!(parse_confirm_button("rm:other:42", "rm:"), None);
        assert_eq!(parse_privacy_button("priv:42"), Some(42));
        assert_eq!(parse_delete_token_button("deltok:42"), Some(42));
        assert_eq!(parse_help_select("help:42"), Some(42));
        assert_eq!(hist(data("discoveries", vec![("time-period", s("year")), ("type", s("album"))])), "year album");
        assert_eq!(hist(data("taste", vec![("user", CommandOptionValue::User(Id::new(5))), ("time-period", s("all"))])), "<@5> all");
        assert_eq!(parse_slash(&data("lastlistened", vec![("type", s("artist")), ("query", s("Björk"))])),
            Some(Cmd::Hist { cmd: Hc::LastListened, kind: Kind::Artist, arg: "Björk".into() }));
        assert_eq!(parse_slash(&data("discoverydate", vec![("type", s("track")), ("query", s("a - b"))])),
            Some(Cmd::Hist { cmd: Hc::DiscoveryDate, kind: Kind::Track, arg: "a - b".into() }));
        for c in PERIOD_CHOICES {
            assert!(crate::stats::period(c.1).is_some(), "{c:?}");
        }
        for c in BOUNDED_PERIOD_CHOICES {
            assert!(crate::stats::period(c.1).is_some_and(|p| p.0.is_some()), "{c:?}");
        }
        assert!(slash_commands(false).len() > HIST_SLASH.len());
    }

    #[test]
    fn library_aliases_preserve_names_and_explicit_periods() {
        for alias in ["search", "sr", "find"] {
            assert_eq!(parse_text(alias, "Radiohead OK"), Some(Cmd::Search("Radiohead OK".into())));
        }
        assert_eq!(parse_text("co", ""), Some(Cmd::Cover(None)));
        assert_eq!(parse_text("at", "Week"), Some(Cmd::Plays {
            kind: Kind::Artist, list: Some(Kind::Track), query: Some("Week".into()), period: "all".into(),
        }));
        assert_eq!(parse_text("abt", "period:14d A - B"), Some(Cmd::Plays {
            kind: Kind::Album, list: Some(Kind::Track), query: Some("A - B".into()), period: "14d".into(),
        }));
    }

    #[test]
    fn slash_list_and_escape() {
        let cmds = slash_commands(false);
        assert_eq!(cmds.len(), 75);
        assert_eq!(cmds.iter().filter(|c| c.kind == CommandType::ChatInput).count(), 72);
        assert_eq!(cmds.iter().filter(|c| c.kind == CommandType::User).count(), 3);
        assert_eq!(escape("a*b_c"), "a\\*b\\_c");
        assert_eq!(link_text("Vignette (Live In Mexico City)"), "Vignette (Live In Mexico City)");
        assert_eq!(link_text("Song [Remix]"), "Song (Remix)");
    }

    #[test]
    fn slash_command_contexts_and_integrations() {
        for user_install in [false, true] {
            let commands = slash_commands(user_install);
            assert_eq!(commands.len(), 75);
            let expected_dm_contexts = if user_install {
                vec![InteractionContextType::Guild, InteractionContextType::BotDm, InteractionContextType::PrivateChannel]
            } else {
                vec![InteractionContextType::Guild, InteractionContextType::BotDm]
            };
            let expected_dm_integrations = if user_install {
                vec![ApplicationIntegrationType::GuildInstall, ApplicationIntegrationType::UserInstall]
            } else {
                vec![ApplicationIntegrationType::GuildInstall]
            };
            for command in &commands {
                twilight_validate::command::command(command).unwrap_or_else(|e| panic!("{}: {e}", command.name));
                if command.kind == CommandType::ChatInput {
                    assert!(command.description.starts_with(SLASH_DESC_PREFIX), "/{} missing visual prefix", command.name);
                    for opt in &command.options {
                        if opt.kind == CommandOptionType::SubCommand {
                            assert!(opt.description.starts_with(SLASH_DESC_PREFIX), "/{} {} missing visual prefix", command.name, opt.name);
                        }
                    }
                } else {
                    assert!(command.description.is_empty(), "User command '{}' must have empty description", command.name);
                }
                if SERVER_ONLY_SLASH.contains(&command.name.as_str()) {
                    assert_eq!(command.contexts.as_deref(), Some(&[InteractionContextType::Guild][..]), "{}", command.name);
                    assert_eq!(command.integration_types.as_deref(), Some(&[ApplicationIntegrationType::GuildInstall][..]), "{}", command.name);
                } else {
                    assert_eq!(command.contexts.as_deref(), Some(expected_dm_contexts.as_slice()), "{}", command.name);
                    assert_eq!(command.integration_types.as_deref(), Some(expected_dm_integrations.as_slice()), "{}", command.name);
                }
            }
            for name in SERVER_ONLY_SLASH {
                assert!(commands.iter().any(|c| c.name == name), "missing server-only command {name}");
            }
        }
    }

    #[test]
    fn admin_subcommands_require_manage_guild() -> Result<()> {
        use twilight_model::application::interaction::application_command::CommandDataOption;
        let admin = slash_commands(false).into_iter().find(|c| c.name == "admin").expect("admin command");
        assert_eq!(admin.default_member_permissions, Some(Permissions::MANAGE_GUILD));
        for sub in &admin.options {
            let data = CommandData {
                guild_id: None,
                id: Id::new(1),
                name: "admin".into(),
                kind: CommandType::ChatInput,
                options: vec![CommandDataOption { name: sub.name.clone(), value: CommandOptionValue::SubCommand(Vec::new()) }],
                resolved: None,
                target_id: None,
            };
            let cmd = parse_slash(&data).unwrap_or_else(|| panic!("/admin {} not parsed", sub.name));
            assert!(cmd.requires_manage_guild(), "/admin {} must require MANAGE_GUILD", sub.name);
        }
        assert!(!Cmd::Np { target: None, lb: None }.requires_manage_guild());
        let make = |perms: Option<&str>| -> Result<Interaction> {
            let mut value = serde_json::json!({
                "id": "1", "application_id": "2", "type": 2, "token": "fixture",
                "attachment_size_limit": 0, "authorizing_integration_owners": {"0": "42"}, "entitlements": [],
                "guild_id": "42",
                "data": {"id": "3", "name": "admin", "type": 1},
                "member": {
                    "deaf": false, "flags": 0, "joined_at": null, "mute": false, "roles": [],
                    "user": {"id": "4", "username": "tester", "discriminator": "0"},
                },
            });
            if let Some(p) = perms {
                value["member"]["permissions"] = serde_json::json!(p);
            }
            Ok(serde_json::from_value(value)?)
        };
        assert!(!has_manage_guild(&make(None)?));
        assert!(!has_manage_guild(&make(Some("0"))?));
        assert!(has_manage_guild(&make(Some(&Permissions::MANAGE_GUILD.bits().to_string()))?));
        Ok(())
    }

    #[test]
    fn interaction_guild_requires_guild_installation() -> Result<()> {
        let make = |guild_id: Option<&str>, owners: serde_json::Value| -> Result<Interaction> {
            let mut value = serde_json::json!({
                "id": "1", "application_id": "2", "type": 2, "token": "fixture",
                "attachment_size_limit": 0, "authorizing_integration_owners": owners, "entitlements": [],
                "data": {"id": "3", "name": "np", "type": 1},
                "user": {"id": "4", "username": "tester", "discriminator": "0"},
            });
            if let Some(id) = guild_id {
                value["guild_id"] = serde_json::json!(id);
            }
            Ok(serde_json::from_value(value)?)
        };
        assert_eq!(interaction_guild(&make(Some("42"), serde_json::json!({"0": "42"}))?), Some(42));
        assert_eq!(interaction_guild(&make(Some("42"), serde_json::json!({"1": "4"}))?), None);
        assert_eq!(interaction_guild(&make(None, serde_json::json!({"0": "0"}))?), None);
        assert_eq!(interaction_guild(&make(None, serde_json::json!({"1": "4"}))?), None);
        Ok(())
    }

    /// Presses go through `on_interaction` against a fake Discord.
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn only_the_person_who_ran_a_command_can_press_its_buttons() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let mut bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        bot.http = Arc::new(Client::builder().proxy(listener.local_addr()?.to_string(), true).ratelimiter(None).build());
        let sent: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
        let discord = tokio::spawn({
            let sent = sent.clone();
            async move {
                while let Ok((mut socket, _)) = listener.accept().await {
                    let (mut request, mut buffer) = (Vec::new(), [0; 4096]);
                    let complete = |r: &[u8]| {
                        let text = String::from_utf8_lossy(r).into_owned();
                        let (head, body) = text.split_once("\r\n\r\n")?;
                        let length = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length: ")?.parse::<usize>().ok());
                        (body.len() >= length.unwrap_or(0)).then(|| body.to_owned())
                    };
                    let body = loop {
                        let n = socket.read(&mut buffer).await.unwrap();
                        request.extend_from_slice(&buffer[..n]);
                        if let Some(body) = complete(&request) { break body }
                        assert_ne!(n, 0, "request cut short");
                    };
                    sent.lock().unwrap().push(body);
                    socket.write_all(b"HTTP/1.1 204 No Content\r\nconnection: close\r\n\r\n").await.unwrap();
                }
            }
        });
        let (owner, stranger) = (9143_i64, 9144_i64);
        let id = db.upsert_user_opt(owner, "button-owner", "tok", true).await?;
        db.finish_index(id).await?;
        let shard = twilight_gateway::Shard::new(twilight_gateway::ShardId::ONE, String::new(), twilight_gateway::Intents::empty());
        let press = async |user: i64, custom_id: String, value: &str| -> Result<Vec<String>> {
            let interaction: Interaction = serde_json::from_value(serde_json::json!({
                "id": "1", "application_id": "2", "type": 3, "token": "fixture",
                "attachment_size_limit": 0, "authorizing_integration_owners": {"0": "0"}, "entitlements": [],
                "data": {"custom_id": custom_id, "component_type": 3, "values": [value]},
                "user": {"id": user.to_string(), "username": "tester", "discriminator": "0"},
            }))?;
            bot.on_interaction(&interaction, &shard.sender(), Instant::now(), None).await?;
            Ok(std::mem::take(&mut *sent.lock().unwrap()))
        };

        let o = owner;
        for (custom_id, value) in [
            (format!("rm:confirm:{o}"), ""), (format!("rm:cancel:{o}"), ""), (format!("priv:{o}"), ""), (format!("deltok:{o}"), ""),
            (format!("help:{o}"), "stats"), (format!("wkp:{o}:a:1:1:0:0"), ""), (format!("top:{o}:{id}:a:7:0:0"), ""),
            (format!("crp:{o}:{id}:0:0"), ""), (format!("ns:{o}:a:1"), "1"), (format!("fls:{o}:0"), "g"), (format!("prf:{o}:"), "month"),
            (format!("flp:{o}:g:0:0:0"), ""), (format!("ov:{o}:1:0:0"), ""), (format!("ch:{o}:0:a:3x3:7:1:0:0:0"), ""),
            (format!("reexp:u:{o}"), ""), (format!("reexp:f:{o}"), ""), (format!("reexp:c:{o}"), ""),
            (format!("upd:prog:{o}"), ""), (format!("upd:retry:{o}"), ""),
        ] {
            let sent = press(stranger, custom_id.clone(), value).await?;
            assert!(sent.len() == 1 && sent[0].contains("Only the person who ran the command can"), "{custom_id}: {sent:?}");
        }
        let untouched = db.user(id).await?;
        assert!(untouched.lb_token.is_some() && !db.is_private(id).await?, "a stranger's press changed the account");

        // A picked period comes back selected, with its lists. In between, the avatar is asked for (here in vain).
        bot.ingest.mark_recent(id);
        let sent = press(owner, format!("prf:{o}:"), "month").await?;
        let card: serde_json::Value = serde_json::from_str(sent.last().unwrap())?;
        assert!(sent.len() == 3 && sent[0].contains(r#""type":6"#) && sent[2].contains("Top tracks"), "{sent:?}");
        let menu = &card["components"][0]["components"].as_array().unwrap().last().unwrap()["components"][0];
        let picked: Vec<_> = menu["options"].as_array().unwrap().iter().filter(|o| o["default"] == true).map(|o| &o["value"]).collect();
        assert_eq!(picked, ["month"]);

        // The owner's press is acknowledged, then the card is replaced.
        let sent = press(owner, format!("priv:{o}"), "").await?;
        assert!(sent.len() == 2 && sent[0].contains(r#""type":6"#) && sent[1].contains("Hidden"), "{sent:?}");
        assert!(db.is_private(id).await?);
        let sent = press(owner, format!("deltok:{o}"), "").await?;
        assert!(sent[1].contains("has been deleted") && db.user(id).await?.lb_token.is_none(), "{sent:?}");
        let sent = press(owner, format!("rm:cancel:{o}"), "").await?;
        assert!(sent[1].contains("were kept") && db.user_by_discord(owner).await?.is_some(), "{sent:?}");
        let sent = press(owner, format!("rm:confirm:{o}"), "").await?;
        assert!(sent[1].contains("were deleted") && db.user_by_discord(owner).await?.is_none(), "{sent:?}");
        discord.abort();
        Ok(())
    }

    #[test]
    fn login_modal_defaults_to_keep_and_public_explore_needs_no_account() {
        for mode in [
            LoginModalMode::Connect,
            LoginModalMode::Reconnect,
            LoginModalMode::Resync { fresh: false },
            LoginModalMode::Resync { fresh: true },
        ] {
            let modal = login_modal(mode);
            let data = modal.data.expect("modal data");
            let title = data.title.as_deref().expect("modal title");
            assert!(title.chars().count() <= 45, "modal title too long: {title}");
            let expected_id = if matches!(mode, LoginModalMode::Resync { fresh: true }) { "login:fresh" } else { "login" };
            assert_eq!(data.custom_id.as_deref(), Some(expected_id));
            let comps = data.components.expect("modal components");
            for comp in &comps {
                twilight_validate::component::component_v2(comp).expect("valid modal component");
            }
            let checkbox = comps.iter().find_map(|c| match c {
                Component::Label(l) => match l.component.as_ref() {
                    Component::Checkbox(cb) if cb.custom_id == "keep_token" => Some(cb),
                    _ => None,
                },
                _ => None,
            }).expect("keep_token checkbox");
            assert_eq!(checkbox.default, Some(true));
        }

        for renew in [false, true] {
            let modal = token_modal(renew);
            let data = modal.data.expect("token modal data");
            assert_eq!(data.custom_id.as_deref(), Some(TOKEN_BUTTON));
            assert!(data.title.as_deref().unwrap().chars().count() <= 45);
            for comp in data.components.as_ref().expect("components") {
                twilight_validate::component::component_v2(comp).expect("valid token modal component");
            }
        }

        // modal_bool handles both Checkbox (new) and legacy StringSelect submissions.
        let checked: ModalInteractionComponent = serde_json::from_value(serde_json::json!({
            "type": 18, "id": 1,
            "component": { "type": 23, "id": 2, "custom_id": "keep_token", "value": true }
        })).unwrap();
        let unchecked: ModalInteractionComponent = serde_json::from_value(serde_json::json!({
            "type": 18, "id": 1,
            "component": { "type": 23, "id": 2, "custom_id": "keep_token", "value": false }
        })).unwrap();
        let legacy_delete: ModalInteractionComponent = serde_json::from_value(serde_json::json!({
            "type": 18, "id": 1,
            "component": { "type": 3, "id": 2, "custom_id": "keep_token", "values": ["delete"] }
        })).unwrap();
        assert_eq!(modal_bool(&checked, "keep_token"), Some(true));
        assert_eq!(modal_bool(&unchecked, "keep_token"), Some(false));
        assert_eq!(modal_bool(&legacy_delete, "keep_token"), Some(false));

        // Every onboarding, token, and update card validates under Components V2 and follows Discord button guidelines.
        let sample_user = |with_token: bool| crate::db::User {
            id: 1,
            discord_hash: 1,
            lb_name: "bohkrik".into(),
            lb_token: with_token.then(|| vec![1, 2, 3]),
            keep_token: with_token,
            indexed: true,
            last_ts: 0,
            listens: 100,
            skipped: 0,
            duplicates: 0,
            tz: None,
            export_id: None,
            export_requested_at: None,
            export_boundary_verified: true,
            counting_version: crate::db::COUNTING_VERSION,
            history_version: crate::db::HISTORY_VERSION,
            reexport_needed: false,
        };
        let connected_tok = sample_user(true);
        let connected_notok = sample_user(false);
        for out in [
            login_first(),
            login_card(42, None),
            login_card(42, Some(&connected_tok)),
            login_card(42, Some(&connected_notok)),
            token_needed_for_feedback(false),
            token_needed_for_feedback(true),
            Bot::invalid_token_card(LOGIN_BUTTON),
            Bot::invalid_token_card(TOKEN_RENEW_BUTTON),
        ] {
            let built = out.card();
            twilight_validate::message::components(&built, true).expect("valid V2 card");
            for row in &out.components {
                if let Component::ActionRow(r) = row {
                    let primaries = r.components.iter().filter(|c| matches!(c, Component::Button(b) if b.style == ButtonStyle::Primary)).count();
                    assert!(primaries <= 1, "Discord guidelines: at most 1 Primary button per row");
                    for c in &r.components {
                        if let Component::Button(b) = c
                            && let Some(lbl) = &b.label
                        {
                            assert!(lbl.chars().count() <= 38, "button label exceeds Discord 38-char guideline: {lbl}");
                        }
                    }
                }
            }
        }

        assert!(!Cmd::Explore(crate::explore::ExploreCmd::Radio { prompt: "artist:Radiohead".into(), mode: "easy".into() }).requires_account());
        assert!(!Cmd::Explore(crate::explore::ExploreCmd::Color { hex: "eb743b".into() }).requires_account());
        assert!(!Cmd::Explore(crate::explore::ExploreCmd::Trending { kind: Kind::Artist, period: String::new() }).requires_account());
        assert!(!Cmd::Explore(crate::explore::ExploreCmd::Listeners { kind: Kind::Artist, query: Some("Radiohead".into()), period: String::new() }).requires_account());
        assert!(Cmd::Explore(crate::explore::ExploreCmd::Listeners { kind: Kind::Artist, query: None, period: String::new() }).requires_account());
        assert!(Cmd::Explore(crate::explore::ExploreCmd::Fresh { days: None, arg: String::new() }).requires_account());
        assert!(!Cmd::Featured.requires_account());
        assert!(!Cmd::FeaturedLog { view: crate::featured::FeaturedView::Global, target: None }.requires_account());
        assert!(!Cmd::FeaturedLog { view: crate::featured::FeaturedView::Server, target: None }.requires_account());
        assert!(Cmd::FeaturedLog { view: crate::featured::FeaturedView::User, target: None }.requires_account());
        assert!(!Cmd::CrownSeeder.requires_account());
        assert!(Cmd::CrownSeeder.requires_manage_guild());
        for alias in ["crownseeder", "crownseed", "seedcrowns"] {
            assert_eq!(parse_text(alias, ""), Some(Cmd::CrownSeeder));
        }
        assert!(!Cmd::ResetCrowns { confirm: false }.requires_account());
        assert!(Cmd::ResetCrowns { confirm: false }.requires_manage_guild());
        for alias in ["killallcrowns", "removeallcrowns", "resetcrowns", "clearcrowns"] {
            assert_eq!(parse_text(alias, ""), Some(Cmd::ResetCrowns { confirm: false }));
        }
        assert_eq!(parse_confirm_button("rc:confirm:42", "rc:"), Some(("confirm", 42)));
        assert_eq!(parse_confirm_button("rc:cancel:42", "rc:"), Some(("cancel", 42)));
        assert_eq!(parse_confirm_button("rc:other:42", "rc:"), None);
        assert_eq!(parse_confirm_button("rc:confirm:42:extra", "rc:"), None);
        for action in ["toggle", "min", "seed", "reset", "back", "run"] {
            assert_eq!(parse_crown_settings_button(&format!("cs:{action}:42")), Some((action, 42)));
        }
        assert_eq!(parse_crown_settings_button("cs:unknown:42"), None);
        assert_eq!(parse_crown_settings_button("cs:toggle:42:extra"), None);
        let modal = crown_min_plays_modal(42, 30);
        let mdata = modal.data.expect("crown modal data");
        assert_eq!(mdata.custom_id.as_deref(), Some("csm:42"));
        assert!(mdata.title.as_deref().unwrap().chars().count() <= 45);
        for comp in mdata.components.expect("crown modal components") {
            twilight_validate::component::component_v2(&comp).expect("valid crown modal component");
        }
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn dm_text_commands_reply_appropriately() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let bot = crate::meta::tests::bot(db, crate::lb::Lb::new(String::new()));
        let dm = Ctx { received: Instant::now(), discord_id: 410, guild: None, name: "DM user".into() };
        let server = Ctx { received: Instant::now(), discord_id: 410, guild: Some(411), name: "Server user".into() };
        assert_eq!(bot.prefix(None), DEFAULT_PREFIX);
        assert_eq!(bot.run_text(&dm, DEFAULT_PREFIX, Cmd::Help { category: None }).await.embed.title.as_deref(), Some("Commands"));
        assert!(bot.run_text(&dm, DEFAULT_PREFIX, Cmd::Prefix(None)).await.embed.description.unwrap().contains("only work in servers"));
        assert!(bot.run_text(&server, DEFAULT_PREFIX, Cmd::Prefix(None)).await.embed.description.unwrap().contains("/admin prefix"));
        assert!(bot.run_text(&dm, DEFAULT_PREFIX, Cmd::RefreshMembers).await.embed.description.unwrap().contains("only works in servers"));
        assert!(bot.run_text(&server, DEFAULT_PREFIX, Cmd::RefreshMembers).await.embed.description.unwrap().contains("/admin refreshmembers"));
        assert!(bot.run_text(&dm, DEFAULT_PREFIX, Cmd::CrownSeeder).await.embed.description.unwrap().contains("only works in servers"));
        assert!(bot.run_text(&server, DEFAULT_PREFIX, Cmd::CrownSeeder).await.embed.description.unwrap().contains("/admin crownseeder"));
        assert!(bot.run_text(&dm, DEFAULT_PREFIX, Cmd::ResetCrowns { confirm: false }).await.embed.description.unwrap().contains("only works in servers"));
        assert!(bot.run_text(&server, DEFAULT_PREFIX, Cmd::ResetCrowns { confirm: false }).await.embed.description.unwrap().contains("/admin resetcrowns"));

        let empty_prefix = bot.run(&server, Cmd::Prefix(None)).await.unwrap().embed.description.unwrap();
        assert!(empty_prefix.contains("1 to 5"));
        let bad_login = bot.login(&dm, "not\nvalid", false, false, "tok", bot.ingest.claim(999).unwrap()).await.unwrap();
        assert!(bad_login.embed.title.as_deref().unwrap_or_default().contains("didn't work"));
        assert_eq!(bad_login.components.len(), 1);

        let registered_dm = Ctx { received: Instant::now(), discord_id: 912, guild: None, name: "DM user".into() };
        let u = bot.db().upsert_user_opt(registered_dm.discord_id, "dm-rejection-user", "tok", true).await?;
        for cmd in [
            Cmd::Wk { kind: Kind::Artist, global: false, query: None },
            Cmd::Hist { cmd: Hc::Taste, kind: Kind::Artist, arg: String::new() },
            Cmd::Hist { cmd: Hc::Affinity, kind: Kind::Artist, arg: String::new() },
            Cmd::Hist { cmd: Hc::ServerIceberg, kind: Kind::Artist, arg: String::new() },
        ] {
            let reply = bot.run_text(&registered_dm, DEFAULT_PREFIX, cmd).await.embed.description.unwrap();
            assert!(reply.contains("only work") || reply.contains("only compares") || reply.contains("only lists"), "{reply}");
        }
        // 1) Active full import (`progress` entry present): defers deletion until finish_index; a second call reports already scheduled.
        bot.ingest.mark_importing_for_test(u, true);
        let deferred = bot.run_text(&registered_dm, DEFAULT_PREFIX, Cmd::Privacy { set: None, delete_token: true, interactive: false }).await.embed.description.unwrap();
        assert!(deferred.contains("as soon as it finishes"), "{deferred}");
        let deferred_again = bot.run_text(&registered_dm, DEFAULT_PREFIX, Cmd::Privacy { set: None, delete_token: true, interactive: false }).await.embed.description.unwrap();
        assert!(deferred_again.contains("already set to be deleted"), "{deferred_again}");
        let mid = bot.db().user(u).await?;
        assert!(mid.lb_token.is_some() && !mid.keep_token);
        bot.ingest.mark_importing_for_test(u, false);
        bot.db().finish_index(u).await?;
        assert!(bot.db().user(u).await?.lb_token.is_none());

        // 2) Failed/idle unindexed import with keep_token=false: deletes immediately and shows Delete button on /privacy before deletion.
        let u_retry = bot.db().upsert_user_opt(registered_dm.discord_id, "dm-rejection-user", "tok-retry", false).await?;
        let retry_card = bot.run(&registered_dm, Cmd::Privacy { set: None, delete_token: false, interactive: true }).await?;
        assert!(retry_card.embed.description.as_deref().unwrap_or_default().contains("Saved temporarily"));
        assert_eq!(match &retry_card.components[0] { Component::ActionRow(r) => r.components.len(), _ => 0 }, 3);
        let cleared_retry = bot.run_text(&registered_dm, DEFAULT_PREFIX, Cmd::Privacy { set: None, delete_token: true, interactive: false }).await.embed.description.unwrap();
        assert!(cleared_retry.contains("has been deleted"), "{cleared_retry}");
        assert!(bot.db().user(u_retry).await?.lb_token.is_none());

        // 3) Indexed user with keep_token=true while a regular refresh/sync holds BusyGuard (not a full import): still deletes immediately.
        let u2 = bot.db().upsert_user_opt(registered_dm.discord_id, "dm-rejection-user", "tok2", true).await?;
        bot.db().finish_index(u2).await?;
        let u2_row = bot.db().user(u2).await?;
        assert!(u2_row.lb_token.is_some());
        let refresh_guard = bot.ingest.claim(u2_row.discord_hash).expect("claim refresh");
        let deleted = bot.run_text(&registered_dm, DEFAULT_PREFIX, Cmd::Privacy { set: None, delete_token: true, interactive: false }).await.embed.description.unwrap();
        assert!(deleted.contains("has been deleted"), "{deleted}");
        drop(refresh_guard);
        let after = bot.db().user(u2).await?;
        assert!(after.lb_token.is_none() && !after.keep_token);
        let again = bot.run_text(&registered_dm, DEFAULT_PREFIX, Cmd::Privacy { set: None, delete_token: true, interactive: false }).await.embed.description.unwrap();
        assert!(again.contains("No ListenBrainz token"), "{again}");

        bot.db().delete_user(u2).await?;
        Ok(())
    }

    #[test]
    fn reexport_button_parsing_and_rows() {
        assert_eq!(parse_reexport_button("reexp:u:42"), Some(("u", 42)));
        assert_eq!(parse_reexport_button("reexp:f:42"), Some(("f", 42)));
        assert_eq!(parse_reexport_button("reexp:c:999999999999"), Some(("c", 999999999999)));
        assert_eq!(parse_reexport_button("reexp:x:42"), None);
        assert_eq!(parse_reexport_button("reexp:u:abc"), None);
        assert_eq!(parse_reexport_button("reexp:u:42:extra"), None);
        assert_eq!(parse_reexport_button("reexp:42"), None);

        assert_eq!(parse_update_button("upd:prog:42"), Some(("prog", 42)));
        assert_eq!(parse_update_button("upd:retry:42"), Some(("retry", 42)));
        assert_eq!(parse_update_button("upd:other:42"), None);
        assert_eq!(parse_update_button("upd:prog:42:extra"), None);

        let with_token = reexport_update_row(42, false);
        let Component::ActionRow(r) = &with_token else { panic!() };
        assert_eq!(r.components.len(), 1);
        assert!(matches!(&r.components[0], Component::Button(b) if b.custom_id.as_deref() == Some("reexp:u:42") && b.style == ButtonStyle::Primary));
        twilight_validate::message::components(&card(&reply("Drifted."), &[with_token]), true).unwrap();

        let no_token = reexport_update_row(42, true);
        let Component::ActionRow(r) = &no_token else { panic!() };
        assert_eq!(r.components.len(), 2);
        assert!(matches!(&r.components[0], Component::Button(b) if b.style == ButtonStyle::Link && b.url.is_some()));
        assert!(matches!(&r.components[1], Component::Button(b) if b.custom_id.as_deref() == Some("reexp:u:42")));
        twilight_validate::message::components(&card(&reply("Drifted."), &[no_token]), true).unwrap();

        let fresh_row = update_action_row(42, true, true, "Add token & re-sync", false);
        let Component::ActionRow(r) = &fresh_row else { panic!() };
        assert_eq!(r.components.len(), 2);
        assert!(matches!(&r.components[1], Component::Button(b) if b.custom_id.as_deref() == Some("reexp:f:42") && b.style == ButtonStyle::Secondary));
        twilight_validate::message::components(&card(&reply("Deleted."), &[fresh_row]), true).unwrap();

        twilight_validate::message::components(&card(&reply("Working."), &[progress_row(42)]), true).unwrap();
        twilight_validate::message::components(&card(&reply("Retry."), &[retry_update_row(42)]), true).unwrap();

        // uncounted_note formats large counts with commas and format_uncounted_subtext turns it into a Discord subtext line.
        let mut with_dupes = crate::db::User {
            id: 1,
            discord_hash: 1,
            lb_name: "bohkrik".into(),
            lb_token: None,
            keep_token: false,
            indexed: true,
            last_ts: 0,
            listens: 72_075,
            skipped: 0,
            duplicates: 7_701,
            tz: None,
            export_id: None,
            export_requested_at: None,
            export_boundary_verified: true,
            counting_version: crate::db::COUNTING_VERSION,
            history_version: crate::db::HISTORY_VERSION,
            reexport_needed: false,
        };
        assert_eq!(
            format_uncounted_subtext(&with_dupes.uncounted_note()),
            "\n-# Not counted (like Last.fm): 7,701 duplicate plays (double-tracking or overlapping imports).",
        );
        with_dupes.duplicates = 0;
        assert_eq!(format_uncounted_subtext(&with_dupes.uncounted_note()), "");

        let drifted = crate::db::User {
            id: 1,
            discord_hash: 1,
            lb_name: "alice".into(),
            lb_token: None,
            keep_token: false,
            indexed: true,
            last_ts: 0,
            listens: 100,
            skipped: 0,
            duplicates: 0,
            tz: None,
            export_id: None,
            export_requested_at: None,
            export_boundary_verified: true,
            counting_version: crate::db::COUNTING_VERSION,
            history_version: crate::db::HISTORY_VERSION,
            reexport_needed: true,
        };
        let own = Out::from(reply("hi")).with_reexport(42, true, &drifted);
        assert_eq!(own.reexport_owner, Some(42));
        let other = Out::from(reply("hi")).with_reexport(42, false, &drifted);
        assert_eq!(other.reexport_owner, None);
        let mut clean = drifted.clone();
        clean.reexport_needed = false;
        assert_eq!(Out::from(reply("hi")).with_reexport(42, true, &clean).reexport_owner, None);
        let mut unindexed = drifted;
        unindexed.indexed = false;
        assert_eq!(Out::from(reply("hi")).with_reexport(42, true, &unindexed).reexport_owner, None);
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn reexport_buttons_handle_tokenless_modal_and_direct_reexport() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let owner_id = 9155_i64;
        let id = db.upsert_user_opt(owner_id, "reexport-btn-user", "tok", false).await?;
        db.finish_index(id).await?;
        db.set_reexport_needed(id, true).await?;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?.to_string();
        let lb = crate::lb::Lb::with_base(&format!("http://{address}"), String::new());
        let mut bot = crate::meta::tests::bot(db.clone(), lb);
        bot.http = Arc::new(Client::builder().proxy(address, true).ratelimiter(None).build());

        // Tokenless FullUpdate returns interactive [Get token, Re-import full history] buttons.
        let ctx = Ctx { received: Instant::now(), discord_id: owner_id, guild: None, name: "Alice".into() };
        let user = db.user(id).await?;
        let out = bot.update_cmd(&ctx, &user, UpdateKind::Full).await?;
        let Component::ActionRow(row) = &out.components[0] else { panic!("expected action row") };
        assert_eq!(row.components.len(), 2);
        assert!(matches!(&row.components[1], Component::Button(b) if b.custom_id.as_deref() == Some("reexp:u:9155")));

        // Helper to build a MessageComponent interaction JSON and deserialize it.
        let make_click = |caller: i64, custom_id: &str| -> Interaction {
            serde_json::from_value(serde_json::json!({
                "id": "1001",
                "application_id": "1",
                "type": 3,
                "token": "inter-tok",
                "version": 1,
                "attachment_size_limit": 0,
                "authorizing_integration_owners": {},
                "entitlements": [],
                "user": { "id": caller.to_string(), "username": "u", "discriminator": "0" },
                "data": { "custom_id": custom_id, "component_type": 2 }
            })).unwrap()
        };

        // 0) update_cmd on drastic drift (missing rows) attaches [Get token, Re-import full history];
        //    in-sync returns 0 buttons.
        let (sync_tx, sync_rx) = tokio::sync::oneshot::channel();
        let sync_server = tokio::spawn(async move {
            let mut responses = Vec::new();
            let mut req_idx = 0usize;
            let mut done = sync_rx;
            loop {
                tokio::select! {
                    _ = &mut done => break,
                    accepted = listener.accept() => {
                        let (mut socket, _) = accepted?;
                        let mut req = Vec::new();
                        loop {
                            let mut buf = [0u8; 4096];
                            let n = socket.read(&mut buf).await?;
                            if n == 0 { break; }
                            req.extend_from_slice(&buf[..n]);
                            if let Some(end) = req.windows(4).position(|w| w == b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&req[..end]);
                                let len = headers.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                                if req.len() >= end + 4 + len {
                                    break;
                                }
                            }
                        }
                        let text = String::from_utf8_lossy(&req).into_owned();
                        let line = text.lines().next().unwrap_or_default().to_owned();
                        let body = text.split_once("\r\n\r\n").map(|(_, b)| b.to_owned()).unwrap_or_default();
                        if line.contains("/api/v10/interactions/") {
                            responses.push(body);
                            socket.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?;
                        } else if line.contains("/listen-count") {
                            // First 2 listen-count calls (drifted sync): 500 listens vs 0 stored -> drastic drift.
                            // Next 2 listen-count calls (in-sync): 0 listens vs 0 stored -> Current.
                            let count = if req_idx < 2 { 500 } else { 0 };
                            req_idx += 1;
                            let payload = format!(r#"{{"payload":{{"count":{count}}}}}"#);
                            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n{payload}", payload.len());
                            socket.write_all(resp.as_bytes()).await?;
                        } else if line.contains("/listens") {
                            let payload = r#"{"payload":{"listens":[]}}"#;
                            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n{payload}", payload.len());
                            socket.write_all(resp.as_bytes()).await?;
                        } else if line.contains("/1/export") {
                            // 403 stops retries immediately via `token_refused` so the background task ends without sleeping.
                            let payload = r#"{"code":403,"error":"test"}"#;
                            let resp = format!("HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 20\r\nConnection: close\r\n\r\n{payload}", payload.len());
                            socket.write_all(resp.as_bytes()).await?;
                        } else {
                            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}").await?;
                        }
                    }
                }
            }
            anyhow::Ok(responses)
        });

        let drifted_update = bot.update_cmd(&ctx, &db.user(id).await?, UpdateKind::Normal).await?;
        assert_eq!(drifted_update.components.len(), 1, "drastic drift shows re-import button");
        let in_sync_update = bot.update_cmd(&ctx, &db.user(id).await?, UpdateKind::Normal).await?;
        assert!(in_sync_update.components.is_empty(), "in-sync update shows no button");

        let shard = twilight_gateway::Shard::new(twilight_gateway::ShardId::ONE, String::new(), twilight_gateway::Intents::empty());
        let sender = shard.sender();

        // 1) Wrong user clicking reexp:c:9155 gets an ephemeral refusal (type 4).
        bot.on_interaction(&make_click(9999, "reexp:c:9155"), &sender, Instant::now(), None).await?;
        // 2) Stale card button when reexport_needed is false gets ephemeral "already in sync" (type 4).
        db.set_reexport_needed(id, false).await?;
        bot.on_interaction(&make_click(owner_id, "reexp:c:9155"), &sender, Instant::now(), None).await?;
        // 3) Tokenless owner clicking reexp:c:9155 while drifted AND busy still opens login modal (type 9).
        db.set_reexport_needed(id, true).await?;
        let busy = bot.ingest.claim(db.user(id).await?.discord_hash).unwrap();
        bot.on_interaction(&make_click(owner_id, "reexp:c:9155"), &sender, Instant::now(), None).await?;
        drop(busy);
        // 4) Token-stored owner clicking reexp:u:9155 while busy gets ephemeral busy reply (type 4).
        let id = db.upsert_user_opt(owner_id, "reexport-btn-user", "tok", true).await?;
        db.finish_index(id).await?;
        let busy = bot.ingest.claim(db.user(id).await?.discord_hash).unwrap();
        bot.on_interaction(&make_click(owner_id, "reexp:u:9155"), &sender, Instant::now(), None).await?;
        drop(busy);
        // 5) Token-stored owner clicking reexp:u:9155 when idle sends UpdateMessage (type 7) and starts export.
        bot.on_interaction(&make_click(owner_id, "reexp:u:9155"), &sender, Instant::now(), None).await?;
        tokio::time::timeout(Duration::from_secs(5), async {
            while !bot.index_notifications.lock().unwrap().is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }).await?;
        // 6) Token-stored owner clicking reexp:c:9155 when idle & drifted sends ephemeral (type 4) and starts export.
        // Step 5's 403 revoked the stored token, so restore it before testing the card button's happy path.
        let id = db.upsert_user_opt(owner_id, "reexport-btn-user", "tok", true).await?;
        db.finish_index(id).await?;
        db.set_reexport_needed(id, true).await?;
        bot.on_interaction(&make_click(owner_id, "reexp:c:9155"), &sender, Instant::now(), None).await?;
        tokio::time::timeout(Duration::from_secs(5), async {
            while !bot.index_notifications.lock().unwrap().is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }).await?;

        let _ = sync_tx.send(());
        let bodies = tokio::time::timeout(Duration::from_secs(5), sync_server).await???;
        assert!(bodies[0].contains(r#""type":4"#) && bodies[0].contains("Only the person who ran the command"), "{}", bodies[0]);
        assert!(bodies[1].contains(r#""type":4"#) && bodies[1].contains("already up to date"), "{}", bodies[1]);
        assert!(bodies[2].contains(r#""type":9"#) && bodies[2].contains(r#""custom_id":"login""#), "{}", bodies[2]);
        assert!(bodies[3].contains(r#""type":4"#) && bodies[3].contains("already downloading"), "{}", bodies[3]);
        assert!(bodies[4].contains(r#""type":7"#) && bodies[4].contains("Refreshing your full history"), "{}", bodies[4]);
        assert!(bodies[5].contains(r#""type":4"#) && bodies[5].contains("Refreshing your full history"), "{}", bodies[5]);

        db.delete_user(id).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn normal_update_auto_backfills_from_existing_export_when_history_version_is_old() -> Result<()> {
        use std::io::Write;
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let owner_id = 9156_i64;
        let id = db.upsert_user_opt(owner_id, "auto-backfill-user", "tok", true).await?;
        let sample: crate::lb::Listen = serde_json::from_str(
            r#"{"listened_at":60,"recording_msid":"m1","track_metadata":{"artist_name":"A","track_name":"T"}}"#,
        )?;
        let mut raw_listens: Vec<crate::lb::Listen> = (1..=10_001_i64)
            .map(|i| crate::lb::Listen {
                listened_at: (i * 60) as f64,
                recording_msid: Some(format!("m{i}")),
                track_metadata: sample.track_metadata.clone(),
            })
            .collect();
        // Only older listens need backfilling. The newest page already matches the export.
        for listen in &mut raw_listens[9_001..] {
            listen.track_metadata.service = Some("Navidrome".into());
        }
        db.store(id, db.intern(&raw_listens).await?, false).await?;
        db.finish_index(id).await?;
        // Simulate an already-indexed >10k account from before `HISTORY_VERSION = 1`.
        sqlx::query("UPDATE users SET history_version = 0 WHERE id = $1")
            .bind(id).execute(&db.0).await?;

        let newest_page: Vec<u8> = serde_json::json!({
            "payload": {
                "listens": (9_002..=10_001_i64).rev().map(|i| serde_json::json!({
                    "listened_at": i * 60,
                    "recording_msid": format!("m{i}"),
                    "track_metadata": { "artist_name": "A", "track_name": "T", "additional_info": {"music_service_name": "navidrome"} }
                })).collect::<Vec<_>>()
            }
        }).to_string().into_bytes();
        let created = (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10)).to_string();
        let until = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 29)).to_string();
        let list_with_export = serde_json::json!([{
            "export_id": 66, "status": "completed", "created": created, "available_until": until
        }]).to_string().into_bytes();
        let status = serde_json::json!({
            "export_id": 66, "status": "completed", "available_until": until
        }).to_string().into_bytes();
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("listens/2026/1.jsonl", zip::write::SimpleFileOptions::default())?;
        for i in 1..=10_001 {
            let ts = i * 60;
            writeln!(zip, r#"{{"listened_at":{ts},"recording_msid":"m{i}","track_metadata":{{"artist_name":"A","track_name":"T","additional_info":{{"music_service_name":"navidrome"}}}}}}"#)?;
        }
        let archive = zip.finish()?.into_inner();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?.to_string();
        let lb = crate::lb::Lb::with_base(&format!("http://{address}"), String::new());
        let mut bot = crate::meta::tests::bot(db.clone(), lb);
        bot.http = Arc::new(Client::builder().proxy(address, true).ratelimiter(None).build());
        let server = tokio::spawn(async move {
            let replies = [
                // Pass 1: no existing export -> does NOT queue POST /1/export/, returns backfill hint.
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listens?count=1000&min_ts=600059 ", "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listens?count=1000 ", "application/json", newest_page.clone()),
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/export/list ", "application/json", b"[]".to_vec()),
                // Pass 2: existing export #66 exists -> auto-starts FullReuse background import (no POST /1/export/).
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listens?count=1000&min_ts=600059 ", "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listens?count=1000 ", "application/json", newest_page.clone()),
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/export/list ", "application/json", list_with_export.clone()),
                // Background FullReuse task runs:
                ("GET /1/export/list ", "application/json", list_with_export),
                ("GET /1/export/66 ", "application/json", status),
                ("GET /1/export/66/download ", "application/zip", archive),
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listens?count=1000&min_ts=600059 ", "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/feedback/user/auto-backfill-user/get-feedback?count=100&offset=0 ", "application/json",
                    br#"{"feedback":[{"recording_mbid":"5da64f24-f9a1-4800-aaee-000000000901","score":1,"created":600060}],"total_count":1}"#.to_vec()),
                // Silent auto-backfill sends no DM on completion.
                // Pass 3: now at HISTORY_VERSION -> does NOT call /1/export/list at all.
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listens?count=1000&min_ts=600059 ", "application/json", br#"{"payload":{"listens":[]}}"#.to_vec()),
                ("GET /1/user/auto-backfill-user/listens?count=1000 ", "application/json", newest_page),
                ("GET /1/user/auto-backfill-user/listen-count ", "application/json", br#"{"payload":{"count":10001}}"#.to_vec()),
            ];
            for (expected, mime, body) in replies {
                let (mut socket, _) = listener.accept().await?;
                let mut req = Vec::new();
                loop {
                    let mut buf = [0; 4096];
                    let n = socket.read(&mut buf).await?;
                    if n == 0 { break; }
                    req.extend_from_slice(&buf[..n]);
                    if let Some(end) = req.windows(4).position(|w| w == b"\r\n\r\n") {
                        let headers = String::from_utf8_lossy(&req[..end]);
                        let len = headers.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                        if req.len() >= end + 4 + len { break; }
                    }
                }
                let head = String::from_utf8_lossy(&req);
                anyhow::ensure!(head.starts_with(expected), "expected {expected:?}, got {:?}", head.lines().next());
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-RateLimit-Remaining: 50\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                socket.write_all(header.as_bytes()).await?;
                socket.write_all(&body).await?;
            }
            anyhow::Ok(())
        });

        let ctx = Ctx { received: Instant::now(), discord_id: owner_id, guild: None, name: "Alice".into() };
        let pass1 = bot.update_cmd(&ctx, &db.user(id).await?, UpdateKind::Normal).await?;
        let d1 = pass1.embed.description.unwrap();
        assert!(d1.contains("missing app info") && pass1.components.len() == 1, "{d1}");

        let pass2 = bot.update_cmd(&ctx, &db.user(id).await?, UpdateKind::Normal).await?;
        let d2 = pass2.embed.description.unwrap();
        assert!(d2.contains("existing ListenBrainz export") && !d2.contains("DM"), "{d2}");
        let waited = tokio::time::timeout(Duration::from_secs(10), async {
            while !bot.index_notifications.lock().unwrap().is_empty() {
                if server.is_finished() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }).await;
        if waited.is_err() {
            anyhow::bail!("timed out waiting for backfill; import_status={:?}, server_finished={}", bot.ingest.import_status(id), server.is_finished());
        }
        if server.is_finished() {
            server.await??;
            anyhow::bail!("mock server ended before background backfill finished");
        }
        assert_eq!(db.user(id).await?.history_version, crate::db::HISTORY_VERSION);
        let backfilled = db.raw_since(id, 0).await?;
        assert!(backfilled.len() == 10_001 && backfilled.iter().all(|e| e.service != 0));
        assert_eq!(db.stored_feedback(id, "5da64f24-f9a1-4800-aaee-000000000901").await?, Some(1));

        let pass3 = bot.update_cmd(&ctx, &db.user(id).await?, UpdateKind::Normal).await?;
        let d3 = pass3.embed.description.unwrap();
        assert!(d3.contains(",update fresh") && !d3.contains("missing app info"), "{d3}");

        tokio::time::timeout(Duration::from_secs(5), server).await???;
        db.delete_user(id).await?;
        Ok(())
    }

    /// Real cards for the preview: stores `LB_USER`'s public listens of the last `LB_DAYS` days (default rob, 120)
    /// and runs the text commands against them. Writes target/cards-live.json and the attached pictures to
    /// target/card-live/, which `card_preview` draws. `TEST_DATABASE_URL=… cargo test -- --ignored live_cards`
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    #[ignore = "real ListenBrainz data"]
    async fn live_cards() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        crate::draw::fonts();
        let name = std::env::var("LB_USER").unwrap_or_else(|_| "rob".into());
        let days: i64 = std::env::var("LB_DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(120);
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let id = db.upsert_user(7301, &name, "token").await?;
        let lb = crate::lb::Lb::new(std::env::var("LB_TOKEN").unwrap_or_default());
        let mut after = jiff::Timestamp::now().as_second() - days * 86_400;
        let mut listens = Vec::new();
        for _ in 0..60 {
            let page = lb.listens_after(&name, after, crate::lb::Prio::Command, &mut None).await?;
            let Some(newest) = page.iter().map(|l| l.listened_at as i64).max() else { break };
            after = newest;
            listens.extend(page);
        }
        db.store(id, db.intern(&listens).await?, true).await?;
        db.finish_index(id).await?;
        let bot = crate::meta::tests::bot(db, lb);
        let ctx = Ctx { received: Instant::now(), discord_id: 7301, guild: None, name: "zoltrons".into() };
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/card-live");
        std::fs::create_dir_all(dir)?;
        let mut cards = Vec::new();
        for (word, rest) in [
            ("np", ""), ("gw", ""), ("gwa", ""), ("gwt", ""), ("o", ""), ("streak", ""), ("streaks", ""), ("gaps", ""),
            ("discoveries", ""), ("dd", ""), ("ll", ""), ("pace", ""), ("apc", ""), ("ms", ""), ("year", ""), ("recap", ""),
            ("receipt", ""), ("iceberg", ""), ("od", ""), ("comebacks", ""), ("movers", ""), ("otd", ""), ("obsessions", ""),
            ("growth", ""), ("decades", ""), ("clock", ""), ("lt", ""), ("hidden", ""), ("ug", ""), ("unlinked", ""),
            ("timezone", ""), ("c", ""), ("ac", "4x4 month"), ("help", ""),
        ] {
            let cmd = parse_text(word, rest).unwrap_or_else(|| panic!("{word}"));
            let out = bot.run_text(&ctx, ",", cmd).await;
            let mut files = serde_json::Map::new();
            for f in &out.files {
                let path = format!("{dir}/{word}-{}", f.filename);
                std::fs::write(&path, &f.file)?;
                files.insert(f.filename.clone(), path.into());
            }
            cards.push(serde_json::json!({ "name": format!(",{word} {rest}").trim_end(), "components": out.card(), "files": files }));
        }
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/target/cards-live.json"), serde_json::to_string(&cards)?)?;
        bot.db().delete_user(id).await?;
        Ok(())
    }

    #[test]
    fn caa_release_mbid_and_mb_first_release_parse_expected_values() {
        let rel = "9aff3b40-bc60-416e-a5a6-317075d5361c";
        let off = "11111111-1111-4000-8000-000000000001";
        assert_eq!(caa_release_mbid(Some(&format!("https://coverartarchive.org/release/{rel}/front-1200"))), Some(rel));
        assert_eq!(caa_release_mbid(Some("https://coverartarchive.org/release/not-a-uuid/front-1200")), None);
        assert_eq!(caa_release_mbid(Some("https://i.scdn.co/image/abc")), None);
        let bootleg_only = serde_json::json!({"releases": [{"id": rel, "status": "Bootleg"}]});
        assert_eq!(mb_first_release(&bootleg_only), Some(rel));
        let mixed = serde_json::json!({"releases": [{"id": "bad", "status": "Official"}, {"id": rel, "status": "Bootleg"}, {"id": off, "status": "Official"}]});
        assert_eq!(mb_first_release(&mixed), Some(off));
        let bad_official = serde_json::json!({"releases": [{"id": "bad", "status": "Official"}, {"id": rel, "status": "Bootleg"}]});
        assert_eq!(mb_first_release(&bad_official), Some(rel));
    }

    #[tokio::test]
    async fn mb_recording_links_covers_single_multi_and_release_discovery() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let rec_single = "d9f3b83d-f27a-411f-bae6-46e2f0e7a372";
        let rel_single = "9aff3b40-bc60-416e-a5a6-317075d5361c";
        let rec_multi = "11111111-1111-4000-8000-000000000010";
        let rel_multi = "11111111-1111-4000-8000-000000000011";
        let yt_single = "https://www.youtube.com/watch?v=pdEZSC_oN-Q";
        let yt_rec = "https://www.youtube.com/watch?v=tracklevel";
        let bc_album = "https://artist.bandcamp.com/album/bootleg";
        let single_body = serde_json::json!({
            "id": rel_single,
            "media": [{"format": "Digital Media", "track-count": 1}],
            "relations": [{"type": "free streaming", "ended": false, "url": {"resource": yt_single}}]
        }).to_string();
        let rec_single_body = serde_json::json!({
            "id": rec_single,
            "relations": [],
            "releases": [{"id": rel_single, "status": "Bootleg"}]
        }).to_string();
        let multi_rel_body = serde_json::json!({
            "id": rel_multi,
            "media": [{"format": "Digital Media", "track-count": 8}],
            "relations": [
                {"type": "free streaming", "ended": false, "url": {"resource": "https://www.youtube.com/watch?v=albumlevel"}},
                {"type": "purchase for download", "ended": false, "url": {"resource": bc_album}}
            ]
        }).to_string();
        let multi_rec_body = serde_json::json!({
            "id": rec_multi,
            "relations": [{"type": "free streaming", "ended": false, "url": {"resource": yt_rec}}],
            "releases": [{"id": rel_multi, "status": "Bootleg"}]
        }).to_string();
        let server = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else { break };
                let (sb, rsb, mrb, mrecb) = (single_body.clone(), rec_single_body.clone(), multi_rel_body.clone(), multi_rec_body.clone());
                tokio::spawn(async move {
                    let mut buf = [0u8; 2048];
                    let n = socket.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let (status, body) = if req.contains(rel_single) {
                        ("200 OK", sb.as_str())
                    } else if req.contains(rec_single) {
                        ("200 OK", rsb.as_str())
                    } else if req.contains(rel_multi) {
                        ("200 OK", mrb.as_str())
                    } else if req.contains(rec_multi) {
                        ("200 OK", mrecb.as_str())
                    } else {
                        ("404 Not Found", "{}")
                    };
                    let resp = format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                    let _ = socket.write_all(resp.as_bytes()).await;
                });
            }
        });
        // Use separate Lb instances so each case doesn't sleep 1 s on MB's per-IP quota.
        let make_lb = || crate::lb::Lb::with_base("http://127.0.0.1:9", String::new())
            .with_mb_base(&format!("http://{addr}/ws/2/"));
        // 1. Single-track release: returns YouTube in one MB call (no recording fetch needed).
        let lb1 = make_lb();
        let links = mb_recording_links(&lb1, rec_single, Some(rel_single)).await?;
        assert_eq!(links, vec![crate::platforms::TrackLink { platform: crate::platforms::Platform::YouTube, url: yt_single.into() }]);
        // 2. No release hint: discovers release from `mb_recording` and reuses cached `mb_release` on `lb1`.
        let links2 = mb_recording_links(&lb1, rec_single, None).await?;
        assert_eq!(links2, vec![crate::platforms::TrackLink { platform: crate::platforms::Platform::YouTube, url: yt_single.into() }]);
        // 3. Multi-track release: recording YouTube overrides release YouTube, Bandcamp kept from release.
        let lb2 = make_lb();
        let links3 = mb_recording_links(&lb2, rec_multi, Some(rel_multi)).await?;
        assert_eq!(links3, vec![
            crate::platforms::TrackLink { platform: crate::platforms::Platform::YouTube, url: yt_rec.into() },
            crate::platforms::TrackLink { platform: crate::platforms::Platform::Bandcamp, url: bc_album.into() },
        ]);
        server.abort();
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn recording_links_falls_back_to_musicbrainz_when_listenbrainz_returns_empty() -> Result<()> {
        let url = crate::db::test_database_url();
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let rec = "d9f3b83d-f27a-411f-bae6-46e2f0e7a372";
        let rel = "9aff3b40-bc60-416e-a5a6-317075d5361c";
        let yt = "https://www.youtube.com/watch?v=pdEZSC_oN-Q";
        let rel_body = serde_json::json!({
            "id": rel,
            "media": [{"format": "Digital Media", "track-count": 1}],
            "relations": [{"type": "free streaming", "ended": false, "url": {"resource": yt}}]
        }).to_string();
        let server = tokio::spawn(async move {
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().await?;
                let mut buf = [0u8; 2048];
                let n = socket.read(&mut buf).await?;
                let req = String::from_utf8_lossy(&buf[..n]);
                let body = if req.contains("/ws/2/release/") { rel_body.as_str() } else { "{}" };
                let resp = format!("HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 10\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                socket.write_all(resp.as_bytes()).await?;
            }
            anyhow::Ok(())
        });
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new())
            .with_mb_base(&format!("http://{addr}/ws/2/"));
        let bot = crate::meta::tests::bot(db, lb);
        let links = bot.recording_links(rec, Some(rel)).await;
        server.await??;
        assert_eq!(links, vec![crate::platforms::TrackLink { platform: crate::platforms::Platform::YouTube, url: yt.into() }]);
        assert_eq!(bot.links_cache.get(rec), Some(links));
        Ok(())
    }

    #[test]
    fn np_feedback_buttons_render_below_card_and_toggle_in_place() {
        let rec = "9f24c0f7-a644-4074-8fbd-a1dba03de129";
        let owner = 42_i64;
        let embed = EmbedBuilder::new()
            .color(COLOR)
            .author(EmbedAuthorBuilder::new("Now playing · zoltrons").url("https://listenbrainz.org/user/zoltrons/"))
            .description("**[Paranoid Android](https://listenbrainz.org/track/x/)**\n**Radiohead** · *OK Computer*\n-# Played <t:1764288000:R>")
            .footer(EmbedFooterBuilder::new("100 artist plays · 20 album plays · 5 track plays"))
            .thumbnail(twilight_util::builder::embed::ImageSource::url("https://coverartarchive.org/release/76df3287-6cda-33eb-8e9a-044b5e15ffdd/829521842-250.jpg").unwrap())
            .build();
        let sp = crate::platforms::TrackLink {
            platform: crate::platforms::Platform::Spotify,
            url: "https://open.spotify.com/track/6LgJvl0Xdtc73RJ1mmpotq".into(),
        };
        let mut emojis = HashMap::new();
        emojis.insert(
            crate::platforms::Platform::Spotify,
            twilight_model::channel::message::EmojiReactionType::Custom {
                animated: false,
                id: Id::new(123456),
                name: Some("spotify".into()),
            },
        );
        let (below, overflow) = crate::social::np_below(owner, Some(rec), None, std::slice::from_ref(&sp), &emojis);
        let out = Out {
            embed,
            components: vec![crate::social::np_wk_button(7)],
            below,
            overflow,
            files: Vec::new(),
            reexport_owner: None,
        };
        let mut components = out.card();
        assert_eq!(components.len(), 2, "card Container followed by top-level ActionRow below it");
        assert!(matches!(components[0], Component::Container(_)));
        assert!(matches!(components[1], Component::ActionRow(_)));
        twilight_validate::message::components(&components, true).unwrap();

        let track_text = |comps: &[Component]| -> String {
            let Component::Container(c) = &comps[0] else { panic!("expected container") };
            let Component::Section(s) = &c.components[0] else { panic!("expected section") };
            let Component::TextDisplay(t) = &s.components[0] else { panic!("expected text") };
            t.content.clone()
        };
        let styles = |comps: &[Component]| -> (ButtonStyle, ButtonStyle) {
            let Component::ActionRow(r) = &comps[1] else { panic!("expected action row below card") };
            let Component::Button(love) = &r.components[0] else { panic!("expected love button") };
            let Component::Button(hate) = &r.components[1] else { panic!("expected hate button") };
            (love.style, hate.style)
        };

        assert_eq!(styles(&components), (ButtonStyle::Secondary, ButtonStyle::Secondary));

        assert!(!update_np_card_feedback(&mut components, owner, rec, 1));
        assert!(track_text(&components).contains("**[Paranoid Android](https://listenbrainz.org/track/x/)** ❤️"));
        assert_eq!(styles(&components), (ButtonStyle::Success, ButtonStyle::Secondary));
        // The sibling textless Spotify Link button survives feedback toggles intact.
        let Component::ActionRow(r) = &components[1] else { panic!() };
        assert_eq!(r.components.len(), 3);
        assert!(matches!(&r.components[2], Component::Button(b) if b.style == ButtonStyle::Link && b.label.is_none() && b.url.as_deref() == Some(sp.url.as_str())));
        twilight_validate::message::components(&components, true).unwrap();

        assert!(!update_np_card_feedback(&mut components, owner, rec, -1));
        let text = track_text(&components);
        assert!(text.contains("**[Paranoid Android](https://listenbrainz.org/track/x/)** 💔") && !text.contains("❤️"));
        assert_eq!(styles(&components), (ButtonStyle::Secondary, ButtonStyle::Danger));
        twilight_validate::message::components(&components, true).unwrap();

        // Simulate Discord echoing an Overflow Menu (`type: 25`) that twilight deserialized as Unknown(25).
        if let Component::ActionRow(r) = &mut components[1] {
            r.components.pop();
            r.components.push(Component::Unknown(crate::card::OVERFLOW_MENU_TYPE));
        }
        assert!(update_np_card_feedback(&mut components, owner, rec, 0));
        let text = track_text(&components);
        assert!(!text.contains("❤️") && !text.contains("💔"));
        assert_eq!(styles(&components), (ButtonStyle::Secondary, ButtonStyle::Secondary));
        twilight_validate::message::components(&components, true).unwrap();
    }
}
