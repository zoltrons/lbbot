//! Native ListenBrainz Explore & Discovery commands that go beyond Last.fm:
//! personalized fresh releases, artist world map, collaborative filtering recs,
//! Troi/Weekly Jams playlists, LB Radio, and official Year in Music stats.

use anyhow::Result;
use twilight_model::channel::message::{
    Component, EmojiReactionType,
    component::{ActionRow, Button, ButtonStyle},
};
use twilight_util::builder::embed::{EmbedBuilder, EmbedFooterBuilder, ImageSource};

use crate::{
    bot::{ARCHIVE_COLOR, Bot, COLOR, Ctx, Out, bold_count, count, escape, link_text, num, reply},
    db::{Kind, User},
    hist::{extract_mention, lb_user, numbered, opts},
};

pub(crate) const COLOR_MODAL_ID: &str = "explore_color";

/// Button that opens Discord's native Color Picker modal (`type: 28`), pre-filled with `hex`.
pub(crate) fn color_picker_button(hex: &str, label: &str) -> Component {
    Component::ActionRow(ActionRow {
        components: vec![Component::Button(Button {
            custom_id: Some(format!("ecolor:{hex}")),
            disabled: false,
            emoji: Some(EmojiReactionType::Unicode { name: "🎨".into() }),
            id: None,
            label: Some(label.to_owned()),
            sku_id: None,
            style: ButtonStyle::Secondary,
            url: None,
        })],
        id: None,
    })
}

