//! Creative, data-backed fun stats commands:
//! `,persona` (listening archetype & trait bars), `,sessions` / `,marathon` (sessions & daily streaks),
//! `,loyalty` / `,ghosted` (lifelong artists & abandoned favorites), `,roast` (deterministic data-driven roast),
//! `,roulette` (forgotten vault spin & server recommendation roulette), and `,awards` (server superlatives).

use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use twilight_util::builder::embed::{EmbedBuilder, EmbedFooterBuilder};

use crate::{
    bot::{ARCHIVE_COLOR, Bot, COLOR, Ctx, Out, bold_count, count, escape, num, reply},
    db::{Kind, User},
    hist::{
        Hist, account_changed, ago, date, day_label, days, embed, extract_mention, now, numbered, roster_pending,
        with_note,
    },
    stats::{self, DAY},
};

const SESSION_GAP: i64 = 30 * 60;

fn bar(pct: f64) -> String {
    let filled = (pct.clamp(0.0, 100.0) / 10.0).round() as usize;
    format!("{}{}", "█".repeat(filled), "░".repeat(10 - filled))
}

fn span_hms(secs: i64) -> String {
    let mins = (secs.max(0) + 30) / 60;
    if mins < 60 {
        format!("{mins}m")
    } else {
        format!("{}h {}m", mins / 60, mins % 60)
    }
}

fn pick_archetype(night_pct: f64, explorer_pct: f64, loop_pct: f64, skip_pct: f64, avg_per_day: f64) -> (&'static str, &'static str) {
    if night_pct >= 42.0 && loop_pct >= 55.0 {
        ("🌙 3 AM Loop Alchemist", "Late nights, headphones glued on, same favorites on endless repeat.")
    } else if night_pct >= 42.0 {
        ("🦉 Midnight Crate-Digger", "Your best listening happens while everyone else is asleep.")
    } else if skip_pct >= 22.0 {
        ("⏭️ Hyperactive Track Hopper", "If the first 25 seconds don't hit, you're already gone.")
    } else if loop_pct >= 68.0 {
        ("🔁 Devoted Obsessive", "When you find an artist you love, you move in permanently.")
    } else if explorer_pct >= 68.0 {
        ("🧭 Restless Explorer", "Always chasing new artists instead of settling into a comfort zone.")
    } else if avg_per_day >= 55.0 {
        ("⚡ Relentless Marathoner", "Music isn't a hobby for you—it's a full-time soundscape.")
    } else if night_pct <= 15.0 {
        ("☀️ Daylight Cruiser", "Healthy sleep schedule, steady daytime soundtrack.")
    } else {
        ("🎧 Balanced Connoisseur", "Equal parts comfort classics and fresh discoveries.")
    }
}

fn pseudo_rand(seed: u64, bound: usize) -> usize {
    if bound <= 1 {
        return 0;
    }
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos() as u64;
    // SplitMix64 finalizer spreads timestamp variation evenly into the low bits for power-of-two bounds.
    let mut x = nanos.wrapping_add(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) as usize) % bound
}

