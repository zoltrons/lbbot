//! Compressed listening history. A chunk is listens in time order, each stored as
//! timestamp delta, track ID and album ID as varints. Extended chunks (format 1) also encode exact recording
//! and artist IDs and a source fingerprint; format 2 adds counting flags and format 3 preserves repeat detection inputs.
//! All formats compress the records using zstd.

use std::cell::RefCell;

use anyhow::{Context, Result, bail};

pub const CHUNK: usize = 4096;
const MAX_RAW: usize = CHUNK * 80;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Entry {
    pub ts: i64,
    pub track: i32,
    /// 0 = no album
    pub album: i32,
    /// Exact recording and artist identities, when provided by ListenBrainz.
    pub recording: i32,
    pub artist: i32,
    /// Stable recording MSID fingerprint for boundary reconciliation. 0 means unavailable.
    pub source: u64,
    /// Why ListenBrainz has this row but the bot doesn't count it; `None` for a counted listen.
    pub uncounted: Option<Uncounted>,
    /// Inputs for `mark_repeats`: seconds from the start of the play to
    /// `ts` (see `TrackMetadata::start_offset`), half the track's length up to 4 minutes, and the fingerprint of what
    /// the player sent (`TrackMetadata::heard`). They fit the struct's padding, so a history costs no more memory.
    pub started_before: u16,
    pub half_length: u8,
    /// Interned listening service/player ID from `services` (0 = unknown/none; format 4+).
    pub service: i32,
    pub heard: u32,
}

/// A stored row that stays out of every count, so totals match what fmbot would show. It is kept so the
/// row count still matches ListenBrainz and a re-sent row at the last stored second is recognized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uncounted {
    /// Played less than 30 s or less than half the track (at most 4 min): Last.fm's scrobble rule.
    Skip = 1,
    /// Another row already counts this play: the same track starting within half its length.
    Duplicate = 2,
}

impl Entry {
    pub fn recording_key(&self) -> i32 {
        if self.recording == 0 { self.track } else { self.recording }
    }

    pub fn counted(&self) -> bool {
        self.uncounted.is_none()
    }

    fn start(&self) -> i64 {
        self.ts - i64::from(self.started_before)
    }
}

/// Marks `new` rows (in time order, after `stored`) that repeat a counted play: the same track starting again
/// before half of it (at least 30 s, at most 4 minutes) could have played. Two scrobblers sending one play, or Last.fm's import and
/// Spotify's history both holding it, give such pairs; the first row counts.
///
/// A track is the stored name, or what the player sent when the mapping named the copies differently. Rows of two
/// known, different artists are namesakes, not one play. Different recordings of one artist's title are not: LB
/// maps two scrobblers' copies of one play to different recordings of the song.
#[cfg(test)]
pub fn mark_repeats(stored: &[Entry], new: &mut [Entry]) {
    mark_repeats_against(&[stored], new);
}

// End-timestamped plays may start much earlier than the first new timestamp.
pub fn repeat_since(new: &[Entry]) -> i64 {
    new.iter().map(Entry::start).min().unwrap_or(i64::MAX).saturating_sub(240)
}

pub fn mark_repeats_against(stored: &[&[Entry]], new: &mut [Entry]) {
    const MIN_WINDOW: i64 = 30;
    // A late end timestamp can match a play before the latest replay. Keep only starts
    // that can overlap a later row, including the largest offset in this batch.
    let lookback = 240 + i64::from(new.iter().map(|e| e.started_before).max().unwrap_or(0));
    type Plays = foldhash::HashMap<u32, Vec<(i64, i64, i32)>>;
    let remember = |plays: &mut Plays, key: u32, play: (i64, i64, i32), ts: i64| {
        let known = plays.entry(key).or_default();
        known.retain(|p| p.0 >= ts.saturating_sub(lookback));
        known.push(play);
    };
    let repeats = |plays: &Plays, key: u32, (start, window, artist): (i64, i64, i32)| {
        plays.get(&key).is_some_and(|known| known.iter().any(|&(s, w, a)| {
            (start - s).abs() < window.max(w) && (a == artist || a == 0 || artist == 0)
        }))
    };
    let (mut by_track, mut by_heard) = (Plays::default(), Plays::default());
    let since = repeat_since(new);
    for slice in stored {
        for e in slice.iter().filter(|e| e.counted() && e.ts >= since) {
            let play = (e.start(), i64::from(e.half_length).max(MIN_WINDOW), e.artist);
            remember(&mut by_track, e.track as u32, play, e.ts);
            if e.heard != 0 {
                remember(&mut by_heard, e.heard, play, e.ts);
            }
        }
    }
    for e in new.iter_mut().filter(|e| e.counted()) {
        let play = (e.start(), i64::from(e.half_length).max(MIN_WINDOW), e.artist);
        if repeats(&by_track, e.track as u32, play) || (e.heard != 0 && repeats(&by_heard, e.heard, play)) {
            e.uncounted = Some(Uncounted::Duplicate);
            continue;
        }
        remember(&mut by_track, e.track as u32, play, e.ts);
        if e.heard != 0 {
            remember(&mut by_heard, e.heard, play, e.ts);
        }
    }
}

