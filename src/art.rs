//! Card extras (cover, artist photo, tags, page link), looked up once and cached in memory for a day.

use std::time::Duration;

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
const ART_WAIT: Duration = Duration::from_secs(3);

impl Bot {
    /// Card image and tags, from the cache or `fetch_art`. An error doesn't break the card and isn't cached.
    pub(crate) async fn art(&self, kind: Kind, artist: &str, track: Option<&str>, album: Option<&str>, mapping: Value) -> Art {
        let name = match kind {
            Kind::Artist => "",
            Kind::Album => album.unwrap_or_default(),
            Kind::Track => track.unwrap_or_default(),
        };
        let (key, name_key) = art_keys(kind, artist, name, &mapping);
        let cached = self.art_cache.get(&key);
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
                    if key != name_key {
                        // Also overwrite the (possibly wrong) result of the name search with the right one.
                        self.art_cache.insert(name_key, art.clone());
                    }
                    self.art_cache.insert(key, art.clone());
                }
                art
            }
            Err(e) => {
                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "art lookup failed");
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
                        // Many MusicBrainz artists have no Apple/Tidal URL relation; exact-name iTunes lookup fills them in.
                        if pages.is_empty()
                            && let Ok(Some(found)) = lb.itunes_artist_image(artist).await
                        {
                            photo = Ok(Some(found));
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
                let photo = photo.inspect_err(|e| tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "artist photo failed")).ok().flatten();
                // If MusicBrainz is down, carry on with what we have (known id, iTunes photo); an incomplete result isn't cached.
                let mut complete = searched.is_ok();
                let a = searched.inspect_err(|e| tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "musicbrainz artist failed")).ok().flatten();
                let a = a.filter(|a| known.is_none_or(|k| a["id"].as_str() == Some(k)));
                let mbid = known.or(a.as_ref().and_then(|a| a["id"].as_str()));
                let mut cover = match (photo, mbid) {
                    (Some(photo), _) => Some(photo),
                    (None, Some(mbid)) => lb.artist_cover(mbid).await.unwrap_or_else(|e| {
                        tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "artist cover failed");
                        complete = false;
                        None
                    }),
                    (None, None) => None,
                };
                if cover.is_none() {
                    cover = crate::lb::cover_url(&mapping);
                }
                if cover.is_none() {
                    cover = self.fallback_album_cover(artist, album, &mapping).await;
                }
                let url = mbid.map(|m| crate::lb::page_url("artist", m));
                (Art { cover, tags: a.as_ref().and_then(crate::lb::tags), url }, complete)
            }
            Kind::Album => {
                let q = format!("releasegroup:{} AND artist:{}", crate::lb::phrase(album.unwrap_or_default()), crate::lb::phrase(artist));
                // If the name is spelled differently (Deluxe etc.) the search is empty; the playing track's cover is still this album's.
                // Without a playing track (typed query) don't cache an empty result, or it blocks the listener's cover all day.
                let (searched, (db_album, digital, pending, saved_cover, db_spotify)) = tokio::join!(lb.mb_search("release-group", &q), async {
                    let Ok(Some((id, _))) = self.db().find(Kind::Album, artist, album).await else {
                        return (None, None, false, None, None);
                    };
                    let ids = [id];
                    let ((release, pending), stored) = tokio::join!(
                        self.album_release(id),
                        self.db().album_covers(&ids),
                    );
                    let info = stored.ok().and_then(|mut m| m.remove(&id));
                    let digital = release.map(|r| format!("https://coverartarchive.org/release/{r}/front-1200"));
                    (Some(id), digital, pending, info.as_ref().and_then(|i| i.cover_url.clone()), info.and_then(|i| i.spotify_album))
                });
                let mapping_cover = crate::lb::cover_url(&mapping);
                let spotify = mapping["spotify_album"].as_str().or(db_spotify.as_deref());
                let Some(rg) = searched.as_ref().ok().and_then(Option::as_ref) else {
                    if let Err(e) = &searched {
                        tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "musicbrainz album failed");
                    }
                    let mut cover = digital.or(mapping_cover).or(saved_cover);
                    if cover.is_none() {
                        cover = crate::chart::resolve_fallback_cover(
                            &self.ingest, &self.chart_cache.fallback_covers, db_album, spotify, artist, album, None,
                        ).await;
                    }
                    let complete = searched.is_ok() && cover.is_some() && !pending;
                    let url = mapping["release_group_mbid"].as_str().map(|m| crate::lb::page_url("album", m));
                    return Ok((Art { cover, tags: None, url }, complete));
                };
                // The digital release's cover first; if the playing track is from this album its mapping's cover surely
                // exists; otherwise saved/Spotify cover (fast & verified), and then the release-group front cover.
                let same = rg["id"].as_str().is_some_and(|id| mapping["release_group_mbid"].as_str() == Some(id));
                let mut cover = digital.or(same.then_some(mapping_cover).flatten()).or(saved_cover);
                if cover.is_none() && spotify.is_some() {
                    let zero = std::sync::atomic::AtomicUsize::new(0);
                    cover = crate::chart::resolve_fallback_cover(
                        &self.ingest, &self.chart_cache.fallback_covers, db_album, spotify, artist, album, Some(&zero),
                    ).await;
                }
                if cover.is_none() {
                    cover = rg["id"].as_str().map(|id| format!("https://coverartarchive.org/release-group/{id}/front-1200"));
                }
                let url = rg["id"].as_str().map(|m| crate::lb::page_url("album", m));
                (Art { cover, tags: crate::lb::tags(rg), url }, !pending)
            }
            Kind::Track => {
                let spotify_hint = mapping["spotify_album"].as_str().map(str::to_owned);
                let mut lookup_ok = true;
                if mapping["recording_mbid"].as_str().is_none()
                    && let Some(t) = track
                {
                    let looked_up = match self.stored_track_mbid(artist, t).await {
                        Some(m) => serde_json::json!({ "recording_mbid": m }),
                        None => match lb.lookup(artist, t, album).await {
                            Ok(v) => v,
                            Err(e) => {
                                tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "track lookup failed");
                                lookup_ok = false;
                                Value::Null
                            }
                        },
                    };
                    if looked_up["recording_mbid"].is_string() {
                        mapping = looked_up;
                        if let Some(sp) = spotify_hint.as_deref() && mapping.is_object() {
                            mapping["spotify_album"] = Value::String(sp.to_owned());
                        }
                    }
                }
                let Some(rec) = mapping["recording_mbid"].as_str() else {
                    let mut cover = crate::lb::cover_url(&mapping);
                    if cover.is_none() {
                        cover = self.fallback_album_cover(artist, album, &mapping).await;
                    }
                    return Ok((Art { cover, tags: None, url: None }, lookup_ok));
                };
                let url = Some(crate::lb::page_url("track", rec));
                // The cover comes from the same release as the track page; if that request fails, use the mapping's and don't cache.
                match lb.recording_release(rec).await {
                    // For a merged (old) id the service returns nothing while the page redirects: use the mapping's cover then.
                    Ok(release) => {
                        let mut cover = crate::lb::cover_url(&release).or_else(|| crate::lb::cover_url(&mapping));
                        if cover.is_none() {
                            cover = self.fallback_album_cover(artist, album, &mapping).await;
                        }
                        (Art { cover, tags: None, url }, true)
                    }
                    Err(e) => {
                        tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "recording release failed");
                        let mut cover = crate::lb::cover_url(&mapping);
                        if cover.is_none() {
                            cover = self.fallback_album_cover(artist, album, &mapping).await;
                        }
                        (Art { cover, tags: None, url }, false)
                    }
                }
            }
        })
    }

    /// Fallback album cover from DB (`albums.release`, `albums.cover_url`, `albums.spotify_album`),
    /// `mapping["spotify_album"]`, Spotify oEmbed, or iTunes Search API.
    async fn fallback_album_cover(&self, artist: &str, album: Option<&str>, mapping: &Value) -> Option<String> {
        let mut db_album = None;
        let mut db_spotify = None;
        if let Some(alb) = album.filter(|a| !a.trim().is_empty())
            && let Ok(Some((id, _))) = self.db().find(Kind::Album, artist, Some(alb)).await
        {
            db_album = Some(id);
            if let Ok(mut map) = self.db().album_covers(&[id]).await
                && let Some(info) = map.remove(&id)
            {
                if let Some(release) = info.release {
                    return Some(format!("https://coverartarchive.org/release/{release}/front-1200"));
                }
                if let Some(url) = info.cover_url {
                    return Some(url);
                }
                db_spotify = info.spotify_album;
            }
        }
        let spotify = mapping["spotify_album"].as_str().or(db_spotify.as_deref());
        crate::chart::resolve_fallback_cover(
            &self.ingest, &self.chart_cache.fallback_covers, db_album, spotify, artist, album, None,
        ).await
    }

    /// The cached card of an artist, without a lookup: under its id key when the mapping has one, else its name.
    pub(crate) fn cached_artist_art(&self, artist: &str, mapping: &Value) -> Option<Art> {
        self.art_cache.get(&art_keys(Kind::Artist, artist, "", mapping).0)
    }
}

