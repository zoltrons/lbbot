//! Name and identity normalization: one canonical key per artist, track and album, whichever client sent the listen.

use std::{borrow::Cow, sync::OnceLock};

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use serde::Deserialize;
use serde_json::Value;

use crate::lb::TrackMetadata;

#[derive(Deserialize)]
pub(crate) struct RawMetadata {
    #[serde(deserialize_with = "clamped")]
    artist_name: String,
    #[serde(deserialize_with = "clamped")]
    track_name: String,
    #[serde(default, deserialize_with = "clamped_opt")]
    release_name: Option<String>,
    /// LB's mapping and the client's free-form field: their shape isn't guaranteed, so they are read as `Value`.
    #[serde(default)]
    mbid_mapping: Value,
    #[serde(default)]
    additional_info: Value,
}

impl From<RawMetadata> for TrackMetadata {
    fn from(r: RawMetadata) -> Self {
        let named = |v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| clamp(s.to_owned()));
        let info = &r.additional_info;
        let mapped_artist = named(&r.mbid_mapping["artists"][0]["artist_credit_name"]);
        let client_artist = named(&info["artist_names"][0]);
        // Priority: the first credit in LB's mapping, then the client's artist list, then the raw credit before "feat.".
        // An id comes with the name it belongs to: the mapping's with the mapping's credit, the player's with its list.
        // Tagged players (e.g. Navidrome) often send `artist_mbids` without `artist_names`; accept a single-artist id
        // so a shared raw credit ("A & B") never receives only the first artist's id.
        let single_id = |v: &Value| v.as_array().filter(|a| a.len() == 1).and_then(|a| uuid(&a[0]));
        let (artist_mbid, artist_mbid_mapped) = match (&mapped_artist, &client_artist) {
            (Some(_), _) => {
                let id = uuid(&r.mbid_mapping["artists"][0]["artist_mbid"])
                    .or_else(|| uuid(&r.mbid_mapping["artist_mbids"][0]));
                let mapped = id.is_some();
                (id, mapped)
            }
            (None, Some(_)) => (uuid(&info["artist_mbids"][0]), false),
            (None, None) => (single_id(&info["artist_mbids"]), false),
        };
        let credits = credits(&r.mbid_mapping, info, mapped_artist.is_some());
        let artist = mapped_artist.or(client_artist).unwrap_or_else(|| r.artist_name.clone());
        let heard = heard(&r.artist_name, &r.track_name);
        let raw_title = title_key(&r.track_name);
        // LB's mapping sometimes picks another version of the song: "Somebody That I Used to Know" becomes its Tiësto
        // remix, "Intro" becomes "Intro II". When its title only adds to the player's, the player's title and
        // recording count, not that version's.
        let mapped_name = named(&r.mbid_mapping["recording_name"]);
        let other_version = mapped_name.as_ref().is_some_and(|mapped| {
            let (mapped, raw) = (title_key(mapped).to_lowercase(), raw_title.to_lowercase());
            !raw.is_empty() && mapped != raw && mapped.starts_with(&raw)
        });
        let mapped_track = mapped_name.filter(|_| !other_version);
        let mapped_recording = if other_version { None } else { uuid(&r.mbid_mapping["recording_mbid"]) };
        let recording_mbid_mapped = mapped_recording.is_some();
        // Per LB's JSON docs, `additional_info.recording_mbid` is unvalidated and some clients mistakenly copy
        // MusicBrainz's `track_mbid` into it; reject an identical `track_mbid` so it cannot poison identity.
        let client_recording = uuid(&info["recording_mbid"]).filter(|id| uuid(&info["track_mbid"]).as_deref() != Some(id.as_str()));
        let recording_mbid = mapped_recording.or(client_recording);
        let track = mapped_track.unwrap_or(r.track_name);
        // Players send `duration_ms`, or `duration` in seconds; the same for the time played.
        let ms = |ms: &str, secs: &str| {
            info[ms].as_f64().or_else(|| info[secs].as_f64().map(|s| s * 1000.0))
                .filter(|ms| (0.0..=86_400_000.0).contains(ms)).map(|ms| ms as i32)
        };
        let client = info["submission_client"].as_str().unwrap_or_default();
        // scotty copies Spotify's "recently played", whose time is when the track ended (checked against other
        // scrobblers' copies of the same plays, which came one track length earlier).
        let ends = (client == SPOTIFY_HISTORY_IMPORTER && info["ms_played"].is_number())
            || (client == "scotty" && info["music_service"].as_str() == Some("spotify.com"));
        let artist = artist_key(&artist);
        let credits = credits.into_iter().filter(|(name, _)| name.to_lowercase() != artist.to_lowercase()).collect();
        let spotify_track = info["spotify_id"].as_str().and_then(|u| spotify_id(u, "track"))
            .or_else(|| info["origin_url"].as_str().and_then(|u| spotify_id(u, "track")));
        let origin_url = info["origin_url"].as_str().and_then(crate::lb::safe_https_url)
            .or_else(|| spotify_track.as_deref().map(|id| format!("https://open.spotify.com/track/{id}")));
        Self {
            credits,
            artist_name: artist,
            track_name: title_key(&track),
            release_name: r.release_name.map(|a| album_key(&a)),
            artist_mbid,
            artist_mbid_mapped,
            recording_mbid,
            recording_mbid_mapped,
            release_group_mbid: uuid(&info["release_group_mbid"]),
            release_mbid: uuid(&info["release_mbid"]),
            spotify_album: info["spotify_album_id"].as_str().and_then(|u| spotify_id(u, "album")),
            spotify_track,
            // LB's Spotify importer lists the credited artists' links, the main one first.
            spotify_artist: info["spotify_artist_ids"][0].as_str().and_then(|u| spotify_id(u, "artist")),
            origin_url,
            service: service_name(info),
            length_ms: ms("duration_ms", "duration").filter(|&ms| ms >= 1000),
            played_ms: ms("duration_played_ms", "duration_played").or_else(|| ms("ms_played", "duration_played")),
            listened_at_is_end: ends,
            heard,
        }
    }
}

