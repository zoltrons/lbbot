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
        let (key, name_key) = art_keys(kind, artist, &card_name(kind, track, album, &mapping), &mapping);
        let cached = self.art_cache.get(&key);
        let mut art = match cached {
            Some(art) => art,
            None => {
                use tracing::Instrument as _;
                let (page, mbid, cover) = match kind {
                    Kind::Artist => ("artist", mapping_artist_id(&mapping), None),
                    Kind::Album => ("album", mapping["release_group_mbid"].as_str(), crate::lb::cover_url(&mapping)),
                    Kind::Track => ("track", mapping["recording_mbid"].as_str(), crate::lb::cover_url(&mapping)),
                };
                let fallback = Art { cover, tags: None, url: mbid.map(|id| crate::lb::page_url(page, id)) };
                let span = tracing::info_span!("phase", label = "art_enrich");
                let found = async {
                    if let Some(bot) = self.me.upgrade() {
                        // MusicBrainz plus an Apple page often take more than the wait; the lookup still finishes and
                        // fills the cache, so the next card has it instead of timing out again.
                        let (artist, track, album) = (artist.to_owned(), track.map(str::to_owned), album.map(str::to_owned));
                        let mut task = tokio::spawn(async move {
                            bot.fetch_art_cached(kind, &artist, track.as_deref(), album.as_deref(), mapping, key, name_key).await
                        }.instrument(tracing::info_span!("phase", label = "art_bg")));
                        tokio::time::timeout(ART_WAIT, &mut task).await.ok().and_then(Result::ok)
                    } else {
                        tokio::time::timeout(ART_WAIT, self.fetch_art_cached(kind, artist, track, album, mapping, key, name_key)).await.ok()
                    }
                }.instrument(span).await;
                found.unwrap_or(fallback)
            }
        };
        // Without an id the title still links somewhere: a ListenBrainz search.
        if art.url.is_none() {
            let (search_type, term) = match kind {
                Kind::Artist => ("artist", artist),
                Kind::Album => ("album", album.unwrap_or_default()),
                Kind::Track => ("track", track.unwrap_or_default()),
            };
            art.url = Some(crate::lb::search_url(search_type, term));
        }
        art
    }

    /// Fills the art cache ahead of a card (`warm`): waits for the whole lookup, which only resolves URLs.
    pub(crate) async fn warm_art(&self, kind: Kind, artist: &str, track: Option<&str>, album: Option<&str>, mapping: Value) {
        let (key, name_key) = art_keys(kind, artist, &card_name(kind, track, album, &mapping), &mapping);
        if self.art_cache.get(&key).is_none() {
            self.fetch_art_cached(kind, artist, track, album, mapping, key, name_key).await;
        }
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

    /// Artist and album from ListenBrainz's metadata (its copy of MusicBrainz, as its own pages use; artist image:
    /// the Apple Music or Tidal photo, else the cover of their most popular album), track from the LB mapping.
    /// Ids come from the playing track's mapping or the database: without one there is no name search, which could
    /// pick a namesake.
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
                // The listen's own Spotify id; a lookup below can replace the mapping.
                let listen_spotify = mapping["spotify_artist"].as_str().map(str::to_owned);
                mapping = self.card_artist_mapping(artist, track, album, mapping).await;
                let known = mapping["artist_mbids"].get(0).and_then(Value::as_str);
                let meta = match known {
                    Some(mbid) => lb.artist_meta(mbid).await,
                    None => Ok(Value::Null),
                };
                let pages = meta.as_ref().map(crate::lb::photo_pages).unwrap_or_default();
                // Spotify first, whose answer is tiny (an Apple page is ~600 KB): the listen's id, else LB's link.
                let spotify = listen_spotify.or_else(|| meta.as_ref().ok().and_then(crate::lb::spotify_artist_link));
                let mut photo = match &spotify {
                    Some(id) => lb.spotify_artist_photo(id).await,
                    None => Ok(None),
                };
                // Then Apple, else Tidal; if one fails, try the next.
                for page in &pages {
                    if matches!(photo, Ok(Some(_))) {
                        break;
                    }
                    photo = lb.page_photo(page).await;
                }
                // Many artists have no Apple/Tidal link; an exact-name iTunes lookup fills them in.
                if pages.is_empty()
                    && !matches!(photo, Ok(Some(_)))
                    && let Ok(Some(found)) = lb.itunes_artist_image(artist).await
                {
                    photo = Ok(Some(found));
                }
                // Without a photo, or when Apple/Tidal fail, fall back to the album cover. This error doesn't block caching:
                // retrying on every command while blocked makes the block last longer; the photo arrives the next day.
                let photo = photo.inspect_err(|e| tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "artist photo failed")).ok().flatten();
                // If ListenBrainz fails, carry on with what we have (known id, iTunes photo); an incomplete result isn't cached.
                let mut complete = meta.is_ok();
                let meta = meta.inspect_err(|e| tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "artist metadata failed")).unwrap_or_default();
                let mut cover = match (photo, known) {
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
                    let (fallback, ok) = self.fallback_album_cover(artist, album, &mapping).await;
                    cover = fallback;
                    complete &= ok;
                }
                let url = known.map(|m| crate::lb::page_url("artist", m));
                (Art { cover, tags: crate::lb::tags(&meta["tag"]["artist"]), url }, complete)
            }
            Kind::Album => {
                let (db_album, digital, pending, stored) = match self.db().find(Kind::Album, artist, album).await {
                    Ok(Some((id, _))) => {
                        let ids = [id];
                        let ((release, pending), stored) = tokio::join!(self.album_release(id), self.db().album_covers(&ids));
                        let digital = release.map(|r| format!("https://coverartarchive.org/release/{r}/front-1200"));
                        (Some(id), digital, pending, stored.ok().and_then(|mut m| m.remove(&id)).unwrap_or_default())
                    }
                    _ => (None, None, false, Default::default()),
                };
                // The group the player sent (stored) is certain. The mapping's names the recording's usual album, not
                // the one played (a single gets the album it later appeared on): it counts when LB names it like this one.
                let (group, certain) = match stored.group {
                    Some(g) => (Some(g), true),
                    None => (mapping["release_group_mbid"].as_str().map(str::to_owned), false),
                };
                // What the player said it played comes first: its Spotify album (the listen's id, else the stored one),
                // then the album's chosen release (the player's own or the digital one), the playing track's (when its
                // group is this album), the saved one, ListenBrainz's for the release group (as its pages show), and an
                // iTunes search last. Run the release-group metadata and played-cover lookups together when both apply.
                let spotify = mapping["spotify_album"].as_str().or(stored.spotify_album.as_deref());
                let (meta, played) = tokio::join!(
                    async {
                        match &group {
                            Some(g) => lb.release_group_meta(g).await,
                            None => Ok(Value::Null),
                        }
                    },
                    async {
                        match crate::lb::played_release_cover(&mapping) {
                            Some(exact) => Some(exact),
                            None => crate::chart::resolve_fallback_cover(
                                &self.ingest, &self.chart_cache.fallback_covers, db_album, spotify, artist, None, None,
                            ).await,
                        }
                    },
                );
                let named_so = |m: &Value| {
                    m["release_group"]["name"].as_str().zip(album).is_some_and(|(n, a)| crate::names::album_match_key(n) == crate::names::album_match_key(a))
                };
                let (group, meta) = match meta {
                    Ok(m) if certain || named_so(&m) => (group, Ok(m)),
                    Ok(_) => (None, Ok(Value::Null)),
                    Err(e) => (group.filter(|_| certain), Err(e)),
                };
                let mapping_is_album = group.is_some() && mapping["release_group_mbid"].as_str() == group.as_deref();
                let mut cover = played
                    .or(digital)
                    .or_else(|| crate::lb::cover_url(&mapping).filter(|_| mapping_is_album))
                    .or(stored.cover_url)
                    .or_else(|| meta.as_ref().ok().and_then(|m| crate::lb::cover_url(&m["release_group"])));
                if cover.is_none() {
                    // Spotify was asked above; only iTunes is left.
                    cover = crate::chart::resolve_fallback_cover(
                        &self.ingest, &self.chart_cache.fallback_covers, db_album, None, artist, album, None,
                    ).await;
                }
                // Cached under the album's name, for typed and playing cards alike: one without the group (a typed name
                // the player never sent a group for) or without a cover would block the playing card's for a day.
                let complete = group.is_some() && meta.is_ok() && cover.is_some() && !pending;
                let meta = meta.inspect_err(|e| tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album metadata failed")).unwrap_or_default();
                let url = group.map(|m| crate::lb::page_url("album", &m));
                (Art { cover, tags: crate::lb::tags(&meta["tag"]["release_group"]), url }, complete)
            }
            Kind::Track => {
                let spotify_hint = mapping["spotify_album"].as_str().map(str::to_owned);
                let spotify_track_hint = mapping["spotify_track"].as_str().map(str::to_owned);
                let played_release_hint = mapping["played_release"].as_str().map(str::to_owned);
                // What the player said it played comes first: LB's track page can show another edition ("Violator" for
                // "Violator | The 12" Singles"). With it, the page's release isn't asked for.
                let played = match crate::lb::played_release_cover(&mapping) {
                    Some(exact) => Some(exact),
                    None => self.played_album_cover(artist, album, &mapping).await,
                };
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
                        if let Some(sp) = spotify_track_hint.as_deref() && mapping.is_object() {
                            mapping["spotify_track"] = Value::String(sp.to_owned());
                        }
                        if let Some(rel) = played_release_hint.as_deref() && mapping.is_object() {
                            mapping["played_release"] = Value::String(rel.to_owned());
                        }
                    }
                }
                let Some(rec) = mapping["recording_mbid"].as_str() else {
                    let mut cover = played.or_else(|| crate::lb::cover_url(&mapping));
                    let mut complete = lookup_ok;
                    if cover.is_none() {
                        let (fallback, ok) = self.fallback_album_cover(artist, album, &mapping).await;
                        cover = fallback;
                        complete &= ok;
                    }
                    return Ok((Art { cover, tags: None, url: None }, complete));
                };
                let url = Some(crate::lb::page_url("track", rec));
                if played.is_some() {
                    return Ok((Art { cover: played, tags: None, url }, lookup_ok));
                }
                // The cover comes from the same release as the track page; if that request fails, use the mapping's and don't cache.
                match lb.recording_release(rec).await {
                    // For a merged (old) id the service returns nothing while the page redirects: use the mapping's cover then.
                    Ok(release) => {
                        let mut cover = crate::lb::cover_url(&release).or_else(|| crate::lb::cover_url(&mapping));
                        let mut complete = true;
                        if cover.is_none() {
                            let (fallback, ok) = self.fallback_album_cover(artist, album, &mapping).await;
                            cover = fallback;
                            complete = ok;
                        }
                        (Art { cover, tags: None, url }, complete)
                    }
                    Err(e) => {
                        tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "recording release failed");
                        let mut cover = crate::lb::cover_url(&mapping);
                        if cover.is_none() {
                            cover = self.fallback_album_cover(artist, album, &mapping).await.0;
                        }
                        (Art { cover, tags: None, url }, false)
                    }
                }
            }
        })
    }

    /// The cover of the album the player says it played, when `lb::played_release_cover` has none: its Spotify album
    /// (the listen's id, else the stored one; cached, and saved with the album), else the album's chosen release (the
    /// player's own or the digital one, see `album_release`). `None` when the player said neither.
    async fn played_album_cover(&self, artist: &str, album: Option<&str>, mapping: &Value) -> Option<String> {
        let id = match album.filter(|a| !a.trim().is_empty()) {
            Some(a) => self.db().find(Kind::Album, artist, Some(a)).await.ok().flatten().map(|(id, _)| id),
            None => None,
        };
        let stored = match id {
            Some(id) => self.db().album_covers(&[id]).await.ok().and_then(|mut m| m.remove(&id)),
            None => None,
        };
        let spotify = mapping["spotify_album"].as_str().or(stored.as_ref().and_then(|s| s.spotify_album.as_deref()));
        let cover = crate::chart::resolve_fallback_cover(&self.ingest, &self.chart_cache.fallback_covers, id, spotify, artist, None, None).await;
        cover.or_else(|| stored?.release.map(|r| format!("https://coverartarchive.org/release/{r}/front-1200")))
    }

    /// Fallback album cover from DB (`albums.release`, `albums.cover_url`, `albums.spotify_album`),
    /// Spotify oEmbed, MusicBrainz release/group (`played_release` / `release_hint`), or iTunes Search API.
    /// Returns `(cover, complete)` where `complete` is false on transient MusicBrainz failure.
    async fn fallback_album_cover(&self, artist: &str, album: Option<&str>, mapping: &Value) -> (Option<String>, bool) {
        let mut db_album = None;
        let mut db_spotify = None;
        let mut db_group = None;
        if let Some(alb) = album.filter(|a| !a.trim().is_empty())
            && let Ok(Some((id, _))) = self.db().find(Kind::Album, artist, Some(alb)).await
        {
            db_album = Some(id);
            if let Ok(mut map) = self.db().album_covers(&[id]).await
                && let Some(info) = map.remove(&id)
            {
                if let Some(release) = info.release {
                    return (Some(format!("https://coverartarchive.org/release/{release}/front-1200")), true);
                }
                if let Some(url) = info.cover_url {
                    return (Some(url), true);
                }
                db_spotify = info.spotify_album;
                db_group = info.group;
            }
        }
        let spotify = mapping["spotify_album"].as_str().or(db_spotify.as_deref());
        if spotify.is_none()
            && let Some(track_id) = mapping["spotify_track"].as_str().filter(|s| !s.is_empty())
        {
            match self.ingest.lb.spotify_track_cover(track_id).await {
                Ok(Some(url)) => return (Some(url), true),
                Ok(None) => {}
                Err(e) => tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "spotify track oembed failed"),
            }
        }
        if let Some(url) = crate::chart::resolve_fallback_cover(
            &self.ingest, &self.chart_cache.fallback_covers, db_album, spotify, artist, None, None,
        ).await {
            return (Some(url), true);
        }
        let (mb_cover, mb_ok) = self.mb_fallback_cover(db_album, db_group.as_deref(), mapping).await;
        if mb_cover.is_some() {
            return (mb_cover, true);
        }
        let itunes = crate::chart::resolve_fallback_cover(
            &self.ingest, &self.chart_cache.fallback_covers, db_album, None, artist, album, None,
        ).await;
        (itunes, mb_ok)
    }

    /// Resolves a cover directly via MusicBrainz when ListenBrainz has no `caa_id` (e.g. Bootleg or newly added
    /// releases), persisting `albums.release` when matched to the album's release group.
    async fn mb_fallback_cover(&self, db_album: Option<i32>, db_group: Option<&str>, mapping: &Value) -> (Option<String>, bool) {
        let played_release = crate::names::uuid(&mapping["played_release"]);
        let mut played_group = None;
        if let Some(rel) = played_release.as_deref() {
            match self.ingest.lb.mb_release(rel).await {
                Ok(Some(mb_rel)) => {
                    let rg = mb_rel["release-group"]["id"].as_str();
                    if mb_rel["cover-art-archive"]["front"].as_bool() == Some(true) {
                        let in_group = db_group.is_none_or(|g| rg.is_some_and(|id| id.eq_ignore_ascii_case(g)));
                        if in_group
                            && let Some(id) = db_album
                            && let Err(e) = self.db().set_album_release(id, rel).await
                        {
                            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release write failed");
                        }
                        return (Some(format!("https://coverartarchive.org/release/{rel}/front-1200")), true);
                    }
                    played_group = rg.and_then(|id| crate::names::uuid(&Value::String(id.to_owned())));
                }
                Ok(None) => {}
                Err(e) => {
                    tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "mb played release lookup failed");
                    return (None, false);
                }
            }
        }
        let (claimed, hints) = match db_album {
            Some(id) => match self.db().claim_album_release(id).await {
                Ok(Some(mut hints)) => {
                    if hints.release_hint.is_none() {
                        hints.release_hint = played_release;
                    }
                    (Some(id), hints)
                }
                Ok(None) => return (None, true),
                Err(e) => {
                    tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release claim failed");
                    return (None, false);
                }
            },
            None => {
                let group_mbid = crate::names::uuid(&mapping["release_group_mbid"]).or(played_group);
                if group_mbid.is_none() {
                    return (None, true);
                }
                (None, crate::db::AlbumRelease { group_mbid, release_hint: None, spotify_album: None })
            }
        };
        match crate::meta::find_album_release(&self.ingest.lb, &hints).await {
            Ok(Some(release)) => {
                if let Some(id) = claimed
                    && let Err(e) = self.db().set_album_release(id, &release).await
                {
                    tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release write failed");
                }
                (Some(format!("https://coverartarchive.org/release/{release}/front-1200")), true)
            }
            Ok(None) => (None, true),
            Err(e) => {
                tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "mb fallback cover lookup failed");
                if let Some(id) = claimed
                    && let Err(e) = self.db().release_album_claim(id).await
                {
                    tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release claim reset failed");
                }
                (None, false)
            }
        }
    }

    /// The cached card of an artist, without a lookup: under its id key when the mapping has one, else its name.
    pub(crate) fn cached_artist_art(&self, artist: &str, mapping: &Value) -> Option<Art> {
        self.art_cache.get(&art_keys(Kind::Artist, artist, "", mapping).0)
    }
}