/// Parses `ecolor:{hex}` into an RGB integer (`0x000000..=0xFFFFFF`).
pub(crate) fn parse_color_button(id: &str) -> Option<u32> {
    let hex = id.strip_prefix("ecolor:")?;
    (hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(hex, 16).ok())
        .flatten()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExploreCmd {
    Fresh { days: Option<i64>, arg: String },
    Map { arg: String },
    Recs { arg: String },
    Playlists { arg: String },
    Radio { prompt: String, mode: String },
    Color { hex: String },
    Yim { year: Option<i32>, arg: String },
    Trending { kind: Kind, period: String },
    Listeners { kind: Kind, query: Option<String>, period: String },
    Genres { arg: String },
    Eras { arg: String },
}

fn recording_badge((plays, score): (i64, i16)) -> String {
    let mut badge = if score == 1 { " ❤️".to_owned() } else { String::new() };
    if plays > 0 { badge.push_str(&format!(" · {}", count(plays, "play"))); }
    badge
}

fn discovery_order(ids: &mut Vec<&str>, context: &std::collections::HashMap<String, (i64, i16)>) {
    let mut seen = std::collections::HashSet::new();
    ids.retain(|&id| seen.insert(id) && context.get(id).is_none_or(|&(_, score)| score != -1));
    // Preserve ListenBrainz ranking within each group.
    ids.sort_by_key(|&id| context.get(id).is_some_and(|&(plays, score)| plays > 0 || score == 1));
    ids.truncate(10);
}

impl Bot {
    pub(crate) async fn explore(&self, ctx: &Ctx, caller: Option<&User>, cmd: ExploreCmd) -> Result<Out> {
        match cmd {
            ExploreCmd::Radio { prompt, mode } => self.explore_radio(caller, &prompt, &mode).await,
            ExploreCmd::Color { hex } => self.explore_color(&hex).await,
            ExploreCmd::Trending { kind, period } => self.explore_trending(kind, &period).await,
            ExploreCmd::Listeners { kind, query, period } => self.explore_listeners(caller, kind, query, &period).await,
            ExploreCmd::Fresh { days, arg } => match caller {
                Some(u) => self.explore_fresh(ctx, u, days, &arg).await,
                None => Ok(crate::bot::login_first()),
            },
            ExploreCmd::Map { arg } => match caller {
                Some(u) => self.explore_map(ctx, u, &arg).await,
                None => Ok(crate::bot::login_first()),
            },
            ExploreCmd::Recs { arg } => match caller {
                Some(u) => self.explore_recs(ctx, u, &arg).await,
                None => Ok(crate::bot::login_first()),
            },
            ExploreCmd::Playlists { arg } => match caller {
                Some(u) => self.explore_playlists(ctx, u, &arg).await,
                None => Ok(crate::bot::login_first()),
            },
            ExploreCmd::Yim { year, arg } => match caller {
                Some(u) => self.explore_yim(ctx, u, year, &arg).await,
                None => Ok(crate::bot::login_first()),
            },
            ExploreCmd::Genres { arg } => match caller {
                Some(u) => self.explore_genres(ctx, u, &arg).await,
                None => Ok(crate::bot::login_first()),
            },
            ExploreCmd::Eras { arg } => match caller {
                Some(u) => self.explore_eras(ctx, u, &arg).await,
                None => Ok(crate::bot::login_first()),
            },
        }
    }

    /// Whose ListenBrainz page a command reads, as (username, name to show): an `@user` of this server, a typed
    /// ListenBrainz username (time periods aside), else the caller.
    pub(crate) async fn resolve_lb_target(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Result<(String, String), Out>> {
        let (target_id, rest) = extract_mention(arg);
        match (target_id, lb_user(&rest)) {
            (None, Some(lb)) => Ok(Ok((lb.clone(), lb))),
            (target, _) => match self.resolve_target(ctx, caller, target).await? {
                Ok((u, name, _)) => Ok(Ok((u.lb_name, name))),
                Err(e) => Ok(Err(e.into())),
            },
        }
    }

    async fn explore_fresh(&self, ctx: &Ctx, caller: &User, days: Option<i64>, arg: &str) -> Result<Out> {
        let mut days = days.unwrap_or(14);
        let mut rest_words = Vec::new();
        for w in arg.split_whitespace() {
            if let Ok(n) = w.trim_end_matches('d').parse::<i64>()
                && (1..=90).contains(&n)
            {
                days = n;
            } else {
                rest_words.push(w);
            }
        }
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, &rest_words.join(" ")).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let releases = match self.ingest.lb.fresh_releases(&lb_name, days).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if releases.is_empty() {
            return Ok(reply(format!("No fresh releases found for **{}** within {days} days.", escape(&display))).into());
        }
        let cover = releases.iter().find_map(|r| r.cover.as_deref());
        let shown = &releases[..releases.len().min(15)];
        let lines = shown.iter().map(|r| {
            let rel = crate::draw::clip(&r.release_name, 90);
            let artist = crate::draw::clip(&r.artist_name, 70);
            let title = match r.release_group_mbid.as_deref() {
                Some(mbid) => format!("[{}]({})", link_text(&rel), crate::lb::page_url("album", mbid)),
                None => escape(&rel),
            };
            let kind = r.primary_type.as_deref().map(|t| format!(" · {t}")).unwrap_or_default();
            let date = if r.release_date.is_empty() { String::new() } else { format!(" · {}", r.release_date) };
            format!("**{title}** — {}{kind}{date}", escape(&artist))
        });
        let mut e = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("New releases ({days}d window) · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} from your artists on ListenBrainz", count(releases.len(), "release"))));
        if let Some(url) = cover
            && let Ok(img) = ImageSource::url(crate::lb::thumb(url, crate::lb::CARD_COVER_PX))
        {
            e = e.thumbnail(img);
        }
        Ok(e.build().into())
    }

    async fn explore_map(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (range, label) = crate::social::lb_range(opts(arg).period.and_then(|p| p.0));
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let rows = match self.ingest.lb.artist_map(&lb_name, range).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if rows.is_empty() {
            return Ok(reply(format!("ListenBrainz has no artist country map for **{}** ({label}) yet.", escape(&display))).into());
        }
        let max_artists = rows[0].artist_count.max(1);
        let total: i64 = rows.iter().map(|r| r.artist_count).sum();
        let lines = rows.iter().take(15).map(|r| {
            let bar = bar(r.artist_count, max_artists);
            let plays = if r.listen_count > 0 { format!(" · {}", count(r.listen_count, "play")) } else { String::new() };
            format!("`{bar}` {} **{}** · {} ({:.1}%){plays}", country_flag(&r.country), country_label(&r.country), count(r.artist_count, "artist"), crate::fun::percent(r.artist_count as f64, total as f64))
        });
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Artist map ({label}) · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} mapped across {} {} · ListenBrainz", count(total, "artist"), rows.len(), if rows.len() == 1 { "country" } else { "countries" })))
            .build();
        Ok(e.into())
    }

    async fn explore_recs(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let recs = match self.ingest.lb.cf_recommendations(&lb_name, 30).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if recs.is_empty() {
            return Ok(reply(format!("No recommendations from ListenBrainz for **{}** yet.", escape(&display))).into());
        }
        let mut ids: Vec<&str> = recs.iter().map(|(id, _)| id.as_str()).collect();
        let context = self.db().recording_context(caller, &ids).await?;
        if context.is_empty() { return Ok(crate::hist::account_changed().into()) }
        discovery_order(&mut ids, &context);
        if ids.is_empty() {
            return Ok(reply("No recommendations left after applying your ListenBrainz feedback.").into());
        }
        let titles = self.ingest.lb.recording_titles(&ids).await.unwrap_or_default();
        let lines = ids.iter().map(|&mbid| {
            let mut line = match titles.get(mbid) {
                Some((title, artist)) => format!(
                    "**[{}]({})** — {}",
                    link_text(&crate::draw::clip(title, 90)),
                    crate::lb::page_url("track", mbid),
                    escape(&crate::draw::clip(artist, 70)),
                ),
                None => format!("[{mbid}]({})", crate::lb::page_url("track", mbid)),
            };
            if let Some(&data) = context.get(mbid) { line.push_str(&recording_badge(data)); }
            line
        });
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Recommendations · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("Recommended by ListenBrainz · Unplayed songs first · Uses {}'s plays & loves", caller.lb_name)))
            .build();
        Ok(e.into())
    }

    async fn explore_playlists(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let lists = match self.ingest.lb.playlists_createdfor(&lb_name, 10).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if lists.is_empty() {
            return Ok(reply(format!("No ListenBrainz playlists for **{}** yet.", escape(&display))).into());
        }
        let lines = lists.iter().map(|p| {
            let title = crate::draw::clip(&p.title, 120);
            let name = match p.url.as_deref() {
                Some(url) => format!("[{}]({url})", link_text(&title)),
                None => escape(&title),
            };
            let date = p.date.as_deref().map(|d| format!(" · {d}")).unwrap_or_default();
            format!("**{name}**{date}")
        });
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Playlists for {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new("ListenBrainz Weekly Jams, Exploration & Daily Jams"))
            .build();
        Ok(e.into())
    }

    async fn explore_radio(&self, caller: Option<&User>, prompt: &str, mode: &str) -> Result<Out> {
        let prompt = prompt.trim();
        if prompt.is_empty() {
            return Ok(reply("Give an LB Radio prompt, e.g. `,radio artist:Radiohead` or `,radio tag:shoegaze`.").into());
        }
        let mode: &'static str = match mode {
            "medium" => "medium",
            "hard" => "hard",
            _ => "easy",
        };
        let (radio, mode_label) = match fetch_radio(&self.ingest.lb, prompt, mode).await {
            Ok(v) => v,
            Err(e) if crate::lb::unauthorized(&e) => {
                return Ok(reply("ListenBrainz Radio requires a ListenBrainz token. Save yours with `/login` (choose **Keep encrypted**) or ask the bot host to set `LB_TOKEN`.").into());
            }
            Err(e) if crate::lb::bad_request(&e) => {
                return Ok(reply(format!("ListenBrainz Radio couldn't understand `{}`. Try `artist:Radiohead`, `tag:shoegaze`, or `user:rob`.", escape(&crate::draw::clip(prompt, 120)))).into());
            }
            Err(e) => return Err(e),
        };
        if radio.tracks.is_empty() {
            let note = radio.feedback.first().map(|s| format!("\n{}", escape(&crate::draw::clip(s, 300)))).unwrap_or_default();
            return Ok(reply(format!("LB Radio returned no tracks for `{}`.{note}", escape(&crate::draw::clip(prompt, 120)))).into());
        }
        let mut footer = format!("ListenBrainz Radio · {mode_label} mode · {}", count(radio.tracks.len(), "track"));
        let context = if let Some(user) = caller {
            let ids: Vec<_> = radio.tracks.iter().take(15).filter_map(|r| r.2.as_deref()).collect();
            let data = self.db().recording_context(user, &ids).await?;
            if data.values().any(|&(n, score)| n > 0 || score == 1) {
                footer.push_str(&format!(" · Play counts & loves from {}'s library", user.lb_name));
            }
            data
        } else { Default::default() };
        let lines = radio.tracks.iter().take(15).map(|(title, artist, mbid)| {
            let title = crate::draw::clip(title, 90);
            let artist = crate::draw::clip(artist, 70);
            let name = match mbid.as_deref() {
                Some(id) => format!("[{}]({})", link_text(&title), crate::lb::page_url("track", id)),
                None => escape(&title),
            };
            let badge = mbid.as_ref().and_then(|id| context.get(id)).copied().map(recording_badge).unwrap_or_default();
            format!("**{name}** — {}{badge}", escape(&artist))
        });
        let e = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("📻 {}", escape(&crate::draw::clip(&radio.title, 200))))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(footer))
            .build();
        Ok(e.into())
    }

    async fn explore_color(&self, raw: &str) -> Result<Out> {
        let hex = raw.trim().trim_start_matches('#').to_ascii_lowercase();
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let msg = if hex.is_empty() {
                "Pick a color below to find albums with matching cover art, or pass a hex code like `,color #ec6544`."
            } else {
                "Give a 6-digit hex color like `,color #ec6544`, or use the color picker below."
            };
            return Ok(Out {
                embed: reply(msg),
                components: vec![color_picker_button("ec6544", "Pick color")],
                below: Vec::new(),
                overflow: None,
                files: Vec::new(),
                reexport_owner: None,
            });
        }
        let accent = u32::from_str_radix(&hex, 16).unwrap_or(COLOR);
        let releases = self.ingest.lb.explore_color(&hex).await?;
        if releases.is_empty() {
            return Ok(Out {
                embed: reply(format!("ListenBrainz found no albums matching `#{hex}`.")),
                components: vec![color_picker_button(&hex, "Pick another color")],
                below: Vec::new(),
                overflow: None,
                files: Vec::new(),
                reexport_owner: None,
            });
        }
        let cover = releases.iter().find_map(|r| r.cover.as_deref());
        let lines = releases.iter().take(12).map(|r| {
            let rel = crate::draw::clip(&r.release_name, 90);
            let artist = crate::draw::clip(&r.artist_name, 70);
            let name = match r.release_mbid.as_deref() {
                Some(mbid) => format!("[{}](https://musicbrainz.org/release/{mbid})", link_text(&rel)),
                None => escape(&rel),
            };
            format!("**{name}** — {}", escape(&artist))
        });
        let mut e = EmbedBuilder::new()
            .color(accent)
            .title(format!("🎨 Albums matching #{hex}"))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new("ListenBrainz cover art color index"));
        if let Some(url) = cover
            && let Ok(img) = ImageSource::url(crate::lb::thumb(url, crate::lb::CARD_COVER_PX))
        {
            e = e.thumbnail(img);
        }
        Ok(Out {
            embed: e.build(),
            components: vec![color_picker_button(&hex, "Pick color")],
            below: Vec::new(),
            overflow: None,
            files: Vec::new(),
            reexport_owner: None,
        })
    }

    async fn explore_yim(&self, ctx: &Ctx, caller: &User, year: Option<i32>, arg: &str) -> Result<Out> {
        let mut year = year;
        let mut rest = Vec::new();
        for w in arg.split_whitespace() {
            if year.is_none() && let Ok(y) = w.parse::<i32>() && (2015..=2100).contains(&y) {
                year = Some(y);
            } else {
                rest.push(w);
            }
        }
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, &rest.join(" ")).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let body = match self.ingest.lb.year_in_music(&lb_name, year).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        let data = &body["payload"]["data"];
        if !data.is_object() {
            return Ok(reply(format!("ListenBrainz has no Year in Music data for **{}**{}.",
                escape(&display), year.map(|y| format!(" ({y})")).unwrap_or_default())).into());
        }
        let y = body["payload"]["year"].as_i64().or_else(|| year.map(i64::from)).unwrap_or(0);
        let mut lines = Vec::new();
        let mut headline = Vec::new();
        if let Some(n) = data["total_listen_count"].as_i64() {
            headline.push(bold_count(n, "listen"));
        }
        if let Some(n) = data["total_artists_count"].as_i64() {
            headline.push(bold_count(n, "artist"));
        }
        if let Some(n) = data["total_new_artists_discovered"].as_i64() {
            headline.push(format!("**{}** new artists", num(n)));
        }
        if !headline.is_empty() {
            lines.push(headline.join(" · "));
        }
        if let Some(day) = data["day_of_week"].as_str() {
            lines.push(format!("Busiest weekday: **{day}**"));
        }
        if let Some(genres) = data["top_genres"].as_array()
            && !genres.is_empty()
        {
            let g: Vec<String> = genres.iter().take(6).filter_map(|v| v["genre"].as_str()).map(|s| escape(&crate::draw::clip(s, 40))).collect();
            if !g.is_empty() {
                lines.push(format!("\n**Top genres**\n{}", g.join(", ")));
            }
        }
        if let Some(rels) = data["new_releases_of_top_artists"].as_array()
            && !rels.is_empty()
        {
            let list: Vec<String> = rels.iter().take(5).filter_map(|r| {
                let title = crate::draw::clip(r["title"].as_str()?, 90);
                let artist = crate::draw::clip(r["artist_credit_name"].as_str().unwrap_or("?"), 70);
                Some(format!("• **{}** — {}", escape(&title), escape(&artist)))
            }).collect();
            if !list.is_empty() {
                lines.push(format!("\n**New releases from your top artists**\n{}", list.join("\n")));
            }
        }
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Year in Music {y} · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(if lines.is_empty() { "No Year in Music summary available.".into() } else { lines.join("\n") })
            .footer(EmbedFooterBuilder::new("Official ListenBrainz Year in Music stats"))
            .build();
        Ok(e.into())
    }

    async fn explore_trending(&self, kind: Kind, period: &str) -> Result<Out> {
        let days = if period.trim().is_empty() { Some(7) } else { opts(period).period.and_then(|p| p.0) };
        let (range, label) = crate::social::lb_range(days);
        let (endpoint, page_kind, plural) = match kind {
            Kind::Artist => ("artists", "artist", "artists"),
            Kind::Album => ("release-groups", "album", "albums"),
            Kind::Track => ("recordings", "track", "tracks"),
        };
        let rows = self.ingest.lb.sitewide_stats(endpoint, range, 15).await?;
        if rows.is_empty() {
            return Ok(reply(format!("ListenBrainz has no sitewide top {plural} for {label} right now.")).into());
        }
        let cover = rows.iter().find_map(|r| r.cover.as_deref());
        let lines = rows.iter().map(|r| {
            let name = crate::draw::clip(&r.name, 80);
            let title = match r.mbid.as_deref() {
                Some(id) => format!("[{}]({})", link_text(&name), crate::lb::page_url(page_kind, id)),
                None => escape(&name),
            };
            match r.artist.as_deref() {
                Some(a) => format!("**{title}** — {} · {}", escape(&crate::draw::clip(a, 60)), count(r.listens, "play")),
                None => format!("**{title}** · {}", count(r.listens, "play")),
            }
        });
        let mut e = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("Trending {plural} ({label})"))
            .url("https://listenbrainz.org/explore/")
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} across the top {} {plural} · ListenBrainz", count(rows.iter().map(|r| r.listens).sum::<i64>(), "play"), rows.len())));
        if let Some(url) = cover
            && let Ok(img) = ImageSource::url(crate::lb::thumb(url, crate::lb::CARD_COVER_PX))
        {
            e = e.thumbnail(img);
        }
        Ok(e.build().into())
    }

    async fn explore_listeners(&self, caller: Option<&User>, kind: Kind, query: Option<String>, period: &str) -> Result<Out> {
        let (range, label) = crate::social::lb_range(opts(period).period.and_then(|p| p.0));
        let (entity, page_kind) = match kind {
            Kind::Album => ("release-group", "album"),
            _ => ("artist", "artist"),
        };
        let resolved = match query.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(q) => {
                if let Some(id) = crate::names::uuid(&serde_json::Value::String(q.to_owned())) {
                    Some((id, q.to_owned()))
                } else if kind == Kind::Album {
                    let Some((artist, album)) = q.split_once(" - ") else {
                        return Ok(reply("Format: `Artist - Album` (or a release-group MBID).").into());
                    };
                    let mbid = match self.db().find(Kind::Album, artist.trim(), Some(album.trim())).await.ok().flatten() {
                        Some((id, _)) => self.db().album_covers(&[id]).await.ok().and_then(|mut m| m.remove(&id)).and_then(|c| c.group),
                        None => None,
                    };
                    mbid.map(|id| (id, q.to_owned()))
                } else {
                    self.stored_artist_mbid(q).await.map(|id| (id, q.to_owned()))
                }
            }
            None => {
                let Some(user) = caller else { return Ok(crate::bot::login_first()) };
                let (artist, album, (track, mapping)) = match self.subject(user, kind, None).await? {
                    Ok(s) => s,
                    Err(e) => return Ok(e.into()),
                };
                let mbid = if kind == Kind::Album {
                    let mut found = crate::names::uuid(&mapping["release_group_mbid"]);
                    if found.is_none() && let Some(alb) = album.as_deref() {
                        found = match self.db().find(Kind::Album, &artist, Some(alb)).await.ok().flatten() {
                            Some((id, _)) => self.db().album_covers(&[id]).await.ok().and_then(|mut m| m.remove(&id)).and_then(|c| c.group),
                            None => None,
                        };
                        if found.is_none() && let Some(t) = track.as_deref() {
                            let rec = match crate::names::uuid(&mapping["recording_mbid"]) {
                                Some(r) => Some(r),
                                None => self.ingest.lb.lookup(&artist, t, Some(alb)).await.ok()
                                    .and_then(|m| crate::names::uuid(&m["recording_mbid"])),
                            };
                            if let Some(rec) = rec
                                && let Ok(rel) = self.ingest.lb.recording_release(&rec).await
                                && rel["name"].as_str().is_some_and(|n| crate::names::album_match_key(n) == crate::names::album_match_key(alb))
                            {
                                found = crate::names::uuid(&rel["release_group_mbid"]);
                            }
                        }
                    }
                    found
                } else {
                    let mapped = self.card_artist_mapping(&artist, track.as_deref(), album.as_deref(), mapping).await;
                    crate::names::uuid(&mapped["artist_mbids"][0])
                };
                let title = match (kind, album.as_deref()) {
                    (Kind::Album, Some(alb)) => format!("{artist} — {alb}"),
                    _ => artist,
                };
                mbid.map(|id| (id, title))
            }
        };
        let Some((mbid, fallback_name)) = resolved else {
            return Ok(reply("Couldn't find a MusicBrainz ID for that yet — try playing it first or pass its MBID.").into());
        };
        let Some(stats) = self.ingest.lb.entity_listeners(entity, &mbid, range).await? else {
            return Ok(reply(format!("ListenBrainz has no listener stats for **{}** ({label}) yet.", escape(&fallback_name))).into());
        };
        let heading = match (stats.name.is_empty(), stats.artist.as_deref()) {
            (true, _) => fallback_name,
            (false, Some(a)) => format!("{a} — {}", stats.name),
            (false, None) => stats.name,
        };
        let lines = stats.listeners.iter().take(15).map(|(user, plays)| {
            format!("**[{}]({})** · {}", link_text(user), crate::lb::profile_url(user), count(*plays, "play"))
        });
        let footer = if stats.total_users > 0 || stats.total_listens > 0 {
            format!("{} · {} on ListenBrainz", count(stats.total_users, "listener"), count(stats.total_listens, "play"))
        } else {
            "ListenBrainz top listeners".into()
        };
        let mut e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Top listeners ({label}) · {heading}"))
            .url(crate::lb::page_url(page_kind, &mbid))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(footer));
        if let Some(url) = stats.cover.as_deref()
            && let Ok(img) = ImageSource::url(crate::lb::thumb(url, crate::lb::CARD_COVER_PX))
        {
            e = e.thumbnail(img);
        }
        Ok(e.build().into())
    }

    async fn explore_genres(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (range, label) = crate::social::lb_range(opts(arg).period.and_then(|p| p.0));
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let rows = match self.ingest.lb.genre_activity(&lb_name, range).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if rows.is_empty() {
            return Ok(reply(format!("ListenBrainz has no genre stats for **{}** ({label}) yet.", escape(&display))).into());
        }
        let max_plays = rows[0].1.max(1);
        let total: i64 = rows.iter().map(|r| r.1).sum();
        let lines = rows.iter().take(15).map(|(genre, plays)| {
            let bar = bar(*plays, max_plays);
            format!("`{bar}` **{}** · {} · {:.1}%", escape(&crate::draw::clip(genre, 40)), count(*plays, "play"), crate::fun::percent(*plays as f64, total as f64))
        });
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Top genres ({label}) · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} · Percentages can overlap because songs can have multiple genres", count(rows.len(), "genre"))))
            .build();
        Ok(e.into())
    }

    async fn explore_eras(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (range, label) = crate::social::lb_range(opts(arg).period.and_then(|p| p.0));
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let years = match self.ingest.lb.era_activity(&lb_name, range).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if years.is_empty() {
            return Ok(reply(format!("ListenBrainz has no era stats for **{}** ({label}) yet.", escape(&display))).into());
        }
        let mut decades: std::collections::BTreeMap<i32, i64> = std::collections::BTreeMap::new();
        let mut peak_year = (0i32, 0i64);
        for &(year, plays) in &years {
            *decades.entry((year / 10) * 10).or_default() += plays;
            if plays > peak_year.1 {
                peak_year = (year, plays);
            }
        }
        let total: i64 = decades.values().sum();
        let max_plays = decades.values().copied().max().unwrap_or(1).max(1);
        let lines = decades.iter().rev().map(|(&decade, &plays)| {
            let bar = bar(plays, max_plays);
            format!("**{decade}s** `{bar}` {} · {:.1}%", count(plays, "play"), crate::fun::percent(plays as f64, total as f64))
        });
        let footer = format!("{} with release years · Peak year {} ({})", count(total, "play"), peak_year.0, count(peak_year.1, "play"));
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Music by decade ({label}) · {display}"))
            .url(crate::lb::profile_url(&lb_name))
            .description(lines.collect::<Vec<_>>().join("\n"))
            .footer(EmbedFooterBuilder::new(footer))
            .build();
        Ok(e.into())
    }
}