/// (read key, name key). The mapping's artist id is more certain than the name: when present it is the read key
/// (third field "mbid" so it can't collide with a name key); otherwise both are the same.
pub(crate) fn art_keys(kind: Kind, artist: &str, name: &str, mapping: &Value) -> (ArtKey, ArtKey) {
    let name_key = (kind, artist.to_lowercase(), name.to_lowercase());
    let mbid = (kind == Kind::Artist).then(|| mapping["artist_mbids"].get(0).and_then(Value::as_str)).flatten();
    (mbid.map_or_else(|| name_key.clone(), |m| (kind, m.to_owned(), "mbid".into())), name_key)
}

/// A size-capped map whose entries expire after [`ART_TTL`]: the card, popularity and chart answer caches.
pub(crate) struct TtlCache<K, V>(moka::sync::Cache<K, V>);

impl<K: std::hash::Hash + Eq + Send + Sync + 'static, V: Clone + Send + Sync + 'static> Default for TtlCache<K, V> {
    fn default() -> Self {
        Self(moka::sync::Cache::builder().max_capacity(ART_CACHE_MAX as u64).time_to_live(ART_TTL).build())
    }
}

impl<K: std::hash::Hash + Eq + Send + Sync + 'static> TtlCache<K, Value> {
    /// Capped by the answers' JSON size rather than their count, so memory stays bounded whatever LB returns.
    pub(crate) fn json(max_bytes: u64) -> Self {
        let weight = |_: &K, v: &Value| u32::try_from(json_bytes(v)).unwrap_or(u32::MAX);
        Self(moka::sync::Cache::builder().weigher(weight).max_capacity(max_bytes).time_to_live(ART_TTL).build())
    }
}