impl Bot {
    async fn load_creative_target(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Result<(User, String, Hist), Out>> {
        let (target_id, _) = extract_mention(arg);
        let (user, name, target_guild) = match self.resolve_target(ctx, caller, target_id).await? {
            Ok(r) => r,
            Err(e) => return Ok(Err(e.into())),
        };
        if let Some(card) = self.first_import(&user, &name).await {
            return Ok(Err(card.into()));
        }
        if let Err(e) = self.ingest.refresh_for_command(&user).await {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during creative command failed");
        }
        let h = match target_guild {
            Some(g) => match self.load_member(g, &user, i64::MIN).await? {
                Ok(h) => h,
                Err(e) => return Ok(Err(e.into())),
            },
            None => match self.load_window(&user, i64::MIN, true).await? {
                Some(h) => h,
                None => return Ok(Err(account_changed().into())),
            },
        };
        // Reload user counters after refresh so `user.skipped` and `user.listens` match the freshly loaded history.
        let user = self.db().user(user.id).await.unwrap_or(user);
        Ok(Ok((user, name, h)))
    }

    /// `,persona` / `,vibe` — Listening personality archetype & trait bars from real history math.
    pub(crate) async fn persona_cmd(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (user, name, h) = match self.load_creative_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(out) => return Ok(out),
        };
        if h.entries.len() < 10 {
            return Ok(reply("Need at least 10 listens to build a listening persona.").into());
        }
        let total = h.entries.len() as f64;
        let grid = stats::clock(&h.entries, |t| h.tz.local(t));
        let mut by_hour = [0u32; 24];
        for day_row in &grid {
            for (hr, &c) in day_row.iter().enumerate() {
                by_hour[hr] += c;
            }
        }
        let night_plays: u32 = [22, 23, 0, 1, 2, 3, 4].iter().map(|&hr| by_hour[hr]).sum();
        let night_pct = f64::from(night_plays) * 100.0 / total;
        let peak_hour = by_hour.iter().enumerate().max_by_key(|&(_, &c)| c).map_or(0, |(hr, _)| hr);

        let artists = stats::top(&h.entries, h.key(Kind::Artist));
        let artist_total: f64 = artists.iter().map(|r| f64::from(r.1)).sum::<f64>().max(1.0);
        let top5_plays: u32 = artists.iter().take(5).map(|r| r.1).sum();
        let top5_pct = f64::from(top5_plays) * 100.0 / artist_total;
        // Diversity index: unique artists per sqrt(plays), scaled so ~10 -> 100%.
        let explorer_pct = ((artists.len() as f64 / total.sqrt()) * 10.0).clamp(0.0, 100.0);

        let binges = stats::binges(&h.entries, h.key(Kind::Track), |t| h.tz.day(t));
        let max_binge = binges.first().map_or(0, |b| b.2);
        let loop_pct = (top5_pct * 1.15 + (f64::from(max_binge) * 1.5).min(30.0)).clamp(0.0, 100.0);

        let span_days = ((now() - h.entries[0].ts).max(DAY) as f64) / DAY as f64;
        let avg_per_day = total / span_days;
        let ds = stats::day_streaks(&h.entries, |t| h.tz.day(t), h.today());
        let dedication_pct = ((ds.active_days as f64 / span_days) * 100.0).clamp(0.0, 100.0);

        let stored_with_skips = f64::from(user.listens) + f64::from(user.skipped);
        let skip_pct = if stored_with_skips > 0.0 { f64::from(user.skipped) * 100.0 / stored_with_skips } else { 0.0 };

        let (archetype, tagline) = pick_archetype(night_pct, explorer_pct, loop_pct, skip_pct, avg_per_day);
        let top_artist_name = if let Some(&(aid, _)) = artists.first() {
            self.names_of(Kind::Artist, [aid]).await?.remove(&aid).unwrap_or_else(|| "?".into())
        } else {
            "?".into()
        };
        let top1_pct = artists.first().map_or(0.0, |a| f64::from(a.1) * 100.0 / total);

        let mut desc = format!(
            "**{archetype}**\n*{tagline}*\n\n\
             `{}` **Night Owl** ({night_pct:.0}%)\n\
             `{}` **Explorer** ({explorer_pct:.0}%)\n\
             `{}` **Loop Factor** ({loop_pct:.0}%)\n\
             `{}` **Dedication** ({dedication_pct:.0}%)\n\n\
             • Peak hour: **{peak_hour:02}:00** · **{avg_per_day:.1}** plays/day\n\
             • Top artist: **{top_artist_name}** ({top1_pct:.1}% of all plays)\n\
             • Longest daily streak: **{}** (current: **{}**)",
            bar(night_pct),
            bar(explorer_pct),
            bar(loop_pct),
            bar(dedication_pct),
            count(ds.longest_len, "day"),
            count(ds.current_len, "day"),
        );
        if user.skipped > 0 {
            desc.push_str(&format!("\n• Skip rate: **{skip_pct:.1}%** ({})", count(user.skipped, "skip")));
        }
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Listening persona · {name}"))
            .url(crate::lb::profile_url(&user.lb_name))
            .description(desc.chars().take(4096).collect::<String>())
            .footer(EmbedFooterBuilder::new(format!(
                "Night Owl = late night · Explorer = variety · Loop = repeats · Dedication = top artist\n{} analyzed · {}",
                count(h.entries.len(), "play"),
                h.tz_note()
            )))
            .build();
        Ok(Out::from(with_note(e, user.indexing_note())).with_reexport(ctx.discord_id, user.id == caller.id, &user))
    }

