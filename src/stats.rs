//! History commands' math: pure functions over a user's listens, oldest first. Times are Unix seconds; day
//! numbers count from 1970-01-01 in whatever time zone the caller turned them into (see `tz`).

use std::{cmp::Reverse, collections::{BTreeMap, HashMap}};

use foldhash::HashMap as FastMap;

use crate::history::Entry;

pub const DAY: i64 = 86_400;

/// Plays per key, most first (ties by key, so the output is stable).
pub fn top<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K) -> Vec<(i32, u32)> {
    ranked_keys(entries.iter().flat_map(key))
}

pub fn ranked_keys(keys: impl Iterator<Item = i32>) -> Vec<(i32, u32)> {
    let mut counts: FastMap<i32, u32> = FastMap::default();
    for k in keys {
        *counts.entry(k).or_default() += 1;
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// Each key's most played (track, album) pair, ties to the lowest ids: the names a chart looks its cover up by.
pub fn top_pairs<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K) -> HashMap<i32, (i32, i32)> {
    let mut counts: FastMap<(i32, i32, i32), u32> = FastMap::default();
    for e in entries {
        for k in key(e) {
            *counts.entry((k, e.recording_key(), e.album)).or_default() += 1;
        }
    }
    let mut best: FastMap<i32, (u32, i32, i32)> = FastMap::default();
    for ((k, track, album), n) in counts {
        let b = best.entry(k).or_insert((n, track, album));
        if (n, std::cmp::Reverse((track, album))) > (b.0, std::cmp::Reverse((b.1, b.2))) {
            *b = (n, track, album);
        }
    }
    best.into_iter().map(|(k, (_, track, album))| (k, (track, album))).collect()
}

/// The listens in [from, to).
pub fn range(entries: &[Entry], from: i64, to: i64) -> &[Entry] {
    let a = entries.partition_point(|e| e.ts < from);
    let b = entries.partition_point(|e| e.ts < to);
    &entries[a..b.max(a)]
}

/// The current streak: (key, how many of the newest listens share it, when it started). A listen with several
/// keys (credited artists) continues each of their runs; the longest wins, the first key on a tie.
pub fn streak<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K) -> Option<(i32, usize, i64)> {
    key(entries.last()?).into_iter()
        .map(|k| {
            let n = entries.iter().rev().take_while(|e| key(e).into_iter().any(|x| x == k)).count();
            (k, n, entries[entries.len() - n].ts)
        })
        .fold(None, |best: Option<(i32, usize, i64)>, s| if best.is_some_and(|b| b.1 >= s.1) { best } else { Some(s) })
}

/// The longest run of each key, at least `min` long, longest first: (key, length, start).
pub fn streaks<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K, min: usize) -> Vec<(i32, usize, i64)> {
    let mut best: FastMap<i32, (usize, i64)> = FastMap::default();
    // The runs still going: key → (length, start).
    let mut open: FastMap<i32, (usize, i64)> = FastMap::default();
    let mut next: FastMap<i32, (usize, i64)> = FastMap::default();
    let mut close = |k: i32, run: (usize, i64)| {
        let b = best.entry(k).or_insert((0, 0));
        if run.0 > b.0 {
            *b = run;
        }
    };
    for e in entries {
        for k in key(e) {
            let (n, start) = open.remove(&k).unwrap_or((0, e.ts));
            next.insert(k, (n + 1, start));
        }
        for (k, run) in open.drain() {
            close(k, run);
        }
        std::mem::swap(&mut open, &mut next);
    }
    for (k, run) in open {
        close(k, run);
    }
    let mut v: Vec<_> = best.into_iter().filter(|(_, (n, _))| *n >= min).map(|(k, (n, t))| (k, n, t)).collect();
    v.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    v
}

/// Each key's longest pause between two plays, longest first: (key, seconds, when they came back).
pub fn gaps<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K) -> Vec<(i32, i64, i64)> {
    let mut last: FastMap<i32, i64> = FastMap::default();
    let mut best: FastMap<i32, (i64, i64)> = FastMap::default();
    for e in entries {
        for k in key(e) {
            if let Some(prev) = last.insert(k, e.ts)
                && e.ts > prev
            {
                let b = best.entry(k).or_insert((0, 0));
                if e.ts - prev > b.0 {
                    *b = (e.ts - prev, e.ts);
                }
            }
        }
    }
    let mut v: Vec<_> = best.into_iter().map(|(k, (g, t))| (k, g, t)).collect();
    v.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// When each key was first played.
pub fn first_plays<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K) -> HashMap<i32, i64> {
    let mut first = HashMap::new();
    for e in entries {
        for k in key(e) {
            first.entry(k).or_insert(e.ts);
        }
    }
    first
}

