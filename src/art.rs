//! Card extras (cover, artist photo, tags, page link), looked up once and cached in memory for a day.

use std::{collections::HashMap, time::Duration};

use anyhow::Result;
use serde_json::Value;
use twilight_model::channel::message::Embed;
use twilight_util::builder::embed::{EmbedBuilder, ImageSource};

use crate::{bot::Bot, db::Kind};

/// (kind, lowercase artist, lowercase album/track)
pub type ArtKey = (Kind, String, String);
/// Card extras: cover, tags and the entity's ListenBrainz page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Art {
    pub cover: Option<String>,
    pub tags: Option<String>,
    pub url: Option<String>,
}
/// For each in-memory cache: card images and tags, popularity.
pub(crate) const ART_TTL: std::time::Duration = std::time::Duration::from_secs(24 * 3600);
const ART_CACHE_MAX: usize = 10_000;
/// How long a card waits for its image before showing what it already knows.
const ART_WAIT: Duration = Duration::from_secs(2);

impl Bot {
    /// Card image and tags, from the cache or `fetch_art`. An error doesn't break the card and isn't cached.
    pub(crate) async fn art(&self, kind: Kind, artist: &str, track: Option<&str>, album: Option<&str>, mapping: Value) -> Art {
        let name = match kind {
            Kind::Artist => "",
            Kind::Album => album.unwrap_or_default(),
            Kind::Track => track.unwrap_or_default(),
        };
        let (key, name_key) = art_keys(kind, artist, name, &mapping);
        let cached = cache_get(&self.art_cache.lock().unwrap(), &key);
        let mut art = match cached {
            Some(art) => art,
            None => {
                let (page, mbid, cover) = match kind {
                    Kind::Artist => ("artist", &mapping["artist_mbids"][0], None),
                    Kind::Album => ("album", &mapping["release_group_mbid"], crate::lb::cover_url(&mapping)),
                    Kind::Track => ("track", &mapping["recording_mbid"], crate::lb::cover_url(&mapping)),
                };
                let fallback = Art { cover, tags: None, url: mbid.as_str().map(|id| crate::lb::page_url(page, id)) };
                let found = if let Some(bot) = self.me.upgrade() {
                    // MusicBrainz plus an Apple page often take more than the wait; the lookup still finishes and
                    // fills the cache, so the next card has it instead of timing out again.
                    let (artist, track, album) = (artist.to_owned(), track.map(str::to_owned), album.map(str::to_owned));
                    let task = tokio::spawn(async move {
                        bot.fetch_art_cached(kind, &artist, track.as_deref(), album.as_deref(), mapping, key, name_key).await
                    });
                    tokio::time::timeout(ART_WAIT, task).await.ok().and_then(Result::ok)
                } else {
                    tokio::time::timeout(ART_WAIT, self.fetch_art_cached(kind, artist, track, album, mapping, key, name_key)).await.ok()
                };
                found.unwrap_or(fallback)
            }
        };
        // Without an id the title still links somewhere: a ListenBrainz search.
        if art.url.is_none() {
            let (search_type, term) = match kind {
                Kind::Artist => ("artist", artist),
                Kind::Album => ("album", name),
                Kind::Track => ("track", name),
            };
            art.url = Some(crate::lb::search_url(search_type, term));
        }
        art
    }

    #[allow(clippy::too_many_arguments)]
    async fn fetch_art_cached(
        &self,
        kind: Kind,
        artist: &str,
        track: Option<&str>,
        album: Option<&str>,
        mapping: Value,
        key: ArtKey,
        name_key: ArtKey,
    ) -> Art {
        match self.fetch_art(kind, artist, track, album, mapping).await {
            Ok((art, complete)) => {
                if complete {
                    let mut cache = self.art_cache.lock().unwrap();
                    let now = std::time::Instant::now();
                    if key != name_key {
                        // Also overwrite the (possibly wrong) result of the name search with the right one.
                        cache_put(&mut cache, name_key, art.clone(), now);
                    }
                    cache_put(&mut cache, key, art.clone(), now);
                }
                art
            }
            Err(e) => {
                tracing::warn!(error = ?e, "art lookup failed");
                Art::default()
            }
        }
    }