/// Canonical display name for common music services and players (zero-allocation ASCII match).
fn known_service(raw: &str) -> Option<&'static str> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 32 || !s.is_ascii() {
        return None;
    }
    let mut buf = [0u8; 32];
    for (dst, &b) in buf.iter_mut().zip(s.as_bytes()) {
        *dst = b.to_ascii_lowercase();
    }
    let lower = std::str::from_utf8(&buf[..s.len()]).ok()?;
    Some(match lower {
        "spotify.com" | "spotify" => "Spotify",
        "music.youtube.com" | "youtube music" => "YouTube Music",
        "youtube.com" | "youtube" => "YouTube",
        "music.apple.com" | "apple music" => "Apple Music",
        "bandcamp.com" | "bandcamp" => "Bandcamp",
        "soundcloud.com" | "soundcloud" => "SoundCloud",
        "tidal.com" | "tidal" => "TIDAL",
        "deezer.com" | "deezer" => "Deezer",
        "qobuz.com" | "play.qobuz.com" | "qobuz" => "Qobuz",
        "music.amazon.com" | "amazon music" => "Amazon Music",
        "pandora.com" | "pandora" => "Pandora",
        "last.fm" | "lastfm" => "Last.fm",
        "navidrome" => "Navidrome",
        "jellyfin" => "Jellyfin",
        "plex" | "plex.tv" => "Plex",
        "plexamp" => "Plexamp",
        "subsonic" => "Subsonic",
        "mpd" => "MPD",
        "vlc" => "VLC",
        "mpv" => "mpv",
        "foobar2000" => "foobar2000",
        _ => return None,
    })
}

/// Service or player reported on the listen: `music_service_name`, `music_service`, `media_player`,
/// or a direct-scrobbling player in `submission_client` (e.g. Navidrome's built-in scrobbler).
fn service_name(info: &Value) -> Option<Cow<'static, str>> {
    let from_field = ["music_service_name", "music_service", "media_player"].iter().find_map(|key| {
        let raw = info[*key].as_str()?;
        if let Some(canonical) = known_service(raw) {
            return Some(Cow::Borrowed(canonical));
        }
        let cleaned = raw
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if cleaned.is_empty() || cleaned.contains("://") {
            return None;
        }
        if let Some(canonical) = known_service(&cleaned) {
            return Some(Cow::Borrowed(canonical));
        }
        let formatted = if !cleaned.contains('.') && !cleaned.chars().any(char::is_uppercase) {
            cleaned
                .split(' ')
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            cleaned
        };
        Some(Cow::Owned(clamp(formatted)))
    });
    from_field.or_else(|| info["submission_client"].as_str().and_then(known_service).map(Cow::Borrowed))
}