/// fmbot's period words: (days back, label); `None` days = all time. `None` when `word` isn't a period.
pub fn period(word: &str) -> Option<(Option<i64>, String)> {
    let days = |d: i64, label: &str| Some((Some(d), label.to_owned()));
    match word.to_lowercase().as_str() {
        "w" | "week" | "weekly" => days(7, "week"),
        "m" | "month" | "monthly" => days(30, "month"),
        "q" | "quarter" | "quarterly" => days(90, "quarter"),
        "h" | "half" | "halfyear" => days(182, "half year"),
        "y" | "year" | "yearly" => days(365, "year"),
        "a" | "at" | "all" | "alltime" | "overall" => Some((None, "all time".to_owned())),
        w => {
            let n: i64 = w.strip_suffix('d')?.parse().ok().filter(|n| (1..=3650).contains(n))?;
            Some((Some(n), format!("{n} days")))
        }
    }
}

/// (year, month, day) of a day number counted from 1970-01-01. Days past jiff's range (years ±9999) clamp to its ends.
pub fn civil(days: i64) -> (i64, u32, u32) {
    let date = jiff::civil::Date::new(1970, 1, 1).unwrap().saturating_add(jiff::SignedDuration::from_hours(days.saturating_mul(24)));
    (i64::from(date.year()), date.month() as u32, date.day() as u32)
}

/// Day number of a date. A day past the month's end rolls over (Feb 30 → Mar 1); years clamp to jiff's ±9999.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let year = y.clamp(-9999, 9999) as i16;
    let first = jiff::civil::Date::new(year, m.clamp(1, 12) as i8, 1).unwrap();
    let date = first.saturating_add(jiff::SignedDuration::from_hours((i64::from(d) - 1) * 24));
    date.since((jiff::Unit::Day, jiff::civil::Date::new(1970, 1, 1).unwrap())).unwrap().get_days().into()
}

/// The same date as day `today` in each earlier year since `first_year`, newest first: (year, day).
/// February 29th only exists in leap years.
pub fn same_days(today: i64, first_year: i64) -> Vec<(i64, i64)> {
    let (y, m, d) = civil(today);
    (first_year..y).rev().map(|yy| (yy, days_from_civil(yy, m, d))).filter(|&(yy, day)| civil(day) == (yy, m, d)).collect()
}

/// Alistral's overdue factor. For keys played at least `min` times: the usual gap is (now - first play) / plays,
/// and the factor is how many of those gaps have passed since the last play. Over 1 means it's late.
/// (key, factor, last play, usual gap in seconds), most overdue first.
pub fn overdue<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K, now: i64, min: u32) -> Vec<(i32, f64, i64, i64)> {
    let mut seen: HashMap<i32, (i64, i64, u32)> = HashMap::new();
    for e in entries {
        for k in key(e) {
            let s = seen.entry(k).or_insert((e.ts, e.ts, 0));
            s.1 = e.ts;
            s.2 += 1;
        }
    }
    let mut v: Vec<_> = seen
        .into_iter()
        .filter(|(_, s)| s.2 >= min)
        .filter_map(|(k, (first, last, n))| {
            let gap = (now - first) / i64::from(n);
            (gap > 0).then(|| (k, (now - last) as f64 / gap as f64, last, gap))
        })
        .filter(|r| r.1 > 1.0)
        .collect();
    v.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// Keys played in [from, to) after a break: not played in the same length of time before `from`, but played
/// earlier. (key, plays in the period, last play before the break), most played first.
pub fn comebacks<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K, from: i64, to: i64) -> Vec<(i32, u32, i64)> {
    let away = from.saturating_sub(to.saturating_sub(from));
    let mut last_before: FastMap<i32, i64> = FastMap::default();
    for e in range(entries, i64::MIN, from) {
        for k in key(e) {
            last_before.insert(k, e.ts);
        }
    }
    top(range(entries, from, to), &key)
        .into_iter()
        .filter_map(|(k, n)| last_before.get(&k).filter(|t| **t < away).map(|t| (k, n, *t)))
        .collect()
}

/// Rank changes in the all-time top since `from`, for today's top `limit`: (key, rank now, rank at `from`, plays
/// since). Ranks start at 1; `None` = not played before. Only keys that climbed, biggest climb first; a new key
/// climbs from just below the old list.
pub fn movers<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K, from: i64, limit: usize) -> Vec<(i32, usize, Option<usize>, u32)> {
    let before = top(range(entries, i64::MIN, from), &key);
    let rank_before: FastMap<i32, usize> = before.iter().enumerate().map(|(i, (k, _))| (*k, i + 1)).collect();
    let mut since: FastMap<i32, u32> = FastMap::default();
    for e in range(entries, from, i64::MAX) {
        for k in key(e) {
            *since.entry(k).or_default() += 1;
        }
    }
    let mut v: Vec<_> = top(entries, &key)
        .into_iter()
        .take(limit)
        .enumerate()
        .filter_map(|(i, (k, _))| {
            let old = rank_before.get(&k).copied();
            old.is_none_or(|o| o > i + 1).then(|| (k, i + 1, old, since.get(&k).copied().unwrap_or(0)))
        })
        .collect();
    v.sort_unstable_by_key(|(k, now, old, _)| (Reverse(old.unwrap_or(before.len() + 1).saturating_sub(*now)), *now, *k));
    v
}