fn bar(val: i64, max: i64) -> String {
    let filled = ((val * 10 + max - 1) / max).clamp(1, 10) as usize;
    format!("{}{}", "█".repeat(filled), "░".repeat(10 - filled))
}

/// Parses text args for `,trending [artists|albums|tracks] [period]`.
pub(crate) fn parse_trending_arg(rest: &str) -> (Kind, String) {
    let mut words = rest.split_whitespace();
    let Some(first) = words.next() else { return (Kind::Artist, String::new()) };
    let kind = match first.to_ascii_lowercase().as_str() {
        "artist" | "artists" | "a" => Some(Kind::Artist),
        "album" | "albums" | "ab" | "al" | "release-groups" => Some(Kind::Album),
        "track" | "tracks" | "song" | "songs" | "t" | "recordings" => Some(Kind::Track),
        _ => None,
    };
    match kind {
        Some(k) => (k, words.collect::<Vec<_>>().join(" ")),
        None => (Kind::Artist, rest.trim().to_owned()),
    }
}

/// ISO-3166-1 alpha-3 → (alpha-2, display name) for common music countries; unknown codes pass through cleanly.
fn iso3_info(code: &str) -> Option<(&'static str, &'static str)> {
    Some(match code {
        "USA" => ("US", "United States"), "GBR" => ("GB", "United Kingdom"), "CAN" => ("CA", "Canada"),
        "DEU" => ("DE", "Germany"), "FRA" => ("FR", "France"), "JPN" => ("JP", "Japan"),
        "SWE" => ("SE", "Sweden"), "AUS" => ("AU", "Australia"), "TUR" => ("TR", "Türkiye"),
        "ITA" => ("IT", "Italy"), "ESP" => ("ES", "Spain"), "NLD" => ("NL", "Netherlands"),
        "BRA" => ("BR", "Brazil"), "KOR" => ("KR", "South Korea"), "NOR" => ("NO", "Norway"),
        "FIN" => ("FI", "Finland"), "DNK" => ("DK", "Denmark"), "IRL" => ("IE", "Ireland"),
        "POL" => ("PL", "Poland"), "RUS" => ("RU", "Russia"), "BEL" => ("BE", "Belgium"),
        "CHE" => ("CH", "Switzerland"), "AUT" => ("AT", "Austria"), "MEX" => ("MX", "Mexico"),
        "ARG" => ("AR", "Argentina"), "NZL" => ("NZ", "New Zealand"), "ISL" => ("IS", "Iceland"),
        "IND" => ("IN", "India"), "CHN" => ("CN", "China"), "TWN" => ("TW", "Taiwan"),
        "PRT" => ("PT", "Portugal"), "GRC" => ("GR", "Greece"), "CZE" => ("CZ", "Czechia"),
        "UKR" => ("UA", "Ukraine"), "ZAF" => ("ZA", "South Africa"), "COL" => ("CO", "Colombia"),
        "CHL" => ("CL", "Chile"), "JAM" => ("JM", "Jamaica"), "NGA" => ("NG", "Nigeria"),
        _ => return None,
    })
}

