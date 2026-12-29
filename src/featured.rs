//! Changes the bot's avatar every hour to an album cover from a random user, like fmbot's "featured",
//! and serves `/featured` and `/featuredlog`.
//! Mode is picked at random: the user's recent listens, or their top albums of the week, month or all time.

use std::{
    collections::HashSet,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use tokio::sync::Mutex;
use twilight_http::Client;
use twilight_model::channel::message::{
    Component,
    component::{ActionRow, SelectMenu, SelectMenuOption, SelectMenuType},
};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFooterBuilder, ImageSource};

use crate::{
    bot::{Bot, COLOR, Ctx, Out, count, escape, link_text, login_first, num, reply},
    db::{FeaturedEntry, FeaturedScope, User},
    hist::{extract_mention, member_missing, roster_pending},
    ingest::Ingest,
};

const MODES: [(Option<&str>, &str); 4] = [
    (None, "Recent listens"),
    (Some("week"), "Weekly albums"),
    (Some("month"), "Monthly albums"),
    (Some("all_time"), "Overall albums"),
];
/// fmbot doesn't feature the same album again within 28 days.
const RECENT_SECS: i64 = 28 * 86_400;
/// Users tried per hour before giving up until the next hour.
const TRIES: usize = 5;
/// Entries shown per page in `/featuredlog`, matching fmbot.
const LOG_PAGE_SIZE: usize = 5;

/// Shared with the bot for `,featured block`. One lock, so the hourly change and the command never run at once.
#[derive(Default)]
pub struct Featured(Mutex<State>);

#[derive(Default)]
struct State {
    /// Release group of the current avatar.
    current: Option<String>,
}

impl State {
    async fn restore(&mut self, db: &crate::db::Db, avatar: Option<&twilight_model::util::image_hash::ImageHash>) -> Result<()> {
        if self.current.is_none() {
            self.current = db.featured_avatar().await?
                .filter(|(_, hash)| avatar.is_some_and(|avatar| avatar.to_string() == *hash))
                .map(|(release_group, _)| release_group);
        }
        Ok(())
    }
}

pub fn mode_label(mode: i16) -> &'static str {
    MODES.get(mode as usize).map_or("Featured", |(_, label)| *label)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeaturedView {
    User,
    Server,
    Global,
}

impl FeaturedView {
    pub fn code(self) -> &'static str {
        match self {
            Self::User => "u",
            Self::Server => "s",
            Self::Global => "g",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "u" | "user" | "self" => Some(Self::User),
            "s" | "server" | "members" | "member" | "m" | "guild" => Some(Self::Server),
            "g" | "global" | "all" => Some(Self::Global),
            _ => None,
        }
    }
}

/// Parses prefix arguments for `,featuredlog` / `,fl`: optional view keyword and/or `@user` mention.
pub fn parse_log_arg(arg: &str) -> (FeaturedView, Option<i64>) {
    let (target, rest) = extract_mention(arg);
    let view = rest
        .split_whitespace()
        .find_map(|w| FeaturedView::from_code(&w.to_ascii_lowercase()))
        .unwrap_or(FeaturedView::User);
    let target = if view == FeaturedView::User { target } else { None };
    (view, target)
}

/// Parses `fls:{owner}:{target_uid}` for the `/featuredlog` view switcher.
pub fn parse_log_select(id: &str) -> Option<(i64, i32)> {
    let mut p = id.strip_prefix("fls:")?.split(':');
    let parsed = (p.next()?.parse().ok()?, p.next()?.parse().ok()?);
    p.next().is_none().then_some(parsed)
}

/// Parses `flp:{owner}:{view_code}:{target_uid}:{page}:{slot}` for `/featuredlog` pagination.
pub fn parse_log_button(id: &str) -> Option<(i64, FeaturedView, i32, usize)> {
    let mut p = id.strip_prefix("flp:")?.split(':');
    let parsed = (
        p.next()?.parse().ok()?,
        FeaturedView::from_code(p.next()?)?,
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
    );
    let _slot: usize = p.next()?.parse().ok()?;
    p.next().is_none().then_some(parsed)
}

pub async fn run(featured: Arc<Featured>, http: Arc<Client>, ingest: Arc<Ingest>) {
    // A bot without any avatar gets one right away; otherwise restarts wait for the hour (avatar change limit).
    match async { anyhow::Ok(http.current_user().await?.model().await?) }.await {
        Ok(me) if me.avatar.is_none() => {
            if let Err(e) = rotate(&mut *featured.0.lock().await, &http, &ingest).await {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "first featured avatar failed");
            }
        }
        Ok(_) => {}
        Err(e) => tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "couldn't read the bot's avatar"),
    }
    loop {
        // On the hour, not at startup: frequent restarts would hit Discord's avatar change limit.
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        tokio::time::sleep(Duration::from_secs(3600 - now % 3600)).await;
        let mut state = featured.0.lock().await;
        if let Err(e) = rotate(&mut state, &http, &ingest).await {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "featured avatar failed");
        }
    }
}