    /// Artist/album from MusicBrainz (artist image: the Apple Music photo, else the cover of their most popular album), track from the LB mapping.
    /// When the playing track's mapping has the right artist/album id, it is used before a name search.
    async fn fetch_art(
        &self,
        kind: Kind,
        artist: &str,
        track: Option<&str>,
        album: Option<&str>,
        mut mapping: Value,
    ) -> Result<(Art, bool)> {
        let lb = &self.ingest.lb;
        Ok(match kind {
            Kind::Artist => {
                mapping = self.card_artist_mapping(artist, track, album, mapping).await;
                // A search can pick the wrong one of two artists with the same name; the playing track's id is certain. Tags only come from the same artist.
                let known = mapping["artist_mbids"].get(0).and_then(Value::as_str);
                let (searched, photo) = match known {
                    // With a known id, read the record directly: tags and the right Apple Music page (a name search can pick a namesake).
                    Some(mbid) => {
                        let info = lb.mb_artist(mbid).await;
                        let pages = info.as_ref().map(crate::lb::photo_pages).unwrap_or_default();
                        // Apple, else Tidal; if one fails, try the next.
                        let mut photo = Ok(None);
                        for page in &pages {
                            photo = lb.page_photo(page).await;
                            if matches!(photo, Ok(Some(_))) {
                                break;
                            }
                        }
                        (info.map(Some), photo)
                    }
                    None => {
                        let q = format!("artist:{}", crate::lb::phrase(artist));
                        let (mut searched, mut photo) = tokio::join!(lb.mb_search("artist", &q), lb.itunes_artist_image(artist));
                        // If "A & B" or "A feat. B" isn't found, try the main artist; names like "Simon & Garfunkel" are searched in full first.
                        // If the full name exists on MusicBrainz it is one artist ("Florence and the Machine") and isn't split; otherwise
                        // iTunes' different spelling ("+") could return someone else's photo, such as "Florence".
                        let main = crate::names::main_artist(artist);
                        if main != artist && matches!(searched, Ok(None)) {
                            let q = format!("artist:{}", crate::lb::phrase(main));
                            let retry_photo = async { if matches!(photo, Ok(None)) { Some(lb.itunes_artist_image(main).await) } else { None } };
                            let (s2, p2) = tokio::join!(lb.mb_search("artist", &q), retry_photo);
                            searched = s2;
                            photo = p2.unwrap_or(photo);
                        }
                        (searched, photo)
                    }
                };
                // Without a photo, or when Apple/Tidal fail, fall back to the album cover. This error doesn't block caching:
                // retrying on every command while blocked makes the block last longer; the photo arrives the next day.
                let photo = photo.inspect_err(|e| tracing::warn!(error = ?e, "artist photo failed")).ok().flatten();
                // If MusicBrainz is down, carry on with what we have (known id, iTunes photo); an incomplete result isn't cached.
                let mut complete = searched.is_ok();
                let a = searched.inspect_err(|e| tracing::warn!(error = ?e, "musicbrainz artist failed")).ok().flatten();
                let a = a.filter(|a| known.is_none_or(|k| a["id"].as_str() == Some(k)));
                let mbid = known.or(a.as_ref().and_then(|a| a["id"].as_str()));
                let cover = match (photo, mbid) {
                    (Some(photo), _) => Some(photo),
                    (None, Some(mbid)) => lb.artist_cover(mbid).await.unwrap_or_else(|e| {
                        tracing::warn!(error = ?e, "artist cover failed");
                        complete = false;
                        None
                    }),
                    (None, None) => None,
                };
                let url = mbid.map(|m| crate::lb::page_url("artist", m));
                (Art { cover, tags: a.as_ref().and_then(crate::lb::tags), url }, complete)
            }
            Kind::Album => {
                let q = format!("releasegroup:{} AND artist:{}", crate::lb::phrase(album.unwrap_or_default()), crate::lb::phrase(artist));
                // If the name is spelled differently (Deluxe etc.) the search is empty; the playing track's cover is still this album's.
                // Without a playing track (typed query) don't cache an empty result, or it blocks the listener's cover all day.
                let (searched, (digital, pending)) = tokio::join!(lb.mb_search("release-group", &q), async {
                    let Ok(Some((id, _))) = self.db().find(Kind::Album, artist, album).await else { return (None, false) };
                    let (release, pending) = self.album_release(id).await;
                    (release.map(|r| format!("https://coverartarchive.org/release/{r}/front-1200")), pending)
                });
                let cover = crate::lb::cover_url(&mapping);
                // If MusicBrainz is down, carry on with the playing track's cover; an incomplete result isn't cached,
                // nor one made while the digital release is being looked up.
                let complete = searched.is_ok() && cover.is_some() && !pending;
                let Some(rg) = searched.inspect_err(|e| tracing::warn!(error = ?e, "musicbrainz album failed")).ok().flatten() else {
                    let url = mapping["release_group_mbid"].as_str().map(|m| crate::lb::page_url("album", m));
                    return Ok((Art { cover: digital.or(cover), tags: None, url }, complete));
                };
                // The digital release's cover first; if the playing track is from this album its mapping's cover surely
                // exists; otherwise the release-group front cover.
                let same = rg["id"].as_str().is_some_and(|id| mapping["release_group_mbid"].as_str() == Some(id));
                let cover = digital.or(same.then_some(cover).flatten()).or_else(|| {
                    rg["id"].as_str().map(|id| format!("https://coverartarchive.org/release-group/{id}/front-1200"))
                });
                let url = rg["id"].as_str().map(|m| crate::lb::page_url("album", m));
                (Art { cover, tags: crate::lb::tags(&rg), url }, true)
            }
            Kind::Track => {
                if mapping["recording_mbid"].as_str().is_none() {
                    let Some(t) = track else { return Ok((Art::default(), true)) };
                    mapping = match self.stored_track_mbid(artist, t).await {
                        Some(m) => serde_json::json!({ "recording_mbid": m }),
                        None => lb.lookup(artist, t, album).await?,
                    };
                }
                let Some(rec) = mapping["recording_mbid"].as_str() else { return Ok((Art::default(), true)) };
                let url = Some(crate::lb::page_url("track", rec));
                // The cover comes from the same release as the track page; if that request fails, use the mapping's and don't cache.
                match lb.recording_release(rec).await {
                    // For a merged (old) id the service returns nothing while the page redirects: use the mapping's cover then.
                    Ok(release) => (Art { cover: crate::lb::cover_url(&release).or_else(|| crate::lb::cover_url(&mapping)), tags: None, url }, true),
                    Err(e) => {
                        tracing::warn!(error = ?e, "recording release failed");
                        (Art { cover: crate::lb::cover_url(&mapping), tags: None, url }, false)
                    }
                }
            }
        })
    }