/// The card's name in its cache key. A track's cover follows the album it was played from (its name, or only its
/// Spotify id for `/track`), so both are part of it.
fn card_name(kind: Kind, track: Option<&str>, album: Option<&str>, mapping: &Value) -> String {
    match kind {
        Kind::Artist => String::new(),
        Kind::Album => album.unwrap_or_default().to_owned(),
        Kind::Track => {
            let spotify = mapping["spotify_album"].as_str().or_else(|| mapping["spotify_track"].as_str()).unwrap_or_default();
            let release = mapping["played_release"].as_str().unwrap_or_default();
            format!("{}\u{1f}{}\u{1f}{spotify}\u{1f}{release}", track.unwrap_or_default(), album.unwrap_or_default())
        }
    }
}

fn mapping_artist_id(mapping: &Value) -> Option<&str> {
    mapping["artist_mbids"][0].as_str().or_else(|| mapping["artists"][0]["artist_mbid"].as_str())
}

/// (read key, name key). The mapping's artist id is more certain than the name: when present it is the read key
/// (third field "mbid" so it can't collide with a name key); otherwise both are the same.
pub(crate) fn art_keys(kind: Kind, artist: &str, name: &str, mapping: &Value) -> (ArtKey, ArtKey) {
    let name_key = (kind, artist.to_lowercase(), name.to_lowercase());
    let mbid = (kind == Kind::Artist).then(|| mapping_artist_id(mapping)).flatten();
    (mbid.map_or_else(|| name_key.clone(), |m| (kind, m.to_owned(), "mbid".into())), name_key)
}