impl Featured {
    /// Bans the current avatar's album and replaces it at once. If no replacement can be set, the avatar falls
    /// back to Discord's default, so a blocked (e.g. explicit) cover never stays up. Returns the reply text.
    pub async fn block(&self, http: &Client, ingest: &Ingest) -> Result<String> {
        let mut state = self.0.lock().await;
        if state.current.is_none() {
            let me = http.current_user().await?.model().await?;
            state.restore(&ingest.db, me.avatar.as_ref()).await?;
        }
        let Some(rg) = state.current.clone() else { return Ok("The current avatar has no saved album to block.".into()) };
        ingest.db.block_featured(&rg).await?;
        let why = match rotate(&mut state, http, ingest).await {
            Ok(Some(label)) => return Ok(format!("Blocked release group {rg}. New avatar: {label}.")),
            Ok(None) => "no new album was found".to_owned(),
            Err(e) => {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "featured avatar after block failed");
                format!("setting a new avatar failed ({e})")
            }
        };
        http.update_current_user().avatar(None).await?;
        state.current = None;
        ingest.db.set_featured_avatar(None).await?;
        Ok(format!("Blocked release group {rg}, but {why}; the avatar is back to Discord's default."))
    }
}

/// Picks the first fresh, unblocked album whose cover downloads cleanly.
async fn pick_cover<'a, F, Fut>(
    recent: &HashSet<String>, blocked: &HashSet<String>, albums: &'a [crate::lb::FeaturedAlbum],
    user: &str, mut fetch: F,
) -> Option<(&'a crate::lb::FeaturedAlbum, String)>
where
    F: FnMut(&'a str) -> Fut,
    Fut: std::future::Future<Output = Result<String>>,
{
    let fresh = |a: &&crate::lb::FeaturedAlbum| !recent.contains(&a.release_group) && !blocked.contains(&a.release_group);
    for album in albums.iter().filter(fresh) {
        match fetch(&album.cover).await {
            Ok(data) => return Some((album, data)),
            Err(error) => tracing::warn!(%user, release_group = %album.release_group, error = %crate::bot::redacted(error.as_ref()), "featured cover download failed"),
        }
    }
    None
}

/// Fetches candidate albums for the selected mode, falling back to recent listens when stats return empty (LB-2057/LB-2110).
async fn fetch_featured_albums(lb: &crate::lb::Lb, user: &str, mode: i32) -> Result<(usize, &'static str, Vec<crate::lb::FeaturedAlbum>)> {
    let mut mode_idx = (mode as usize) % MODES.len();
    let (range, mut mode_name) = MODES[mode_idx];
    let mut albums = lb.featured_albums(user, range).await?;
    if albums.is_empty() && range.is_some() {
        let recent_albums = lb.featured_albums(user, None).await?;
        if !recent_albums.is_empty() {
            albums = recent_albums;
            mode_idx = 0;
            mode_name = MODES[0].1;
        }
    }
    Ok((mode_idx, mode_name, albums))
}

/// Avatar canvas bounds: big enough for crisp badge text, small enough for fast Discord uploads.
const AVATAR_MIN_EDGE: u32 = 256;
const AVATAR_MAX_EDGE: u32 = 512;

/// Pre-cropped 512x512 iridescent glass bubble on pure black, composited with `Screen` blend mode.
const BUBBLE_JPG: &[u8] = include_bytes!("../assets/bubble.jpg");

fn bubble_overlay() -> &'static resvg::tiny_skia::Pixmap {
    static OVERLAY: std::sync::OnceLock<Arc<crate::covers::CoverImage>> = std::sync::OnceLock::new();
    &OVERLAY
        .get_or_init(|| {
            let decoded = crate::draw::decode_cover("image/jpeg", BUBBLE_JPG).expect("bundled bubble.jpg must decode");
            crate::covers::CoverImage::new(decoded, AVATAR_MAX_EDGE)
        })
        .pixels
}

/// Frames a center-cropped square copy of the cover inside the iridescent glass bubble
/// and returns a PNG data URI for Discord.
fn badge_avatar(kind: &str, bytes: &[u8]) -> Result<String> {
    use base64::Engine;
    use resvg::tiny_skia::{BlendMode, Color, FilterQuality, Pixmap, PixmapPaint, Transform};

    let decoded = crate::draw::decode_cover(kind, bytes)?;
    let tile = crate::covers::CoverImage::new(decoded, AVATAR_MAX_EDGE);
    let src_edge = tile.pixels.width();
    let size = src_edge.clamp(AVATAR_MIN_EDGE, AVATAR_MAX_EDGE);

    let mut canvas = Pixmap::new(size, size).ok_or_else(|| anyhow::anyhow!("avatar canvas allocation failed"))?;
    canvas.fill(Color::from_rgba8(0x0C, 0x0C, 0x10, 0xFF));

    let inset = size as f32 * 0.04;
    let cover_scale = (size as f32 * 0.92) / src_edge as f32;
    canvas.draw_pixmap(
        0,
        0,
        tile.pixels.as_ref(),
        &crate::covers::COVER_PAINT,
        Transform::from_scale(cover_scale, cover_scale).post_translate(inset, inset),
        None,
    );

    // Subtle spherical edge vignette so the cover curves into the glass rim without darkening the center.
    let shade = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 100 100">
  <defs>
    <radialGradient id="s" cx="50%" cy="50%" r="50%">
      <stop offset="68%" stop-color="#000000" stop-opacity="0"/>
      <stop offset="88%" stop-color="#000000" stop-opacity="0.28"/>
      <stop offset="97%" stop-color="#000000" stop-opacity="0.60"/>
      <stop offset="100%" stop-color="#0c0c10" stop-opacity="1"/>
    </radialGradient>
  </defs>
  <rect width="100" height="100" fill="url(#s)"/>
</svg>"##,
    );
    crate::draw::paint(&shade, &mut canvas.as_mut())?;

    let bubble = bubble_overlay();
    let bubble_scale = size as f32 / bubble.width() as f32;
    let paint = PixmapPaint { opacity: 0.68, blend_mode: BlendMode::Screen, quality: FilterQuality::Bilinear };
    canvas.draw_pixmap(0, 0, bubble.as_ref(), &paint, Transform::from_scale(bubble_scale, bubble_scale), None);

    let png = crate::draw::encode_opaque_png(canvas)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&png)))
}