/// Each key's biggest day: (key, day, plays that day), biggest first. `day` turns a time into a day number.
pub fn binges<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K, day: impl Fn(i64) -> i64) -> Vec<(i32, i64, u32)> {
    let mut per_day: FastMap<(i32, i64), u32> = FastMap::default();
    for e in entries {
        for k in key(e) {
            *per_day.entry((k, day(e.ts))).or_default() += 1;
        }
    }
    let mut best: FastMap<i32, (i64, u32)> = FastMap::default();
    for ((k, d), n) in per_day {
        let b = best.entry(k).or_insert((d, 0));
        if n > b.1 || (n == b.1 && d < b.0) {
            *b = (d, n);
        }
    }
    let mut v: Vec<_> = best.into_iter().map(|(k, (d, n))| (k, d, n)).collect();
    v.sort_unstable_by_key(|(k, d, n)| (Reverse(*n), *d, *k));
    v
}

/// Artists with at least `min` plays, at least `share` of them one track: (artist, track, track plays, artist
/// plays), most played first.
pub fn one_track_artists<A: IntoIterator<Item = i32>, T: IntoIterator<Item = i32>>(
    entries: &[Entry], artist_of: impl Fn(&Entry) -> A, track_of: impl Fn(&Entry) -> T, min: u32, share: f64,
) -> Vec<(i32, i32, u32, u32)> {
    let mut artists: FastMap<i32, (u32, i32, u32)> = FastMap::default();
    let mut tracks: FastMap<(i32, i32), u32> = FastMap::default();
    for entry in entries {
        let Some(track) = track_of(entry).into_iter().next() else { continue };
        for artist in artist_of(entry) {
            *tracks.entry((artist, track)).or_default() += 1;
        }
    }
    for ((artist, track), n) in tracks {
        let row = artists.entry(artist).or_insert((0, track, 0));
        row.0 += n;
        if n > row.2 || (n == row.2 && track < row.1) { row.1 = track; row.2 = n; }
    }
    let mut v: Vec<_> = artists
        .into_iter()
        .filter(|(_, (total, _, n))| *total >= min && f64::from(*n) >= share * f64::from(*total))
        .map(|(a, (total, t, n))| (a, t, n, total))
        .collect();
    v.sort_unstable_by_key(|(a, _, _, total)| (Reverse(*total), *a));
    v
}

/// Plays per local weekday (Monday first) and hour. `local` turns a time into local wall-clock seconds.
pub fn clock(entries: &[Entry], local: impl Fn(i64) -> i64) -> [[u32; 24]; 7] {
    let mut grid = [[0u32; 24]; 7];
    for e in entries {
        let t = local(e.ts);
        // 1970-01-01 was a Thursday.
        let weekday = (t.div_euclid(DAY) + 3).rem_euclid(7) as usize;
        grid[weekday][(t.rem_euclid(DAY) / 3600) as usize] += 1;
    }
    grid
}

/// Plays per bucket, e.g. per year: `bucket` turns a time into the bucket's number.
pub fn buckets(entries: &[Entry], bucket: impl Fn(i64) -> i64) -> BTreeMap<i64, u32> {
    let mut out = BTreeMap::new();
    for e in entries {
        *out.entry(bucket(e.ts)).or_default() += 1;
    }
    out
}

/// 0 (everybody knows them) to 100 (nobody does): the play-weighted mean of each artist's place on a log scale
/// from 100,000 LB listeners (0, the iceberg's tip) down to 1 listener (100). `(plays, listeners)` in.
pub fn underground(artists: &[(u32, i64)]) -> f64 {
    let total: f64 = artists.iter().map(|a| f64::from(a.0)).sum();
    if total == 0.0 {
        return 0.0;
    }
    let depth = |listeners: i64| (100.0 * (1.0 - (listeners.max(1) as f64).log10() / 5.0)).clamp(0.0, 100.0);
    artists.iter().map(|&(plays, l)| f64::from(plays) * depth(l)).sum::<f64>() / total
}

/// Alistral's underrated score: up to 100 for a high place in your own top (`rank` 0 = your most played, 1000 and
/// below = 0) plus up to 100 for the share of all ListenBrainz listens that are yours. LB's count includes yours;
/// when it lags behind (0 or fewer than yours) you count as the only listener.
pub fn underrated(rank: usize, yours: i64, everyone: i64) -> f64 {
    let share = if everyone > 0 { (yours as f64 / everyone as f64).clamp(0.0, 1.0) } else { 1.0 };
    1000usize.saturating_sub(rank) as f64 / 10.0 + share * 100.0
}

/// The play-weighted average track length of `entries` from the known lengths (ms), and the share of plays that
/// had one. `None` when no length is known.
pub fn average_length(entries: &[Entry], length: impl Fn(i32) -> Option<i64>) -> Option<(f64, f64)> {
    let (sum, count) = entries.iter().filter_map(|e| length(e.recording_key())).fold((0i64, 0usize), |(s, c), l| (s + l, c + 1));
    (count > 0).then(|| (sum as f64 / count as f64, count as f64 / entries.len() as f64))
}