    /// `,sessions` / `,marathon` — Listening sessions, longest marathon, daily streak, and longest drought.
    pub(crate) async fn sessions_cmd(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (user, name, h) = match self.load_creative_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(out) => return Ok(out),
        };
        if h.entries.is_empty() {
            return Ok(reply("No listens yet.").into());
        }
        let sess = stats::sessions(&h.entries, SESSION_GAP);
        let ds = stats::day_streaks(&h.entries, |t| h.tz.day(t), h.today());

        let mut lines = vec![format!(
            "**{}** total sessions · **{:.1}** plays/session on average",
            num(sess.count),
            sess.avg_plays
        )];
        if ds.active_days > 0 {
            lines.push(format!("**{:.1}** sessions per active day · {}", sess.count as f64 / ds.active_days as f64, count(ds.active_days, "active day")));
        }
        if let Some(m) = sess.longest_by_plays {
            let slice = &h.entries[m.start_idx..=m.end_idx];
            let top_artist = stats::top(slice, h.key(Kind::Artist)).first().copied();
            let artist_note = match top_artist {
                Some((aid, n)) => {
                    let aname = self.names_of(Kind::Artist, [aid]).await?.remove(&aid).unwrap_or_else(|| "?".into());
                    format!(" · mostly **{aname}** ({n})")
                }
                None => String::new(),
            };
            lines.push(format!(
                "\n**🏃 Longest marathon (plays)**\n{} over **{}** on {}{artist_note}",
                bold_count(m.plays, "play"),
                span_hms(m.end_ts - m.start_ts),
                date(m.start_ts),
            ));
        }
        if let Some(s) = sess.longest_by_span
            && sess.longest_by_plays.is_none_or(|p| p.start_idx != s.start_idx)
        {
            lines.push(format!(
                "**⏱️ Longest continuous span**\n**{}** ({}) on {}",
                span_hms(s.end_ts - s.start_ts),
                count(s.plays, "play"),
                date(s.start_ts),
            ));
        }
        lines.push(format!(
            "\n**🔥 Daily listening streaks**\nLongest: **{}** ({} → {})\nCurrent: **{}**",
            count(ds.longest_len, "day"),
            day_label(ds.longest_start),
            day_label(ds.longest_end),
            count(ds.current_len, "day"),
        ));
        if ds.longest_drought > 0 {
            lines.push(format!(
                "\n**🏜️ Longest silence**\n**{}** without a play ({} → {})",
                count(ds.longest_drought, "day"),
                day_label(ds.drought_start),
                day_label(ds.drought_end),
            ));
        }
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Sessions & marathons · {name}"))
            .url(crate::lb::profile_url(&user.lb_name))
            .description(lines.join("\n"))
            .footer(EmbedFooterBuilder::new(format!("A 30+ minute gap starts a new session · {}", h.tz_note())))
            .build();
        Ok(Out::from(with_note(e, user.indexing_note())).with_reexport(ctx.discord_id, user.id == caller.id, &user))
    }

    /// `,loyalty` / `,loyal` / `,ghosted` — Lifelong ride-or-die artists & ghosted past favorites.
    pub(crate) async fn loyalty_cmd(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (user, name, h) = match self.load_creative_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(out) => return Ok(out),
        };
        if h.entries.is_empty() {
            return Ok(reply("No listens yet.").into());
        }
        let loyal = stats::loyalty(&h.entries, h.key(Kind::Artist), |t| stats::civil(h.tz.day(t)).0, 10);
        let ghost = stats::ghosted(&h.entries, h.key(Kind::Artist), now(), 20, 180 * DAY);
        let ids: Vec<i32> = loyal.iter().take(6).map(|r| r.0).chain(ghost.iter().take(6).map(|r| r.0)).collect();
        let names = self.names_of(Kind::Artist, ids).await?;

        let loyal_lines = loyal.iter().take(6).map(|(id, plays, span, years, ..)| {
            format!(
                "**{}**: {} · {} ({})",
                names[id],
                count(*years, "year"),
                days(*span),
                count(*plays, "play")
            )
        });
        let mut desc = format!("**🤝 Ride-or-die artists**\n{}", numbered(loyal_lines));

        if !ghost.is_empty() {
            let ghost_lines = ghost.iter().take(6).map(|(id, plays, last)| {
                format!("**{}**: {}, last heard {}", names[id], count(*plays, "play"), ago(*last))
            });
            desc.push_str(&format!("\n\n**👻 Ghosted favorites (6+ months silent)**\n{}", numbered(ghost_lines)));
        }
        let e = EmbedBuilder::new()
            .color(ARCHIVE_COLOR)
            .title(format!("Artist loyalty · {name}"))
            .url(crate::lb::profile_url(&user.lb_name))
            .description(desc.chars().take(4096).collect::<String>())
            .footer(EmbedFooterBuilder::new("Loyal = 10+ plays ranked by years active · Ghosted = 20+ plays, unplayed for 6+ months"))
            .build();
        Ok(Out::from(with_note(e, user.indexing_note())).with_reexport(ctx.discord_id, user.id == caller.id, &user))
    }

    /// `,roast` / `,judge` — Deterministic, 100% data-backed witty roast of a user's listening habits.
    pub(crate) async fn roast_cmd(&self, ctx: &Ctx, caller: &User, arg: &str) -> Result<Out> {
        let (user, name, h) = match self.load_creative_target(ctx, caller, arg).await? {
            Ok(v) => v,
            Err(out) => return Ok(out),
        };
        if h.entries.len() < 15 {
            return Ok(reply("Not enough listens to roast yet (need at least 15).").into());
        }
        let total = h.entries.len() as f64;
        let artists = stats::top(&h.entries, h.key(Kind::Artist));
        let binges = stats::binges(&h.entries, h.key(Kind::Track), |t| h.tz.day(t));
        let one_hit = stats::one_track_artists(&h.entries, h.key(Kind::Artist), h.key(Kind::Track), 15, 0.85);
        let track_streaks = stats::streaks(&h.entries, h.key(Kind::Track), 4);
        let ds = stats::day_streaks(&h.entries, |t| h.tz.day(t), h.today());

        let grid = stats::clock(&h.entries, |t| h.tz.local(t));
        let late_night: u32 = grid.iter().map(|d| d[0] + d[1] + d[2] + d[3] + d[4]).sum();
        let late_pct = f64::from(late_night) * 100.0 / total;

        let mut burn_lines = Vec::new();
        if let Some(&(aid, plays)) = artists.first() {
            let pct = f64::from(plays) * 100.0 / total;
            let aname = self.names_of(Kind::Artist, [aid]).await?.remove(&aid).unwrap_or_else(|| "?".into());
            if pct >= 12.0 {
                burn_lines.push(format!(
                    "• **{aname}** is **{pct:.1}%** of your entire history ({}). Have you considered a second personality?",
                    count(plays, "play")
                ));
            } else {
                burn_lines.push(format!(
                    "• Your #1 artist **{aname}** is only **{pct:.1}%** of your plays—commitment issues much?",
                ));
            }
        }
        if let Some(&(tid, day, n)) = binges.first().filter(|b| b.2 >= 6) {
            let tname = self.names_of(Kind::Track, [tid]).await?.remove(&tid).unwrap_or_else(|| "?".into());
            burn_lines.push(format!(
                "• You played **{tname}** **{n} times** on {} alone. Blink twice if you're okay.",
                day_label(day)
            ));
        }
        if let Some(&(tid, len, ts)) = track_streaks.first().filter(|s| s.1 >= 5) {
            let tname = self.names_of(Kind::Track, [tid]).await?.remove(&tid).unwrap_or_else(|| "?".into());
            burn_lines.push(format!(
                "• **{len} plays in a row** of **{tname}** ({})—the repeat button called, it wants a restraining order.",
                date(ts)
            ));
        }
        if let Some(&(aid, tid, n, tot)) = one_hit.first() {
            let aname = self.names_of(Kind::Artist, [aid]).await?.remove(&aid).unwrap_or_else(|| "?".into());
            let title = self.db().name_parts(Kind::Track, &[tid]).await?.remove(&tid).map_or("?".into(), |p| escape(&p.1));
            let pct = f64::from(n) * 100.0 / f64::from(tot);
            burn_lines.push(format!(
                "• Claiming to listen to **{aname}** when **{pct:.0}%** of your {tot} plays are just *{title}*.",
            ));
        }
        if late_pct >= 15.0 {
            burn_lines.push(format!(
                "• **{late_pct:.0}%** of your listens happen between midnight and 5 AM. Therapy is cheaper than insomnia.",
            ));
        }
        if user.skipped >= 20 {
            burn_lines.push(format!(
                "• **{}** skipped before finishing—attention span confirmed.",
                count(user.skipped, "track")
            ));
        }
        if ds.longest_drought >= 30 {
            burn_lines.push(format!(
                "• Disappeared from music for **{}** straight ({} → {}). Were you in witness protection?",
                count(ds.longest_drought, "day"),
                day_label(ds.drought_start),
                day_label(ds.drought_end),
            ));
        }
        if burn_lines.is_empty() {
            burn_lines.push("• Honestly your listening history is suspiciously normal. Almost boring.".into());
        }
        let e = EmbedBuilder::new()
            .color(COLOR)
            .title(format!("🔥 Roasting {name}"))
            .url(crate::lb::profile_url(&user.lb_name))
            .description(burn_lines.join("\n"))
            .footer(EmbedFooterBuilder::new("100% real numbers from your ListenBrainz history · all in good fun"))
            .build();
        Ok(Out::from(with_note(e, user.indexing_note())).with_reexport(ctx.discord_id, user.id == caller.id, &user))
    }

    /// `,roulette` / `,spin` — Random rediscovery from your vault, or `,roulette server` for a random server member's favorite you haven't heard.
    pub(crate) async fn roulette_cmd(&self, ctx: &Ctx, user: &User, arg: &str) -> Result<Out> {
        let server_mode = arg.split_whitespace().any(|w| matches!(w.to_lowercase().as_str(), "server" | "s" | "guild"));
        if server_mode {
            let Some(guild) = ctx.guild else {
                return Ok(reply("Server roulette only works in servers.").into());
            };
            let Some(pick) = self.roster_read(Some(guild), self.db().random_server_pick(guild, user.id)).await? else {
                return Ok(roster_pending().into());
            };
            let Some((member_name, track_title, their_plays)) = pick else {
                return Ok(reply("Couldn't find an unheard favorite from another member in this server yet.").into());
            };
            let art = match track_title.split_once(" - ") {
                Some((artist, track)) => self.art(Kind::Track, artist, Some(track), None, serde_json::Value::Null).await,
                None => Default::default(),
            };
            let track_line = match art.url.as_deref() {
                Some(url) => format!("**[{}]({url})**", crate::bot::link_text(&track_title)),
                None => format!("**{}**", escape(&track_title)),
            };
            let mb_line = crate::art::mb_url(Kind::Track, &art)
                .map(|mb| format!("\n-# [MusicBrainz]({mb})"))
                .unwrap_or_default();
            let e = embed(
                "🎰 Server Roulette".into(),
                format!(
                    "{track_line}\n\nRecommended from **{}**'s library ({}, and you have **0** plays).{mb_line}",
                    escape(&member_name),
                    count(their_plays, "play"),
                ),
            )
            .color(self.accent_color(&art))
            .footer(EmbedFooterBuilder::new("A random member's favorite (5+ plays) that you haven't played yet"));
            let cover_only = crate::art::Art { cover: art.cover, ..Default::default() };
            return Ok(crate::art::with_art(e, cover_only).into());
        }

        if let Err(e) = self.ingest.refresh_for_command(user).await {
            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "update during roulette failed");
        }
        let Some(h) = self.load_window(user, i64::MIN, false).await? else {
            return Ok(account_changed().into());
        };
        let mut vault = stats::ghosted(&h.entries, h.key(Kind::Track), now(), 5, 90 * DAY);
        let mut window_note = "90+ days";
        if vault.is_empty() {
            vault = stats::ghosted(&h.entries, h.key(Kind::Track), now(), 3, 30 * DAY);
            window_note = "30+ days";
        }
        if vault.is_empty() {
            return Ok(reply(format!("No forgotten tracks in your vault yet! Try {} with `mode: Server pick` in a server.", self.cmd_mention("roulette"))).into());
        }
        let idx = pseudo_rand(user.id as u64 ^ (h.entries.len() as u64), vault.len());
        let (tid, plays, last) = vault[idx];
        let parts = self.db().name_parts(Kind::Track, &[tid]).await?.remove(&tid);
        let (raw_title, art) = match parts {
            Some((artist, track)) => {
                let art = self.art(Kind::Track, &artist, Some(&track), None, serde_json::Value::Null).await;
                (format!("{artist} - {track}"), art)
            }
            None => (self.db().names(Kind::Track, &[tid]).await?.remove(&tid).unwrap_or_else(|| "?".into()), Default::default()),
        };
        let track_line = match art.url.as_deref() {
            Some(url) => format!("**[{}]({url})**", crate::bot::link_text(&raw_title)),
            None => format!("**{}**", escape(&raw_title)),
        };
        let mb_line = crate::art::mb_url(Kind::Track, &art)
            .map(|mb| format!("\n-# [MusicBrainz]({mb})"))
            .unwrap_or_default();
        let e = embed(
            "🎰 Vault Roulette".into(),
            format!(
                "{track_line}\n\nYou played this **{}**, last heard {} ({}).{mb_line}",
                count(plays, "time"),
                date(last),
                ago(last),
            ),
        )
        .color(self.accent_color(&art))
        .footer(EmbedFooterBuilder::new(format!(
            "Picked from {} forgotten tracks (unplayed for {window_note}) · try `,roulette server`",
            num(vault.len())
        )));
        let cover_only = crate::art::Art { cover: art.cover, ..Default::default() };
        Ok(Out::from(with_note(crate::art::with_art(e, cover_only), user.indexing_note())).with_reexport(ctx.discord_id, true, user))
    }

    /// `,awards` / `,superlatives` — Fun server-wide awards card.
    pub(crate) async fn server_awards(&self, ctx: &Ctx) -> Result<Out> {
        let Some(guild) = ctx.guild else {
            return Ok(reply("Server awards only work in servers.").into());
        };
        let data = async {
            tokio::try_join!(
                self.db().server_members(guild, 1),
                self.db().crown_leaderboard(guild, 1),
                self.db().guild_settings(guild),
                self.db().server_eclectic_leader(guild),
                self.db().member_obscurity(guild),
            )
        };
        let Some((members, crowns, settings, eclectic, obscurity)) = self.roster_read(Some(guild), data).await? else {
            return Ok(roster_pending().into());
        };
        let mut lines = Vec::new();
        if let Some((_, name, _, listens)) = members.first() {
            lines.push(format!("🏆 **Biggest Addict**\n{} · {}", escape(name), bold_count(*listens, "play")));
        }
        if settings.crowns_enabled && let Some((_, name, _, c)) = crowns.first() {
            lines.push(format!("👑 **Crown Monarch**\n{} · {}", escape(name), bold_count(*c, "crown")));
        }
        if let Some((_, name, unique)) = eclectic {
            lines.push(format!("🧭 **Most Eclectic**\n{} · {} unique artists", escape(&name), num(unique)));
        }
        if let Some((_, name, score)) = obscurity.first() {
            lines.push(format!("🕳️ **Deepest Underground**\n{} · **{score}**/100 obscurity", escape(name)));
        }
        if lines.is_empty() {
            return Ok(reply("No server members with listens yet.").into());
        }
        let server = self.guild_names.read().unwrap().get(&guild).cloned().unwrap_or_else(|| "this server".into());
        let e = embed(format!("🏅 Server Awards · {server}"), lines.join("\n\n"))
            .footer(EmbedFooterBuilder::new("Run /wk to claim crowns and /obscurity to join the underground ranking"))
            .build();
        Ok(e.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_and_archetype_sanity() {
        assert_eq!(bar(0.0), "░░░░░░░░░░");
        assert_eq!(bar(50.0), "█████░░░░░");
        assert_eq!(bar(100.0), "██████████");
        assert_eq!(span_hms(3720), "1h 2m");
        assert_eq!(span_hms(900), "15m");
        assert!(pick_archetype(50.0, 20.0, 70.0, 5.0, 20.0).0.contains("Loop Alchemist"));
        assert!(pick_archetype(10.0, 80.0, 20.0, 5.0, 20.0).0.contains("Explorer"));
        assert!(pick_archetype(10.0, 30.0, 20.0, 30.0, 20.0).0.contains("Hopper"));
    }
}