pub(crate) async fn fetch_featured_avatar(lb: &crate::lb::Lb, url: &str) -> Result<String> {
    let (kind, bytes) = lb.image_bytes(url, 8 << 20).await?;
    tokio::task::spawn_blocking(move || badge_avatar(&kind, &bytes)).await?
}

/// Sets a new avatar and returns its "Album - Artist", or `None` when no user had a new album with a cover.
async fn rotate(state: &mut State, http: &Client, ingest: &Ingest) -> Result<Option<String>> {
    // shortcut: no automatic check for explicit covers (fmbot keeps a hand-made list too); the owner blocks them.
    let blocked = ingest.db.featured_blocked().await?;
    let recent = ingest.db.featured_recent_groups(RECENT_SECS).await?;
    let mut tried = Vec::with_capacity(TRIES);
    for _ in 0..TRIES {
        let Some((user_id, user, mode)) = ingest.db.featured_user(&tried).await? else {
            if tried.is_empty() {
                tracing::info!("featured: no eligible user");
            }
            return Ok(None);
        };
        tried.push(user_id);
        let (mode_idx, mode_name, albums) = match fetch_featured_albums(&ingest.lb, &user, mode).await {
            Ok(v) => v,
            Err(error) => {
                tracing::warn!(%user, error = %crate::bot::redacted(error.as_ref()), "featured album lookup failed");
                continue;
            }
        };
        let Some((album, data)) = pick_cover(&recent, &blocked, &albums, &user, |url| fetch_featured_avatar(&ingest.lb, url)).await else {
            continue;
        };
        let me = http.update_current_user().avatar(Some(&data)).await?.model().await?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        tracing::info!(%user, mode = mode_name, album = %album.label, release_group = %album.release_group, "featured avatar changed");
        let hash = me.avatar.as_ref().map(ToString::to_string);
        if hash.is_none() {
            tracing::warn!("Discord returned no avatar after updating it");
        }
        state.current = hash.as_ref().map(|_| album.release_group.clone());
        if let Err(error) = ingest.db.save_featured(now, user_id, mode_idx as i16, album, hash.as_deref()).await {
            tracing::warn!(error = %crate::bot::redacted(error.as_ref()), "couldn't save featured log entry");
        }
        return Ok(Some(album.label.clone()));
    }
    tracing::info!("featured: no new album with a cover after {TRIES} users");
    Ok(None)
}

fn format_album_artist(entry: &FeaturedEntry, sep: &str) -> String {
    let album = if uuid::Uuid::try_parse(&entry.release_group).is_ok() {
        format!("**[{}]({})**", link_text(&entry.album_name), crate::lb::page_url("album", &entry.release_group))
    } else {
        format!("**{}**", escape(&entry.album_name))
    };
    let artist = match entry.artist_mbid.as_deref().filter(|s| uuid::Uuid::try_parse(s).is_ok()) {
        Some(mbid) => format!("**[{}]({})**", link_text(&entry.artist_name), crate::lb::page_url("artist", mbid)),
        None => format!("**{}**", escape(&entry.artist_name)),
    };
    format!("{album}{sep}{artist}")
}

fn format_user_link(display: &str, lb_name: Option<&str>) -> String {
    match lb_name {
        Some(lb) => format!("**[{}]({})**", link_text(display), crate::lb::profile_url(lb)),
        None => format!("**{}**", escape(display)),
    }
}

fn format_log_entry(entry: &FeaturedEntry, view: FeaturedView) -> String {
    let mut lines = vec![format_album_artist(entry, " by ")];
    let mut meta = mode_label(entry.mode).to_owned();
    let display_user = match view {
        FeaturedView::User => None,
        FeaturedView::Server => entry.member_name.as_deref(),
        FeaturedView::Global => (!entry.private).then_some(entry.lb_name.as_deref()).flatten(),
    };
    if let Some(name) = display_user {
        meta.push_str(&format!(" from {}", format_user_link(name, entry.lb_name.as_deref())));
    }
    lines.push(meta);
    lines.push(format!("<t:{0}:f> · <t:{0}:R>", entry.featured_at));
    lines.join("\n")
}