pub fn encode(entries: &[Entry]) -> Vec<u8> {
    encode_measured(entries).0
}

pub fn encode_measured(entries: &[Entry]) -> (Vec<u8>, usize) {
    let has_service = entries.iter().any(|e| e.service != 0);
    let timing = has_service || entries.iter().any(|e| e.started_before != 0 || e.half_length != 0 || e.heard != 0);
    let flagged = timing || entries.iter().any(|e| !e.counted());
    let extended = flagged || entries.iter().any(|e| e.recording != 0 || e.artist != 0 || e.source != 0);
    // Reuse a thread-local zstd CCtx (~1 MB) and varint scratch buffer across chunk writes.
    thread_local! {
        static SCRATCH: RefCell<(zstd::bulk::Compressor<'static>, Vec<u8>)> = RefCell::new((
            zstd::bulk::Compressor::new(3).expect("zstd compressor"),
            Vec::with_capacity(CHUNK * 19),
        ));
    }
    SCRATCH.with(|cell| {
        let mut scratch = cell.borrow_mut();
        let (ref mut compressor, ref mut raw) = *scratch;
        raw.clear();
        let mut prev = 0i64;
        for e in entries {
            put(raw, e.ts.wrapping_sub(prev) as u64);
            put(raw, e.track as u64);
            put(raw, e.album as u64);
            if extended {
                put(raw, e.recording as u64);
                put(raw, e.artist as u64);
                put(raw, e.source);
            }
            if flagged {
                put(raw, e.uncounted.map_or(0, |u| u as u64));
            }
            if timing {
                put(raw, u64::from(e.started_before));
                put(raw, u64::from(e.half_length));
                put(raw, u64::from(e.heard));
            }
            if has_service {
                put(raw, e.service as u64);
            }
            prev = e.ts;
        }
        let raw_len = raw.len();
        let compressed = compressor.compress(raw).expect("zstd compress into Vec cannot fail");
        let out = if extended {
            let mut versioned = Vec::with_capacity(compressed.len() + 1);
            // Legacy chunks start with zstd's frame magic, not this format byte.
            versioned.push(if has_service { 4 } else if timing { 3 } else if flagged { 2 } else { 1 });
            versioned.extend(compressed);
            versioned
        } else {
            compressed
        };
        (out, raw_len)
    })
}

pub fn decode(data: &[u8]) -> Result<Vec<Entry>> {
    decode_measured(data).map(|(entries, _)| entries)
}