#[derive(Default)]
struct CacheCounters {
    hits: std::sync::atomic::AtomicU64,
    misses: std::sync::atomic::AtomicU64,
}

/// A size-capped map whose entries expire after [`ART_TTL`]: the card, popularity and chart answer caches.
#[derive(Clone)]
pub(crate) struct TtlCache<K, V> {
    inner: moka::sync::Cache<K, V>,
    counters: std::sync::Arc<CacheCounters>,
    max_capacity: u64,
    weighted: bool,
}

impl<K: std::hash::Hash + Eq + Send + Sync + 'static, V: Clone + Send + Sync + 'static> Default for TtlCache<K, V> {
    fn default() -> Self {
        Self::with_ttl(ART_CACHE_MAX as u64, ART_TTL)
    }
}

impl<K: std::hash::Hash + Eq + Send + Sync + 'static, V: Clone + Send + Sync + 'static> TtlCache<K, V> {
    pub(crate) fn with_ttl(max_capacity: u64, ttl: Duration) -> Self {
        Self {
            inner: moka::sync::Cache::builder().max_capacity(max_capacity).time_to_live(ttl).build(),
            counters: std::sync::Arc::default(),
            max_capacity,
            weighted: false,
        }
    }

    pub(crate) fn invalidate_all(&self) {
        self.inner.invalidate_all();
    }