fn view_select_menu(owner: i64, target_uid: i32, active: FeaturedView, in_guild: bool) -> Component {
    let mut options = vec![SelectMenuOption {
        default: active == FeaturedView::User,
        description: Some("Personal featured history".into()),
        emoji: None,
        label: "User".into(),
        value: FeaturedView::User.code().into(),
    }];
    if in_guild {
        options.push(SelectMenuOption {
            default: active == FeaturedView::Server,
            description: Some("Members of this server featured globally".into()),
            emoji: None,
            label: "Members".into(),
            value: FeaturedView::Server.code().into(),
        });
    }
    options.push(SelectMenuOption {
        default: active == FeaturedView::Global,
        description: Some("Everyone featured globally".into()),
        emoji: None,
        label: "Global".into(),
        value: FeaturedView::Global.code().into(),
    });
    Component::ActionRow(ActionRow {
        components: vec![Component::SelectMenu(SelectMenu {
            channel_types: None,
            custom_id: format!("fls:{owner}:{target_uid}"),
            default_values: None,
            disabled: false,
            id: None,
            kind: SelectMenuType::Text,
            max_values: Some(1),
            min_values: Some(1),
            options: Some(options),
            placeholder: Some("Select featured view".into()),
            required: None,
        })],
        id: None,
    })
}

impl Bot {
    /// `/featured` / `,featured` — shows the currently featured album (and the bot's avatar).
    pub(crate) async fn featured_cmd(&self, ctx: &Ctx, caller: Option<&User>) -> Result<Out> {
        let Some(entry) = self.db().current_featured().await? else {
            return Ok(reply("Nothing is currently featured yet. Check back at the top of the hour.").into());
        };
        let is_self = matches!((caller, entry.user_id), (Some(u), Some(uid)) if u.id == uid);
        let member_name = match (ctx.guild, entry.user_id) {
            (Some(g), Some(uid)) if !is_self => self
                .roster_read(Some(g), self.db().visible_member_name(g, uid))
                .await?
                .flatten(),
            _ => None,
        };
        let show_user = is_self || member_name.is_some() || !entry.private;

        let mut source_line = mode_label(entry.mode).to_owned();
        if show_user && let Some(lb) = entry.lb_name.as_deref() {
            source_line.push_str(&format!(" from {}", format_user_link(lb, Some(lb))));
        }

        let mut desc = format!("{}\n\n{source_line}\n-# Featured <t:{}:R>", format_album_artist(&entry, "\nby "), entry.featured_at);
        if is_self {
            let next_hour = (entry.featured_at / 3600 + 1) * 3600;
            desc.push_str(&format!("\n\n🥳 Congratulations, it's you! You'll be featured until <t:{next_hour}:t>."));
        } else if let Some(name) = member_name {
            desc.push_str(&format!("\n\n🥳 Congratulations! This user is in this server as **{}**.", escape(&name)));
        } else {
            desc.push_str(&format!("\n\n-# View your featured history with {}", self.cmd_mention("featuredlog")));
        }

        let accent = self.chart_cache.cached_accent(&entry.cover_url).unwrap_or(COLOR);
        let mut eb = EmbedBuilder::new()
            .color(accent)
            .title("Featured")
            .description(desc);
        if let Some(url) = crate::lb::safe_https_url(&entry.cover_url)
            && let Ok(thumb) = ImageSource::url(url)
        {
            eb = eb.thumbnail(thumb);
        }
        let odds = self.db().featured_odds().await?;
        if odds > 0 {
            eb = eb.footer(EmbedFooterBuilder::new(format!("Changes hourly · 1 in {} chance each hour", num(odds))));
        }
        Ok(eb.build().into())
    }

    /// `/featuredlog` / `,fl` — shows featured history for a user, server members, or globally.
    pub(crate) async fn featuredlog_cmd(
        &self, ctx: &Ctx, caller: Option<&User>, view: FeaturedView, target_discord: Option<i64>,
    ) -> Result<Out> {
        let target_uid = match view {
            FeaturedView::User => {
                let Some(caller) = caller else { return Ok(login_first()) };
                let (target, _, _) = match self.resolve_target(ctx, caller, target_discord).await? {
                    Ok(r) => r,
                    Err(e) => return Ok(e.into()),
                };
                if target.id == caller.id { 0 } else { target.id }
            }
            FeaturedView::Server | FeaturedView::Global => 0,
        };
        self.featuredlog_render(ctx, caller, view, target_uid, 0).await
    }

    /// Handles `/featuredlog` view switches and pagination clicks.
    pub(crate) async fn featuredlog_turn(
        &self, ctx: &Ctx, view: FeaturedView, target_uid: i32, page: usize,
    ) -> Result<Out> {
        let caller = self.registered(ctx).await?;
        self.featuredlog_render(ctx, caller.as_ref(), view, target_uid, page).await
    }

