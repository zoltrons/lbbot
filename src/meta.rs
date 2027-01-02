//! MusicBrainz ids, track facts and ListenBrainz popularity for the stats commands. Ids usually come with the
//! listens (`Db::intern`); what's missing is looked up by name the first time a command needs it, and stored.
//! Popularity changes, so it is only cached in memory, for a day like the card images.

use std::{collections::{BTreeMap, HashMap, HashSet}, time::Duration};

use anyhow::Result;
use serde_json::Value;

use crate::{
    bot::{Bot, CachedPopularity},
    db::{Db, Kind, TrackFacts},
    names::{artist_key, uuid},
};

/// Tracks or artists looked up by name per command: LB takes 50 per request.
const LOOKUPS: usize = 200;
/// Tracks whose facts are fetched per command: LB takes 1000 per request.
const FACTS: usize = 5000;

#[derive(Clone, Copy)]
pub(crate) enum TrackField {
    Id,
    RecordingDetails,
}

impl Bot {
    /// Facts of `tracks`, most important first. Looks up at most `LOOKUPS` tracks without an id by name and
    /// fetches facts for at most `FACTS` tracks; the rest stay unknown until a later command.
    pub(crate) async fn track_facts(&self, tracks: &[i32], field: TrackField) -> Result<HashMap<i32, TrackFacts>> {
        let (db, lb) = (self.db(), &self.ingest.lb);
        let mut facts = db.track_facts(tracks).await?;
        let unresolved: Vec<i32> = tracks.iter().copied()
            .filter(|t| facts.get(t).is_some_and(|f| f.mbid.is_none() && f.released.is_none())).collect();
        let mut unknown = Vec::new();
        for ids in unresolved.chunks(250) {
            let names = db.name_parts(Kind::Track, ids).await?;
            for &id in ids {
                if let Some((artist, track)) = names.get(&id)
                    && crate::lb::lookup_release(artist, track, None).is_some()
                {
                    unknown.push((id, artist.clone(), track.clone()));
                    if unknown.len() == LOOKUPS {
                        break;
                    }
                }
            }
            if unknown.len() == LOOKUPS {
                break;
            }
        }
        for chunk in unknown.chunks(50) {
            let ids: Vec<i32> = chunk.iter().map(|(id, ..)| *id).collect();
            let items: Vec<_> = chunk.iter().map(|(_, artist, track)| (artist.as_str(), track.as_str(), None)).collect();
            let found = lb.lookup_many(&items).await?;
            save_found(db, &ids, &found).await?;
            // A valid request with no usable match gets a retry delay, including rejected credits.
            let mut retry = ids;
            retry.sort_unstable();
            db.retry_track_lookups_later(&retry).await?;
        }
        if !unknown.is_empty() {
            let refreshed: Vec<i32> = unknown.iter().map(|(id, ..)| *id).collect();
            facts.extend(db.track_facts(&refreshed).await?);
        }
        if matches!(field, TrackField::Id) {
            return Ok(facts);
        }
        let due = db.due_track_facts(tracks).await?;
        let todo: Vec<(i32, String)> = tracks
            .iter()
            .filter_map(|t| facts.get(t).filter(|_| due.contains(t)).and_then(|f| Some((*t, f.mbid.clone()?))))
            .take(FACTS)
            .collect();
        if todo.is_empty() {
            return Ok(facts);
        }
        let mut updated = Vec::new();
        for chunk in todo.chunks(1000) {
            let mbids: Vec<&str> = chunk.iter().map(|(_, m)| m.as_str()).collect();
            let got = lb.recording_facts(&mbids).await?;
            // A recording LB doesn't return stays unasked-for and is asked again by a later command: LB may not have
            // a new release yet. (A merged recording keeps being asked; it rides along in requests made anyway.)
            let sorted: BTreeMap<i32, crate::lb::RecordingFacts> = chunk.iter()
                .filter_map(|(id, m)| Some((*id, *got.get(m.as_str())?)))
                .collect();
            if !sorted.is_empty() {
                let (ids, rows): (Vec<i32>, Vec<crate::lb::RecordingFacts>) = sorted.into_iter().unzip();
                db.set_track_facts(&ids, &rows).await?;
                updated.extend(ids);
            }
        }
        if !updated.is_empty() {
            facts.extend(db.track_facts(&updated).await?);
        }
        Ok(facts)
    }

    /// Fold resolved aliases together before applying a limit to personal artist rankings.
    pub(crate) async fn ranked_artists(
        &self, counts: Vec<(i32, i64)>, limit: usize,
    ) -> Result<(Vec<(i32, i64)>, HashMap<i32, String>)> {
        let ids: Vec<_> = counts.iter().map(|&(id, _)| id).collect();
        let mut mbids = self.db().artist_mbids(&ids).await?;
        let mut ranked = merge_ranked_artists(&counts, &mbids);
        let shortlist: Vec<i32> = ranked.iter()
            .take(limit.max(LOOKUPS))
            .map(|&(id, _)| id)
            .filter(|id| !mbids.contains_key(id))
            .collect();
        if !shortlist.is_empty() {
            mbids.extend(self.artist_mbids(&shortlist).await?);
            ranked = merge_ranked_artists(&counts, &mbids);
        }
        ranked.truncate(limit);
        let mbids = ranked.iter().filter_map(|&(id, _)| Some((id, mbids.get(&id)?.clone()))).collect();
        Ok((ranked, mbids))
    }