fn country_flag(iso3: &str) -> String {
    let Some((iso2, _)) = iso3_info(iso3) else { return "🌍".to_owned() };
    iso2.bytes().map(|b| char::from_u32(0x1F1E6 + u32::from(b - b'A')).unwrap_or('🌍')).collect()
}

fn country_label(iso3: &str) -> &str {
    iso3_info(iso3).map_or(iso3, |(_, name)| name)
}

/// Fetches LB Radio tracks, falling back from `hard` to `medium` when `hard` returns empty or a non-outage error (LB-2112).
async fn fetch_radio(lb: &crate::lb::Lb, prompt: &str, mode: &'static str) -> Result<(crate::lb::RadioPlaylist, &'static str)> {
    let first = lb.lb_radio(prompt, mode).await;
    let should_fallback = match &first {
        Ok(r) => r.tracks.is_empty(),
        Err(e) => !crate::lb::unavailable(e) && !crate::lb::unauthorized(e),
    };
    if mode == "hard" && should_fallback
        && let Ok(fallback) = lb.lb_radio(prompt, "medium").await
        && !fallback.tracks.is_empty()
    {
        return Ok((fallback, "hard → medium"));
    }
    Ok((first?, mode))
}

#[cfg(test)]
mod tests {
    #[test]
    fn discovery_respects_feedback_and_ranking() {
        let mut ids = vec!["love", "a", "skip", "b", "a", "played"];
        let context = [("love".into(), (0, 1)), ("skip".into(), (4, -1)), ("played".into(), (2, 0))].into();
        super::discovery_order(&mut ids, &context);
        assert_eq!(ids, ["a", "b", "love", "played"]);
        assert_eq!(super::recording_badge((2, 1)), " ❤️ · 2 plays");
        assert_eq!(super::recording_badge((0, 0)), "");
        let pool = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"];
        for size in 9..=11 {
            let mut ids = pool[..size].to_vec();
            super::discovery_order(&mut ids, &context);
            assert_eq!(ids, pool[..size.min(10)]);
        }
    }