pub fn decode_measured(data: &[u8]) -> Result<(Vec<Entry>, usize)> {
    let format = match data.first() {
        Some(&f @ 1..=4) => f,
        _ => 0,
    };
    let extended = format != 0;
    let payload = &data[usize::from(extended)..];
    anyhow::ensure!(!payload.is_empty(), "empty history chunk");
    // Reuse a thread-local zstd DCtx and scratch buffer so decoding 100+ chunks doesn't allocate/free ~128 KB per chunk.
    thread_local! {
        static SCRATCH: RefCell<(zstd::bulk::Decompressor<'static>, Vec<u8>)> = RefCell::new((
            zstd::bulk::Decompressor::new().expect("zstd decompressor"),
            vec![0u8; MAX_RAW],
        ));
    }
    SCRATCH.with(|cell| {
        let mut scratch = cell.borrow_mut();
        let (ref mut decompressor, ref mut buf) = *scratch;
        let len = decompressor
            .decompress_to_buffer(payload, buf)
            .context("history chunk is not valid zstd or exceeds size limit")?;
        let raw = &buf[..len];
        let mut out = Vec::with_capacity(raw.len() / 6);
        let (mut pos, mut prev) = (0usize, 0i64);
        while pos < raw.len() {
            prev = prev.wrapping_add(get(raw, &mut pos)? as i64);
            let track = get(raw, &mut pos)? as i32;
            let album = get(raw, &mut pos)? as i32;
            let mut entry = Entry { ts: prev, track, album, ..Entry::default() };
            if extended {
                entry.recording = get(raw, &mut pos)? as i32;
                entry.artist = get(raw, &mut pos)? as i32;
                entry.source = get(raw, &mut pos)?;
            }
            if format >= 2 {
                entry.uncounted = match get(raw, &mut pos)? {
                    0 => None,
                    1 => Some(Uncounted::Skip),
                    2 => Some(Uncounted::Duplicate),
                    other => bail!("unknown listen flag {other}"),
                };
            }
            if format >= 3 {
                entry.started_before = get(raw, &mut pos)?.try_into()?;
                entry.half_length = get(raw, &mut pos)?.try_into()?;
                entry.heard = get(raw, &mut pos)?.try_into()?;
            }
            if format >= 4 {
                entry.service = get(raw, &mut pos)? as i32;
            }
            out.push(entry);
        }
        Ok((out, len))
    })
}

fn put(buf: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        buf.push(v as u8 | 0x80);
        v >>= 7;
    }
    buf.push(v as u8);
}