    /// MusicBrainz ids of `artists`. Up to `LOOKUPS` artists without one are looked up by their most played track;
    /// the ones found are stored. Artists LB can't match are left out (and tried again next time).
    pub(crate) async fn artist_mbids(&self, artists: &[i32]) -> Result<HashMap<i32, String>> {
        let (db, lb) = (self.db(), &self.ingest.lb);
        let mut known = db.artist_mbids(artists).await?;
        let missing: Vec<i32> = artists.iter().copied().filter(|a| !known.contains_key(a)).collect();
        if missing.is_empty() {
            return Ok(known);
        }
        let mut candidates = Vec::new();
        for chunk in missing.chunks(250) {
            let top = db.artist_lookup_tracks(chunk).await?;
            if top.is_empty() {
                continue;
            }
            let names = db.name_parts(Kind::Track, &top.values().copied().collect::<Vec<_>>()).await?;
            for &artist_id in chunk {
                if let Some(&track_id) = top.get(&artist_id)
                    && let Some((artist, track)) = names.get(&track_id)
                    && crate::lb::lookup_release(artist, track, None).is_some()
                {
                    candidates.push((artist_id, track_id, artist.clone(), track.clone()));
                    if candidates.len() == LOOKUPS {
                        break;
                    }
                }
            }
            if candidates.len() == LOOKUPS {
                break;
            }
        }
        if candidates.is_empty() {
            return Ok(known);
        }
        for chunk in candidates.chunks(50) {
            let tracks: Vec<i32> = chunk.iter().map(|&(_, track, ..)| track).collect();
            let items: Vec<_> = chunk.iter().map(|(_, _, artist, track)| (artist.as_str(), track.as_str(), None)).collect();
            let found = lb.lookup_many(&items).await?;
            save_found(db, &tracks, &found).await?;
            // Only names that still have no artist ID receive a retry delay.
            let mut retry: Vec<i32> = chunk.iter().map(|&(artist, ..)| artist).collect();
            retry.sort_unstable();
            db.retry_artist_lookups_later(&retry).await?;
        }
        // What the database kept: an id stored meanwhile (by a listen) wins over this lookup's.
        let looked_up: Vec<i32> = candidates.iter().map(|&(artist, ..)| artist).collect();
        known.extend(db.artist_mbids(&looked_up).await?);
        Ok(known)
    }