/// The credited artists after the first, canonical names deduplicated: the mapping's (with their ids), then the
/// player's names when the player sent a MusicBrainz artist id the mapping lacks. Its tags then credit someone
/// the recording doesn't, such as the release's "Daniel Hart & The Vampire Lestat" for a recording by "Daniel Hart
/// & Sam Reid". The player's names stay name-only: its ids don't always come in the order of its names. A player
/// without ids (Spotify) adds nothing, so its spellings of the mapping's artists don't become artists of their own.
fn credits(mapping: &Value, info: &Value, mapped: bool) -> Vec<(String, Option<String>)> {
    fn list(v: &Value) -> Vec<&Value> { v.as_array().map(|a| a.iter().collect()).unwrap_or_default() }
    let name = |v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| artist_key(&clamp(s.to_owned())));
    let mapped_artists = if mapped { list(&mapping["artists"]) } else { Vec::new() };
    let client_names: Vec<String> = list(&info["artist_names"]).into_iter().filter_map(name).collect();
    let client_ids: Vec<String> = list(&info["artist_mbids"]).into_iter().filter_map(uuid).collect();
    // Who the main artist and the mapping already name; without a mapping the main artist is the player's first.
    let (known_names, known_ids): (Vec<String>, Vec<Option<String>>) = if mapped {
        mapped_artists.iter().map(|a| (name(&a["artist_credit_name"]).unwrap_or_default(), uuid(&a["artist_mbid"]))).unzip()
    } else {
        (client_names.iter().take(1).cloned().collect(), client_ids.iter().take(1).cloned().map(Some).collect())
    };
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    for a in mapped_artists.iter().skip(1) {
        if let Some(n) = name(&a["artist_credit_name"]) { out.push((n, uuid(&a["artist_mbid"]))); }
    }
    if client_ids.iter().any(|id| !known_ids.contains(&Some(id.clone()))) {
        for n in client_names {
            if !known_names.iter().any(|k| k.to_lowercase() == n.to_lowercase()) {
                out.push((n, None));
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|(n, _)| !n.is_empty() && seen.insert(n.to_lowercase()));
    out
}

/// LB's importer for Spotify's extended streaming history. It sends `ms_played` and the time the track stopped.
const SPOTIFY_HISTORY_IMPORTER: &str = "ListenBrainz Archive Importer";

/// A fingerprint of the artist and title as the player sent them, after the usual normalization. It only decides
/// whether two rows minutes apart are one play.
fn heard(artist: &str, title: &str) -> u32 {
    let key = format!("{}\n{}", artist_key(artist).to_lowercase(), title_key(title).to_lowercase());
    u32::from_le_bytes(blake3::hash(key.as_bytes()).as_bytes()[..4].try_into().expect("4 bytes")).max(1)
}

/// The id in a Spotify link of `kind` (album, artist, track): `http(s)://open.spotify.com/<kind>/<22 letters and digits>`.
pub(crate) fn spotify_id(url: &str, kind: &str) -> Option<String> {
    let rest = url.strip_prefix("https://open.spotify.com/").or_else(|| url.strip_prefix("http://open.spotify.com/"))?;
    let id = rest.strip_prefix(kind)?.strip_prefix('/')?.split(['?', '/']).next()?;
    (id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric())).then(|| id.to_owned())
}

/// A MusicBrainz id in canonical form, lowercase. Anything else is `None`: one bad id would make Postgres refuse
/// the whole batch of listens it is stored with.
pub fn uuid(v: &Value) -> Option<String> {
    Some(uuid::Uuid::try_parse(v.as_str()?).ok()?.hyphenated().to_string())
}

/// "A feat. B" → "A". `&` and `,` are not split: "Simon & Garfunkel", "Tyler, The Creator".
pub fn artist_key(credit: &str) -> String {
    static FEAT: OnceLock<AhoCorasick> = OnceLock::new();
    let ac = FEAT.get_or_init(|| {
        AhoCorasickBuilder::new()
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::Standard)
            .build([" feat. ", " feat ", " ft. ", " featuring ", " (feat", " (ft."])
            .expect("valid patterns")
    });
    let credit = apostrophes(credit);
    let trimmed = credit.trim();
    match ac.find_iter(trimmed).map(|m| m.start()).min() {
        Some(0) | None => trimmed.to_owned(),
        Some(i) => {
            let head = trimmed[..i].trim();
            if head.is_empty() { trimmed.to_owned() } else { head.to_owned() }
        }
    }
}

/// MusicBrainz writes typographic apostrophes ("Don’t"); clients and users type a straight '.
fn apostrophes(s: &str) -> Cow<'_, str> {
    if s.contains(['’', '‘']) { Cow::Owned(s.replace(['’', '‘'], "'")) } else { Cow::Borrowed(s) }
}

/// Strips feat. and remaster suffixes from a track title: "Song (feat. X) - 2011 Remaster" → "Song". Live/remix stay.
pub fn title_key(title: &str) -> String {
    strip_tags(title, &["feat.", "feat ", "ft.", "ft ", "featuring ", "with "], &["remaster"])
}