    async fn featuredlog_render(
        &self, ctx: &Ctx, caller: Option<&User>, view: FeaturedView, target_uid: i32, page: usize,
    ) -> Result<Out> {
        let title;
        let mut title_url: Option<String> = None;
        let mut footer_lines: Vec<String> = Vec::new();
        let (rows, total, empty_body): (Vec<FeaturedEntry>, i64, String);

        match view {
            FeaturedView::User => {
                let Some(caller) = caller else { return Ok(login_first()) };
                let (target, display_name, is_other) = if target_uid > 0 && target_uid != caller.id {
                    let Some(guild) = ctx.guild else { return Ok(member_missing().into()) };
                    let Some(name) = self.roster_read(Some(guild), self.db().member_name(guild, target_uid)).await? else {
                        return Ok(roster_pending().into());
                    };
                    let Some(name) = name else { return Ok(member_missing().into()) };
                    let Ok(user) = self.db().user(target_uid).await else { return Ok(reply("That account is gone.").into()) };
                    (user, name, true)
                } else {
                    (caller.clone(), ctx.name.clone(), false)
                };
                title = format!("Featured history · {display_name}");
                title_url = Some(crate::lb::profile_url(&target.lb_name));
                let (fetched, count_total) = self.load_featured_page(FeaturedScope::User(target.id), page).await?;
                if count_total == 0 {
                    let mut msg = if is_other {
                        format!("**{}** hasn't been featured yet.", escape(&display_name))
                    } else {
                        "You haven't been featured yet.".to_owned()
                    };
                    if !is_other && self.db().is_private(target.id).await? {
                        msg.push_str(&format!("\n\nYou have {} enabled, so you won't be picked for featured.", self.cmd_mention("privacy")));
                    } else if !is_other && !target.indexed {
                        msg.push_str("\n\nYou'll become eligible once your history finishes importing.");
                    } else {
                        let odds = self.db().featured_odds().await?;
                        if odds > 0 {
                            msg.push_str(&format!(
                                "\n\nEvery hour there's a **1 in {}** chance {} might be picked.",
                                num(odds),
                                if is_other { "they" } else { "you" },
                            ));
                        }
                    }
                    empty_body = msg;
                } else {
                    empty_body = String::new();
                    let odds = if count_total == 1 { self.db().featured_odds().await? } else { 0 };
                    let summary = match (is_other, count_total) {
                        (false, 1) if odds > 0 => format!("You've been featured once · 1 in {} hourly chance", num(odds)),
                        (true, 1) if odds > 0 => format!("Featured once · 1 in {} hourly chance", num(odds)),
                        (false, n) => format!("You've been featured {}", count(n, "time")),
                        (true, n) => format!("Featured {}", count(n, "time")),
                    };
                    footer_lines.push(summary);
                }
                rows = fetched;
                total = count_total;
            }
            FeaturedView::Server => {
                let Some(guild) = ctx.guild else {
                    return Ok(reply("Server featured history only works in servers.").into());
                };
                let gname = self.guild_names.read().unwrap().get(&guild).cloned();
                title = match gname {
                    Some(name) => format!("Members of {name} featured"),
                    None => "Server members featured".into(),
                };
                let Some((fetched, count_total)) = self.roster_read(Some(guild), self.load_featured_page(FeaturedScope::Guild(guild), page)).await? else {
                    return Ok(roster_pending().into());
                };
                rows = fetched;
                total = count_total;
                empty_body = "No members of this server have been featured yet.".into();
            }
            FeaturedView::Global => {
                title = "🌐 Global featured history".into();
                let (fetched, count_total) = self.load_featured_page(FeaturedScope::Global, page).await?;
                rows = fetched;
                total = count_total;
                empty_body = "Nobody has been featured yet.".into();
            }
        }

        let pages = ((total as usize).max(1)).div_ceil(LOG_PAGE_SIZE);
        let clamped_page = page.min(pages - 1);
        let description = if rows.is_empty() {
            empty_body
        } else {
            rows.iter().map(|e| format_log_entry(e, view)).collect::<Vec<_>>().join("\n\n")
        };

        let mut footer = Vec::new();
        if total > 0 {
            if pages > 1 {
                footer.push(format!("Page {}/{} · {} total", clamped_page + 1, pages, num(total)));
            } else if footer_lines.is_empty() {
                footer.push(format!("{} total", num(total)));
            }
        }
        footer.extend(footer_lines);

        let mut eb = EmbedBuilder::new()
            .color(COLOR)
            .title(title)
            .description(description);
        if let Some(url) = title_url {
            eb = eb.url(url);
        }
        if !footer.is_empty() {
            eb = eb.footer(EmbedFooterBuilder::new(footer.join("\n")));
        }

        let mut components = vec![view_select_menu(ctx.discord_id, target_uid, view, ctx.guild.is_some())];
        if pages > 1 {
            let prefix = format!("flp:{}:{}:{target_uid}", ctx.discord_id, view.code());
            components.push(crate::social::pager_row(&prefix, clamped_page, pages));
        }
        Ok(Out { embed: eb.build(), components, below: Vec::new(), overflow: None, files: Vec::new(), reexport_owner: None })
    }