    pub(crate) fn get<Q>(&self, key: &Q) -> Option<V>
    where
        K: std::borrow::Borrow<Q>,
        Q: std::hash::Hash + Eq + ?Sized,
    {
        let out = self.inner.get(key);
        let counter = if out.is_some() { &self.counters.hits } else { &self.counters.misses };
        counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        out
    }

    pub(crate) fn stats(&self) -> serde_json::Value {
        self.inner.run_pending_tasks();
        let hits = self.counters.hits.load(std::sync::atomic::Ordering::Relaxed);
        let misses = self.counters.misses.load(std::sync::atomic::Ordering::Relaxed);
        let mut obj = serde_json::json!({
            "entries": self.inner.entry_count(),
            "max_capacity": self.max_capacity,
            "hits": hits,
            "misses": misses,
            "hit_rate": crate::telemetry::hit_rate(hits, misses),
        });
        if self.weighted {
            obj["weighted_bytes"] = serde_json::json!(self.inner.weighted_size());
        }
        obj
    }
}

impl<K: std::hash::Hash + Eq + Send + Sync + 'static> TtlCache<K, Value> {
    /// Capped by the answers' JSON size rather than their count, so memory stays bounded whatever LB returns.
    pub(crate) fn json(max_bytes: u64) -> Self {
        let weight = |_: &K, v: &Value| u32::try_from(json_bytes(v)).unwrap_or(u32::MAX);
        Self {
            inner: moka::sync::Cache::builder().weigher(weight).max_capacity(max_bytes).time_to_live(ART_TTL).build(),
            counters: std::sync::Arc::default(),
            max_capacity: max_bytes,
            weighted: true,
        }
    }
}

