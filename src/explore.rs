//! Native ListenBrainz Explore & Discovery commands that go beyond Last.fm:
//! personalized fresh releases, artist world map, collaborative filtering recs,
//! Troi/Weekly Jams playlists, LB Radio, and official Year in Music stats.

use anyhow::Result;
use twilight_util::builder::embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFooterBuilder, ImageSource};

use crate::{
    bot::{Bot, COLOR, Ctx, Out, bold_count, count, escape, link_text, num, reply},
    db::User,
    hist::{extract_mention, lb_user, numbered, opts},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExploreCmd {
    Fresh { days: Option<i64>, arg: String },
    Map { arg: String },
    Recs { arg: String },
    Playlists { arg: String },
    Radio { prompt: String, mode: String },
    Color { hex: String },
    Yim { year: Option<i32>, arg: String },
}

impl Bot {
    pub(crate) async fn explore(&self, ctx: &Ctx, caller: Option<&User>, cmd: ExploreCmd) -> Result<Out> {
        match cmd {
            ExploreCmd::Radio { prompt, mode } => self.explore_radio(&prompt, &mode).await,
            ExploreCmd::Color { hex } => self.explore_color(&hex).await,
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
            .author(EmbedAuthorBuilder::new(format!("Fresh releases (±{days}d) · {display}")).url(crate::lb::profile_url(&lb_name)))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} from your artists on ListenBrainz", count(releases.len(), "release"))));
        if let Some(url) = cover
            && let Ok(img) = ImageSource::url(crate::lb::thumb(url, 250))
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
        let lines = rows.iter().take(15).map(|r| {
            let bar_len = ((r.artist_count * 10 + max_artists - 1) / max_artists).clamp(1, 10) as usize;
            let bar = format!("{}{}", "█".repeat(bar_len), "░".repeat(10 - bar_len));
            let plays = if r.listen_count > 0 { format!(" · {}", count(r.listen_count, "play")) } else { String::new() };
            format!("{} **{}** `{bar}` {}{plays}", country_flag(&r.country), country_label(&r.country), count(r.artist_count, "artist"))
        });
        let e = EmbedBuilder::new()
            .color(COLOR)
            .author(EmbedAuthorBuilder::new(format!("Artist map ({label}) · {display}")).url(crate::lb::profile_url(&lb_name)))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("{} {} in total · ListenBrainz", rows.len(), if rows.len() == 1 { "country" } else { "countries" })))
            .build();
        Ok(e.into())
    }

    async fn explore_recs(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (lb_name, display) = match self.resolve_lb_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(e) => return Ok(e),
        };
        let recs = match self.ingest.lb.cf_recommendations(&lb_name, 10).await {
            Ok(v) => v,
            Err(e) if crate::lb::not_found(&e) => {
                return Ok(reply(format!("There's no ListenBrainz user named **{}**.", escape(&lb_name))).into());
            }
            Err(e) => return Err(e),
        };
        if recs.is_empty() {
            return Ok(reply(format!("No recommendations from ListenBrainz for **{}** yet.", escape(&display))).into());
        }
        let ids: Vec<&str> = recs.iter().map(|(id, _)| id.as_str()).collect();
        let titles = self.ingest.lb.recording_titles(&ids).await.unwrap_or_default();
        let lines = recs.iter().map(|(mbid, _)| {
            match titles.get(mbid.as_str()) {
                Some((title, artist)) => format!(
                    "**[{}]({})** — {}",
                    link_text(&crate::draw::clip(title, 90)),
                    crate::lb::page_url("track", mbid),
                    escape(&crate::draw::clip(artist, 70)),
                ),
                None => format!("[{mbid}]({})", crate::lb::page_url("track", mbid)),
            }
        });
        let e = EmbedBuilder::new()
            .color(COLOR)
            .author(EmbedAuthorBuilder::new(format!("Recommendations · {display}")).url(crate::lb::profile_url(&lb_name)))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new("Recommended by ListenBrainz"))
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
            .color(COLOR)
            .author(EmbedAuthorBuilder::new(format!("Made for {display}")).url(crate::lb::profile_url(&lb_name)))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new("ListenBrainz Weekly Jams, Exploration & Daily Jams"))
            .build();
        Ok(e.into())
    }

    async fn explore_radio(&self, prompt: &str, mode: &str) -> Result<Out> {
        let prompt = prompt.trim();
        if prompt.is_empty() {
            return Ok(reply("Give an LB Radio prompt, e.g. `,radio artist:Radiohead` or `,radio tag:shoegaze`.").into());
        }
        let mode: &'static str = match mode {
            "medium" => "medium",
            "hard" => "hard",
            _ => "easy",
        };
        let (radio, mode_label) = fetch_radio(&self.ingest.lb, prompt, mode).await?;
        if radio.tracks.is_empty() {
            let note = radio.feedback.first().map(|s| format!("\n{}", escape(&crate::draw::clip(s, 300)))).unwrap_or_default();
            return Ok(reply(format!("LB Radio returned no tracks for `{}`.{note}", escape(&crate::draw::clip(prompt, 120)))).into());
        }
        let lines = radio.tracks.iter().take(15).map(|(title, artist, mbid)| {
            let title = crate::draw::clip(title, 90);
            let artist = crate::draw::clip(artist, 70);
            let name = match mbid.as_deref() {
                Some(id) => format!("[{}]({})", link_text(&title), crate::lb::page_url("track", id)),
                None => escape(&title),
            };
            format!("**{name}** — {}", escape(&artist))
        });
        let e = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("📻 {}", escape(&crate::draw::clip(&radio.title, 200))))
            .description(numbered(lines))
            .footer(EmbedFooterBuilder::new(format!("LB Radio ({mode_label}) · {}", count(radio.tracks.len(), "track"))))
            .build();
        Ok(e.into())
    }

    async fn explore_color(&self, raw: &str) -> Result<Out> {
        let hex = raw.trim().trim_start_matches('#').to_ascii_lowercase();
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(reply("Give a 6-digit hex color, e.g. `,color #eb743b` or `/explore color hex:eb743b`.").into());
        }
        let accent = u32::from_str_radix(&hex, 16).unwrap_or(COLOR);
        let releases = self.ingest.lb.explore_color(&hex).await?;
        if releases.is_empty() {
            return Ok(reply(format!("ListenBrainz found no albums matching `#{hex}`.")).into());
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
            && let Ok(img) = ImageSource::url(crate::lb::thumb(url, 250))
        {
            e = e.thumbnail(img);
        }
        Ok(e.build().into())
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
            .color(COLOR)
            .author(EmbedAuthorBuilder::new(format!("Year in Music {y} · {display}")).url(crate::lb::profile_url(&lb_name)))
            .description(if lines.is_empty() { "No Year in Music summary available.".into() } else { lines.join("\n") })
            .footer(EmbedFooterBuilder::new("Official ListenBrainz Year in Music stats"))
            .build();
        Ok(e.into())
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
        Err(e) => !crate::lb::unavailable(e),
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
    use super::*;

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
        const MAP: &str = r#"{"payload":{"artist_map":[{"country":"TUR","artist_count":12,"listen_count":400},{"country":"GBR","artist_count":25,"listen_count":900}]}}"#;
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
        Ok(())
    }
}