    use super::*;

    #[tokio::test]
    async fn neighbor_profiles_aggregate_and_reuse_public_stats() {
        const BOTH: &str = r#"{"payload":{"genre_activity":[{"genre":"rock","listen_count":3},{"genre":"rock","listen_count":7}],"artist_map":[{"country":"TUR","artist_count":2,"listen_count":80},{"country":"ZZZ","artist_count":1}]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 20, BOTH), (200, 19, BOTH)]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into());
        let profile = lb.taste_profile("alice").await.unwrap();
        assert_eq!(profile.genres["rock"], 10);
        assert_eq!(profile.countries.len(), 1);
        assert_eq!(profile.countries["TUR"], 2);
        assert!(std::sync::Arc::ptr_eq(&profile, &lb.taste_profile("alice").await.unwrap()));
        assert_eq!(server.await.unwrap().len(), 2);
        // A partial transient error must not cache an empty dimension for 6 hours.
        let (addr, server) = crate::lb::tests::fake_lb(&[(200, 20, BOTH), (503, 19, "{}"), (503, 18, "{}"), (503, 17, "{}")]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into());
        assert!(lb.taste_profile("bob").await.is_none());
        assert!(!lb.profiles.contains_key("bob"));
        server.await.unwrap();
    }

    #[test]
    fn country_flags_and_labels() {
        assert_eq!(country_flag("TUR"), "🇹🇷");
        assert_eq!(country_label("TUR"), "Türkiye");
        assert_eq!(country_flag("USA"), "🇺🇸");
        assert_eq!(country_flag("ZZZ"), "🌍");
        assert_eq!(country_label("ZZZ"), "ZZZ");
    }