    async fn load_featured_page(&self, scope: FeaturedScope, page: usize) -> Result<(Vec<FeaturedEntry>, i64)> {
        let limit = LOG_PAGE_SIZE as i64;
        let offset = page.saturating_mul(LOG_PAGE_SIZE).min(i64::MAX as usize) as i64;
        let (rows, total) = self.db().featured_log_page(scope, limit, offset).await?;
        if total > 0 && rows.is_empty() && page > 0 {
            let last_page = (total as usize - 1) / LOG_PAGE_SIZE;
            return self.db().featured_log_page(scope, limit, (last_page * LOG_PAGE_SIZE) as i64).await;
        }
        Ok((rows, total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serializes DB tests that share the singleton `featured_avatar` row.
    static AVATAR_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    fn sample_album(rg: &str, cover: &str, album: &str, artist: &str) -> crate::lb::FeaturedAlbum {
        crate::lb::FeaturedAlbum {
            release_group: rg.into(),
            cover: cover.into(),
            album: album.into(),
            artist: artist.into(),
            artist_mbid: Some("00000000-0000-0000-0000-000000000010".into()),
            label: format!("{album} - {artist}"),
        }
    }

    #[test]
    fn parse_featuredlog_args_and_ids() {
        assert_eq!(parse_log_arg(""), (FeaturedView::User, None));
        assert_eq!(parse_log_arg("<@42>"), (FeaturedView::User, Some(42)));
        assert_eq!(parse_log_arg("global"), (FeaturedView::Global, None));
        assert_eq!(parse_log_arg("members"), (FeaturedView::Server, None));
        assert_eq!(parse_log_arg("server"), (FeaturedView::Server, None));
        assert_eq!(parse_log_arg("global <@42>"), (FeaturedView::Global, None));
        assert_eq!(parse_log_select("fls:42:7"), Some((42, 7)));
        assert_eq!(parse_log_select("fls:42:7:extra"), None);
        assert_eq!(parse_log_select("fls:bad"), None);
        assert_eq!(parse_log_button("flp:42:g:0:3:2"), Some((42, FeaturedView::Global, 0, 3)));
        assert_eq!(parse_log_button("flp:42:s:5:1:0"), Some((42, FeaturedView::Server, 5, 1)));
        assert_eq!(parse_log_button("flp:42:u:5:0:0"), Some((42, FeaturedView::User, 5, 0)));
        assert_eq!(parse_log_button("flp:42:u:5:0"), None);
        assert_eq!(parse_log_button("flp:42:u:5:0:0:extra"), None);
    }

    #[test]
    fn badge_avatar_crops_squares_and_frames_with_bubble() -> Result<()> {
        use base64::Engine;
        let mut src = resvg::tiny_skia::Pixmap::new(1000, 800).unwrap();
        src.fill(resvg::tiny_skia::Color::from_rgba8(20, 40, 80, 255));
        let raw_jpeg = crate::draw::encode_jpeg(&src)?;

        let uri = badge_avatar("image/jpeg", &raw_jpeg)?;
        let b64 = uri.strip_prefix("data:image/png;base64,").expect("png data uri");
        let out_bytes = base64::engine::general_purpose::STANDARD.decode(b64)?;
        let out = crate::draw::decode_png(&out_bytes, AVATAR_MAX_EDGE)?;
        assert_eq!((out.width(), out.height()), (AVATAR_MAX_EDGE, AVATAR_MAX_EDGE));

        // Center preserves the album cover color (bubble interior is black; Screen with black is identity).
        let center_px = out.pixel(AVATAR_MAX_EDGE / 2, AVATAR_MAX_EDGE / 2).unwrap();
        assert!(
            [(center_px.red(), 20), (center_px.green(), 40), (center_px.blue(), 80)].iter().all(|&(got, want)| got.abs_diff(want) <= 5),
            "{center_px:?}"
        );

        // Rim shimmer highlights from bubble.jpg lift brightness well above the dark cover.
        let bright = (0..AVATAR_MAX_EDGE)
            .flat_map(|y| (0..AVATAR_MAX_EDGE).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let p = out.pixel(x, y).unwrap();
                p.red() > 130 || p.green() > 130 || p.blue() > 130
            })
            .count();
        assert!(bright > 1_000, "expected subtle rim shimmer highlights, got {bright}");

        // Tiny covers upscale cleanly to AVATAR_MIN_EDGE so the bubble stays sharp.
        let mut tiny = resvg::tiny_skia::Pixmap::new(64, 64).unwrap();
        tiny.fill(resvg::tiny_skia::Color::from_rgba8(10, 10, 10, 255));
        let tiny_uri = badge_avatar("image/png", &crate::draw::encode_opaque_png(tiny)?)?;
        let tiny_bytes = base64::engine::general_purpose::STANDARD.decode(tiny_uri.strip_prefix("data:image/png;base64,").unwrap())?;
        let tiny_out = crate::draw::decode_png(&tiny_bytes, AVATAR_MAX_EDGE)?;
        assert_eq!((tiny_out.width(), tiny_out.height()), (AVATAR_MIN_EDGE, AVATAR_MIN_EDGE));
        Ok(())
    }

    #[tokio::test]
    async fn featured_falls_back_to_recent_listens_when_stats_are_empty() -> Result<()> {
        const RECENT: &str = r#"{"payload":{"listens":[{"track_metadata":{"artist_name":"Radiohead","release_name":"OK Computer","track_name":"Airbag","mbid_mapping":{"caa_release_mbid":"11111111-1111-4000-8000-000000000002","caa_id":1,"release_group_mbid":"11111111-1111-4000-8000-000000000001"}}}]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[(204, 20, ""), (200, 19, RECENT)]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let (mode_idx, mode_name, albums) = fetch_featured_albums(&lb, "rob", 1).await?;
        assert_eq!((mode_idx, mode_name), (0, "Recent listens"));
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].album, "OK Computer");
        let paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert!(paths[0].contains("/stats/user/rob/release-groups") && paths[1].contains("/user/rob/listens"));
        Ok(())
    }

