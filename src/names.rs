//! Name and identity normalization: one canonical key per artist, track and album, whichever client sent the listen.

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
        // Priority: the first credit in LB's mapping, then the client's artist list, then the raw credit before "feat.".
        let artist = named(&r.mbid_mapping["artists"][0]["artist_credit_name"])
            .or_else(|| named(&r.additional_info["artist_names"][0]))
            .unwrap_or_else(|| r.artist_name.clone());
        let mapped_track = named(&r.mbid_mapping["recording_name"]);
        let artist_mbid = named(&r.mbid_mapping["artists"][0]["artist_credit_name"]).and_then(|_| uuid(&r.mbid_mapping["artists"][0]["artist_mbid"]));
        let recording_mbid = uuid(&r.mbid_mapping["recording_mbid"]);
        let track = mapped_track.unwrap_or(r.track_name);
        // Players send `duration_ms`, or `duration` in seconds.
        let info = &r.additional_info;
        let ms = info["duration_ms"].as_f64().or_else(|| info["duration"].as_f64().map(|s| s * 1000.0));
        Self {
            artist_name: artist_key(&artist),
            track_name: title_key(&track),
            release_name: r.release_name.map(|a| album_key(&a)),
            artist_mbid,
            recording_mbid,
            length_ms: ms.filter(|ms| (1000.0..=86_400_000.0).contains(ms)).map(|ms| ms as i32),
        }
    }
}

/// A MusicBrainz id in canonical form, lowercase. Anything else is `None`: one bad id would make Postgres refuse
/// the whole batch of listens it is stored with.
pub fn uuid(v: &Value) -> Option<String> {
    let s = v.as_str()?.to_ascii_lowercase();
    let ok = s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() });
    ok.then_some(s)
}

/// "A feat. B" → "A". `&` and `,` are not split: "Simon & Garfunkel", "Tyler, The Creator".
pub fn artist_key(credit: &str) -> String {
    const FEAT: [&str; 6] = [" feat. ", " feat ", " ft. ", " featuring ", " (feat", " (ft."];
    let credit = apostrophes(credit);
    let lower = credit.to_ascii_lowercase();
    match FEAT.iter().filter_map(|s| lower.find(s)).min() {
        Some(0) | None => credit.trim().to_owned(),
        Some(i) => credit[..i].trim().to_owned(),
    }
}

/// MusicBrainz writes typographic apostrophes ("Don’t"); clients and users type a straight '.
fn apostrophes(s: &str) -> String {
    s.replace(['’', '‘'], "'")
}

/// Strips feat. and remaster suffixes from a track title: "Song (feat. X) - 2011 Remaster" → "Song". Live/remix stay.
pub fn title_key(title: &str) -> String {
    strip_tags(title, &["feat.", "feat ", "ft.", "ft ", "featuring ", "with "], &["remaster"])
}

/// Strips edition suffixes from an album title: "Album (Deluxe Edition)" → "Album".
pub fn album_key(album: &str) -> String {
    strip_tags(album, &[], &["remaster", "deluxe", "edition", "expanded", "anniversary", "bonus track"])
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
    let name = &apostrophes(name);
    let mut out = String::with_capacity(name.len());
    let mut rest = name.as_str();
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
    // ASCII lowercasing keeps byte positions, so the cut point is valid in the original too.
    let lower = credit.to_ascii_lowercase();
    match SEPARATORS.iter().filter_map(|s| lower.find(s)).min() {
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
}