/// Estimates serialized JSON byte length without allocating a String.
pub(crate) fn json_bytes(v: &Value) -> usize {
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
        &self.inner
    }
}

/// MusicBrainz entity URL derived from a resolved ListenBrainz page URL (when an MBID is present).
pub(crate) fn mb_url(kind: Kind, art: &Art) -> Option<String> {
    let (lb_seg, mb_seg) = match kind {
        Kind::Artist => ("artist", "artist"),
        Kind::Album => ("album", "release-group"),
        Kind::Track => ("track", "recording"),
    };
    let prefix = format!("https://listenbrainz.org/{lb_seg}/");
    let mbid = art.url.as_deref()?.strip_prefix(&prefix)?.strip_suffix('/')?;
    (!mbid.is_empty() && !mbid.contains('/')).then(|| format!("https://musicbrainz.org/{mb_seg}/{mbid}"))
}

/// Uses the cover as the thumbnail and the page link as the title link (a card without a title shows no link).
pub(crate) fn apply_art(mut embed: EmbedBuilder, art: &Art) -> EmbedBuilder {
    if let Some(img) = art.cover.as_deref().and_then(|u| ImageSource::url(crate::lb::thumb(u, crate::lb::CARD_COVER_PX)).ok()) {
        embed = embed.thumbnail(img);
    }
    if let Some(url) = art.url.as_deref() {
        embed = embed.url(url);
    }
    embed
}