    #[tokio::test]
    async fn explore_endpoints_parse_listenbrainz_payloads() -> Result<()> {
        const FRESH: &str = r#"{"payload":{"releases":[{"artist_credit_name":"Radiohead","release_name":"Kid A","release_date":"2026-10-02","release_group_primary_type":"Album","release_group_mbid":"5da64f24-f9a1-4800-aaee-000000000801","caa_id":123,"caa_release_mbid":"5da64f24-f9a1-4800-aaee-000000000802"}]}}"#;
        const MAP: &str = r#"{"payload":{"artist_map":[{"country":"TUR","artist_count":12,"listen_count":400},{"country":"GBR","artist_count":25,"listen_count":900},{"country":"ZZZ","artist_count":50},{"country":"","artist_count":66}]}}"#;
        const RECS: &str = r#"{"payload":{"mbids":[{"recording_mbid":"5da64f24-f9a1-4800-aaee-000000000803","score":8.5}]}}"#;
        const LISTS: &str = r#"{"playlists":[{"playlist":{"title":"Weekly Jams for alice","identifier":"https://listenbrainz.org/playlist/abc/","date":"2026-12-09T00:00:00Z"}}]}"#;
        const RADIO: &str = r#"{"payload":{"jspf":{"playlist":{"title":"Radiohead radio","track":[{"title":"Reckoner","creator":"Radiohead","identifier":["https://musicbrainz.org/recording/5da64f24-f9a1-4800-aaee-000000000804"]}]}},"feedback":["Generated 1 track"]}}"#;
        const COLOR_JSON: &str = r#"{"payload":{"releases":[{"artist_name":"Letherette","release_name":"EP5","release_mbid":"5da64f24-f9a1-4800-aaee-000000000805","caa_id":456,"color":[235,116,59]}]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[
            (200, 20, FRESH), (200, 19, MAP), (200, 18, RECS), (200, 17, LISTS), (200, 16, RADIO), (200, 15, COLOR_JSON),
        ]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into());
        let fresh = lb.fresh_releases("alice", 14).await?;
        assert_eq!(fresh.len(), 1);
        assert_eq!(fresh[0].artist_name, "Radiohead");
        assert!(fresh[0].cover.as_deref().unwrap().contains("123-1200.jpg"));
        let map = lb.artist_map("alice", "all_time").await?;
        assert_eq!(map.len(), 2);
        assert_eq!(map[0].country, "GBR");
        assert_eq!(map[1].country, "TUR");
        let recs = lb.cf_recommendations("alice", 10).await?;
        assert_eq!(recs[0].0, "5da64f24-f9a1-4800-aaee-000000000803");
        let lists = lb.playlists_createdfor("alice", 10).await?;
        assert_eq!(lists[0].title, "Weekly Jams for alice");
        let radio = lb.lb_radio("artist:Radiohead", "easy").await?;
        assert_eq!(radio.tracks[0].0, "Reckoner");
        assert_eq!(radio.tracks[0].2.as_deref(), Some("5da64f24-f9a1-4800-aaee-000000000804"));
        let colored = lb.explore_color("eb743b").await?;
        assert_eq!(colored[0].release_name, "EP5");
        assert_eq!(colored[0].rgb, [235, 116, 59]);
        assert_eq!(server.await?.len(), 6);
        Ok(())
    }

    #[tokio::test]
    async fn statistics_endpoints_parse_sitewide_listeners_genres_and_eras() -> Result<()> {
        const SITEWIDE: &str = r#"{"payload":{"release_groups":[{"artist_name":"BTS","release_group_name":"ARIRANG","release_group_mbid":"21159e3f-172e-43f6-aa7d-8e06a81fea49","caa_id":44649457301,"caa_release_mbid":"9643849e-1d87-49eb-bbf0-53336942d1b5","listen_count":254344}]}}"#;
        const LISTENERS: &str = r#"{"payload":{"artist_name":"Radiohead","total_listen_count":8326133,"total_user_count":34705,"listeners":[{"user_name":"PixelGRM","listen_count":135184},{"user_name":"Dilucas","listen_count":26153}]}}"#;
        const GENRES: &str = r#"{"payload":{"genre_activity":[{"genre":"alternative rock","hour":0,"listen_count":100},{"genre":"alternative rock","hour":1,"listen_count":50},{"genre":"shoegaze","hour":2,"listen_count":80}]}}"#;
        const ERAS: &str = r#"{"payload":{"era_activity":[{"year":1997,"listen_count":40},{"year":2007,"listen_count":90},{"year":1995,"listen_count":25}]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[
            (200, 20, SITEWIDE), (200, 19, LISTENERS), (200, 18, GENRES), (200, 17, ERAS),
        ]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into());
        let sw = lb.sitewide_stats("release-groups", "week", 15).await?;
        assert_eq!((sw[0].name.as_str(), sw[0].artist.as_deref(), sw[0].listens), ("ARIRANG", Some("BTS"), 254344));
        assert!(sw[0].cover.as_deref().unwrap().contains("44649457301-1200.jpg"));
        let l = lb.entity_listeners("artist", "a74b1b7f-71a5-4011-9441-d0b5e4122711", "all_time").await?.unwrap();
        assert_eq!((l.name.as_str(), l.total_users, l.listeners[0].0.as_str(), l.listeners[0].1), ("Radiohead", 34705, "PixelGRM", 135184));
        let g = lb.genre_activity("alice", "all_time").await?;
        assert_eq!(g, [("alternative rock".into(), 150), ("shoegaze".into(), 80)]);
        let e = lb.era_activity("alice", "all_time").await?;
        assert_eq!(e, [(1995, 25), (1997, 40), (2007, 90)]);
        assert_eq!(parse_trending_arg("albums month"), (Kind::Album, "month".into()));
        assert_eq!(parse_trending_arg("week"), (Kind::Artist, "week".into()));
        assert_eq!(server.await?.len(), 4);
        Ok(())
    }

    #[tokio::test]
    async fn fetch_radio_falls_back_from_hard_to_medium_when_hard_fails_or_empty() -> Result<()> {
        const EMPTY: &str = r#"{"payload":{"jspf":{"playlist":{"title":"Empty","track":[]}},"feedback":["No tracks"]}}"#;
        const MEDIUM: &str = r#"{"payload":{"jspf":{"playlist":{"title":"Tag radio","track":[{"title":"Track","creator":"Artist","identifier":["https://musicbrainz.org/recording/5da64f24-f9a1-4800-aaee-000000000809"]}]}},"feedback":[]}}"#;
        let (addr, server) = crate::lb::tests::fake_lb(&[
            (400, 20, r#"{"error":"not enough similar tags"}"#),
            (200, 19, MEDIUM),
            (200, 18, EMPTY),
            (200, 17, MEDIUM),
        ]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into());
        let (radio, label) = fetch_radio(&lb, "tag:raretag", "hard").await?;
        assert_eq!(label, "hard → medium");
        assert_eq!(radio.tracks.len(), 1);
        let (radio2, label2) = fetch_radio(&lb, "tag:raretag", "hard").await?;
        assert_eq!(label2, "hard → medium");
        assert_eq!(radio2.tracks.len(), 1);
        let paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert!(paths[0].contains("mode=hard") && paths[1].contains("mode=medium"));
        assert!(paths[2].contains("mode=hard") && paths[3].contains("mode=medium"));
        // Service outages (503) must not double-retry by falling back to medium.
        let (addr, server) = crate::lb::tests::fake_lb(&[(503, 20, r#"{"error":"down"}"#); 5]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), "svc".into());
        assert!(fetch_radio(&lb, "tag:raretag", "hard").await.is_err());
        let outage_paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert!(outage_paths.iter().all(|p| p.contains("mode=hard")), "outage must not fall back: {outage_paths:?}");
        // Auth errors (401) must not fall back to medium either.
        let (addr, server) = crate::lb::tests::fake_lb(&[(401, 20, r#"{"error":"auth required"}"#); 1]).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let err = fetch_radio(&lb, "artist:Radiohead", "hard").await.unwrap_err();
        assert!(crate::lb::unauthorized(&err));
        let auth_paths: Vec<String> = server.await?.into_iter().map(|(_, p)| p).collect();
        assert_eq!(auth_paths.len(), 1, "401 must not fall back: {auth_paths:?}");
        Ok(())
    }

    #[test]
    fn color_picker_button_parses_and_validates() {
        assert_eq!(parse_color_button("ecolor:ec6544"), Some(0xEC6544));
        assert_eq!(parse_color_button("ecolor:000000"), Some(0));
        assert_eq!(parse_color_button("ecolor:zzzzzz"), None);
        assert_eq!(parse_color_button("ecolor:fff"), None);
        assert_eq!(parse_color_button("other:ec6544"), None);
        let btn = color_picker_button("ec6544", "Pick color");
        twilight_validate::message::components(&[btn], true).unwrap();
    }
}