/// Time per key in ms, most first; `length` gives each play's length.
pub fn time_by<K: IntoIterator<Item = i32>>(entries: &[Entry], key: impl Fn(&Entry) -> K, length: impl Fn(&Entry) -> i64) -> Vec<(i32, i64)> {
    let mut out: FastMap<i32, i64> = FastMap::default();
    for e in entries {
        for k in key(e) {
            *out.entry(k).or_default() += length(e);
        }
    }
    let mut v: Vec<_> = out.into_iter().collect();
    v.sort_unstable_by_key(|(k, ms)| (Reverse(*ms), *k));
    v
}

/// Plays per decade of release (1990 = the 1990s) and the play-weighted mean release year. `(year, plays)` in.
pub fn decades(rows: &[(i32, u32)]) -> (BTreeMap<i32, u32>, Option<f64>) {
    let mut out: BTreeMap<i32, u32> = BTreeMap::new();
    let mut plays = 0u64;
    let mut weighted = 0.0f64;
    for &(year, n) in rows {
        let e = out.entry(year / 10 * 10).or_default();
        *e = e.saturating_add(n);
        plays += u64::from(n);
        weighted += f64::from(year) * f64::from(n);
    }
    let mean = (plays > 0).then(|| weighted / plays as f64);
    (out, mean)
}

/// The next round number above `n` for pace goals: the next 1,000 below 10,000, else the next 10,000.
pub fn next_goal(n: i64, small: bool) -> i64 {
    let step = match (small, n) {
        (true, n) if n < 100 => 10,
        (true, n) if n < 1000 => 100,
        (_, n) if n < 10_000 => 1000,
        _ => 10_000,
    };
    (n / step).saturating_add(1).saturating_mul(step)
}

/// The largest round milestone reached: 1, 10, 100, 1000…, then every 10,000.
pub fn last_milestone(n: i64) -> i64 {
    match n {
        n if n < 1 => 0,
        n if n < 10_000 => 10i64.pow(n.ilog10()) * (n / 10i64.pow(n.ilog10())),
        n => n / 10_000 * 10_000,
    }
}

/// Iceberg tiers by ListenBrainz listener count, top of the iceberg first.
pub const TIERS: [i64; 6] = [100_000, 25_000, 5_000, 1_000, 200, 0];

pub fn tier(listeners: i64) -> usize {
    TIERS.iter().position(|&min| listeners >= min).unwrap_or(TIERS.len() - 1)
}

/// How much two listeners' artist shares overlap, 0..=1: the sum over artists of the smaller share.
pub fn affinity<K: Eq + std::hash::Hash>(a: &HashMap<K, i64>, a_total: i64, b: &HashMap<K, i64>, b_total: i64) -> f64 {
    if a_total <= 0 || b_total <= 0 {
        return 0.0;
    }
    a.iter()
        .filter_map(|(k, pa)| b.get(k).map(|pb| (*pa as f64 / a_total as f64).min(*pb as f64 / b_total as f64)))
        .sum()
}

/// A contiguous listening session where consecutive listens are at most `max_gap` seconds apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    pub start_idx: usize,
    pub end_idx: usize,
    pub start_ts: i64,
    pub end_ts: i64,
    pub plays: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SessionSummary {
    pub count: usize,
    pub avg_plays: f64,
    pub longest_by_plays: Option<Session>,
    pub longest_by_span: Option<Session>,
}

/// Groups listens into sessions (a gap larger than `max_gap` seconds starts a new session).
pub fn sessions(entries: &[Entry], max_gap: i64) -> SessionSummary {
    if entries.is_empty() {
        return SessionSummary { count: 0, avg_plays: 0.0, longest_by_plays: None, longest_by_span: None };
    }
    let mut count = 0usize;
    let mut best_plays: Option<Session> = None;
    let mut best_span: Option<Session> = None;
    let mut start = 0usize;
    let mut flush = |start_idx: usize, end_idx: usize| {
        let s = Session {
            start_idx,
            end_idx,
            start_ts: entries[start_idx].ts,
            end_ts: entries[end_idx].ts,
            plays: end_idx - start_idx + 1,
        };
        count += 1;
        if best_plays.is_none_or(|b| s.plays > b.plays) {
            best_plays = Some(s);
        }
        if best_span.is_none_or(|b| s.end_ts.saturating_sub(s.start_ts) > b.end_ts.saturating_sub(b.start_ts)) {
            best_span = Some(s);
        }
    };
    for i in 1..entries.len() {
        if entries[i].ts.saturating_sub(entries[i - 1].ts) > max_gap {
            flush(start, i - 1);
            start = i;
        }
    }
    flush(start, entries.len() - 1);
    SessionSummary {
        count,
        avg_plays: entries.len() as f64 / count as f64,
        longest_by_plays: best_plays,
        longest_by_span: best_span,
    }
}

