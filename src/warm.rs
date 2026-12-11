//! Warms what a card would otherwise resolve cold (like neon's stored covers, but ahead of the command): every
//! minute each currently playing listener's playing track gets its track and artist art resolved into the art cache, their
//! listens are fetched when the track changed (the previous one was scrobbled), and the pooled connections to
//! ListenBrainz and Discord stay open. Only URLs are resolved: cards embed cover URLs, so nothing is
//! downloaded.

use std::{sync::Arc, time::Duration};

use futures_util::StreamExt as _;

use crate::{bot::Bot, db::Kind, lb::Prio};

/// Under hyper's 90 s idle timeout, so the pooled connections never close between rounds.
const WARM_EVERY: Duration = Duration::from_secs(60);
/// Listeners warmed at once; background requests already yield to commands.
const WARM_CONCURRENCY: usize = 2;

pub async fn run(bot: Arc<Bot>) {
    // The track each listener played at the last round: a new one means the previous was scrobbled.
    let playing: std::sync::Mutex<std::collections::HashMap<i32, String>> = Default::default();
    let mut tick = tokio::time::interval(WARM_EVERY);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tick.tick().await;
        // A cheap unauthenticated request keeps the Discord connection a command's reply reuses.
        if let Err(e) = bot.http.gateway().await {
            tracing::debug!(error = %crate::bot::redacted(&e), "discord warm request failed");
        }
        let minute = crate::hist::now() / 60;
        let active: Vec<i32> = playing.lock().unwrap().keys().copied().collect();
        let users = match bot.db().warm_users(minute, &active).await {
            Ok(users) => users,
            Err(e) => {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "warm: listing users failed");
                continue;
            }
        };
        let live: std::collections::HashSet<_> = users.iter().map(|u| u.id).collect();
        playing.lock().unwrap().retain(|id, _| live.contains(id));
        futures_util::stream::iter(users)
            .for_each_concurrent(WARM_CONCURRENCY, |user| {
                let (bot, playing) = (&bot, &playing);
                // Its art lookups share code with commands: their ListenBrainz requests must still yield to them.
                crate::lb::in_background(async move {
                    match bot.ingest.lb.playing_now(&user.lb_name, Prio::Background).await {
                        Ok(Some((t, mapping))) => {
                            let key = format!("{}\u{1f}{}", t.artist_name, t.track_name);
                            let changed = playing.lock().unwrap().insert(user.id, key.clone()).as_ref() != Some(&key);
                            let mapping = Bot::with_spotify(mapping, &t);
                            tokio::join!(
                                bot.warm_art(Kind::Track, &t.artist_name, Some(&t.track_name), t.release_name.as_deref(), mapping.clone()),
                                bot.warm_art(Kind::Artist, &t.artist_name, Some(&t.track_name), t.release_name.as_deref(), mapping),
                                async {
                                    if changed {
                                        bot.ingest.refresh_background(&user).await;
                                    }
                                },
                            );
                        }
                        Ok(None) => {
                            let stopped = playing.lock().unwrap().remove(&user.id).is_some();
                            if stopped {
                                bot.ingest.refresh_background(&user).await;
                            }
                        }
                        Err(e) => tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "warm: playing now failed"),
                    }
                })
            })
            .await;
    }
}