/// Strips edition suffixes from an album title: "Album (Deluxe Edition)" → "Album".
pub fn album_key(album: &str) -> String {
    const WORDS: &[&str] = &["remaster", "deluxe", "edition", "expanded", "anniversary", "bonus track"];
    let mut name = strip_tags(album, &[], WORDS);
    // Apple and Spotify add " - Single" / " - EP" to the title; stripping one can expose an earlier tag ("A - Deluxe - EP").
    loop {
        let suffix_len = [" - single", " - ep"].iter().find_map(|s| {
            let start = name.len().checked_sub(s.len())?;
            (name.is_char_boundary(start) && name[start..].eq_ignore_ascii_case(s)).then_some(s.len())
        });
        let Some(len) = suffix_len else { break };
        let trimmed = name[..name.len() - len].trim_end();
        if trimmed.is_empty() {
            break;
        }
        let next = strip_tags(trimmed, &[], WORDS);
        if next == name {
            break;
        }
        name = next;
    }
    name
}

/// Normalizes an album or artist title for fuzzy matching: strips edition suffixes, lowercases,
/// and keeps alphanumerics ("E•MO•TION (Deluxe)" → "emotion"). Symbol-only titles ("÷") stay intact.
pub fn album_match_key(name: &str) -> String {
    let key = album_key(name).to_lowercase();
    let alnum: String = key.chars().filter(|c| c.is_alphanumeric()).collect();
    if alnum.is_empty() { key } else { alnum }
}

/// Removes `(...)`/`[...]` groups and a trailing ` - ...` suffix when the inside starts with `prefixes` or contains `words`.
/// A `words` tag mentioning live/remix/acoustic/demo is never removed, so "Song - Live / Remastered" stays apart from the studio take.
fn strip_tags(name: &str, prefixes: &[&str], words: &[&str]) -> String {
    const KEEP: [&str; 4] = ["live", "remix", "acoustic", "demo"];
    let drop = |inner: &str| {
        let l = inner.trim().to_lowercase();
        // A feat. group only names artists, so the guard applies to `words` alone ("feat. Clive" holds "live").
        prefixes.iter().any(|p| l.starts_with(p)) || (!KEEP.iter().any(|k| l.contains(k)) && words.iter().any(|w| l.contains(w)))
    };
    let name = apostrophes(name);
    let mut out = String::with_capacity(name.len());
    let mut rest = name.as_ref();
    while let Some(i) = rest.find(['(', '[']) {
        let (open, close) = if rest.as_bytes()[i] == b'(' { (b'(', b')') } else { (b'[', b']') };
        // Match the closing bracket at the same depth: "Song (feat. A (B))".
        let mut depth = 0;
        let Some(j) = rest.bytes().enumerate().skip(i).find_map(|(k, b)| {
            depth += (b == open) as i32 - (b == close) as i32;
            (depth == 0).then_some(k)
        }) else {
            break;
        };
        out.push_str(&rest[..i]);
        if !drop(&rest[i + 1..j]) {
            out.push_str(&rest[i..=j]);
        }
        rest = &rest[j + 1..];
    }
    out.push_str(rest);
    if let Some((head, tail)) = out.rsplit_once(" - ")
        && drop(tail)
    {
        out.truncate(head.len());
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.is_empty() { name.trim().to_owned() } else { out }
}

/// LB accepts names up to 10 KB; a Postgres btree index row can't exceed ~2.7 KB.
const MAX_NAME_CHARS: usize = 512;

fn clamp(s: String) -> String {
    match s.char_indices().nth(MAX_NAME_CHARS) {
        Some((cut, _)) => s[..cut].to_owned(),
        None => s,
    }
}

fn clamped<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    String::deserialize(d).map(clamp)
}

fn clamped_opt<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(d).map(|o| o.map(clamp))
}

/// Whether the lookup credit matches `artist` (whole credit, or the first of several credited artists).
pub(crate) fn lookup_artist_matches(artist: &str, r: &Value) -> bool {
    let credit = artist_key(r["artist_credit_name"].as_str().unwrap_or_default()).to_lowercase();
    let name = artist_key(artist).to_lowercase();
    let several = r["artist_mbids"].as_array().is_some_and(|a| a.len() > 1);
    let sign = |rest: &str| rest.starts_with(char::is_whitespace) && rest.trim_start().starts_with(|c: char| !c.is_alphanumeric());
    let first = |rest: &str| SEPARATORS.iter().any(|s| rest.starts_with(s)) || sign(rest);
    credit == name || (several && credit.strip_prefix(&name).is_some_and(first))
}