fn get(buf: &[u8], pos: &mut usize) -> Result<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let Some(&b) = buf.get(*pos) else { bail!("truncated varint") };
        *pos += 1;
        v |= ((b & 0x7f) as u64) << shift;
        if b < 0x80 {
            return Ok(v);
        }
    }
    bail!("varint too long")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_size() {
        let entries: Vec<Entry> = (0..CHUNK as i64)
            .map(|i| Entry { ts: 1_700_000_000 + i * 200, track: (i % 300) as i32 + 50_000, album: (i % 40) as i32, ..Entry::default() })
            .collect();
        let data = encode(&entries);
        assert_eq!(decode(&data).unwrap(), entries);
        assert!(data.len() < CHUNK * 4, "{} bytes for {CHUNK} listens", data.len());
        assert!(decode(&encode(&[])).unwrap().is_empty());

        // Format 4 preserves per-listen service ids without affecting older format 0/3 chunks.
        let with_service = vec![
            Entry { ts: 1_700_000_000, track: 10, album: 2, service: 1, ..Entry::default() },
            Entry { ts: 1_700_000_180, track: 11, album: 0, service: 0, ..Entry::default() },
            Entry { ts: 1_700_000_360, track: 12, album: 3, service: 42, heard: 7, ..Entry::default() },
        ];
        let enc4 = encode(&with_service);
        assert_eq!(enc4[0], 4);
        assert_eq!(decode(&enc4).unwrap(), with_service);
    }

    #[test]
    fn extended_v1_roundtrip_and_corruption() {
        let entries = vec![
            Entry { ts: 1_700_000_000, track: 10, album: 2, recording: 0, artist: 55, source: u64::MAX, ..Entry::default() },
            Entry { ts: 1_700_000_000, track: 11, album: 0, recording: 99, artist: 0, source: 1, ..Entry::default() },
        ];
        assert_eq!(entries[0].recording_key(), 10);
        assert_eq!(entries[1].recording_key(), 99);
        let enc = encode(&entries);
        assert_eq!(enc[0], 1);
        assert_eq!(decode(&enc).unwrap(), entries);

        assert!(decode(&[]).is_err());
        assert!(decode(&[1]).is_err());
        // Truncated varint inside compressed v1 payload.
        let truncated = zstd::bulk::compress(&[0x80], 3).unwrap();
        let mut bad = vec![1];
        bad.extend(truncated);
        assert!(decode(&bad).is_err());
        // Overlong varint (> 10 continuation bytes).
        let overlong = zstd::bulk::compress(&[0x80; 11], 3).unwrap();
        let mut bad_long = vec![1];
        bad_long.extend(overlong);
        assert!(decode(&bad_long).is_err());
    }

    #[test]
    fn flagged_rows_roundtrip_and_older_formats_still_decode() {
        let v1 = encode(&[Entry { ts: 5, track: 1, recording: 7, ..Entry::default() }]);
        assert_eq!(v1[0], 1, "an unflagged chunk keeps the older format");
        let entries = vec![
            Entry { ts: 10, track: 1, ..Entry::default() },
            Entry { ts: 11, track: 1, uncounted: Some(Uncounted::Duplicate), ..Entry::default() },
            Entry { ts: 90, track: 2, uncounted: Some(Uncounted::Skip), ..Entry::default() },
        ];
        let enc = encode(&entries);
        assert_eq!(enc[0], 2);
        assert_eq!(decode(&enc).unwrap(), entries);
        // Keep `Entry` compact: a loaded history of 500k listens stays 24 MB.
        assert_eq!(std::mem::size_of::<Entry>(), 48);
        assert!(!entries[1].counted() && entries[0].counted());
        let mut raw = Vec::new();
        for v in [1, 1, 0, 0, 0, 0, 9] { put(&mut raw, v); }
        let mut bad = vec![2];
        bad.extend(zstd::bulk::compress(&raw, 3).unwrap());
        assert!(decode(&bad).is_err(), "an unknown flag is refused rather than counted");
    }

    #[test]
    fn split_import_matches_single_batch() {
        let first = Entry { ts: 1000, track: 1, half_length: 100, heard: 42, ..Entry::default() };
        for next in [
            Entry { ts: 1060, track: 1, ..Entry::default() },
            Entry { ts: 1200, started_before: 190, track: 2, heard: 42, ..Entry::default() },
            Entry { ts: 5000, started_before: 4000, track: 1, ..Entry::default() },
        ] {
            let mut both = [first, next];
            mark_repeats(&[], &mut both);
            let stored = decode(&encode(&[first])).unwrap();
            let mut later = [next];
            mark_repeats(&stored, &mut later);
            assert_eq!(later[0].uncounted, Some(Uncounted::Duplicate));
            assert_eq!(both, [stored[0], later[0]]);
            assert_eq!(decode(&encode(&both)).unwrap(), both);
        }
    }

    #[test]
    fn late_end_time_can_match_a_play_before_the_latest_one() {
        let first = Entry { ts: 1000, track: 1, half_length: 100, ..Entry::default() };
        let second = Entry { ts: 1200, ..first };
        let delayed = Entry { ts: 1201, started_before: 201, ..first };
        let mut rows = [first, second, delayed];
        mark_repeats(&[], &mut rows);
        assert_eq!(rows[2].uncounted, Some(Uncounted::Duplicate));
        let mut tail = [delayed];
        mark_repeats(&decode(&encode(&rows[..2])).unwrap(), &mut tail);
        assert_eq!(tail[0], rows[2]);
    }

    #[test]
    fn repeats_of_one_play_count_once() {
        let row = |ts: i64, track: i32, started_before: u16, half_length: u8| Entry { ts, track, started_before, half_length, ..Entry::default() };
        let mut new = vec![
            row(1000, 1, 0, 100),   // Last.fm: started at 1000
            row(1190, 1, 190, 100), // Spotify's history: stopped at 1190 after 190 s, so the same play
            row(1200, 1, 0, 100),   // played again right after: a new play
            row(1205, 2, 0, 0),     // another track
            row(1220, 2, 0, 0),     // a second scrobbler 15 s later, no length known: within 30 s
            row(1300, 3, 0, 0),
        ];
        new[5].uncounted = Some(Uncounted::Skip);
        mark_repeats(&[], &mut new);
        let flags: Vec<_> = new.iter().map(|e| e.uncounted).collect();
        assert_eq!(flags, [None, Some(Uncounted::Duplicate), None, None, Some(Uncounted::Duplicate), Some(Uncounted::Skip)]);
        // The stored tail counts: a re-sent play right after it is a repeat, one an hour later isn't looked at.
        let stored = [row(5000, 7, 0, 0), row(1000, 8, 0, 0)];
        let mut later = vec![row(5010, 7, 0, 0), row(5011, 8, 0, 0)];
        mark_repeats(&stored, &mut later);
        assert_eq!(later.iter().map(|e| e.uncounted).collect::<Vec<_>>(), [Some(Uncounted::Duplicate), None]);
        // Two known artists with one name are namesakes; an unmapped row of either is the same play, and so is
        // one artist's title mapped to two recordings.
        let mut namesakes = vec![Entry { artist: 1, ..row(10, 4, 0, 0) }, Entry { artist: 2, ..row(10, 4, 0, 0) }, row(11, 4, 0, 0),
            Entry { artist: 1, recording: 8, ..row(500, 4, 0, 0) }, Entry { artist: 1, recording: 9, ..row(500, 4, 0, 0) }];
        mark_repeats(&[], &mut namesakes);
        assert_eq!(namesakes.iter().map(|e| e.uncounted).collect::<Vec<_>>(),
            [None, None, Some(Uncounted::Duplicate), None, Some(Uncounted::Duplicate)]);
    }

    #[test]
    fn copies_named_differently_and_namesakes_between_them() {
        let row = |ts: i64, track: i32, artist: i32, heard: u32| Entry { ts, track, artist, heard, ..Entry::default() };
        // The mapping renamed one copy ("Dios es un stalker" became a different version): what the player sent matches.
        let mut copies = vec![row(10, 1, 7, 99), row(10, 2, 7, 99), row(400, 2, 7, 99)];
        mark_repeats(&[], &mut copies);
        assert_eq!(copies.iter().map(|e| e.uncounted).collect::<Vec<_>>(), [None, Some(Uncounted::Duplicate), None]);
        // Namesakes A and B, then a second scrobbler's copy of A: still a repeat of A.
        let mut namesakes = vec![row(10, 4, 1, 0), row(15, 4, 2, 0), row(20, 4, 1, 0)];
        mark_repeats(&[], &mut namesakes);
        assert_eq!(namesakes.iter().map(|e| e.uncounted).collect::<Vec<_>>(), [None, None, Some(Uncounted::Duplicate)]);
    }
}

