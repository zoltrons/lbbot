//! Public streaming platform detection, recording link extraction, and Discord application emoji sync.

use std::collections::HashMap;

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use reqwest::Url;
use serde_json::Value;
use twilight_model::{
    channel::message::EmojiReactionType,
    id::{Id, marker::ApplicationMarker},
};

use crate::lb::TrackMetadata;

/// Discord allows at most 8 Menu Action Items across all groups in an Overflow Menu.
pub(crate) const MAX_OVERFLOW_LINKS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Platform {
    Spotify,
    AppleMusic,
    YouTubeMusic,
    YouTube,
    Tidal,
    Deezer,
    Qobuz,
    Bandcamp,
    SoundCloud,
    AmazonMusic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TrackLink {
    pub platform: Platform,
    pub url: String,
}

impl Platform {
    pub(crate) const ALL: &'static [Self] = &[
        Self::Spotify,
        Self::AppleMusic,
        Self::YouTubeMusic,
        Self::YouTube,
        Self::Tidal,
        Self::Deezer,
        Self::Qobuz,
        Self::Bandcamp,
        Self::SoundCloud,
        Self::AmazonMusic,
    ];

    pub(crate) const fn emoji_name(self) -> &'static str {
        match self {
            Self::Spotify => "spotify",
            Self::AppleMusic => "apple_music",
            Self::YouTubeMusic => "youtube_music",
            Self::YouTube => "youtube",
            Self::Tidal => "tidal",
            Self::Deezer => "deezer",
            Self::Qobuz => "qobuz",
            Self::Bandcamp => "bandcamp",
            Self::SoundCloud => "soundcloud",
            Self::AmazonMusic => "amazon_music",
        }
    }

    const fn emoji_aliases(self) -> &'static [&'static str] {
        match self {
            Self::Spotify => &["spotify"],
            Self::AppleMusic => &["apple_music", "applemusic", "apple"],
            Self::YouTubeMusic => &["youtube_music", "youtubemusic", "yt_music", "ytmusic"],
            Self::YouTube => &["youtube", "yt"],
            Self::Tidal => &["tidal"],
            Self::Deezer => &["deezer"],
            Self::Qobuz => &["qobuz"],
            Self::Bandcamp => &["bandcamp"],
            Self::SoundCloud => &["soundcloud"],
            Self::AmazonMusic => &["amazon_music", "amazonmusic"],
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Spotify => "Spotify",
            Self::AppleMusic => "Apple Music",
            Self::YouTubeMusic => "YouTube Music",
            Self::YouTube => "YouTube",
            Self::Tidal => "TIDAL",
            Self::Deezer => "Deezer",
            Self::Qobuz => "Qobuz",
            Self::Bandcamp => "Bandcamp",
            Self::SoundCloud => "SoundCloud",
            Self::AmazonMusic => "Amazon Music",
        }
    }

    /// Maps a normalized service/player display name (e.g. `"Spotify"`, `"TIDAL"`) back to its `Platform`.
    pub(crate) fn from_service_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.label().eq_ignore_ascii_case(name.trim()))
    }

    const fn rank(self) -> usize {
        match self {
            Self::Spotify => 0,
            Self::AppleMusic => 1,
            Self::YouTubeMusic => 2,
            Self::YouTube => 3,
            Self::Tidal => 4,
            Self::Deezer => 5,
            Self::Qobuz => 6,
            Self::Bandcamp => 7,
            Self::SoundCloud => 8,
            Self::AmazonMusic => 9,
        }
    }

    /// Recognizes a public streaming/listening platform from a validated HTTPS URL.
    pub(crate) fn from_url(raw: &str) -> Option<(Self, String)> {
        let safe = crate::lb::safe_https_url(raw)?;
        if safe.len() > 512 {
            return None;
        }
        let parsed = Url::parse(&safe).ok()?;
        let host = parsed.host_str()?.to_ascii_lowercase();
        let platform = match host.as_str() {
            "open.spotify.com" => Self::Spotify,
            "music.apple.com" => Self::AppleMusic,
            "music.youtube.com" => Self::YouTubeMusic,
            "youtube.com" | "www.youtube.com" | "m.youtube.com" | "youtu.be" => Self::YouTube,
            "tidal.com" | "listen.tidal.com" | "www.tidal.com" => Self::Tidal,
            "deezer.com" | "www.deezer.com" => Self::Deezer,
            "qobuz.com" | "open.qobuz.com" | "play.qobuz.com" | "www.qobuz.com" => Self::Qobuz,
            "soundcloud.com" | "www.soundcloud.com" | "m.soundcloud.com" => Self::SoundCloud,
            h if h == "bandcamp.com" || h.ends_with(".bandcamp.com") => Self::Bandcamp,
            "music.amazon.com"
            | "music.amazon.co.uk"
            | "music.amazon.de"
            | "music.amazon.fr"
            | "music.amazon.it"
            | "music.amazon.es"
            | "music.amazon.ca"
            | "music.amazon.co.jp"
            | "music.amazon.com.au"
            | "music.amazon.com.br"
            | "music.amazon.in"
            | "music.amazon.com.mx"
            | "music.amazon.nl"
            | "music.amazon.pl"
            | "music.amazon.se" => Self::AmazonMusic,
            _ => return None,
        };
        Some((platform, safe))
    }

    /// Bundled 128×128 official brand icon PNG (Simple Icons / Wikimedia Commons / App Store), uploaded as a
    /// Discord application emoji on startup when missing.
    pub(crate) const fn icon_png(self) -> &'static [u8] {
        match self {
            Self::Spotify => include_bytes!("../assets/platforms/spotify.png"),
            Self::AppleMusic => include_bytes!("../assets/platforms/apple_music.png"),
            Self::YouTubeMusic => include_bytes!("../assets/platforms/youtube_music.png"),
            Self::YouTube => include_bytes!("../assets/platforms/youtube.png"),
            Self::Tidal => include_bytes!("../assets/platforms/tidal.png"),
            Self::Deezer => include_bytes!("../assets/platforms/deezer.png"),
            Self::Qobuz => include_bytes!("../assets/platforms/qobuz.png"),
            Self::Bandcamp => include_bytes!("../assets/platforms/bandcamp.png"),
            Self::SoundCloud => include_bytes!("../assets/platforms/soundcloud.png"),
            Self::AmazonMusic => include_bytes!("../assets/platforms/amazon_music.png"),
        }
    }
}