/// Main (first) artist of a multi-artist credit: "A feat. B", "A & B", "A, B", "A x B" → "A". Unchanged without a separator.
pub fn main_artist(credit: &str) -> &str {
    static SEP: OnceLock<AhoCorasick> = OnceLock::new();
    let ac = SEP.get_or_init(|| {
        AhoCorasickBuilder::new()
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::Standard)
            .build(SEPARATORS)
            .expect("valid patterns")
    });
    match ac.find_iter(credit).map(|m| m.start()).min() {
        Some(0) | None => credit,
        Some(i) => credit[..i].trim(),
    }
}

/// What joins artists in a credit, lowercase.
const SEPARATORS: [&str; 12] = [" feat. ", " feat ", " ft. ", " ft ", " featuring ", " & ", ", ", " x ", " and ", " with ", " vs. ", " + "];

#[cfg(test)]
mod tests {
    use crate::lb::TrackMetadata;

    #[test]
    fn long_names_are_clamped() {
        let long = "ä".repeat(3000);
        let json = serde_json::json!({"artist_name": long, "track_name": "x", "release_name": long});
        let m: TrackMetadata = serde_json::from_value(json).unwrap();
        assert_eq!(m.artist_name.chars().count(), super::MAX_NAME_CHARS);
        assert_eq!(m.release_name.unwrap().chars().count(), super::MAX_NAME_CHARS);
        assert_eq!(m.track_name, "x");
    }

    #[test]
    fn other_credited_artists_come_from_the_mapping_and_tagged_players() {
        let meta = |v: serde_json::Value| serde_json::from_value::<TrackMetadata>(v).unwrap();
        let (hart, reid, band) = ("52f73fa9-1e83-48d9-a8e3-3efcf1b67ac1", "9dba28c5-c0a5-4ca1-ba5a-c15b3b0e02ce", "13d6902a-2250-4916-a77f-1dc41bb37e88");
        let mapping = serde_json::json!({"artists": [{"artist_credit_name": "Daniel Hart", "artist_mbid": hart},
                                                     {"artist_credit_name": "Sam Reid", "artist_mbid": reid}]});
        // Tagged files credit the release's artists; their ids are not in the order of their names.
        let m = meta(serde_json::json!({"artist_name": "The Vampire Lestat, Daniel Hart", "track_name": "Brutal Love", "mbid_mapping": mapping,
            "additional_info": {"artist_names": ["The Vampire Lestat", "Daniel Hart"], "artist_mbids": [hart, band]}}));
        assert_eq!(m.artist_name, "Daniel Hart");
        assert_eq!(m.credits, [("Sam Reid".to_owned(), Some(reid.to_owned())), ("The Vampire Lestat".to_owned(), None)]);
        // A player without ids adds nothing to the mapping: its spellings would become artists of their own.
        let m = meta(serde_json::json!({"artist_name": "x", "track_name": "y", "mbid_mapping": mapping,
            "additional_info": {"artist_names": ["DANIEL HART", "Sam Reid (actor)"]}}));
        assert_eq!(m.credits, [("Sam Reid".to_owned(), Some(reid.to_owned()))]);
        // No mapping: the player's other names when it sent ids; never the main artist again.
        let m = meta(serde_json::json!({"artist_name": "x", "track_name": "y",
            "additional_info": {"artist_names": ["Daniel Hart", "daniel hart", "Sam Reid"], "artist_mbids": [hart, reid]}}));
        assert_eq!((m.artist_name.as_str(), m.credits.as_slice()), ("Daniel Hart", &[("Sam Reid".to_owned(), None)][..]));
        let m = meta(serde_json::json!({"artist_name": "Röyksopp feat. Robyn", "track_name": "y"}));
        assert!(m.credits.is_empty(), "an unmapped credit is one artist, as on ListenBrainz");
    }