/// Properties over random histories; each guards a format bug class (lost fields, corrupt chunks panicking).
#[cfg(test)]
mod props {
    use proptest::prelude::*;

    use super::*;

    fn entries() -> impl Strategy<Value = Vec<Entry>> {
        let uncounted = prop_oneof![Just(None), Just(Some(Uncounted::Skip)), Just(Some(Uncounted::Duplicate))];
        prop::collection::vec((0i64..1 << 40, any::<i32>(), any::<i32>(), any::<i32>(), any::<i32>(), any::<u64>(), uncounted), 0..200)
            .prop_map(|rows| {
                let mut v: Vec<Entry> = rows.into_iter()
                    .map(|(ts, track, album, recording, artist, source, uncounted)| Entry { ts, track, album, recording, artist, source, uncounted, ..Entry::default() })
                    .collect();
                v.sort_by_key(|e| e.ts);
                v
            })
    }

    proptest! {
        #[test]
        fn every_stored_field_survives_a_round_trip(v in entries()) {
            prop_assert_eq!(decode(&encode(&v)).unwrap(), v);
        }

        #[test]
        fn varints_round_trip(x in any::<u64>()) {
            let mut buf = Vec::new();
            put(&mut buf, x);
            let mut pos = 0;
            prop_assert_eq!(get(&buf, &mut pos).unwrap(), x);
            prop_assert_eq!(pos, buf.len());
        }

        /// A corrupt chunk in the database is an error, never a panic that takes the command down.
        #[test]
        fn any_payload_decodes_or_errors(format in 0u8..4, raw in prop::collection::vec(any::<u8>(), 0..300)) {
            let mut data = if format == 0 { Vec::new() } else { vec![format] };
            data.extend(zstd::bulk::compress(&raw, 1).unwrap());
            let _ = decode(&data);
            let _ = decode(&raw);
        }
    }
}