/// Estimates serialized JSON byte length without allocating a String.
fn json_bytes(v: &Value) -> usize {
    match v {
        Value::Null => 4,
        Value::Bool(true) => 4,
        Value::Bool(false) => 5,
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() { 10 } else { 16 }
        }
        Value::String(s) => s.len() + 2,
        Value::Array(a) => 2 + a.iter().map(|x| json_bytes(x) + 1).sum::<usize>(),
        Value::Object(m) => 2 + m.iter().map(|(k, x)| k.len() + 4 + json_bytes(x)).sum::<usize>(),
    }
}

impl<K, V> std::ops::Deref for TtlCache<K, V> {
    type Target = moka::sync::Cache<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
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
        assert!(bot.art_cache.iter().next().is_none());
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

    #[tokio::test]
    async fn track_lookup_error_is_not_cached() -> Result<()> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return Ok(()) };
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([(500, 10, "{}")]))).await;
        let bot = crate::meta::tests::bot(db, crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let art = bot.art(Kind::Track, "Transient Artist", Some("Transient Track"), None, Value::Null).await;
        server.abort();
        assert_eq!(art.cover, None);
        assert!(bot.art_cache.iter().next().is_none(), "transient LB lookup failure must not be cached");
        Ok(())
    }

    #[test]
    fn json_answer_cache_stays_within_its_byte_budget() {
        let cache = TtlCache::<u32, Value>::json(1000);
        for i in 0..10 {
            cache.insert(i, Value::String("x".repeat(300)));
        }
        cache.run_pending_tasks();
        assert!(cache.weighted_size() <= 1000, "{} bytes", cache.weighted_size());
        assert!(cache.entry_count() > 0);
    }
}