    #[test]
    fn names_are_canonical_across_clients() {
        let meta = |v: serde_json::Value| serde_json::from_value::<TrackMetadata>(v).unwrap();
        // LB mapping: first credit + MusicBrainz track title.
        let m = meta(serde_json::json!({"artist_name": "Röyksopp feat. Susanne Sundfør", "track_name": "Tell Him - 2022 Remaster",
            "mbid_mapping": {"artists": [{"artist_credit_name": "Röyksopp"}, {"artist_credit_name": "Susanne Sundfør"}], "recording_name": "Tell Him"}}));
        assert_eq!((m.artist_name.as_str(), m.track_name.as_str()), ("Röyksopp", "Tell Him"));
        // No mapping, but the client's list is there.
        let m = meta(serde_json::json!({"artist_name": "Röyksopp, Susanne Sundfør", "track_name": "Tell Him (feat. Susanne Sundfør)",
            "additional_info": {"artist_names": ["Röyksopp", "Susanne Sundfør"]}}));
        assert_eq!((m.artist_name.as_str(), m.track_name.as_str()), ("Röyksopp", "Tell Him"));
        // Neither; a broken additional_info doesn't drop the listen.
        let m = meta(serde_json::json!({"artist_name": "Röyksopp ft. Susanne Sundfør", "track_name": "Tell Him",
            "release_name": "Profound Mysteries II (Deluxe Edition)", "additional_info": {"artist_names": 5}}));
        assert_eq!((m.artist_name.as_str(), m.release_name.as_deref()), ("Röyksopp", Some("Profound Mysteries II")));

        assert_eq!(super::artist_key("Simon & Garfunkel"), "Simon & Garfunkel");
        assert_eq!(super::artist_key("Tyler, The Creator"), "Tyler, The Creator");
        assert_eq!(super::title_key("Song (Live) [2011 Remastered Version]"), "Song (Live)");
        assert_eq!(super::title_key("Song - Remastered 2009"), "Song");
        assert_eq!(super::title_key("Song (with Justin Bieber)"), "Song");
        assert_eq!(super::title_key("Song - Live"), "Song - Live");
        assert_eq!(super::title_key("(Remastered)"), "(Remastered)");
        assert_eq!(super::album_key("Album [Expanded Edition]"), "Album");
    }

    #[test]
    fn review_cases() {
        // MusicBrainz writes ’, clients write '.
        assert_eq!(super::title_key("Don’t Stop Me Now"), super::title_key("Don't Stop Me Now"));
        assert_eq!(super::artist_key("Guns N’ Roses"), super::artist_key("Guns N' Roses"));
        assert_eq!(super::title_key("Song - Live / Remastered 2011"), "Song - Live / Remastered 2011");
        assert_eq!(super::title_key("Song (Live) [Remix Remastered]"), "Song (Live) [Remix Remastered]");
        assert_eq!(super::title_key("Song (Feathers)"), "Song (Feathers)");
        assert_eq!(super::title_key("Song (feat. A (B))"), "Song");
        assert_eq!(super::title_key("Song (feat. A (B)) (Live)"), "Song (Live)");
        assert_eq!(super::title_key("Song (feat. Clive Davis)"), "Song");
        assert_eq!(super::title_key("Song (with Lil Demon)"), "Song");
    }

    #[test]
    fn main_artist_cuts_at_the_first_separator() {
        assert_eq!(super::main_artist("Travis Scott feat. Drake"), "Travis Scott");
        assert_eq!(super::main_artist("Şebnem Ferah & Teoman"), "Şebnem Ferah");
        assert_eq!(super::main_artist("Rosalía, The Weeknd"), "Rosalía");
        assert_eq!(super::main_artist("Charli XCX x Lorde"), "Charli XCX");
        assert_eq!(super::main_artist("Twenty One Pilots"), "Twenty One Pilots");
    }