/// Formats a Discord emoji for inline Markdown (`<:name:id>`, `<a:name:id>`, or Unicode).
pub(crate) fn format_inline_emoji(emoji: &EmojiReactionType) -> String {
    match emoji {
        EmojiReactionType::Custom { animated, id, name } => {
            let prefix = if *animated { "a" } else { "" };
            let name = name.as_deref().unwrap_or("e");
            format!("<{prefix}:{name}:{id}>")
        }
        EmojiReactionType::Unicode { name } => name.clone(),
    }
}

/// Extracts deduplicated public streaming links from ListenBrainz `url_rels` or MusicBrainz `relations`.
pub(crate) fn extract_recording_links(entity: &Value) -> Vec<TrackLink> {
    let Some(rels) = entity["url_rels"].as_array().or_else(|| entity["relations"].as_array()) else {
        return Vec::new();
    };
    let mut by_platform: HashMap<Platform, String> = HashMap::new();
    let is_streaming = |rel: &Value| matches!(rel["type"].as_str(), Some("free streaming" | "streaming"));
    for prefer_streaming in [true, false] {
        for rel in rels {
            if rel["ended"].as_bool() == Some(true) || is_streaming(rel) != prefer_streaming {
                continue;
            }
            if let Some(url) = rel["url"].as_str().or_else(|| rel["url"]["resource"].as_str())
                && let Some((platform, safe)) = Platform::from_url(url)
            {
                by_platform.entry(platform).or_insert(safe);
            }
        }
    }
    let mut links: Vec<TrackLink> = by_platform.into_iter().map(|(platform, url)| TrackLink { platform, url }).collect();
    links.sort_by_key(|l| l.platform.rank());
    links
}

/// True when a MusicBrainz release has exactly one track across its media (so release-level streaming URLs are the track's own).
pub(crate) fn is_single_track_release(release: &Value) -> bool {
    let Some(media) = release["media"].as_array() else { return false };
    !media.is_empty() && media.iter().try_fold(0u64, |acc, m| acc.checked_add(m["track-count"].as_u64()?)) == Some(1)
}

/// Combines primary links with fallback links, keeping `primary` when both cover the same platform.
pub(crate) fn combine_links(primary: Vec<TrackLink>, fallback: Vec<TrackLink>) -> Vec<TrackLink> {
    let mut by_platform: HashMap<Platform, String> = HashMap::new();
    for link in primary.into_iter().chain(fallback) {
        by_platform.entry(link.platform).or_insert(link.url);
    }
    let mut links: Vec<TrackLink> = by_platform.into_iter().map(|(platform, url)| TrackLink { platform, url }).collect();
    links.sort_by_key(|l| l.platform.rank());
    links
}