pub(crate) fn with_art(embed: EmbedBuilder, art: Art) -> Embed {
    apply_art(embed, &art).build()
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "db-tests")]
    use std::sync::Arc;

    use super::*;
    #[cfg(feature = "db-tests")]
    use crate::bot::tests::reply_after;

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn art_timeout_uses_the_known_cover_and_track_link() -> Result<()> {
        let url = crate::db::test_database_url();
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

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_slow_art_lookup_still_fills_the_cache() -> Result<()> {
        let url = crate::db::test_database_url();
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

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn warmed_art_serves_the_card_without_waiting() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = Arc::new_cyclic(|me| crate::bot::Bot { me: me.clone(), ..crate::meta::tests::bot(db, lb) });
        let (track, release) = ("e97f805a-ab48-4c52-855e-07049142113d", "e97f805a-ab48-4c52-855e-07049142113f");
        let body = format!(r#"{{"{track}":{{"release":{{"caa_release_mbid":"{release}","caa_id":7}}}}}}"#);
        // Slower than any card would wait: only the warm-up waits for it.
        let server = tokio::spawn(async move {
            reply_after(listener, async { tokio::time::sleep(ART_WAIT + Duration::from_millis(200)).await; Ok(()) }, &body).await
        });
        let mapping = serde_json::json!({"recording_mbid": track});
        bot.warm_art(Kind::Track, "Artist", Some("Track"), None, mapping.clone()).await;
        server.await??;
        let started = std::time::Instant::now();
        let art = bot.art(Kind::Track, "Artist", Some("Track"), None, mapping).await;
        assert!(started.elapsed() < Duration::from_millis(50), "a warmed card waited");
        assert_eq!(art.cover, Some(format!("https://coverartarchive.org/release/{release}/7-1200.jpg")));
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn an_album_card_takes_cover_and_tags_from_listenbrainz_for_its_own_group_only() -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = Arc::new_cyclic(|me| crate::bot::Bot { me: me.clone(), ..crate::meta::tests::bot(db, lb) });
        let (group, release) = ("e97f805a-ab48-4c52-855e-07049142115d", "e97f805a-ab48-4c52-855e-07049142115f");
        let body = format!(
            r#"{{"{group}":{{"release_group":{{"caa_id":9,"caa_release_mbid":"{release}","name":"Dummy"}},"tag":{{"release_group":[{{"tag":"electronic","count":3}},{{"tag":"trip-hop","count":4}}]}}}}}}"#
        );
        let server = tokio::spawn(async move {
            let mut paths = Vec::new();
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().await?;
                let mut request = [0; 2048];
                let n = socket.read(&mut request).await?;
                paths.push(String::from_utf8_lossy(&request[..n]).split_whitespace().nth(1).unwrap_or_default().to_owned());
                let response = format!("HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 10\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                socket.write_all(response.as_bytes()).await?;
            }
            anyhow::Ok(paths)
        });
        let mapping = serde_json::json!({"release_group_mbid": group});
        let art = bot.art(Kind::Album, "LB Only Artist", None, Some("Dummy (Deluxe Edition)"), mapping.clone()).await;
        assert_eq!(art.cover, Some(format!("https://coverartarchive.org/release/{release}/9-1200.jpg")));
        assert_eq!(art.tags.as_deref(), Some("trip-hop · electronic"));
        assert_eq!(art.url, Some(crate::lb::page_url("album", group)));
        // A single the mapping filed under the album it later appeared on: not that album's page, genres or cover.
        bot.chart_cache.fallback_covers.insert("it:lb only artist:sour times".into(), None);
        let album_cover = serde_json::json!({"release_group_mbid": group, "caa_id": 9, "caa_release_mbid": release});
        let single = bot.art(Kind::Album, "LB Only Artist", None, Some("Sour Times"), album_cover).await;
        assert_eq!(single.cover, None, "a single got its album's cover");
        assert_eq!(single.url, Some(crate::lb::search_url("album", "Sour Times")), "a single got its album's page");
        assert_eq!(single.tags, None, "a single got its album's genres");
        let paths = server.await??;
        assert!(paths.iter().all(|p| p.starts_with("/1/metadata/release_group/?release_group_mbids=")), "asked something other than ListenBrainz: {paths:?}");
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn a_typed_album_without_a_group_is_not_cached_over_the_playing_card() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let lb = crate::lb::Lb::with_base("http://127.0.0.1:9", String::new());
        let bot = Arc::new_cyclic(|me| crate::bot::Bot { me: me.clone(), ..crate::meta::tests::bot(db, lb) });
        let itunes = "https://is1-ssl.mzstatic.com/image/thumb/x/600x600bb.jpg";
        bot.chart_cache.fallback_covers.insert("it:typed artist:typed album".into(), Some(itunes.into()));
        let art = bot.art(Kind::Album, "Typed Artist", None, Some("Typed Album"), Value::Null).await;
        assert_eq!(art.cover.as_deref(), Some(itunes));
        let (key, _) = art_keys(Kind::Album, "Typed Artist", "Typed Album", &Value::Null);
        assert!(bot.art_cache.get(&key).is_none(), "a card without the album's group was cached for the playing one too");
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn cards_show_the_spotify_album_played_before_listenbrainz_s_edition() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let lb = crate::lb::Lb::with_base(&format!("http://{}", listener.local_addr()?), String::new());
        let bot = Arc::new_cyclic(|me| crate::bot::Bot { me: me.clone(), ..crate::meta::tests::bot(db, lb) });
        let (track, release) = ("e97f805a-ab48-4c52-855e-07049142116d", "e97f805a-ab48-4c52-855e-07049142116f");
        // LB's track page shows another edition; the player named the box set by its Spotify id.
        let body = format!(r#"{{"{track}":{{"release":{{"caa_release_mbid":"{release}","caa_id":7}}}}}}"#);
        let server = tokio::spawn(async move { crate::bot::tests::reply_after(listener, async { Ok(()) }, &body).await });
        let spotify = "https://i.scdn.co/image/ab67616d00001e02972ac79d249efed1c7b2c8c1";
        bot.chart_cache.fallback_covers.insert("sp:0c2eDi1S58XzaqxwOC1FMZ".into(), Some(spotify.into()));
        let mapping = serde_json::json!({"recording_mbid": track, "spotify_album": "0c2eDi1S58XzaqxwOC1FMZ",
            "caa_release_mbid": release, "caa_id": 7});
        let art = bot.art(Kind::Track, "Played Artist", Some("Played Track"), Some("Played Box Set"), mapping.clone()).await;
        assert_eq!(art.cover.as_deref(), Some(spotify), "the track page's edition won over the album played");
        assert_eq!(art.url, Some(crate::lb::page_url("track", track)));
        // The same track played from another album shows that album, not the cached box set.
        let other = "https://i.scdn.co/image/ab67616d00001e02other";
        bot.chart_cache.fallback_covers.insert("sp:0Tg76MY2wNK4j37iCb6qyH".into(), Some(other.into()));
        let mut from_album = mapping.clone();
        from_album["spotify_album"] = "0Tg76MY2wNK4j37iCb6qyH".into();
        let art = bot.art(Kind::Track, "Played Artist", Some("Played Track"), Some("Played Album"), from_album.clone()).await;
        assert_eq!(art.cover.as_deref(), Some(other), "a track's cover cached for one album showed for another");
        // `/track` sends no album name, only the playing listen's Spotify album.
        let art = bot.art(Kind::Track, "Played Artist", Some("Played Track"), None, mapping.clone()).await;
        assert_eq!(art.cover.as_deref(), Some(spotify));
        let art = bot.art(Kind::Track, "Played Artist", Some("Played Track"), None, from_album).await;
        assert_eq!(art.cover.as_deref(), Some(other), "a /track cover cached for one Spotify album showed for another");
        let album = bot.art(Kind::Album, "Played Artist", None, Some("Played Box Set"), mapping).await;
        assert_eq!(album.cover.as_deref(), Some(spotify), "the album card didn't show the album played");
        assert!(!server.is_finished(), "asked LB for the page's release though the played album's cover was known");
        server.abort();
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn cards_show_the_release_the_player_played_before_spotify_and_the_track_page() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        // No LB server: the played release needs no request, a lookup would fail the card.
        let bot = Arc::new_cyclic(|me| crate::bot::Bot { me: me.clone(), ..crate::meta::tests::bot(db, crate::lb::Lb::with_base("http://127.0.0.1:9", String::new())) });
        let (track, played, other) = ("e97f805a-ab48-4c52-855e-07049142117d", "e97f805a-ab48-4c52-855e-07049142117e", "e97f805a-ab48-4c52-855e-07049142117f");
        bot.chart_cache.fallback_covers.insert("sp:5aB9WbbQ6Pb7FdBcLmDhYz".into(), Some("https://i.scdn.co/image/ab67616d00001e02sp".into()));
        let t = crate::lb::TrackMetadata { release_mbid: Some(played.into()), spotify_album: Some("5aB9WbbQ6Pb7FdBcLmDhYz".into()), ..Default::default() };
        let mapping = crate::bot::Bot::with_spotify(serde_json::json!({"recording_mbid": track, "caa_release_mbid": played, "caa_id": 9}), &t);
        let art = bot.art(Kind::Track, "Played Artist", Some("Played Track"), Some("Played Album"), mapping.clone()).await;
        assert_eq!(art.cover, Some(format!("https://coverartarchive.org/release/{played}/9-1200.jpg")));
        let album = bot.art(Kind::Album, "Played Artist", None, Some("Played Album"), mapping.clone()).await;
        assert_eq!(album.cover, art.cover);
        // Another edition with the same names isn't served the cached one.
        let mut edition = mapping;
        (edition["played_release"], edition["caa_release_mbid"]) = (other.into(), other.into());
        let art = bot.art(Kind::Track, "Played Artist", Some("Played Track"), Some("Played Album"), edition).await;
        assert_eq!(art.cover, Some(format!("https://coverartarchive.org/release/{other}/9-1200.jpg")));
        Ok(())
    }

    #[test]
    fn art_keys_prefer_mbid_for_artists() {
        let mapped = serde_json::json!({"artist_mbids": ["m1"]});
        let (key, name) = art_keys(Kind::Artist, "Eden", "", &mapped);
        assert_eq!(key, (Kind::Artist, "m1".into(), "mbid".into()));
        assert_eq!(name, (Kind::Artist, "eden".into(), String::new()));
        let from_artists = serde_json::json!({"artists": [{"artist_mbid": "m2"}]});
        let (key, _) = art_keys(Kind::Artist, "Eden", "", &from_artists);
        assert_eq!(key, (Kind::Artist, "m2".into(), "mbid".into()));
        let (key, name) = art_keys(Kind::Artist, "Eden", "", &Value::Null);
        assert_eq!(key, name);
        // Albums and tracks don't use the id key.
        let (key, name) = art_keys(Kind::Album, "Eden", "Vertigo", &mapped);
        assert_eq!(key, name);
        // Track cache keys distinguish listens carrying only `spotify_track`.
        let with_track = serde_json::json!({"spotify_track": "4cOdK2wGLETKBW3PvgPWqT"});
        assert_ne!(card_name(Kind::Track, Some("Song"), None, &with_track), card_name(Kind::Track, Some("Song"), None, &Value::Null));
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn track_cover_and_links_fall_back_to_musicbrainz_for_bootleg_played_release() -> Result<()> {
        let url = crate::db::test_database_url();
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let rec = "d9f3b83d-f27a-411f-bae6-46e2f0e7a372";
        let rel = "9aff3b40-bc60-416e-a5a6-317075d5361c";
        let group = "08d42bfb-dc6d-4e67-9b43-1f81e1c412b2";
        let yt = "https://www.youtube.com/watch?v=pdEZSC_oN-Q";
        let mb_body = serde_json::json!({
            "id": rel,
            "status": "Bootleg",
            "cover-art-archive": {"front": true},
            "release-group": {"id": group},
            "media": [{"format": "Digital Media", "track-count": 1}],
            "relations": [{"type": "free streaming", "ended": false, "url": {"resource": yt}}]
        }).to_string();
        let server = tokio::spawn(async move {
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().await?;
                let mut buf = [0u8; 2048];
                let n = socket.read(&mut buf).await?;
                let req = String::from_utf8_lossy(&buf[..n]);
                let body = if req.contains("/ws/2/release/") { mb_body.as_str() } else { "{}" };
                let resp = format!("HTTP/1.1 200 OK\r\nx-ratelimit-remaining: 10\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
                socket.write_all(resp.as_bytes()).await?;
            }
            anyhow::Ok(())
        });
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new())
            .with_mb_base(&format!("http://{addr}/ws/2/"));
        let bot = Arc::new_cyclic(|me| crate::bot::Bot { me: me.clone(), ..crate::meta::tests::bot(db, lb) });
        let mapping = serde_json::json!({"recording_mbid": rec, "played_release": rel});
        let art = bot.art(Kind::Track, "Deniz Simsek", Some("Write This Down"), Some("Write This Down"), mapping).await;
        server.await??;
        assert_eq!(art.cover, Some(format!("https://coverartarchive.org/release/{rel}/front-1200")));
        assert_eq!(art.url, Some(crate::lb::page_url("track", rec)));
        // The same MB release response is already cached on `Lb`, so link lookup needs no second MB request.
        let cached = bot.ingest.lb.mb_release(rel).await?.expect("mb_release cached");
        assert_eq!(
            crate::platforms::extract_recording_links(&cached),
            vec![crate::platforms::TrackLink { platform: crate::platforms::Platform::YouTube, url: yt.into() }]
        );
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn track_lookup_error_is_not_cached() -> Result<()> {
        let url = crate::db::test_database_url();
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
    fn mb_url_derives_musicbrainz_links_only_from_entity_pages() {
        let with = |url: &str| Art { cover: None, tags: None, url: Some(url.into()) };
        assert_eq!(mb_url(Kind::Artist, &with("https://listenbrainz.org/artist/abc-123/")).as_deref(), Some("https://musicbrainz.org/artist/abc-123"));
        assert_eq!(mb_url(Kind::Album, &with("https://listenbrainz.org/album/rg-1/")).as_deref(), Some("https://musicbrainz.org/release-group/rg-1"));
        assert_eq!(mb_url(Kind::Track, &with("https://listenbrainz.org/track/rec-1/")).as_deref(), Some("https://musicbrainz.org/recording/rec-1"));
        assert_eq!(mb_url(Kind::Track, &with("https://listenbrainz.org/search/?search_term=x")), None);
        assert_eq!(mb_url(Kind::Track, &Art::default()), None);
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
        let kept = *cache.iter().next().unwrap().0;
        assert!(cache.get(&999).is_none());
        assert!(cache.get(&kept).is_some());
        let stats = cache.stats();
        assert_eq!(stats["hits"], 1);
        assert_eq!(stats["misses"], 1);
        assert_eq!(stats["hit_rate"], 0.5);
        assert!(stats["weighted_bytes"].as_u64().unwrap() <= 1000);
        assert_eq!(stats["max_capacity"], 1000);
    }
}