    #[test]
    fn players_ids_play_time_and_spotify_history() {
        let meta = |v: serde_json::Value| serde_json::from_value::<TrackMetadata>(v).unwrap();
        // Navidrome: unmapped, but the files are tagged.
        let (rec, artist, group) =
            ("5339459c-d3b2-44c8-bf30-11feb9d2db87", "381086ea-f511-4aba-bdf9-71c753dc5077", "ceccd668-a928-4041-a3c3-99a5ce880de9");
        let m = meta(serde_json::json!({"artist_name": "Kendrick Lamar", "track_name": "HiiiPoWeR", "release_name": "Section.80",
            "additional_info": {"artist_mbids": [artist], "artist_names": ["Kendrick Lamar"], "duration_ms": 279_860,
                "recording_mbid": rec, "release_group_mbid": group, "submission_client": "navidrome"}}));
        assert_eq!((m.recording_mbid.as_deref(), m.artist_mbid.as_deref(), m.release_group_mbid.as_deref()), (Some(rec), Some(artist), Some(group)));
        assert_eq!(m.service.as_deref(), Some("Navidrome"));
        assert!(!m.skipped() && m.start_offset() == 0, "no play time: it counts");
        // A player's artist id doesn't go with the mapping's (possibly different) credit.
        let m = meta(serde_json::json!({"artist_name": "X", "track_name": "Y",
            "mbid_mapping": {"artists": [{"artist_credit_name": "Mapped"}]}, "additional_info": {"artist_mbids": [artist], "artist_names": ["X"]}}));
        assert_eq!(m.artist_mbid, None);
        // Navidrome often sends `artist_mbids` without `artist_names`: a single-artist id is kept, a multi-artist list isn't.
        let m = meta(serde_json::json!({"artist_name": "Röyksopp", "track_name": "Some Resolve",
            "additional_info": {"artist_mbids": [artist], "submission_client": "navidrome"}}));
        assert_eq!((m.artist_mbid.as_deref(), m.artist_mbid_mapped), (Some(artist), false));
        let m = meta(serde_json::json!({"artist_name": "A & B", "track_name": "Duet",
            "additional_info": {"artist_mbids": [artist, "52f73fa9-1e83-48d9-a8e3-3efcf1b67ac1"]}}));
        assert_eq!(m.artist_mbid, None);
        // `mbid_mapping.artist_mbids` works when `mbid_mapping.artists` names the credit,
        // but without a credit name it is not locked onto an unverified raw name.
        let m = meta(serde_json::json!({"artist_name": "Röyksopp", "track_name": "Some Resolve",
            "mbid_mapping": {"artists": [{"artist_credit_name": "Röyksopp"}], "artist_mbids": [artist]}}));
        assert_eq!((m.artist_mbid.as_deref(), m.artist_mbid_mapped), (Some(artist), true));
        let m = meta(serde_json::json!({"artist_name": "A & B", "track_name": "Some Resolve",
            "mbid_mapping": {"artist_mbids": [artist]}}));
        assert_eq!((m.artist_mbid, m.artist_mbid_mapped), (None, false));
        // Spotify's history: `listened_at` is the end; a 20 s play is a skip, as is less than half a 3 min track.
        let spotify = |played: i64| meta(serde_json::json!({"artist_name": "A", "track_name": "T",
            "additional_info": {"submission_client": "ListenBrainz Archive Importer", "ms_played": played, "duration_ms": 180_000}}));
        assert!(spotify(20_000).skipped() && spotify(80_000).skipped() && !spotify(95_000).skipped());
        assert_eq!(spotify(95_000).start_offset(), 95);
        // multi-scrobbler: seconds, and a long track needs 4 minutes.
        let live = |played: i64, duration: i64| meta(serde_json::json!({"artist_name": "A", "track_name": "T",
            "additional_info": {"submission_client": "multi-scrobbler", "duration": duration, "duration_played": played}}));
        assert!(!live(215, 221).skipped() && live(239, 1200).skipped() && !live(240, 1200).skipped());
        assert_eq!(live(215, 221).start_offset(), 0);
        // Official LB JSON schema alternative: `duration_played_ms` in milliseconds.
        let played_ms = |played: i64| meta(serde_json::json!({"artist_name": "A", "track_name": "T",
            "additional_info": {"duration_ms": 180_000, "duration_played_ms": played}}));
        assert!(played_ms(20_000).skipped() && played_ms(80_000).skipped() && !played_ms(95_000).skipped());
        let m = meta(serde_json::json!({"artist_name": "A", "track_name": "T", "additional_info": {
            "spotify_album_id": "https://open.spotify.com/album/7dUxfVqKIjBK0vqR1GxAjr", "release_mbid": "D0B24C41-8562-47fb-bfe7-5f03397c41c7"}}));
        assert_eq!((m.spotify_album.as_deref(), m.release_mbid.as_deref()), (Some("7dUxfVqKIjBK0vqR1GxAjr"), Some("d0b24c41-8562-47fb-bfe7-5f03397c41c7")));
        assert_eq!(super::spotify_id("https://open.spotify.com/album/x'; DROP", "album"), None);
        assert_eq!(super::spotify_id("https://open.spotify.com/album/7dUxfVqKIjBK0vqR1GxAjr", "artist"), None);
        // Official LB JSON schema `spotify_id` example uses plain http://; we extract the id and upgrade origin_url to https://.
        let m = meta(serde_json::json!({"artist_name": "Rick Astley", "track_name": "Never Gonna Give You Up",
            "additional_info": {"spotify_id": "http://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT"}}));
        assert_eq!(m.spotify_track.as_deref(), Some("4cOdK2wGLETKBW3PvgPWqT"));
        assert_eq!(m.origin_url.as_deref(), Some("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT"));
        // A Spotify track URL in `origin_url` alone also populates `spotify_track`.
        let m = meta(serde_json::json!({"artist_name": "A", "track_name": "T",
            "additional_info": {"origin_url": "https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT?si=abc"}}));
        assert_eq!(m.spotify_track.as_deref(), Some("4cOdK2wGLETKBW3PvgPWqT"));
        let m = meta(serde_json::json!({"artist_name": "A", "track_name": "T", "additional_info": {"spotify_artist_ids": [
            "https://open.spotify.com/artist/3YQKmKGau1PzlVlkL1iodx", "https://open.spotify.com/artist/6waa8mKu91GjzD4NlONlNJ"]}}));
        assert_eq!(m.spotify_artist.as_deref(), Some("3YQKmKGau1PzlVlkL1iodx"), "the main artist is the first");
        assert_eq!(super::album_key("INDUSTRY BABY - Single"), "INDUSTRY BABY");
        assert_eq!(super::album_key("Lights Up - EP"), "Lights Up");
        assert_eq!(super::album_key("Single - EP"), "Single");
        // scotty's Spotify plays end at `listened_at`; without a play time the whole track is assumed.
        let m = meta(serde_json::json!({"artist_name": "A", "track_name": "T", "additional_info": {"submission_client": "scotty",
            "music_service": "spotify.com", "duration_ms": 190_797}}));
        assert_eq!(m.start_offset(), 190);
        // Clients sometimes mistakenly submit a MusicBrainz Track ID as `recording_mbid` (LB JSON docs warning).
        let bogus_track_id = "11111111-2222-3333-4444-555555555555";
        let m = meta(serde_json::json!({"artist_name": "A", "track_name": "T",
            "additional_info": {"recording_mbid": bogus_track_id, "track_mbid": bogus_track_id}}));
        assert_eq!(m.recording_mbid, None);
        assert!(!m.recording_mbid_mapped);
        // Raw names decide the fingerprint, whatever the mapping says.
        let mapped = meta(serde_json::json!({"artist_name": "ROSALÍA", "track_name": "Dios Es Un Stalker",
            "mbid_mapping": {"recording_name": "Dios es un stalker (versión francotiradora)"}}));
        let unmapped = meta(serde_json::json!({"artist_name": "ROSALÍA", "track_name": "Dios es un stalker"}));
        assert_eq!(mapped.heard, unmapped.heard);
        assert_ne!(mapped.heard, meta(serde_json::json!({"artist_name": "ROSALÍA", "track_name": "Saoko"})).heard);
    }