    /// The cached card of an artist, without a lookup: under its id key when the mapping has one, else its name.
    pub(crate) fn cached_artist_art(&self, artist: &str, mapping: &Value) -> Option<Art> {
        cache_get(&self.art_cache.lock().unwrap(), &art_keys(Kind::Artist, artist, "", mapping).0)
    }
}

/// (read key, name key). The mapping's artist id is more certain than the name: when present it is the read key
/// (third field "mbid" so it can't collide with a name key); otherwise both are the same.
pub(crate) fn art_keys(kind: Kind, artist: &str, name: &str, mapping: &Value) -> (ArtKey, ArtKey) {
    let name_key = (kind, artist.to_lowercase(), name.to_lowercase());
    let mbid = (kind == Kind::Artist).then(|| mapping["artist_mbids"].get(0).and_then(Value::as_str)).flatten();
    (mbid.map_or_else(|| name_key.clone(), |m| (kind, m.to_owned(), "mbid".into())), name_key)
}

pub(crate) fn cache_get<K: Eq + std::hash::Hash, V: Clone>(cache: &HashMap<K, (std::time::Instant, V)>, key: &K) -> Option<V> {
    cache.get(key).filter(|(at, _)| at.elapsed() < ART_TTL).map(|(_, art)| art.clone())
}

pub(crate) fn cache_put<K: Eq + std::hash::Hash + Clone, V>(
    cache: &mut HashMap<K, (std::time::Instant, V)>, key: K, art: V, at: std::time::Instant,
) {
    if !cache.contains_key(&key) && cache.len() >= ART_CACHE_MAX {
        cache.retain(|_, (at, _)| at.elapsed() < ART_TTL);
        if cache.len() >= ART_CACHE_MAX {
            let mut oldest: Vec<_> = cache.iter().map(|(k, (at, _))| (*at, k.clone())).collect();
            oldest.sort_unstable_by_key(|(at, _)| *at);
            for (_, k) in oldest.into_iter().take((ART_CACHE_MAX / 4).max(1)) {
                cache.remove(&k);
            }
        }
    }
    cache.insert(key, (at, art));
}