/// Combines the listen's own public track URLs (`spotify_track`, `origin_url`) with links from ListenBrainz
/// recording metadata. The played platform stays first when present; at most `MAX_OVERFLOW_LINKS` links are returned.
pub(crate) fn merge_track_links(t: &TrackMetadata, recording_links: &[TrackLink]) -> Vec<TrackLink> {
    let mut by_platform: HashMap<Platform, String> = HashMap::new();
    let mut played_platform: Option<Platform> = None;

    if let Some(url) = t.origin_url.as_deref()
        && let Some((platform, safe)) = Platform::from_url(url)
    {
        played_platform = Some(platform);
        by_platform.insert(platform, safe);
    }
    if let Some(id) = t.spotify_track.as_deref() {
        let url = format!("https://open.spotify.com/track/{id}");
        if let Some((platform, safe)) = Platform::from_url(&url) {
            played_platform.get_or_insert(platform);
            by_platform.entry(platform).or_insert(safe);
        }
    }
    for link in recording_links {
        by_platform.entry(link.platform).or_insert_with(|| link.url.clone());
    }

    let mut links: Vec<TrackLink> = by_platform.into_iter().map(|(platform, url)| TrackLink { platform, url }).collect();
    links.sort_by_key(|l| (Some(l.platform) != played_platform, l.platform.rank()));
    links.truncate(MAX_OVERFLOW_LINKS);
    links
}