    #[test]
    fn a_mapping_to_another_version_keeps_the_players_title() {
        let meta = |raw: &str, mapped: &str| serde_json::from_value::<TrackMetadata>(serde_json::json!({"artist_name": "A", "track_name": raw,
            "mbid_mapping": {"recording_name": mapped, "recording_mbid": "e97f805a-ab48-4c52-855e-07049142113d"}})).unwrap();
        let m = meta("Somebody That I Used To Know", "Somebody That I Used to Know (Tiësto remix)");
        assert_eq!((m.track_name.as_str(), m.recording_mbid), ("Somebody That I Used To Know", None));
        assert_eq!(meta("Intro", "Intro II").track_name, "Intro");
        // The same title in MusicBrainz's spelling, or a remaster tag, still takes the mapping.
        let m = meta("dont fear the reaper", "Don't Fear the Reaper");
        assert_eq!((m.track_name.as_str(), m.recording_mbid.is_some()), ("Don't Fear the Reaper", true));
        assert_eq!(meta("Tell Him - 2022 Remaster", "Tell Him").track_name, "Tell Him");
        assert_eq!(meta("Song (Live)", "Song (Live) [Remastered]").track_name, "Song (Live)");
        // A player's tag the mapping leaves out isn't kept: "[Explicit]" would split the song.
        assert_eq!(meta("Song [Explicit]", "Song").track_name, "Song");
        // A blank title from the player takes the mapping's.
        assert_eq!(meta("  ", "Real Title").track_name, "Real Title");
        // Regression cases for idempotence and leading-whitespace credits.
        assert_eq!(super::album_key("A - Deluxe - EP"), "A");
        assert_eq!(super::album_key(&super::album_key("A - Deluxe - EP")), "A");
        assert_eq!(super::artist_key(" feat. A"), "feat. A");
    }

    proptest::proptest! {
        #[test]
        fn prop_keys_are_idempotent_and_non_empty(s in ".{0,120}") {
            let ak = super::artist_key(&s);
            let tk = super::title_key(&s);
            let al = super::album_key(&s);
            proptest::prop_assert_eq!(super::album_key(&al), al.clone(), "album_key must be idempotent for {:?}", s);
            if !s.trim().is_empty() {
                proptest::prop_assert!(!ak.is_empty());
                proptest::prop_assert!(!tk.is_empty());
                proptest::prop_assert!(!al.is_empty());
            }
        }

        #[test]
        fn prop_lookup_artist_never_matches_prefix_extension(
            base in "[A-Za-z]{2,15}",
            ext in "[a-z]{1,8}",
        ) {
            let extended = format!("{base}{ext}");
            let r = serde_json::json!({
                "artist_credit_name": extended,
                "artist_mbids": ["00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002"],
            });
            proptest::prop_assert!(!super::lookup_artist_matches(&base, &r));
        }
    }
}