/// Calendar-day streak and drought stats in the user's local timezone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayStreakSummary {
    pub active_days: usize,
    pub longest_len: usize,
    pub longest_start: i64,
    pub longest_end: i64,
    pub current_len: usize,
    pub longest_drought: usize,
    pub drought_start: i64,
    pub drought_end: i64,
}

/// Computes longest consecutive active-day streak, current streak (counting up to `today` or `today - 1`),
/// and longest silent drought between two active days.
pub fn day_streaks(entries: &[Entry], day: impl Fn(i64) -> i64, today: i64) -> DayStreakSummary {
    let mut days: Vec<i64> = entries.iter().map(|e| day(e.ts)).collect();
    days.sort_unstable();
    days.dedup();
    if days.is_empty() {
        return DayStreakSummary::default();
    }
    let mut out = DayStreakSummary { active_days: days.len(), ..Default::default() };
    let (mut run_start, mut run_len) = (days[0], 1usize);
    for w in days.windows(2) {
        let gap = w[1] - w[0];
        if gap == 1 {
            run_len += 1;
        } else {
            if run_len > out.longest_len {
                (out.longest_len, out.longest_start, out.longest_end) = (run_len, run_start, w[0]);
            }
            let silent = (gap - 1).max(0) as usize;
            if silent > out.longest_drought {
                (out.longest_drought, out.drought_start, out.drought_end) = (silent, w[0] + 1, w[1] - 1);
            }
            (run_start, run_len) = (w[1], 1);
        }
    }
    let last = *days.last().unwrap();
    if run_len > out.longest_len {
        (out.longest_len, out.longest_start, out.longest_end) = (run_len, run_start, last);
    }
    // Current streak only counts days up to `today`, ignoring any future-dated imported listens.
    let upto_today = days.partition_point(|&d| d <= today);
    if upto_today > 0 && days[upto_today - 1] >= today - 1 {
        let mut cur = 1usize;
        for i in (1..upto_today).rev() {
            if days[i] - days[i - 1] == 1 {
                cur += 1;
            } else {
                break;
            }
        }
        out.current_len = cur;
    }
    out
}

/// Most loyal keys: played at least `min_plays` times, ranked by distinct years listened, then lifespan, then plays.
/// Returns `(key, plays, span_secs, distinct_years, first_ts, last_ts)`.
pub fn loyalty<K: IntoIterator<Item = i32>>(
    entries: &[Entry], key: impl Fn(&Entry) -> K, year: impl Fn(i64) -> i64, min_plays: u32,
) -> Vec<(i32, u32, i64, usize, i64, i64)> {
    // Entries are oldest-first, so `year(e.ts)` is monotonic; tracking `(last_year, distinct_years)` avoids
    // allocating a HashSet per artist.
    let mut seen: FastMap<i32, (u32, i64, i64, i64, usize)> = FastMap::default();
    for e in entries {
        let y = year(e.ts);
        for k in key(e) {
            let s = seen.entry(k).or_insert((0, e.ts, e.ts, y, 1));
            s.0 += 1;
            s.2 = e.ts;
            if y != s.3 {
                s.3 = y;
                s.4 += 1;
            }
        }
    }
    let mut v: Vec<_> = seen
        .into_iter()
        .filter(|(_, (plays, ..))| *plays >= min_plays)
        .map(|(k, (plays, first, last, _, years))| (k, plays, last.saturating_sub(first), years, first, last))
        .collect();
    v.sort_unstable_by_key(|&(k, plays, span, years, ..)| (Reverse(years), Reverse(span), Reverse(plays), k));
    v
}