    #[tokio::test]
    async fn rotate_skips_failing_and_db_recent_covers() -> Result<()> {
        let recent = HashSet::from(["rg-recent".to_owned()]);
        let blocked = HashSet::new();
        let albums = vec![
            sample_album("rg-recent", "https://valid.example/recent.jpg", "Recent", "A"),
            sample_album("rg-broken", "https://invalid.example/broken.jpg", "Broken", "A"),
            sample_album("rg-working", "https://valid.example/ok.jpg", "Working", "A"),
        ];
        let (picked, data) = pick_cover(&recent, &blocked, &albums, "tester", |url| async move {
            if url.contains("broken") { anyhow::bail!("404") } else { Ok("data:image/png;base64,AA==".into()) }
        }).await.expect("third album succeeds");
        assert_eq!((picked.release_group.as_str(), data.as_str()), ("rg-working", "data:image/png;base64,AA=="));
        Ok(())
    }

    #[tokio::test]
    async fn restores_only_the_avatar_still_displayed_by_discord() -> Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let _guard = AVATAR_LOCK.lock().await;
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let hash = "0123456789abcdef0123456789abcdef";
        db.set_featured_avatar(Some(("saved-release-group", hash))).await?;
        let avatar = hash.parse()?;
        let mut restarted = State::default();
        restarted.restore(&db, Some(&avatar)).await?;
        assert_eq!(restarted.current.as_deref(), Some("saved-release-group"));
        let mut changed = State::default();
        changed.restore(&db, None).await?;
        assert!(changed.current.is_none(), "a manually cleared avatar must not restore the old album");
        let other = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".parse()?;
        changed.restore(&db, Some(&other)).await?;
        assert!(changed.current.is_none(), "a manually replaced avatar must not block the old album");
        db.set_featured_avatar(None).await?;
        Ok(())
    }

    #[tokio::test]
    async fn featured_and_featuredlog_end_to_end() -> Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let _guard = AVATAR_LOCK.lock().await;
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let tag = std::process::id() as i64;
        let d1 = 9_991_000_000 + tag;
        let d2 = 9_991_001_000 + tag;
        let d_unreg = 9_991_003_000 + tag;
        let guild = 9_991_002_000 + tag;
        let u1 = db.upsert_user(d1, &format!("feat-u1-{tag}"), "tok").await?;
        let u2 = db.upsert_user(d2, &format!("feat-u2-{tag}"), "tok").await?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
        for uid in [u1, u2] {
            db.finish_index(uid).await?;
            sqlx::query("UPDATE users SET last_ts = $2 WHERE id = $1").bind(uid).bind(now).execute(&db.0).await?;
        }
        db.add_members(guild, &[(d1, "Alice".into()), (d2, "Bob".into())]).await?;

        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        bot.roster_gate.lock().unwrap().mark_ready(guild);
        let rg = "11111111-1111-4000-8000-000000000001";
        let album = sample_album(rg, "https://coverartarchive.org/release/11111111-1111-4000-8000-000000000002/1-1200.jpg", "OK Computer", "Radiohead");
        let hash = "0123456789abcdef0123456789abcdef";
        let mut log_ids = Vec::new();
        for i in (1..6).rev() {
            let a = sample_album(
                &format!("11111111-1111-4000-8000-00000000010{i}"),
                "https://coverartarchive.org/release/11111111-1111-4000-8000-000000000002/1-1200.jpg",
                &format!("Album {i}"),
                "Artist",
            );
            log_ids.push(db.save_featured(now - i * 3600, u1, (i % 4) as i16, &a, Some(hash)).await?);
        }
        log_ids.push(db.save_featured(now, u1, 1, &album, Some(hash)).await?);

        // Recent groups from DB includes the saved album.
        assert!(db.featured_recent_groups(RECENT_SECS).await?.contains(rg));
        // featured_user skips `tried` and deprioritizes u1 (featured in last 24h) in favor of u2.
        let picked = db.featured_user(&[]).await?.expect("eligible user");
        if picked.0 == u1 || picked.0 == u2 {
            // If only our test users are active, u2 must win over recently-featured u1.
            assert_eq!(picked.0, u2);
        }
        assert_ne!(db.featured_user(&[u1]).await?.map(|x| x.0), Some(u1));

        let ctx_u1 = Ctx { received: std::time::Instant::now(), discord_id: d1, guild: Some(guild), name: "Alice".into() };
        let ctx_u2 = Ctx { received: std::time::Instant::now(), discord_id: d2, guild: Some(guild), name: "Bob".into() };
        let ctx_unreg = Ctx { received: std::time::Instant::now(), discord_id: d_unreg, guild: None, name: "Guest".into() };
        let user1 = db.user(u1).await?;
        let user2 = db.user(u2).await?;

        // 1. /featured shows congratulations for self and server-member callout for another member.
        let out_self = bot.featured_cmd(&ctx_u1, Some(&user1)).await?;
        twilight_validate::message::components(&out_self.card(), true)?;
        assert!(out_self.embed.description.as_deref().unwrap().contains("Congratulations, it's you!"));
        let out_other = bot.featured_cmd(&ctx_u2, Some(&user2)).await?;
        twilight_validate::message::components(&out_other.card(), true)?;
        assert!(out_other.embed.description.as_deref().unwrap().contains("Alice"));
        // Unregistered guest can still view /featured and /featuredlog Global, while User view prompts login.
        let out_guest = bot.featured_cmd(&ctx_unreg, None).await?;
        twilight_validate::message::components(&out_guest.card(), true)?;
        assert!(out_guest.embed.description.as_deref().unwrap().contains("OK Computer"));
        let log_guest_user = bot.featuredlog_cmd(&ctx_unreg, None, FeaturedView::User, None).await?;
        assert!(log_guest_user.embed.description.as_deref().unwrap().contains("Connect your ListenBrainz account"));

        // 2. /featuredlog User (paginated + huge page clamp), Server, and Global views all render valid V2 cards.
        let log_u1 = bot.featuredlog_cmd(&ctx_u1, Some(&user1), FeaturedView::User, None).await?;
        twilight_validate::message::components(&log_u1.card(), true)?;
        assert!(log_u1.embed.description.as_deref().unwrap().contains("OK Computer"));
        assert_eq!(log_u1.components.len(), 2, "select menu + pager row on 6 entries");
        let log_u1_p2 = bot.featuredlog_turn(&ctx_u1, FeaturedView::User, 0, 1).await?;
        twilight_validate::message::components(&log_u1_p2.card(), true)?;
        assert!(log_u1_p2.embed.description.as_deref().unwrap().contains("Album 5"));
        let log_clamped = bot.featuredlog_turn(&ctx_u1, FeaturedView::User, 0, usize::MAX).await?;
        twilight_validate::message::components(&log_clamped.card(), true)?;
        assert!(log_clamped.embed.description.as_deref().unwrap().contains("Album 5"));
        assert!(log_clamped.embed.footer.as_ref().unwrap().text.contains("Page 2/2"));

        let log_u2 = bot.featuredlog_cmd(&ctx_u2, Some(&user2), FeaturedView::User, None).await?;
        twilight_validate::message::components(&log_u2.card(), true)?;
        assert!(log_u2.embed.description.as_deref().unwrap().contains("haven't been featured yet"));
        let log_srv = bot.featuredlog_cmd(&ctx_u2, Some(&user2), FeaturedView::Server, None).await?;
        twilight_validate::message::components(&log_srv.card(), true)?;
        assert!(log_srv.embed.description.as_deref().unwrap().contains("Alice"));
        let log_glb = bot.featuredlog_cmd(&ctx_u2, Some(&user2), FeaturedView::Global, None).await?;
        twilight_validate::message::components(&log_glb.card(), true)?;
        assert!(log_glb.embed.description.as_deref().unwrap().contains(&user1.lb_name));

        // 3. Enabling /privacy hides username from global view, while user count remains.
        db.set_private(u1, true).await?;
        let log_glb_priv = bot.featuredlog_cmd(&ctx_u2, Some(&user2), FeaturedView::Global, None).await?;
        assert!(!log_glb_priv.embed.description.as_deref().unwrap().contains(&user1.lb_name));
        assert_eq!(db.user_featured_count(u1).await?, 6);

        // 4. Blocking release group hides it from /featured and /featuredlog.
        db.block_featured(rg).await?;
        assert!(db.current_featured().await?.is_none());
        assert_eq!(db.user_featured_count(u1).await?, 5);

        // 5. Switching LB account unlinks prior featured_log rows so they aren't attributed to the new account.
        db.upsert_user(d1, &format!("feat-u1-new-{tag}"), "tok2").await?;
        assert_eq!(db.user_featured_count(u1).await?, 0);

        // 6. save_featured with avatar_hash = None clears featured_avatar so stale covers never linger.
        let id_no_av = db.save_featured(now + 10, u2, 0, &album, None).await?;
        log_ids.push(id_no_av);
        assert!(db.featured_avatar().await?.is_none());

        // 7. Deleting a user unlinks their featured_log entries via ON DELETE SET NULL.
        db.delete_user(u2).await?;
        let orphaned: Option<i32> = sqlx::query_scalar("SELECT user_id FROM featured_log WHERE id = $1")
            .bind(id_no_av).fetch_one(&db.0).await?;
        assert_eq!(orphaned, None);

        // Clean up test rows.
        db.set_featured_avatar(None).await?;
        sqlx::query("DELETE FROM featured_log WHERE id = ANY($1)").bind(&log_ids).execute(&db.0).await?;
        sqlx::query("DELETE FROM featured_block WHERE release_group = $1").bind(rg).execute(&db.0).await?;
        db.delete_user(u1).await?;
        Ok(())
    }
}