    /// The mapping an artist card finds its artist by: the listen's own, else an already-identified unambiguous
    /// `(artist, track)` in the database, else a lookup by the playing track (the first id is the main artist,
    /// "A feat. B" → A), else the id stored for the name. Namesakes share a stored id, so an unseen or ambiguous
    /// playing track still goes to ListenBrainz first; the stored id saves a name search for a typed name.
    pub(crate) async fn card_artist_mapping(&self, artist: &str, track: Option<&str>, album: Option<&str>, mut mapping: Value) -> Value {
        if mapping["artist_mbids"].get(0).is_none()
            && let Some(id) = uuid(&mapping["artists"][0]["artist_mbid"])
        {
            mapping["artist_mbids"] = serde_json::json!([id]);
        }
        if mapping["artist_mbids"].get(0).is_none()
            && let Some(t) = track
        {
            if let Ok(Some(m)) = self.db().artist_mbid_for_track(artist, t).await {
                mapping["artist_mbids"] = serde_json::json!([m]);
            } else {
                match self.ingest.lb.lookup(artist, t, album).await {
                    Ok(m) => mapping = m,
                    Err(e) => tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "artist lookup failed"),
                }
            }
        }
        if mapping["artist_mbids"].get(0).is_none()
            && let Some(m) = self.stored_artist_mbid(artist).await
        {
            mapping["artist_mbids"] = serde_json::json!([m]);
        }
        mapping
    }

    /// The stored id of an artist, by name as typed or played. `None` when there is none (or the database fails:
    /// callers fall back to searching by name).
    pub(crate) async fn stored_artist_mbid(&self, artist: &str) -> Option<String> {
        let (id, _) = self.db().find(Kind::Artist, artist, None).await.ok()??;
        self.db().artist_mbids(&[id]).await.ok()?.remove(&id)
    }

    /// The stored recording id of a track, by names as typed or played.
    pub(crate) async fn stored_track_mbid(&self, artist: &str, track: &str) -> Option<String> {
        let (id, _) = self.db().find(Kind::Track, artist, Some(track)).await.ok()??;
        self.db().track_facts(&[id]).await.ok()?.remove(&id)?.mbid
    }

    /// LB-wide (listeners, listens) of artists or recordings (`entity`: "artist", "recording") by id. Ids LB has
    /// no stats for yet are left out; that is cached too.
    pub(crate) async fn popularity(&self, entity: &'static str, mbids: &[&str]) -> Result<HashMap<String, (i64, i64)>> {
        self.popularity_with_minimum(entity, mbids, &HashMap::new()).await.map(|(counts, _)| counts)
    }

    pub(crate) async fn popularity_with_minimum(
        &self, entity: &'static str, mbids: &[&str], minimum: &HashMap<&str, i64>,
    ) -> Result<(HashMap<String, (i64, i64)>, bool)> {
        const MISMATCH_RECHECK_DELAY: Duration = Duration::from_secs(60);
        let mut out = HashMap::new();
        let mut missing = Vec::new();
        let mut rechecks = HashSet::new();
        {
            let cache = &self.popularity_cache;
            for &id in mbids {
                let key = (entity, id.to_owned());
                let minimum = minimum.get(id).copied().unwrap_or(0);
                if let Some((at, entry)) = cache.get(&key) {
                    let within_recheck_delay = at.elapsed() < MISMATCH_RECHECK_DELAY;
                    match entry.counts {
                        Some(counts) if counts.1 >= minimum || (entry.checked_below_minimum && within_recheck_delay) => {
                            out.insert(key.1, counts);
                            continue;
                        }
                        None if minimum <= 0 || within_recheck_delay => continue,
                        _ => {}
                    }
                    rechecks.insert(id);
                }
                missing.push(id);
            }
        }
        missing.sort_unstable();
        missing.dedup();
        let mut incomplete = false;
        for chunk in missing.chunks(1000) {
            let got = match self.ingest.lb.popularity(entity, chunk).await {
                Ok(counts) => counts,
                Err(error) if chunk.iter().all(|id| rechecks.contains(id))
                    || out.iter().any(|(id, &(_, plays))| minimum.get(id.as_str()).is_some_and(|&min| plays >= min)) =>
                {
                    tracing::warn!(error = %crate::bot::redacted(error.as_ref()), "popularity refresh failed");
                    incomplete = true;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let now = std::time::Instant::now();
            for &id in chunk {
                let counts = got.get(id).copied();
                let checked_below_minimum = counts.is_some_and(|(_, plays)| plays < minimum.get(id).copied().unwrap_or(0));
                self.popularity_cache.insert((entity, id.to_owned()), (now, CachedPopularity { counts, checked_below_minimum }));
                if let Some(counts) = counts {
                    out.insert(id.to_owned(), counts);
                }
            }
        }
        Ok((out, incomplete))
    }
}

/// The release to show for an album heard on a streaming service: an official digital release with a front cover,
/// worldwide before a single country's, then the earliest. `None` when the group has no digital release with art.
pub(crate) fn digital_release(releases: &[Value]) -> Option<&str> {
    let digital = |r: &Value| {
        r["media"].as_array().is_some_and(|m| !m.is_empty() && m.iter().all(|m| m["format"].as_str() == Some("Digital Media")))
    };
    releases.iter()
        .filter(|r| digital(r) && r["cover-art-archive"]["front"].as_bool() == Some(true))
        .min_by_key(|r| (r["status"].as_str() != Some("Official"), r["country"].as_str() != Some("XW"), r["date"].as_str().filter(|d| !d.is_empty()).unwrap_or("9999")))
        .and_then(|r| r["id"].as_str())
}

impl Bot {
    /// The album's digital release, chosen once and kept for everyone (see migration 0014): the release the player
    /// named, else the one MusicBrainz links to its Spotify album, else the release group's digital release.
    /// A lookup takes a few MusicBrainz requests at one a second, so it runs on its own and this returns what is
    /// known now, and whether a lookup just started; a miss is looked up again after a day.
    pub(crate) async fn album_release(&self, album: i32) -> (Option<String>, bool) {
        let known = self.db().album_release(album).await.inspect_err(|e| tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release read failed"));
        if let Ok(Some(release)) = known {
            return (Some(release), false);
        }
        let claim = self.db().claim_album_release(album).await.inspect_err(|e| tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release claim failed"));
        if let Ok(Some(hints)) = claim {
            let ingest = self.ingest.clone();
            tokio::spawn(async move {
                match find_album_release(&ingest.lb, &hints).await {
                    Ok(Some(release)) => {
                        if let Err(e) = ingest.db.set_album_release(album, &release).await {
                            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release write failed");
                        }
                    }
                    Ok(None) => {}
                    Err(e) => {
                        tracing::debug!(error = %crate::bot::redacted(e.as_ref()), "album release lookup failed");
                        if let Err(e) = ingest.db.release_album_claim(album).await {
                            tracing::warn!(error = %crate::bot::redacted(e.as_ref()), "album release claim reset failed");
                        }
                    }
                }
            });
            return (None, true);
        }
        (None, false)
    }
}

pub(crate) async fn find_album_release(lb: &crate::lb::Lb, hints: &crate::db::AlbumRelease) -> Result<Option<String>> {
    // A named release without cover art still names its release group, whose digital releases may have one.
    let mut group = hints.group_mbid.clone();
    let mut candidates: Vec<String> = hints.release_hint.iter().cloned().collect();
    if let Some(album) = &hints.spotify_album
        && let Some(url) = lb.mb_spotify_releases(album).await?
    {
        let linked = url["relations"].as_array().into_iter().flatten().filter_map(|r| r["release"]["id"].as_str());
        candidates.extend(linked.map(str::to_owned));
    }
    for id in candidates {
        let Some(release) = lb.mb_release(&id).await? else { continue };
        // A Spotify link or a player's tag can name a release of another album with the same title.
        let in_group = hints.group_mbid.as_deref()
            .is_none_or(|g| release["release-group"]["id"].as_str().is_some_and(|id| id.eq_ignore_ascii_case(g)));
        if in_group && release["cover-art-archive"]["front"].as_bool() == Some(true) {
            return Ok(Some(id));
        }
        group = group.or_else(|| release["release-group"]["id"].as_str().map(str::to_owned));
    }
    let Some(group) = &group else { return Ok(None) };
    let body = lb.mb_group_releases(group).await?;
    Ok(digital_release(body["releases"].as_array().map_or(&[], Vec::as_slice)).map(str::to_owned))
}

fn merge_ranked_artists(counts: &[(i32, i64)], mbids: &HashMap<i32, String>) -> Vec<(i32, i64)> {
    let mut merged = HashMap::<&str, (i32, i64)>::new();
    let mut ranked = Vec::new();
    for &(id, count) in counts {
        if let Some(mbid) = mbids.get(&id) {
            merged.entry(mbid.as_str()).and_modify(|(_, total)| *total += count).or_insert((id, count));
        } else {
            ranked.push((id, count));
        }
    }
    ranked.extend(merged.into_values());
    ranked.sort_unstable_by_key(|&(id, count)| (std::cmp::Reverse(count), id));
    ranked
}

/// A name match must agree with the primary artist when that identity is known.
pub(crate) fn matches_artist(mapping: &Value, expected: Option<&str>) -> bool {
    expected.is_none_or(|id| mapping["artist_mbids"][0].as_str().is_some_and(|found| found.eq_ignore_ascii_case(id)))
}

/// Stores what a name lookup found for `tracks` (`found` in the same order, from `Lb::lookup_many`): each
/// track's recording id and its artist's id, where they have none yet. Every lookup in the bot comes through
/// here, so the stats, charts and cards share what any of them found.
pub(crate) async fn save_found(db: &Db, tracks: &[i32], found: &[Value]) -> Result<()> {
    let artists = db.track_artists(tracks).await?;
    let ids: Vec<_> = artists.values().copied().collect();
    let (names, known) = tokio::try_join!(db.names(Kind::Artist, &ids), db.artist_mbids(&ids))?;
    let mut track_mbids: BTreeMap<i32, String> = Default::default();
    let mut artist_mbids: BTreeMap<i32, String> = Default::default();
    for (t, r) in tracks.iter().zip(found) {
        let expected = artists.get(t).and_then(|artist| known.get(artist)).map(String::as_str);
        if !matches_artist(r, expected) { continue; }
        if let Some(m) = uuid(&r["recording_mbid"]) {
            track_mbids.entry(*t).or_insert(m);
        }
        // An entry named like a whole shared credit ("A & B" from a player without a mapping) is no single
        // artist, so it gets no artist id; the first artist's would lend it A's popularity.
        let credit = artist_key(r["artist_credit_name"].as_str().unwrap_or_default()).to_lowercase();
        let shared = |a: &i32| r["artist_mbids"].as_array().is_some_and(|m| m.len() > 1) && names.get(a).is_some_and(|n| n.to_lowercase() == credit);
        if let (Some(a), Some(m)) = (artists.get(t), uuid(&r["artist_mbids"][0]))
            && !shared(a)
        {
            artist_mbids.entry(*a).or_insert(m);
        }
    }
    if !track_mbids.is_empty() {
        let (ids, mbids): (Vec<i32>, Vec<&str>) = track_mbids.iter().map(|(id, m)| (*id, m.as_str())).unzip();
        db.set_track_mbids(&ids, &mbids).await?;
    }
    if !artist_mbids.is_empty() {
        let (ids, mbids): (Vec<i32>, Vec<&str>) = artist_mbids.iter().map(|(id, m)| (*id, m.as_str())).unzip();
        db.set_artist_mbids(&ids, &mbids).await?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use twilight_model::id::Id;

    #[tokio::test]
    async fn find_album_release_handles_bootleg_cover_and_caches_mb_release() -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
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
        // Server accepts only ONE connection: proves the second `mb_release` call hits the in-memory cache.
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut buf = [0u8; 2048];
            let n = socket.read(&mut buf).await?;
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let resp = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{mb_body}", mb_body.len());
            socket.write_all(resp.as_bytes()).await?;
            anyhow::Ok(req)
        });
        let lb = crate::lb::Lb::with_base("http://127.0.0.1:9", String::new())
            .with_mb_base(&format!("http://{addr}/ws/2/"));
        let hints = crate::db::AlbumRelease { group_mbid: Some(group.into()), release_hint: Some(rel.into()), spotify_album: None };
        let found = super::find_album_release(&lb, &hints).await?;
        let req = server.await??;
        assert!(req.contains("url-rels"), "expected url-rels in request: {req}");
        assert_eq!(found.as_deref(), Some(rel));
        let cached = lb.mb_release(&rel.to_uppercase()).await?.expect("cached mb release json");
        assert!(crate::platforms::is_single_track_release(&cached));
        assert_eq!(
            crate::platforms::extract_recording_links(&cached),
            vec![crate::platforms::TrackLink { platform: crate::platforms::Platform::YouTube, url: yt.into() }]
        );
        Ok(())
    }

    /// Hits the real MusicBrainz: `cargo test -- --ignored live_album_release --nocapture`
    #[tokio::test]
    #[ignore]
    async fn live_album_release() -> anyhow::Result<()> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let lb = crate::lb::Lb::new(String::new());
        let hints = |group: Option<&str>, spotify: Option<&str>| crate::db::AlbumRelease {
            group_mbid: group.map(Into::into), release_hint: None, spotify_album: spotify.map(Into::into),
        };
        // Section.80: the worldwide digital edition.
        let section = super::find_album_release(&lb, &hints(Some("ceccd668-a928-4041-a3c3-99a5ce880de9"), None)).await?;
        println!("Section.80 → {section:?}");
        assert_eq!(section.as_deref(), Some("16687dd5-e875-4db5-9423-30fd80363c7e"));
        // lovely (Billie Eilish & Khalid): MusicBrainz links the Spotify album to its release.
        let lovely = super::find_album_release(&lb, &hints(None, Some("2sBB17RXTamvj7Ncps15AK"))).await?;
        println!("lovely → {lovely:?}");
        assert!(lovely.is_some());
        // Flower in a Hurricane: too new for LB's metadata, found on MusicBrainz from the Spotify album alone.
        let flower = super::find_album_release(&lb, &hints(None, Some("1V8Qu6CwkBfYucnCWxynq8"))).await?;
        assert_eq!(flower.as_deref(), Some("1a37fb3d-abe6-4ebd-ac5f-0131cd6ed430"));
        Ok(())
    }

    #[test]
    fn digital_release_prefers_official_worldwide_digital_with_art() {
        let r = |id: &str, formats: &[&str], front: bool, country: &str, date: &str| serde_json::json!({"id": id, "status": "Official",
            "country": country, "date": date, "cover-art-archive": {"front": front},
            "media": formats.iter().map(|f| serde_json::json!({"format": f})).collect::<Vec<_>>()});
        // Section.80: CD and digital editions, the digital ones worldwide and in the US.
        let releases = [r("cd", &["CD"], true, "US", "2011-07-02"), r("us", &["Digital Media"], true, "US", "2011-07-02"),
            r("xw", &["Digital Media"], true, "XW", "2011-07-02"), r("bare", &["Digital Media"], false, "XW", "2010")];
        assert_eq!(super::digital_release(&releases), Some("xw"));
        assert_eq!(super::digital_release(&releases[..2]), Some("us"));
        assert_eq!(super::digital_release(&[r("mixed", &["CD", "Digital Media"], true, "XW", "2011")]), None);
        assert_eq!(super::digital_release(&[r("old", &["Digital Media"], true, "US", "2009"), r("new", &["Digital Media"], true, "US", "2012")]), Some("old"));
    }

    use super::*;
    #[cfg(feature = "db-tests")]
    use crate::lb::{Listen, TrackMetadata};

    #[test]
    fn artist_identity_validation_requires_a_matching_primary_credit() {
        let id = "5da64f24-f9a1-4800-aaee-000000000212";
        assert!(matches_artist(&Value::Null, None));
        assert!(!matches_artist(&Value::Null, Some(id)));
        assert!(!matches_artist(&serde_json::json!({"artist_mbids": ["5da64f24-f9a1-4800-aaee-000000000211", id]}), Some(id)));
        assert!(matches_artist(&serde_json::json!({"artist_mbids": [id.to_ascii_uppercase()]}), Some(id)));
    }

    #[cfg(feature = "db-tests")]
    fn leak(s: String) -> &'static str {
        Box::leak(s.into_boxed_str())
    }

    pub(crate) fn bot(db: crate::db::Db, lb: crate::lb::Lb) -> Bot {
        // The Discord client needs it; a test run on its own has no other test to install it first.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        Bot {
            me: std::sync::Weak::new(),
            http: Arc::new(twilight_http::Client::new(String::new())),
            app_id: Id::new(1),
            ingest: crate::ingest::Ingest::new(db, lb),
            prefixes: Default::default(),
            guild_names: Default::default(),
            art_cache: Default::default(),
            links_cache: Default::default(),
            np_overflow_cache: Default::default(),
            platform_emojis: Default::default(),
            popularity_cache: Default::default(),
            server_top_cache: crate::art::TtlCache::with_ttl(64, std::time::Duration::from_secs(60)),
            chart_uses: Default::default(),
            featured: Default::default(),
            owner: None,
            suggest_cache: Default::default(),
            members: Default::default(),
            chart_cache: Default::default(),
            chart_slots: tokio::sync::Semaphore::new(2),
            chart_slot_waits: Default::default(),
            roster_gate: Default::default(),
            index_notifications: Default::default(),
            slash_ids: Default::default(),
        }
    }

    /// Two artists can share a name (and so a stored id). A card for a playing track finds its artist by that
    /// track first; the id stored for the name is for a typed name, or when the track doesn't match.
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn card_prefers_the_playing_track_over_the_name() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let artist = format!("Namesake {}", std::process::id());
        let (stored, playing) = ("8f6bd1e4-fbe1-4f50-aa9b-94c450ec0f11", "5082a11f-7203-4ff3-ae04-2a0150d3bbb6");
        let mut first = Listen { listened_at: 1.0, recording_msid: None, track_metadata: TrackMetadata { artist_name: artist.clone(), track_name: "Theirs".into(), ..Default::default() } };
        first.track_metadata.artist_mbid = Some(stored.into());
        db.intern(&[first]).await?;
        let lookup = leak(format!(r#"{{"artist_credit_name": "{artist}", "artist_mbids": ["{playing}"], "recording_mbid": "e97f805a-ab48-4c52-855e-07049142113d"}}"#));
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(vec![(200, 10, lookup)].into_boxed_slice())).await;
        let bot = bot(db, crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));

        let by_track = bot.card_artist_mapping(&artist, Some("Ours"), None, Value::Null).await;
        assert_eq!(by_track["artist_mbids"][0], playing, "the playing track tells which of the two it is");
        let by_name = bot.card_artist_mapping(&artist, None, None, Value::Null).await;
        assert_eq!(by_name["artist_mbids"][0], stored, "a typed name uses the stored id, with no request");
        // An already-identified unambiguous (artist, track) skips the LB lookup too.
        let known_artist = format!("Known Artist {}", std::process::id());
        let known_rec = "e97f805a-ab48-4c52-855e-07049142113e";
        let known_listen = Listen {
            listened_at: 2.0,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: known_artist.clone(),
                track_name: "Known Song".into(),
                artist_mbid: Some(stored.into()),
                artist_mbid_mapped: true,
                recording_mbid: Some(known_rec.into()),
                recording_mbid_mapped: true,
                ..Default::default()
            },
        };
        bot.db().intern(&[known_listen]).await?;
        let from_db = bot.card_artist_mapping(&known_artist, Some("Known Song"), None, Value::Null).await;
        assert_eq!(from_db["artist_mbids"][0], stored, "identified unambiguous track reuses DB without LB lookup");
        // Multiple recordings (e.g. album + remaster) by the same unambiguous artist still skip the LB lookup.
        let remaster = Listen {
            listened_at: 2.5,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: known_artist.clone(),
                track_name: "Known Song".into(),
                artist_mbid: Some(stored.into()),
                artist_mbid_mapped: true,
                recording_mbid: Some("e97f805a-ab48-4c52-855e-07049142113f".into()),
                recording_mbid_mapped: true,
                ..Default::default()
            },
        };
        bot.db().intern(&[remaster]).await?;
        let from_multi_rec = bot.card_artist_mapping(&known_artist, Some("Known Song"), None, Value::Null).await;
        assert_eq!(from_multi_rec["artist_mbids"][0], stored, "multi-recording track of one artist still reuses DB");
        // A mapping with `artists[0].artist_mbid` alone also avoids any lookup.
        let from_artists = bot.card_artist_mapping(
            &known_artist,
            Some("Unseen Song"),
            None,
            serde_json::json!({"artists": [{"artist_credit_name": known_artist, "artist_mbid": playing}]}),
        ).await;
        assert_eq!(from_artists["artist_mbids"][0], playing);
        // Once an artist name becomes ambiguous in the DB, even a previously seen track goes to LB to disambiguate.
        let other = Listen {
            listened_at: 3.0,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: known_artist.clone(),
                track_name: "Other Song".into(),
                artist_mbid: Some(playing.into()),
                artist_mbid_mapped: true,
                ..Default::default()
            },
        };
        bot.db().intern(&[other]).await?;
        assert_eq!(bot.db().artist_mbid_for_track(&known_artist, "Known Song").await?, None);
        assert_eq!(server.await?.len(), 1);
        Ok(())
    }

    /// Needs Postgres. The first call looks names up and fetches facts once; after that everything comes from the
    /// database or the cache, with no requests.
    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn invalid_artist_lookup_names_do_not_consume_the_budget() -> Result<()> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let user = db.upsert_user(408, "artist-lookup-budget", "token").await?;
        let prefix = format!("Artist Lookup {}", std::process::id());
        let listens: Vec<_> = (0..202).map(|i| Listen {
            listened_at: 100.0,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: format!("{prefix} {i}"),
                track_name: if i < 200 { "x".repeat(250) } else { "Song".into() },
                ..Default::default()
            },
        }).collect();
        let mut entries = db.intern(&listens).await?;
        let by_track = db.track_artists(&entries.iter().map(|e| e.track).collect::<Vec<_>>()).await?;
        let artists: Vec<_> = entries.iter().map(|e| by_track[&e.track]).collect();
        let mut long = listens[201].clone();
        long.track_metadata.track_name = "x".repeat(250);
        let popular = db.intern(&[long]).await?[0];
        entries.extend([popular; 2]);
        db.store(user, entries, true).await?;
        let mbid = "ba3c03a1-3afd-4020-8b7c-1ed9de733e76";
        let response = leak(format!(r#"[{{"index":0,"artist_credit_name":"Wrong Artist","artist_mbids":["{mbid}"],"recording_mbid":"d08a3fd4-93c4-49fc-b3ac-827c543124c0"}},{{"index":1,"artist_credit_name":"{prefix} 201","artist_mbids":["{mbid}"],"recording_mbid":"d08a3fd4-93c4-49fc-b3ac-827c543124c0"}}]"#));
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([(200, 20, response)]))).await;
        let bot = bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        for _ in 0..2 {
            let ids = bot.artist_mbids(&artists).await?;
            assert_eq!(ids.get(&artists[201]).map(String::as_str), Some(mbid));
            assert!(!ids.contains_key(&artists[200]));
        }
        assert_eq!(server.await?.len(), 1);
        db.delete_user(user).await?;
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn long_names_and_rejected_matches_do_not_starve_valid_tracks() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let artist = format!("Lookup budget {}", std::process::id());
        let candidates: Vec<_> = (0..202).map(|i| Listen {
            listened_at: 1.0,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: artist.clone(),
                track_name: if i < 200 { format!("{}{i}", "x".repeat(250)) } else { format!("Track {i}") },
                ..Default::default()
            },
        }).collect();
        let rows = db.intern(&candidates).await?;
        let tracks: Vec<_> = rows.iter().map(|e| e.track).collect();
        let rec = "246b0907-6058-4adf-9ca7-cd4f5d068345";
        let response = leak(format!(r#"[{{"index":0,"artist_credit_name":"Another Artist","recording_mbid":"{rec}"}},{{"index":1,"artist_credit_name":"{artist}","recording_mbid":"{rec}"}}]"#));
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([(200, 20, response)]))).await;
        let bot = bot(db, crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        for _ in 0..2 {
            let facts = bot.track_facts(&tracks, TrackField::Id).await?;
            assert_eq!(facts[&tracks[201]].mbid.as_deref(), Some(rec));
            assert_eq!(facts[&tracks[200]].mbid, None);
        }
        assert_eq!(server.await?.len(), 1);
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn rejected_artist_ids_leave_room_for_later_tracks() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let artist = format!("Rejected IDs {}", std::process::id());
        let expected = "5da64f24-f9a1-4800-aaee-000000000312";
        let wrong = "5da64f24-f9a1-4800-aaee-000000000311";
        let recording = "5da64f24-f9a1-4800-aaee-000000000313";
        let listens: Vec<_> = (0..201).map(|i| Listen {
            listened_at: 1.0, recording_msid: None,
            track_metadata: TrackMetadata { artist_name: artist.clone(), track_name: format!("Track {i}"),
                artist_mbid: Some(expected.into()), ..Default::default() },
        }).collect();
        let tracks: Vec<_> = db.intern(&listens).await?.iter().map(|e| e.track).collect();
        let rejected = leak(serde_json::to_string(&(0..50).map(|index| serde_json::json!({
            "index": index, "artist_credit_name": artist, "artist_mbids": [wrong], "recording_mbid": recording
        })).collect::<Vec<_>>())?);
        let accepted = leak(serde_json::json!([{"index": 0, "artist_credit_name": artist,
            "artist_mbids": [expected], "recording_mbid": recording}]).to_string());
        let mut responses = vec![(200, 100, rejected); 4];
        responses.push((200, 100, accepted));
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(responses.into_boxed_slice())).await;
        let bot = bot(db.clone(), crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        let facts = bot.track_facts(&tracks, TrackField::Id).await?;
        assert!(facts.values().all(|f| f.mbid.is_none()));
        let delayed: i64 = sqlx::query_scalar("SELECT count(*) FROM tracks WHERE id = ANY($1) AND lookup_retry_after > now()")
            .bind(&tracks[..200]).fetch_one(&db.0).await?;
        assert_eq!(delayed, 200, "rejected artist IDs must receive the existing retry delay");
        let facts = bot.track_facts(&tracks, TrackField::Id).await?;
        assert_eq!(facts[&tracks[200]].mbid.as_deref(), Some(recording));
        assert!(facts.iter().filter(|(id, _)| **id != tracks[200]).all(|(_, f)| f.mbid.is_none()));
        assert_eq!(server.await?.len(), 5);
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn looks_up_once_then_reads_what_it_stored() -> Result<()> {
        let url = crate::db::test_database_url();
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        // A new name on every run: the name tables keep what earlier runs stored.
        let artist = format!("Lookup {}", std::process::id());
        let listen = |track: &str| Listen {
            listened_at: 1.0,
            recording_msid: None,
            track_metadata: TrackMetadata {
                artist_name: artist.clone(), track_name: track.into(), length_ms: (track == "Found").then_some(120_000),
                ..Default::default()
            },
        };
        let entries = db.intern(&[listen("Found"), listen("Missing"), listen("Unknown to LB")]).await?;
        let (found, missing, new) = (entries[0].track, entries[1].track, entries[2].track);
        let (artist_mbid, rec) = ("8f6bd1e4-fbe1-4f50-aa9b-94c450ec0f11", "e97f805a-ab48-4c52-855e-07049142113d");
        let new_rec = "13dd61c7-0000-4000-8000-000000000002";
        let responses = vec![
            // LB matches the first and third track; it has no facts yet for the third.
            (200, 10, leak(format!(
                r#"[{{"index": 0, "artist_credit_name": "{artist}", "artist_mbids": ["{artist_mbid}"], "recording_mbid": "{rec}"}},
                    {{"index": 1}},
                    {{"index": 2, "artist_credit_name": "{artist}", "artist_mbids": ["{artist_mbid}"], "recording_mbid": "{new_rec}"}}]"#
            ))),
            (200, 10, leak(format!(r#"{{"{rec}": {{"recording": {{"length": 238000, "first_release_date": "1994-08-22"}}, "release": {{}}}}}}"#))),
            (200, 10, leak(format!(r#"[{{"recording_mbid": "{rec}", "total_listen_count": 1000, "total_user_count": 10}}]"#))),
        ];
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(responses.into_boxed_slice())).await;
        let lb = crate::lb::Lb::with_base(&format!("http://{addr}"), String::new());
        let bot = bot(db, lb);

        let ids = bot.track_facts(&[found, missing, new], TrackField::Id).await?;
        assert_eq!(ids[&found].length_ms, Some(120_000));
        assert_eq!(ids[&found].released, None);
        let mut facts = bot.track_facts(&[found, missing, new], TrackField::RecordingDetails).await?;
        assert_eq!(facts[&found], TrackFacts { mbid: Some(rec.into()), length_ms: Some(238_000), released: Some(19_940_822) });
        assert_eq!(facts[&missing], TrackFacts { mbid: None, length_ms: None, released: Some(0) }, "temporarily cached as unmatched");
        assert_eq!(facts.remove(&new), Some(TrackFacts { mbid: Some(new_rec.into()), length_ms: None, released: None }), "left to ask again");
        let artist_id = bot.db().track_artists(&[found]).await?[&found];
        assert_eq!(bot.artist_mbids(&[artist_id]).await?[&artist_id], artist_mbid, "stored by the track lookup");
        assert_eq!(bot.popularity("recording", &[rec]).await?[rec], (10, 1000));
        // A fourth request would find the fake server gone and fail.
        assert_eq!(bot.track_facts(&[found, missing], TrackField::RecordingDetails).await?, facts);
        assert_eq!(bot.popularity("recording", &[rec]).await?[rec], (10, 1000));
        assert_eq!(server.await?.len(), 3);

        // Cards and genres read the stored ids by name; a chart's lookup stores what it found.
        assert_eq!(bot.stored_artist_mbid(&artist.to_uppercase()).await.as_deref(), Some(artist_mbid));
        assert_eq!(bot.stored_track_mbid(&artist, "found").await.as_deref(), Some(rec));
        assert_eq!(bot.stored_track_mbid(&artist, "Missing").await, None);
        let chart_found = "13dd61c7-0000-4000-8000-000000000003";
        save_found(bot.db(), &[missing, new], &[serde_json::json!({"recording_mbid": chart_found, "artist_mbids": [artist_mbid]}), serde_json::Value::Null]).await?;
        assert_eq!(bot.stored_track_mbid(&artist, "Missing").await.as_deref(), Some(chart_found));
        assert_eq!(bot.stored_track_mbid(&artist, "Unknown to LB").await.as_deref(), Some(new_rec), "a miss changes nothing");

        // An entry named like a whole shared credit gets the recording id, but not the first artist's id.
        let combined = format!("{artist} & Someone");
        let duet = bot.db().intern(&[Listen { listened_at: 1.0, recording_msid: None, track_metadata: TrackMetadata { artist_name: combined.clone(), track_name: "Duet".into(), ..Default::default() } }]).await?[0].track;
        let duet_rec = "13dd61c7-0000-4000-8000-000000000004";
        let shared = serde_json::json!({"artist_credit_name": combined, "artist_mbids": [artist_mbid, "5082a11f-7203-4ff3-ae04-2a0150d3bbb6"], "recording_mbid": duet_rec});
        save_found(bot.db(), &[duet], &[shared]).await?;
        assert_eq!(bot.stored_track_mbid(&combined, "Duet").await.as_deref(), Some(duet_rec));
        assert_eq!(bot.stored_artist_mbid(&combined).await, None);
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn popularity_refresh_propagates_error_when_chunk_has_uncached_ids() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let (recheck_id, fresh_id) = ("11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222");
        let (addr, server) = crate::lb::tests::fake_lb(Box::leak(Box::new([
            (200, 20, leak(format!(r#"[{{"recording_mbid":"{recheck_id}","total_listen_count":1,"total_user_count":1}}]"#))),
            (404, 20, "{}"),
        ]))).await;
        let bot = bot(db, crate::lb::Lb::with_base(&format!("http://{addr}"), String::new()));
        // Prime cache below minimum (minimum 5 > 1), then let the chunk re-check alongside an uncached id.
        let min = HashMap::from([(recheck_id, 5)]);
        bot.popularity_with_minimum("recording", &[recheck_id], &min).await?;
        let key = ("recording", recheck_id.to_owned());
        let (at, entry) = bot.popularity_cache.get(&key).unwrap();
        bot.popularity_cache.insert(key, (at - Duration::from_secs(120), entry));
        let result = bot.popularity_with_minimum("recording", &[recheck_id, fresh_id], &min).await;
        server.abort();
        assert!(result.is_err());
        Ok(())
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn save_found_deduplicates_shared_artists() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let artist = format!("DedupeArtist {}", std::process::id());
        let entries = db.intern(&[
            Listen { listened_at: 1.0, recording_msid: None, track_metadata: TrackMetadata { artist_name: artist.clone(), track_name: "One".into(), ..Default::default() } },
            Listen { listened_at: 2.0, recording_msid: None, track_metadata: TrackMetadata { artist_name: artist.clone(), track_name: "Two".into(), ..Default::default() } },
        ]).await?;
        let artist_mbid = "33333333-3333-4333-8333-333333333333";
        let r1 = "44444444-4444-4444-8444-444444444441";
        let r2 = "44444444-4444-4444-8444-444444444442";
        let found = vec![
            serde_json::json!({"artist_credit_name": artist, "artist_mbids": [artist_mbid], "recording_mbid": r1}),
            serde_json::json!({"artist_credit_name": artist, "artist_mbids": [artist_mbid], "recording_mbid": r2}),
        ];
        save_found(&db, &[entries[0].track, entries[1].track], &found).await?;
        assert_eq!(db.track_facts(&[entries[0].track]).await?[&entries[0].track].mbid.as_deref(), Some(r1));
        assert_eq!(db.track_facts(&[entries[1].track]).await?[&entries[1].track].mbid.as_deref(), Some(r2));
        let a_id = db.find(Kind::Artist, &artist, None).await?.unwrap().0;
        assert_eq!(db.artist_mbids(&[a_id]).await?[&a_id], artist_mbid);
        Ok(())
    }
}