/// Keys you used to play at least `min_plays` times but haven't played in `silent_secs`: `(key, plays, last_ts)`.
pub fn ghosted<K: IntoIterator<Item = i32>>(
    entries: &[Entry], key: impl Fn(&Entry) -> K, now: i64, min_plays: u32, silent_secs: i64,
) -> Vec<(i32, u32, i64)> {
    let cutoff = now.saturating_sub(silent_secs);
    let mut seen: FastMap<i32, (u32, i64)> = FastMap::default();
    for e in entries {
        for k in key(e) {
            let s = seen.entry(k).or_insert((0, e.ts));
            s.0 += 1;
            s.1 = e.ts;
        }
    }
    let mut v: Vec<_> = seen
        .into_iter()
        .filter(|(_, (plays, last))| *plays >= min_plays && *last < cutoff)
        .map(|(k, (plays, last))| (k, plays, last))
        .collect();
    v.sort_unstable_by_key(|&(k, plays, last)| (Reverse(plays), last, k));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(ts: i64, track: i32) -> Entry {
        Entry { ts, track, ..Entry::default() }
    }

    #[test]
    fn top_pairs_pick_the_most_played_then_lowest_ids() {
        let p = |track, album| Entry { track, album, ..Entry::default() };
        // Album 7: track 2 twice beats track 1 once; album 8: a tie goes to the lower track id.
        let h = [p(1, 7), p(2, 7), p(2, 7), p(5, 8), p(4, 8)];
        let pairs = top_pairs(&h, |x| Some(x.album));
        assert_eq!((pairs[&7], pairs[&8]), ((2, 7), (4, 8)));
        // By track: the album it was played from most.
        let h = [p(3, 9), p(3, 6), p(3, 9)];
        assert_eq!(top_pairs(&h, |x| Some(x.track))[&3], (3, 9));
    }

    #[test]
    fn runs_gaps_and_tops() {
        let h = [e(10, 1), e(20, 1), e(30, 2), e(40, 1), e(50, 1), e(60, 1), e(1000, 2)];
        let key = |x: &Entry| Some(x.track);
        assert_eq!(top(&h, key), [(1, 5), (2, 2)]);
        assert_eq!(streak(&h, key), Some((2, 1, 1000)));
        assert_eq!(streak(&h[..6], key), Some((1, 3, 40)));
        assert_eq!(streaks(&h, key, 2), [(1, 3, 40)]);
        assert_eq!(gaps(&h, key), [(2, 970, 1000), (1, 20, 40)]);
        assert_eq!(range(&h, 20, 50).len(), 3);
        assert_eq!(range(&h, 50, 20).len(), 0);
        assert_eq!(first_plays(&h, key)[&2], 30);
    }

    #[test]
    fn a_listen_with_several_keys_counts_for_each() {
        // Tracks 1 and 2 credit artists 10 and 20; track 3 only 10.
        let artists = |x: &Entry| match x.track { 1 | 2 => vec![10, 20], _ => vec![10] };
        let h = [e(0, 1), e(10, 2), e(20, 3), e(30, 1), e(40, 2)];
        assert_eq!(top(&h, artists), [(10, 5), (20, 4)]);
        assert_eq!(streaks(&h, artists, 2), [(10, 5, 0), (20, 2, 0)]);
        assert_eq!(streak(&h, artists), Some((10, 5, 0)));
        assert_eq!(streak(&h[3..], |x: &Entry| if x.track == 1 { vec![20, 10] } else { vec![10] }), Some((10, 2, 30)));
        assert_eq!(gaps(&h, artists)[0], (20, 20, 30));
        assert_eq!(one_track_artists(&h, artists, |x: &Entry| Some(x.track), 1, 0.0).len(), 2);
    }

    #[test]
    fn dates_and_goals() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(19_723), (2024, 1, 1));
        assert_eq!(civil(19_782), (2024, 2, 29));
        assert_eq!(days_from_civil(2024, 1, 1) * DAY, 1_704_067_200);
        assert_eq!(days_from_civil(2000, 1, 1) * DAY, 946_684_800);
        assert_eq!(days_from_civil(2024, 2, 29), 19_782);
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2023, 2, 29), days_from_civil(2023, 3, 1), "rolls over");
        for day in (-700_000..2_900_000).step_by(997) {
            let (y, m, d) = civil(day);
            assert_eq!(days_from_civil(y, m, d), day);
        }
        // A typed year out of range clamps instead of panicking.
        assert_eq!(civil(days_from_civil(99_999, 1, 1)).0, 9999);
        // Day 19_782 is 2024-02-29: earlier leap years only.
        assert_eq!(same_days(19_782, 2015), [(2020, days_from_civil(2020, 2, 29)), (2016, days_from_civil(2016, 2, 29))]);
        assert_eq!(same_days(19_723, 2022).iter().map(|d| d.0).collect::<Vec<_>>(), [2023, 2022]);
        assert_eq!(next_goal(12_345, false), 20_000);
        assert_eq!(next_goal(999, false), 1000);
        assert_eq!(next_goal(42, true), 50);
        assert_eq!(last_milestone(12_345), 10_000);
        assert_eq!(last_milestone(4_321), 4_000);
        assert_eq!(last_milestone(7), 7);
        assert_eq!(period("30d"), Some((Some(30), "30 days".into())));
        assert_eq!(period("alltime"), Some((None, "all time".into())));
        assert_eq!(period("radiohead"), None);
        assert_eq!(tier(2_000_000), 0);
        assert_eq!(tier(3), 5);
    }

    #[test]
    fn alistral_stats() {
        let day = |d: i64| d * DAY;
        // Track 1: 10 plays over days 0-9 (usually every 3 days by day 30), track 2: 5 plays on day 0 (every 6 days).
        let mut h: Vec<Entry> = (0..10).map(|d| e(day(d), 1)).collect();
        h.extend((0..5).map(|i| e(i, 2)));
        h.sort_by_key(|x| x.ts);
        let key = |x: &Entry| Some(x.track);
        let od = overdue(&h, key, day(30), 5);
        assert_eq!(od.iter().map(|r| r.0).collect::<Vec<_>>(), [1, 2]);
        assert!((od[0].1 - 7.0).abs() < 1e-9, "21 days since, usually every 3 days: {od:?}");
        assert!(overdue(&h, key, day(30), 11).is_empty(), "fewer plays than the minimum");

        // Track 3: played on day 0, away, back on days 60-61; track 4 played all along.
        let h = [e(0, 3), e(day(1), 4), e(day(50), 4), e(day(60), 3), e(day(61), 3), e(day(61), 4)];
        assert_eq!(comebacks(&h, key, day(55), day(65)), [(3, 2, 0)]);
        assert!(comebacks(&h, key, day(10), day(65)).is_empty(), "the break must be as long as the period");

        let h = [e(1, 5), e(2, 5), e(3, 6), e(10, 7), e(11, 7), e(12, 7), e(13, 6), e(14, 6)];
        // Before 10: 5 (2 plays), 6 (1). Now: 6 (3), 7 (3), 5 (2).
        assert_eq!(movers(&h, key, 10, 10), [(6, 1, Some(2), 2), (7, 2, None, 3)]);
        assert_eq!(movers(&h, key, 100, 10), [], "nothing moved without new plays");

        let h = [e(0, 1), e(10, 1), e(day(1), 2), e(day(1) + 5, 2), e(day(1) + 9, 2), e(day(2), 1)];
        assert_eq!(binges(&h, key, |t| t.div_euclid(DAY)), [(2, 1, 3), (1, 0, 2)]);
        let artist_of = |t: i32| Some(if t == 1 { 100 } else { 200 });
        let h = [e(0, 1), e(1, 1), e(2, 1), e(3, 1), e(4, 2)];
        assert_eq!(one_track_artists(&h, |e| artist_of(e.track), key, 2, 0.8), [(100, 1, 4, 4)]);

        // 1970-01-05 was a Monday; 13:00 UTC is 16:00 three hours ahead.
        let grid = clock(&[e(day(4) + 13 * 3600, 1)], |t| t + 3 * 3600);
        assert_eq!(grid[0][16], 1);
        assert_eq!(grid.iter().flatten().sum::<u32>(), 1);
        assert_eq!(buckets(&[e(0, 1), e(day(400), 1), e(day(401), 1)], |t| civil(t.div_euclid(DAY)).0), BTreeMap::from([(1970, 1), (1971, 2)]));

        assert_eq!(underground(&[(10, 100_000)]), 0.0);
        assert_eq!(underground(&[(10, 1)]), 100.0);
        assert!((underground(&[(1, 1), (1, 100_000)]) - 50.0).abs() < 1e-9);
        assert_eq!(underground(&[]), 0.0);
        assert!((underrated(0, 50, 100) - 150.0).abs() < 1e-9);
        assert!((underrated(2000, 10, 0) - 100.0).abs() < 1e-9, "no LB count yet: the only listener");
        assert!((underrated(999, 300, 100) - 100.1).abs() < 1e-9, "share capped at 100%");

        let h = [e(0, 1), e(1, 1), e(2, 2)];
        let len = |t: i32| (t == 1).then_some(200_000);
        assert_eq!(average_length(&h, len), Some((200_000.0, 2.0 / 3.0)));
        assert_eq!(average_length(&h, |_| None), None);
        assert_eq!(time_by(&h, key, |x| len(x.track).unwrap_or(100_000)), [(1, 400_000), (2, 100_000)]);
        let (by_decade, mean) = decades(&[(1994, 3), (1999, 1), (2012, 4)]);
        assert_eq!(by_decade, BTreeMap::from([(1990, 4), (2010, 4)]));
        assert!((mean.unwrap() - 2003.625).abs() < 1e-9);
    }

    #[test]
    fn affinity_is_symmetric_overlap() {
        let a = HashMap::from([(1, 50), (2, 50)]);
        let b = HashMap::from([(1, 10)]);
        assert!((affinity(&a, 100, &b, 10) - 0.5).abs() < 1e-9);
        assert!((affinity(&a, 100, &a, 100) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn gaps_movers_and_clock_edge_cases() {
        let key = |x: &Entry| Some(x.track);
        // Same-second plays must not emit a bogus 0-second gap with ts = 0.
        assert!(gaps(&[e(100, 1), e(100, 1)], key).is_empty());

        // Empty-before movers ties break by lower current rank (`now`), not lower key id.
        let h = [e(10, 200), e(11, 200), e(12, 100)];
        assert_eq!(movers(&h, key, 10, 10), [(200, 1, None, 2), (100, 2, None, 1)]);

        // Tie on climb distance (+1): rank 1 outranks rank 2.
        let h = [e(1, 1), e(2, 1), e(3, 2), e(4, 3), e(5, 3), e(6, 4), e(10, 2), e(11, 2), e(12, 4), e(13, 4)];
        // Before 10: #1=1 (2), #2=3 (2), #3=2 (1), #4=4 (1). Now: #1=2 (3), #2=4 (3), #3=1 (2), #4=3 (2).
        // 2 climbed 3->1 (+2), 4 climbed 4->2 (+2); current rank #1 precedes #2 even if id differs.
        let m = movers(&h, key, 10, 10);
        assert_eq!(m[0].0, 2);
        assert_eq!(m[1].0, 4);

        // Pre-1970 negative local time: UTC 1970-01-01 00:00 (Thu) shifted -5h is Wed (day index 2) 19:00.
        let grid = clock(&[e(0, 1)], |t| t - 5 * 3600);
        assert_eq!(grid[2][19], 1);
    }

    #[test]
    fn sessions_day_streaks_loyalty_and_ghosted() {
        // Two sessions: 3 listens 10m apart, then a 2h gap, then 2 listens 5m apart.
        let h = [e(0, 1), e(600, 1), e(1200, 2), e(8400, 1), e(8700, 2)];
        let s = sessions(&h, 1800);
        assert_eq!(s.count, 2);
        assert_eq!(s.longest_by_plays.unwrap().plays, 3);
        assert_eq!(s.longest_by_span.unwrap().end_ts - s.longest_by_span.unwrap().start_ts, 1200);

        // Active days: 1, 2, 3 (streak 3), silent 4..=8 (drought 5), active 9, 10 (current streak 2 on day 10).
        let h = [e(DAY, 1), e(2 * DAY, 1), e(3 * DAY, 1), e(9 * DAY, 1), e(10 * DAY, 1)];
        let ds = day_streaks(&h, |t| t.div_euclid(DAY), 10);
        assert_eq!((ds.active_days, ds.longest_len, ds.current_len, ds.longest_drought), (5, 3, 2, 5));

        // Loyalty & ghosted.
        let h = [e(0, 1), e(400 * DAY, 1), e(800 * DAY, 1), e(10, 2), e(20, 2), e(30, 2)];
        let l = loyalty(&h, |x| Some(x.track), |t| civil(t.div_euclid(DAY)).0, 3);
        assert_eq!(l[0].0, 1);
        assert_eq!(l[0].3, 3);
        let g = ghosted(&h, |x| Some(x.track), 800 * DAY, 3, 180 * DAY);
        assert_eq!(g, [(2, 3, 30)]);
    }

    proptest::proptest! {
        #[test]
        fn prop_stats_invariants(
            rows in proptest::collection::vec((0i64..2_000_000_000, 1i32..30), 0..120),
            split in 0i64..2_000_000_000,
            max_gap in 1i64..10_000,
        ) {
            let mut entries: Vec<Entry> = rows.into_iter().map(|(ts, track)| e(ts, track)).collect();
            entries.sort_by_key(|x| x.ts);
            let key = |x: &Entry| Some(x.track);

            // gaps: strictly positive durations
            for &(_, gap, _) in &gaps(&entries, key) {
                proptest::prop_assert!(gap > 0);
            }

            // movers: every item strictly climbed
            for &(_, now_rank, old_rank, _) in &movers(&entries, key, split, 20) {
                proptest::prop_assert!(old_rank.is_none_or(|o| o > now_rank));
            }

            // clock: total equals entries.len() even with negative offsets
            let grid = clock(&entries, |t| t - 10 * 3600);
            let total: u32 = grid.iter().flat_map(|row| row.iter()).sum();
            proptest::prop_assert_eq!(total as usize, entries.len());

            // sessions invariants
            let s = sessions(&entries, max_gap);
            if entries.is_empty() {
                proptest::prop_assert_eq!(s.count, 0);
            } else {
                proptest::prop_assert!(s.count >= 1);
                proptest::prop_assert!(s.avg_plays >= 1.0);
                proptest::prop_assert!(s.longest_by_plays.unwrap().plays <= entries.len());
            }

            // loyalty fast path matches HashSet reference on chronological input
            let fast = loyalty(&entries, key, |t| civil(t.div_euclid(DAY)).0, 1);
            let mut ref_years: HashMap<i32, std::collections::HashSet<i64>> = HashMap::new();
            for x in &entries {
                ref_years.entry(x.track).or_default().insert(civil(x.ts.div_euclid(DAY)).0);
            }
            for (k, _, _, years, _, _) in fast {
                proptest::prop_assert_eq!(years, ref_years[&k].len());
            }
        }

        #[test]
        fn prop_extreme_numeric_invariants(
            n in proptest::prelude::any::<i64>(),
            small in proptest::prelude::any::<bool>(),
            rank in 0usize..2000,
            yours in proptest::prelude::any::<i64>(),
            everyone in proptest::prelude::any::<i64>(),
            from in proptest::prelude::any::<i64>(),
            to in proptest::prelude::any::<i64>(),
        ) {
            let g = next_goal(n, small);
            if (0..i64::MAX - 20_000).contains(&n) {
                proptest::prop_assert!(g > n);
            }
            let u = underrated(rank, yours, everyone);
            proptest::prop_assert!((0.0..=200.0).contains(&u), "underrated out of bounds: {u}");
            let _ = comebacks(&[], |x: &Entry| Some(x.track), from, to);
            let (_, mean) = decades(&[(2000, u32::MAX), (2010, u32::MAX)]);
            proptest::prop_assert!(mean.is_some());
        }
    }
}