/// Uses the cover as the thumbnail and the page link as the title link (a card without a title shows no link).
pub(crate) fn with_art(mut embed: EmbedBuilder, art: Art) -> Embed {
    if let Some(img) = art.cover.and_then(|u| ImageSource::url(u).ok()) {
        embed = embed.thumbnail(img);
    }
    if let Some(url) = art.url {
        embed = embed.url(url);
    }
    embed.build()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::bot::tests::reply_after;

    #[tokio::test]
    async fn art_timeout_uses_the_known_cover_and_track_link() -> Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = crate::meta::tests::bot(db, lb);
        let (seen, received) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(reply_after(listener, async {
            let _ = seen.send(());
            std::future::pending::<Result<()>>().await
        }, "{}"));
        let track_id = "e97f805a-ab48-4c52-855e-07049142113d";
        let mapping = serde_json::json!({
            "recording_mbid": track_id, "caa_release_mbid": "e97f805a-ab48-4c52-855e-07049142113e", "caa_id": 42
        });
        let cover = crate::lb::cover_url(&mapping).unwrap();
        let art = bot.art(Kind::Track, "Artist", Some("Track"), Some("Album"), mapping).await;
        server.abort();
        received.await?;
        assert_eq!(art.cover, Some(cover));
        assert_eq!(art.url, Some(crate::lb::page_url("track", track_id)));
        assert!(bot.art_cache.lock().unwrap().is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn a_slow_art_lookup_still_fills_the_cache() -> Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = Arc::new_cyclic(|me| crate::bot::Bot { me: me.clone(), ..crate::meta::tests::bot(db, lb) });
        let (track, release) = ("e97f805a-ab48-4c52-855e-07049142113d", "e97f805a-ab48-4c52-855e-07049142113f");
        let body = format!(r#"{{"{track}":{{"release":{{"caa_release_mbid":"{release}","caa_id":7}}}}}}"#);
        let server = tokio::spawn(async move {
            reply_after(listener, async { tokio::time::sleep(ART_WAIT + Duration::from_millis(300)).await; Ok(()) }, &body).await
        });
        let mapping = serde_json::json!({"recording_mbid": track});
        let first = bot.art(Kind::Track, "Artist", Some("Track"), None, mapping.clone()).await;
        assert_eq!(first.cover, None, "the card must not wait for the slow lookup");
        server.await??;
        let cached = format!("https://coverartarchive.org/release/{release}/7-1200.jpg");
        for _ in 0..50 {
            if bot.art(Kind::Track, "Artist", Some("Track"), None, mapping.clone()).await.cover.as_deref() == Some(cached.as_str()) {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("the finished lookup was not cached");
    }

    #[test]
    fn art_keys_prefer_mbid_for_artists() {
        let mapped = serde_json::json!({"artist_mbids": ["m1"]});
        let (key, name) = art_keys(Kind::Artist, "Eden", "", &mapped);
        assert_eq!(key, (Kind::Artist, "m1".into(), "mbid".into()));
        assert_eq!(name, (Kind::Artist, "eden".into(), String::new()));
        let (key, name) = art_keys(Kind::Artist, "Eden", "", &Value::Null);
        assert_eq!(key, name);
        // Albums and tracks don't use the id key.
        let (key, name) = art_keys(Kind::Album, "Eden", "Vertigo", &mapped);
        assert_eq!(key, name);
    }

    #[test]
    fn art_cache_ttl_and_cap() {
        let now = std::time::Instant::now();
        let old = now - ART_TTL - std::time::Duration::from_secs(1);
        let key = |i: usize| (Kind::Artist, format!("a{i}"), String::new());
        let art = Art { cover: Some("u".into()), ..Art::default() };
        let mut c = HashMap::new();
        cache_put(&mut c, key(0), art.clone(), old);
        assert_eq!(cache_get(&c, &key(0)), None, "expired entry is not served");
        cache_put(&mut c, key(1), art.clone(), now);
        assert_eq!(cache_get(&c, &key(1)), Some(art.clone()));
        // When full, expired entries go first and fresh ones stay.
        for i in 2..ART_CACHE_MAX {
            cache_put(&mut c, key(i), art.clone(), now);
        }
        cache_put(&mut c, key(ART_CACHE_MAX), art.clone(), now);
        assert_eq!(c.len(), ART_CACHE_MAX);
        assert!(!c.contains_key(&key(0)) && c.contains_key(&key(1)));
        // When full of fresh entries, it evicts the oldest quarter rather than wiping the cache.
        let newer = now + std::time::Duration::from_secs(1);
        cache_put(&mut c, key(ART_CACHE_MAX - 1), art.clone(), newer);
        cache_put(&mut c, key(ART_CACHE_MAX + 1), art.clone(), newer);
        assert!(c.len() <= ART_CACHE_MAX && c.len() >= ART_CACHE_MAX * 3 / 4);
        assert!(c.contains_key(&key(ART_CACHE_MAX - 1)));
        assert!(c.contains_key(&key(ART_CACHE_MAX + 1)));
    }
}