/// Loads existing Discord application emojis for supported platforms and uploads any missing ones
/// from the bundled official icon PNGs. Failures are logged and never block startup.
pub(crate) async fn sync_application_emojis(
    http: &twilight_http::Client,
    app_id: Id<ApplicationMarker>,
) -> HashMap<Platform, EmojiReactionType> {
    let mut found = HashMap::new();
    let existing = match http.get_application_emojis(app_id).await {
        Ok(resp) => match resp.model().await {
            Ok(list) => list.items,
            Err(e) => {
                tracing::warn!(error = %crate::bot::redacted(&e), "couldn't decode application emojis");
                return found;
            }
        },
        Err(e) => {
            tracing::warn!(error = %crate::bot::redacted(&e), "couldn't fetch application emojis");
            return found;
        }
    };

    for &platform in Platform::ALL {
        if let Some(emoji) = existing.iter().find(|e| {
            let lower = e.name.to_ascii_lowercase();
            platform.emoji_aliases().iter().any(|alias| *alias == lower)
        }) {
            found.insert(
                platform,
                EmojiReactionType::Custom {
                    animated: emoji.animated,
                    id: emoji.id,
                    name: Some(emoji.name.clone()),
                },
            );
            continue;
        }
        let data_uri = format!("data:image/png;base64,{}", B64.encode(platform.icon_png()));
        match http.add_application_emoji(app_id, platform.emoji_name(), &data_uri).await {
            Ok(resp) => match resp.model().await {
                Ok(emoji) => {
                    tracing::info!(platform = platform.emoji_name(), id = %emoji.id, "uploaded platform application emoji");
                    found.insert(
                        platform,
                        EmojiReactionType::Custom {
                            animated: emoji.animated,
                            id: emoji.id,
                            name: Some(emoji.name),
                        },
                    );
                }
                Err(e) => tracing::warn!(platform = platform.emoji_name(), error = %crate::bot::redacted(&e), "couldn't decode uploaded emoji"),
            },
            Err(e) => tracing::warn!(platform = platform.emoji_name(), error = %crate::bot::redacted(&e), "couldn't upload platform application emoji"),
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_deduplicates_recording_links() {
        let recording = serde_json::json!({
            "url_rels": [
                {"type": "purchase for download", "url": "https://music.apple.com/us/song/old"},
                {"type": "streaming", "url": "https://music.apple.com/us/song/432158347"},
                {"type": "streaming", "url": "https://open.qobuz.com/track/65045365"},
                {"type": "streaming", "url": "https://tidal.com/track/6548961"},
                {"type": "free streaming", "url": "https://open.spotify.com/track/4WEuEfFiczWxblHyuucSBL"},
                {"type": "free streaming", "url": "https://www.deezer.com/track/723393612"},
                {"type": "other", "url": "https://en.wikipedia.org/wiki/Song"}
            ]
        });
        let links = extract_recording_links(&recording);
        let pairs: Vec<(Platform, &str)> = links.iter().map(|l| (l.platform, l.url.as_str())).collect();
        assert_eq!(
            pairs,
            vec![
                (Platform::Spotify, "https://open.spotify.com/track/4WEuEfFiczWxblHyuucSBL"),
                (Platform::AppleMusic, "https://music.apple.com/us/song/432158347"),
                (Platform::Tidal, "https://tidal.com/track/6548961"),
                (Platform::Deezer, "https://www.deezer.com/track/723393612"),
                (Platform::Qobuz, "https://open.qobuz.com/track/65045365"),
            ]
        );
    }

    #[test]
    fn merge_prefers_played_platform_and_its_url() {
        let t = TrackMetadata {
            origin_url: Some("https://music.youtube.com/watch?v=abc".into()),
            ..Default::default()
        };
        let rec_links = vec![
            TrackLink { platform: Platform::Spotify, url: "https://open.spotify.com/track/1".into() },
            TrackLink { platform: Platform::YouTubeMusic, url: "https://music.youtube.com/watch?v=other".into() },
            TrackLink { platform: Platform::Tidal, url: "https://tidal.com/track/2".into() },
        ];
        let merged = merge_track_links(&t, &rec_links);
        assert_eq!(merged[0].platform, Platform::YouTubeMusic);
        assert_eq!(merged[0].url, "https://music.youtube.com/watch?v=abc");
        assert_eq!(merged[1].platform, Platform::Spotify);
        assert_eq!(merged[2].platform, Platform::Tidal);
    }

    #[test]
    fn from_url_rejects_spoofed_amazon_and_untrusted_hosts() {
        assert_eq!(Platform::from_url("https://music.amazon.com/albums/B001").map(|(p, _)| p), Some(Platform::AmazonMusic));
        assert_eq!(Platform::from_url("https://music.amazon.co.uk/albums/B001").map(|(p, _)| p), Some(Platform::AmazonMusic));
        assert_eq!(Platform::from_url("https://music.amazon.evil.com/phish"), None);
        assert_eq!(Platform::from_url("http://open.spotify.com/track/123"), None);
    }

    #[test]
    fn extracts_musicbrainz_relations_and_checks_single_track_release() {
        let mb_release = serde_json::json!({
            "media": [{"format": "Digital Media", "track-count": 1}],
            "relations": [
                {"type": "free streaming", "ended": true, "url": {"resource": "https://soundcloud.com/dead"}},
                {"type": "purchase for download", "ended": false, "url": {"resource": "https://www.youtube.com/watch?v=old"}},
                {"type": "free streaming", "ended": false, "url": {"resource": "https://www.youtube.com/watch?v=pdEZSC_oN-Q"}},
                {"type": "artist", "artist": {"id": "not-a-url"}}
            ]
        });
        assert!(is_single_track_release(&mb_release));
        let links = extract_recording_links(&mb_release);
        assert_eq!(links, vec![TrackLink { platform: Platform::YouTube, url: "https://www.youtube.com/watch?v=pdEZSC_oN-Q".into() }]);
        let album = serde_json::json!({"media": [{"track-count": 10}]});
        assert!(!is_single_track_release(&album));
        let partial = serde_json::json!({"media": [{"track-count": 1}, {}]});
        assert!(!is_single_track_release(&partial));
        let combined = combine_links(
            vec![TrackLink { platform: Platform::YouTube, url: "https://www.youtube.com/watch?v=rec".into() }],
            vec![
                TrackLink { platform: Platform::YouTube, url: "https://www.youtube.com/watch?v=rel".into() },
                TrackLink { platform: Platform::Bandcamp, url: "https://x.bandcamp.com/track/a".into() },
            ],
        );
        assert_eq!(combined.len(), 2);
        assert_eq!(combined[0], TrackLink { platform: Platform::YouTube, url: "https://www.youtube.com/watch?v=rec".into() });
        assert_eq!(combined[1].platform, Platform::Bandcamp);
    }

    #[test]
    fn all_bundled_platform_icons_are_valid_pngs() {
        for &p in Platform::ALL {
            let png = p.icon_png();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{} is not PNG", p.emoji_name());
            assert!(png.len() < 256 * 1024, "{} exceeds Discord 256 KiB emoji limit", p.emoji_name());
        }
    }
}
