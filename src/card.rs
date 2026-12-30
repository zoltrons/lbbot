//! Replies as fmbot's Components V2 cards. Commands still build an `Embed`; `card` lays it out the way fmbot does:
//! one container in the accent colour, the picture on top, the header with the cover beside it, the text, then the
//! small footer, with the buttons inside the card (a lone button sits beside the footer).

use serde::Serialize;
use twilight_model::channel::message::{
    Component, Embed, EmojiReactionType, MessageFlags,
    component::{
        Container, MediaGallery, MediaGalleryItem, Section, Separator, SeparatorSpacingSize, TextDisplay, Thumbnail,
        UnfurledMediaItem,
    },
};

use crate::bot::{escape, link_text};

pub(crate) const V2: MessageFlags = MessageFlags::IS_COMPONENTS_V2;
/// Discord allows this much text in a whole message.
const MESSAGE_TEXT: usize = 4000;
/// twilight's limit for one text display.
const TEXT: usize = 2000;
/// Discord Thumbnail `size` value: `1` = Large (stays full-size instead of shrinking on narrow layouts).
/// Added in Discord's Dec 17, 2026 Components V2 update (`twilight-model 0.18` predates this field).
pub(crate) const THUMBNAIL_SIZE_LARGE: u8 = 1;
/// Discord Overflow Menu component type (`25`, added Dec 17, 2026).
pub(crate) const OVERFLOW_MENU_TYPE: u8 = 25;
/// Discord Menu Action Item component type (`26`, added Dec 17, 2026).
pub(crate) const MENU_ACTION_ITEM_TYPE: u8 = 26;
/// Discord Menu Action Item style for Link (`3`).
pub(crate) const MENU_ACTION_ITEM_STYLE_LINK: u8 = 3;
/// Discord Color Picker modal component type (`28`, added Dec 17, 2026).
pub(crate) const COLOR_PICKER_TYPE: u8 = 28;

/// Builds a Discord Modal (`type: 9`) payload containing a Color Picker (`type: 28`) inside a Label (`type: 18`),
/// per Discord's Dec 17, 2026 Components reference (`twilight-model 0.18` predates `type: 28`).
pub(crate) fn color_picker_modal_json(custom_id: &str, title: &str, default_rgb: u32) -> serde_json::Value {
    serde_json::json!({
        "type": 9,
        "data": {
            "custom_id": custom_id,
            "title": title,
            "components": [
                {
                    "type": 18,
                    "label": "Album cover color",
                    "description": "Pick a color to find ListenBrainz releases with matching cover art.",
                    "component": {
                        "type": COLOR_PICKER_TYPE,
                        "custom_id": "color",
                        "required": true,
                        "default": default_rgb & 0xFF_FFFF,
                    }
                }
            ]
        }
    })
}

/// Sends a raw JSON interaction callback (such as a modal with a Color Picker `type: 28`) using `twilight_http`'s
/// interaction callback route and headers.
pub(crate) async fn send_raw_interaction_callback(
    http: &twilight_http::Client,
    app_id: twilight_model::id::Id<twilight_model::id::marker::ApplicationMarker>,
    interaction_id: twilight_model::id::Id<twilight_model::id::marker::InteractionMarker>,
    interaction_token: &str,
    payload: &serde_json::Value,
) -> anyhow::Result<()> {
    use twilight_http::request::TryIntoRequest as _;
    let dummy = twilight_model::http::interaction::InteractionResponse {
        kind: twilight_model::http::interaction::InteractionResponseType::Pong,
        data: None,
    };
    let built = http.interaction(app_id).create_response(interaction_id, interaction_token, &dummy).try_into_request()?;
    let body = serde_json::to_vec(payload)?;
    let mut rb = twilight_http::request::RequestBuilder::raw(built.method(), built.path().to_owned())
        .use_authorization_token(built.use_authorization_token())
        .body(body);
    if let Some(headers) = built.headers() {
        rb = rb.headers(headers.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    http.request::<twilight_http::response::marker::EmptyBody>(rb.build()?).await?;
    Ok(())
}

/// Extracts submitted Color Picker (`type: 28`) RGB values from a raw Gateway `INTERACTION_CREATE` JSON message
/// before `twilight-model 0.18` discards them into `ModalInteractionComponent::Unknown(28)`.
pub(crate) fn extract_color_picker_values(raw_json: &str) -> std::collections::HashMap<String, Option<u32>> {
    let mut out = std::collections::HashMap::new();
    if (!raw_json.contains("\"type\":28") && !raw_json.contains("\"type\": 28"))
        || (raw_json.contains("\"t\":") && !raw_json.contains("INTERACTION_CREATE"))
    {
        return out;
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw_json) else { return out };
    if let Some(t) = val.get("t").and_then(serde_json::Value::as_str)
        && t != "INTERACTION_CREATE"
    {
        return out;
    }
    fn walk(v: &serde_json::Value, out: &mut std::collections::HashMap<String, Option<u32>>) {
        match v {
            serde_json::Value::Array(items) => {
                for item in items {
                    walk(item, out);
                }
            }
            serde_json::Value::Object(map) => {
                if map.get("type").and_then(serde_json::Value::as_u64) == Some(u64::from(COLOR_PICKER_TYPE))
                    && let Some(id) = map.get("custom_id").and_then(serde_json::Value::as_str)
                {
                    let rgb = map
                        .get("value")
                        .and_then(serde_json::Value::as_u64)
                        .filter(|&n| n <= 0xFF_FFFF)
                        .map(|n| n as u32);
                    out.insert(id.to_owned(), rgb);
                }
                if let Some(child) = map.get("component") {
                    walk(child, out);
                }
                if let Some(children) = map.get("components") {
                    walk(children, out);
                }
            }
            _ => {}
        }
    }
    if let Some(components) = val.pointer("/d/data/components").or_else(|| val.pointer("/data/components")) {
        walk(components, &mut out);
    }
    out
}

/// Discord Overflow Menu (`type: 25`), placed in an Action Row alongside buttons or in its own Action Row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct OverflowMenu {
    #[serde(rename = "type")]
    pub kind: u8,
    pub groups: Vec<OverflowMenuGroup>,
}

/// Overflow Menu Group Structure (`label?` + `components`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct OverflowMenuGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub components: Vec<MenuActionItem>,
}

/// Menu Action Item (`type: 26`), currently used for Link items (`style: 3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct MenuActionItem {
    #[serde(rename = "type")]
    pub kind: u8,
    pub label: String,
    pub style: u8,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<MenuEmoji>,
}

/// Partial emoji object accepted by Menu Action Items (`id`, `name`, `animated`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct MenuEmoji {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animated: Option<bool>,
}

impl From<&EmojiReactionType> for MenuEmoji {
    fn from(emoji: &EmojiReactionType) -> Self {
        match emoji {
            EmojiReactionType::Custom { animated, id, name } => Self {
                id: Some(id.to_string()),
                name: name.clone(),
                animated: Some(*animated),
            },
            EmojiReactionType::Unicode { name } => Self {
                id: None,
                name: Some(name.clone()),
                animated: None,
            },
        }
    }
}

/// Sends a `twilight_http` message/interaction request after setting `"size": 1` (Large) on every
/// Components V2 Thumbnail (`"type": 11`) in its JSON body so album covers stay full-size on all viewports.
pub(crate) async fn send<T: Unpin>(
    http: &twilight_http::Client,
    req: impl twilight_http::request::TryIntoRequest,
) -> Result<twilight_http::Response<T>, twilight_http::Error> {
    send_with_overflow(http, req, None).await
}

/// Like `send`, also injecting an Overflow Menu (`type: 25`) into the last top-level Action Row (or a new
/// top-level Action Row when none has room) because `twilight-model 0.18` predates Dec 17, 2026 components.
pub(crate) async fn send_with_overflow<T: Unpin>(
    http: &twilight_http::Client,
    req: impl twilight_http::request::TryIntoRequest,
    overflow: Option<&OverflowMenu>,
) -> Result<twilight_http::Response<T>, twilight_http::Error> {
    let mut built = req.try_into_request()?;
    if let Some(body) = built.body()
        && let Some(patched) = patch_payload(body, overflow)
    {
        let mut rb = twilight_http::request::RequestBuilder::raw(built.method(), built.path().to_owned())
            .use_authorization_token(built.use_authorization_token())
            .body(patched);
        if let Some(headers) = built.headers() {
            rb = rb.headers(headers.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        built = rb.build()?;
    }
    http.request(built).await
}

fn top_level_components_mut(value: &mut serde_json::Value) -> Option<&mut Vec<serde_json::Value>> {
    if value.get("components").is_some_and(serde_json::Value::is_array) {
        return value["components"].as_array_mut();
    }
    value.get_mut("data")?.get_mut("components")?.as_array_mut()
}

/// Patches outgoing Components V2 JSON payloads: sets `"size": THUMBNAIL_SIZE_LARGE` on every Thumbnail
/// (`"type": 11`) and injects an optional Overflow Menu (`"type": 25`) into the top-level Action Row.
fn patch_payload(body: &[u8], overflow: Option<&OverflowMenu>) -> Option<Vec<u8>> {
    let has_thumb = body.windows(10).any(|w| w == br#""type":11,"# || w == br#""type":11}"#);
    if !has_thumb && overflow.is_none() {
        return None;
    }
    let mut value: serde_json::Value = serde_json::from_slice(body).ok()?;
    fn walk(v: &mut serde_json::Value) -> bool {
        let mut changed = false;
        match v {
            serde_json::Value::Array(items) => {
                for item in items {
                    changed |= walk(item);
                }
            }
            serde_json::Value::Object(map) => {
                if map.get("type").and_then(serde_json::Value::as_u64) == Some(11)
                    && map.contains_key("media")
                    && !map.contains_key("size")
                {
                    map.insert("size".into(), THUMBNAIL_SIZE_LARGE.into());
                    changed = true;
                }
                for val in map.values_mut() {
                    changed |= walk(val);
                }
            }
            _ => {}
        }
        changed
    }
    let mut changed = if has_thumb { walk(&mut value) } else { false };
    if let Some(menu) = overflow
        && let Ok(menu_val) = serde_json::to_value(menu)
        && let Some(components) = top_level_components_mut(&mut value)
    {
        let appended = components.last_mut().is_some_and(|last| {
            if last.get("type").and_then(serde_json::Value::as_u64) == Some(1)
                && let Some(children) = last.get_mut("components").and_then(serde_json::Value::as_array_mut)
                && children.len() < 5
                && children.iter().all(|c| matches!(c.get("type").and_then(serde_json::Value::as_u64), Some(2 | 25)))
            {
                children.push(menu_val.clone());
                true
            } else {
                false
            }
        });
        if !appended {
            components.push(serde_json::json!({ "type": 1, "components": [menu_val] }));
        }
        changed = true;
    }
    if !changed {
        return None;
    }
    serde_json::to_vec(&value).ok()
}

pub(crate) fn card(e: &Embed, rows: &[Component]) -> Vec<Component> {
    card_with_reexport(e, rows, None)
}

/// Like `card`, turning `crate::db::REEXPORT_NOTE` in the footer into an interactive Components V2 `Section`
/// with a one-click Re-sync button when `reexport_owner` is `Some(discord_id)`.
pub(crate) fn card_with_reexport(e: &Embed, rows: &[Component], reexport_owner: Option<i64>) -> Vec<Component> {
    // Discord shows escapes inside link text as they are, so a link's text only loses its square brackets.
    // A leading emoji inside `### [❤️ Title](url)` breaks Discord's link parser, so keep it before `[`.
    let header_line = |prefix: &str, suffix: &str, t: &str, url: Option<&String>| -> String {
        if let Some(u) = url {
            let (lead, body) = split_leading_emoji(t);
            let linked = format!("{prefix}{lead}[{}]({u}){suffix}", link_text(body));
            if linked.chars().count() <= TEXT {
                return linked;
            }
        }
        let plain = format!("{prefix}{}{suffix}", escape(t));
        if plain.chars().count() <= TEXT {
            return plain;
        }
        let budget = TEXT.saturating_sub(prefix.chars().count() + suffix.chars().count());
        let mut cut: String = escape(t).chars().take(budget).collect();
        while cut.ends_with('\\') {
            cut.pop();
        }
        format!("{prefix}{cut}{suffix}")
    };
    let mut header = Vec::new();
    // Put `### title` before `-# author` so Discord drops the heading's top margin (no gap above the title).
    if let Some(t) = &e.title {
        header.push(header_line("### ", "", t, e.url.as_ref()));
    }
    if let Some(a) = &e.author {
        if a.url.is_none()
            && let Some(server) = a.name.strip_prefix("Listeners in ")
            && !server.is_empty()
            && server != "this server"
        {
            header.push(header_line("-# Listeners in **", "**", server, None));
        } else {
            header.push(header_line("-# ", "", &a.name, a.url.as_ref()));
        }
    }
    // Embed footers show no Markdown, so their text is escaped; keep footer within both per-display and total budgets.
    let header_used: usize = header.iter().map(|h| h.chars().count() + 1).sum();
    let drift_text = reexport_owner.and_then(|_| {
        let has = e.footer.as_ref()?.text.lines().any(|l| l.trim() == crate::db::REEXPORT_NOTE);
        has.then(|| format!("-# {}", escape("Your history looks out of sync with ListenBrainz.")))
    });
    let drift_used = drift_text.as_ref().map_or(0, |d| d.chars().count() + 1);
    let footer_budget = MESSAGE_TEXT.saturating_sub(header_used + drift_used).min(TEXT);
    let footer = e.footer.as_ref().and_then(|f| {
        let joined = f
            .text
            .lines()
            .filter(|l| !l.trim().is_empty() && !(drift_text.is_some() && l.trim() == crate::db::REEXPORT_NOTE))
            .map(|l| format!("-# {}", escape(l)))
            .collect::<Vec<_>>()
            .join("\n");
        let mut cut: String = joined.chars().take(footer_budget).collect();
        if cut.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 1 {
            cut.pop();
        }
        (!cut.is_empty()).then_some(cut)
    });
    let fields: Vec<String> = e.fields.iter().map(|f| format!("### {}\n{}", escape(&f.name), f.value)).collect();
    let used = header_used + drift_used + footer.as_ref().map_or(0, |f| f.chars().count()) + fields.iter().map(|f| f.chars().count()).sum::<usize>();
    let titled = e.title.is_some();
    let header_text = header.join("\n");
    let first_limit = if !titled && !header.is_empty() {
        let rem = TEXT.saturating_sub(header_text.chars().count() + 1);
        if rem > 0 { rem } else { TEXT }
    } else {
        TEXT
    };
    let body = chunks_with_first(e.description.as_deref().unwrap_or_default(), MESSAGE_TEXT.saturating_sub(used + 2), first_limit);

    let alt = alt_text(e);
    let mut parts = Vec::new();
    if let Some(img) = &e.image {
        parts.push(Component::MediaGallery(MediaGallery {
            id: None,
            items: vec![MediaGalleryItem { description: alt.clone(), media: media(&img.url), spoiler: None }],
        }));
    }
    // A title starts a card of its own (WhoKnows, lists); without one, the header and text are one block (np).
    let mut texts: Vec<String> = Vec::new();
    match (titled, header.is_empty()) {
        (_, true) => texts.extend(body),
        (false, false) => {
            let mut body_iter = body.into_iter();
            if let Some(first) = body_iter.next() {
                if header_text.chars().count() + 1 + first.chars().count() <= TEXT {
                    texts.push(format!("{header_text}\n{first}").trim_end().to_owned());
                } else {
                    texts.push(header_text);
                    texts.push(first);
                }
            } else {
                texts.push(header_text);
            }
            texts.extend(body_iter);
        }
        (true, false) => {
            if header_text.chars().count() <= TEXT {
                texts.push(header_text);
            } else {
                texts.extend(header);
            }
            texts.extend(body);
        }
    }
    match &e.thumbnail {
        Some(thumb) if !texts.is_empty() => {
            // A section holds at most three texts; the rest follow below it.
            let rest = texts.split_off(texts.len().min(3));
            parts.push(Component::Section(Section {
                accessory: Box::new(Component::Thumbnail(Thumbnail { description: Some(alt), id: None, media: media(&thumb.url), spoiler: None })),
                components: texts.into_iter().map(text).collect(),
                id: None,
            }));
            parts.extend(rest.into_iter().map(text));
        }
        _ if titled && e.image.is_none() && texts.len() > 1 => {
            let mut texts = texts.into_iter();
            parts.extend(texts.next().map(text));
            parts.push(separator());
            parts.extend(texts.map(text));
        }
        _ => parts.extend(texts.into_iter().map(text)),
    }
    for f in fields {
        parts.push(separator());
        parts.push(text(f));
    }
    let mut rows = rows.to_vec();
    if (footer.is_some() || drift_text.is_some()) && titled && e.image.is_none() {
        parts.push(separator());
    }
    if let Some(f) = footer {
        match rows.as_slice() {
            // fmbot puts a lone button (the chart's Edit) beside the footer.
            [Component::ActionRow(row)] if matches!(row.components.as_slice(), [Component::Button(_)]) => {
                parts.push(Component::Section(Section { accessory: Box::new(row.components[0].clone()), components: vec![text(f)], id: None }));
                rows.clear();
            }
            _ => parts.push(text(f)),
        }
    }
    if let (Some(owner), Some(drift)) = (reexport_owner, drift_text) {
        parts.push(Component::Section(Section {
            accessory: Box::new(crate::bot::reexport_card_button(owner)),
            components: vec![text(drift)],
            id: None,
        }));
    }
    parts.extend(rows);
    let accent_color = e.color.map(Some);
    vec![Component::Container(Container { accent_color, components: parts, id: None, spoiler: None })]
}

/// Alt text for the card's picture, for screen readers: the title, or else the first two lines of the text (np's
/// track and artist), or the footer's first line (pictures), without Markdown.
fn alt_text(e: &Embed) -> Option<String> {
    let first_lines = |s: &str| s.lines().filter(|l| !l.trim().is_empty() && !l.starts_with("-# ")).take(2).collect::<Vec<_>>().join(" - ");
    // Titles and footers are plain text (escaped only when shown); the description is Markdown.
    let source = e.title.clone()
        .or_else(|| e.description.as_deref().map(|d| plain(&first_lines(d))))
        .filter(|s| !s.trim().is_empty())
        .or_else(|| e.footer.as_ref().and_then(|f| f.text.lines().next().map(str::to_owned)))?;
    let alt: String = source.trim().chars().take(ALT).collect();
    (!alt.is_empty()).then_some(alt)
}

/// Discord's limit for a picture's description.
const ALT: usize = 1024;

/// `s` without Markdown: a link becomes its text, emphasis and escapes go.
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    // Open parentheses inside a link's URL; balanced ones belong to the URL, as in Discord.
    let mut url_depth = 0;
    while let Some(c) = chars.next() {
        match c {
            '(' if url_depth > 0 => url_depth += 1,
            ')' if url_depth > 0 => url_depth -= 1,
            _ if url_depth > 0 => {}
            '\\' => out.extend(chars.next()),
            ']' if chars.peek() == Some(&'(') => {
                chars.next();
                url_depth = 1;
            }
            '*' | '_' | '[' | '`' | '~' | '|' => {}
            _ => out.push(c),
        }
    }
    out
}

fn split_leading_emoji(s: &str) -> (&str, &str) {
    let Some((first, rest)) = s.split_once(' ') else { return ("", s) };
    if !first.is_empty() && !rest.is_empty() && !first.chars().any(char::is_alphanumeric) && !first.is_ascii() {
        (&s[..first.len() + 1], rest)
    } else {
        ("", s)
    }
}

fn text(content: String) -> Component {
    Component::TextDisplay(TextDisplay { content, id: None })
}

fn separator() -> Component {
    Component::Separator(Separator { divider: Some(true), id: None, spacing: Some(SeparatorSpacingSize::Small) })
}

fn media(url: &str) -> UnfurledMediaItem {
    UnfurledMediaItem { content_type: None, height: None, proxy_url: None, url: url.to_owned(), width: None }
}

/// `s` cut to `budget` characters at a line end, in texts of at most `TEXT` characters, split between paragraphs
/// when possible so a block (a code block, a day of the overview) stays whole.
#[cfg(test)]
fn chunks(s: &str, budget: usize) -> Vec<String> {
    chunks_with_first(s, budget, TEXT)
}

fn chunks_with_first(s: &str, budget: usize, first_max: usize) -> Vec<String> {
    let mut s = s.trim_end();
    if s.chars().count() > budget {
        let cut = s.char_indices().nth(budget.saturating_sub(1)).map_or(s.len(), |(i, _)| i);
        s = s[..cut].rfind('\n').map_or(&s[..cut], |i| &s[..i]).trim_end();
    }
    let mut out = Vec::new();
    while !s.is_empty() {
        let limit = if out.is_empty() { first_max } else { TEXT }.max(1);
        if s.chars().count() <= limit {
            let piece = s.trim_end();
            if !piece.is_empty() {
                out.push(piece.to_owned());
            }
            break;
        }
        let cut = s.char_indices().nth(limit).map_or(s.len(), |(i, _)| i);
        let at = s[..cut].rfind("\n\n").or_else(|| s[..cut].rfind('\n')).filter(|&i| i > 0).unwrap_or(cut);
        let piece = s[..at].trim_end();
        if !piece.is_empty() {
            out.push(piece.to_owned());
        }
        s = s[at..].trim_start_matches('\n');
        if piece.is_empty() {
            s = s.trim_start();
        }
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use twilight_model::channel::message::{component::{ActionRow, Button, ButtonStyle}, embed::EmbedField};
    use twilight_util::builder::embed::{EmbedAuthorBuilder, EmbedBuilder, EmbedFooterBuilder, ImageSource};

    const COVER: &str = "https://coverartarchive.org/release/76df3287-6cda-33eb-8e9a-044b5e15ffdd/829521842-250.jpg";

    fn button(label: &str, id: &str, disabled: bool) -> Component {
        Component::Button(Button {
            custom_id: Some(id.into()),
            disabled,
            emoji: None,
            id: None,
            label: Some(label.into()),
            sku_id: None,
            style: ButtonStyle::Secondary,
            url: None,
        })
    }

    fn row(buttons: Vec<Component>) -> Component {
        Component::ActionRow(ActionRow { components: buttons, id: None })
    }

    /// One card of each layout the bot sends, shaped like the real commands' embeds.
    pub(crate) fn samples() -> Vec<(&'static str, Embed, Vec<Component>)> {
        let base = || EmbedBuilder::new().color(crate::bot::COLOR);
        let np = base()
            .author(EmbedAuthorBuilder::new("Now playing · zoltrons").url("https://listenbrainz.org/user/zoltrons/"))
            .description("**[Paranoid Android](https://listenbrainz.org/track/x/)**\n**Radiohead** · *OK Computer*\n-# Played <t:1764288000:R>")
            .footer(EmbedFooterBuilder::new("1,204 artist plays · 402 album plays · 77 track plays"))
            .thumbnail(ImageSource::url(COVER).unwrap())
            .build();
        let wk_lines = (1..=10)
            .map(|n| {
                let rank = if n == 1 { "👑".to_owned() } else { format!("{n}\\.") };
                let link = format!("[user_{n}](https://listenbrainz.org/user/u{n}/)");
                if n == 3 { format!("**{rank} {link}** · **{}** plays", 500 / n) } else { format!("{rank} {link} · **{}** plays", 500 / n) }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let wk = base()
            .author(EmbedAuthorBuilder::new("Listeners in Brainz Lounge"))
            .title("Radiohead")
            .url("https://listenbrainz.org/artist/a74b1b7f/")
            .description(wk_lines)
            .footer(EmbedFooterBuilder::new("alternative rock · art rock · electronic\nArtist · 10 listeners · 1,463 plays · 146 plays per listener on average"))
            .thumbnail(ImageSource::url(COVER).unwrap())
            .build();
        let days = (0..4)
            .map(|d| {
                format!(
                    "**Saturday, November {}** · <t:1764288000:R>\n**{}** plays · **{}m** · 12 artists\n**Radiohead** · *OK Computer* · Paranoid Android\n`  42` Radiohead\n`  17` Björk\n`   9` Portishead",
                    28 - d,
                    80 - d * 7,
                    250 - d * 20
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let overview = base()
            .title("Daily overview for zoltrons")
            .url("https://listenbrainz.org/user/zoltrons/")
            .description(days)
            .footer(EmbedFooterBuilder::new("Page 1/3 · 28 days\nDays are counted in Europe/Istanbul"))
            .build();
        let pages = crate::hist::page_buttons(1, 0, 0, 3, None);
        let chart = base()
            .title("3x3 weekly album chart for zoltrons")
            .url("https://listenbrainz.org/user/zoltrons/")
            .image(ImageSource::attachment("chart.png").unwrap())
            .description("Rainbow sorted")
            .footer(EmbedFooterBuilder::new("zoltrons has 48,211 listens · 1 without a cover"))
            .build();
        let picture = base()
            .image(ImageSource::attachment("iceberg.png").unwrap())
            .footer(EmbedFooterBuilder::new("Your iceberg · all time\nDays are counted in Europe/Istanbul"))
            .build();
        let summary = base()
            .title("2026 in music")
            .description("**18,204** plays · **1,032** hours\n**612** artists · **1,840** albums · **6,112** tracks\n\n**Top artists**\n1\\. Radiohead · 1204\n2\\. Björk · 822\n3\\. Portishead · 610\n\n**Top albums**\n1\\. OK Computer · 402\n2\\. Homogenic · 300")
            .footer(EmbedFooterBuilder::new("+12% plays compared to 2025\nDays are counted in Europe/Istanbul"))
            .build();
        let receipt = base()
            .description("```\n        LISTENBRAINZ\n------------------------------\n  1  Paranoid Android\n  2  Hyperballad\n------------------------------\nTOTAL PLAYS                 82\n```")
            .build();
        let login = crate::bot::login_first();
        let reply = crate::bot::reply("Connect your ListenBrainz account with `/login` first.");
        vec![
            ("np", np, vec![]),
            ("whoknows", wk, vec![]),
            ("overview", overview, vec![pages]),
            ("chart", chart, vec![row(vec![button("Edit", "e", false)])]),
            ("picture", picture, vec![]),
            ("summary", summary, vec![]),
            ("receipt", receipt, vec![]),
            ("reply", reply, vec![]),
            ("login", login.embed, login.components),
        ]
    }

    fn all_text(c: &Component) -> usize {
        match c {
            Component::TextDisplay(t) => t.content.chars().count(),
            Component::Container(c) => c.components.iter().map(all_text).sum(),
            Component::Section(s) => s.components.iter().map(all_text).sum(),
            _ => 0,
        }
    }

    #[test]
    fn cards_pass_v2_validation_and_limits() {
        let long = EmbedBuilder::new().title("t").description("line of text here\n".repeat(400)).footer(EmbedFooterBuilder::new("f")).build();
        for (name, e, rows) in samples().into_iter().chain([("long", long, vec![])]) {
            let c = card(&e, &rows);
            twilight_validate::message::components(&c, true).unwrap_or_else(|err| panic!("{name}: {err}"));
            assert!(all_text(&c[0]) <= MESSAGE_TEXT, "{name}");
        }
    }

    /// Writes target/card-preview.html: the samples' cards beside fmbot's, drawn like Discord (scripts/card-preview.html).
    #[test]
    #[ignore = "writes a preview file"]
    fn card_preview() {
        let cards: Vec<_> =
            samples().into_iter().map(|(name, e, rows)| serde_json::json!({ "name": name, "components": card(&e, &rows) })).collect();
        let json = serde_json::to_string(&cards).unwrap().replace("</", "<\\/");
        // live_cards' real cards, when it has run.
        let live = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/target/cards-live.json")).unwrap_or_else(|_| "[]".into());
        let page = include_str!("../scripts/card-preview.html")
            .replacen("/*BRAINZ*/[]", &json, 1)
            .replacen("/*LIVE*/[]", &live.replace("</", "<\\/"), 1);
        let out = concat!(env!("CARGO_MANIFEST_DIR"), "/target/card-preview.html");
        std::fs::write(out, page).unwrap();
        println!("{out}");
    }

    #[test]
    fn layout() {
        let s = samples();
        let parts = |i: usize| match &card(&s[i].1, &s[i].2)[0] {
            Component::Container(c) => c.components.clone(),
            _ => panic!(),
        };
        // np: header and track beside the cover, the footer right under it.
        assert!(matches!(parts(0).as_slice(), [Component::Section(_), Component::TextDisplay(f)] if f.content.starts_with("-# 1,204 artist plays")));
        // whoknows: server name in "Listeners in ..." is bolded.
        let Component::Section(wk_top) = &parts(1)[0] else { panic!() };
        let Component::TextDisplay(wk_head) = &wk_top.components[0] else { panic!() };
        assert!(wk_head.content.contains("-# Listeners in **Brainz Lounge**"), "{}", wk_head.content);
        // chart: picture first, the Edit button beside the footer, as in fmbot.
        assert!(matches!(parts(3).as_slice(), [Component::MediaGallery(_), Component::TextDisplay(_), Component::TextDisplay(_), Component::Section(_)]));
        // login: title, rule, steps, then its buttons.
        assert!(matches!(parts(8).as_slice(), [Component::TextDisplay(_), Component::Separator(_), Component::TextDisplay(_), Component::ActionRow(_)]));
        // overview: title, rule, days, rule, footer, buttons.
        assert!(matches!(parts(2).as_slice(), [Component::TextDisplay(_), Component::Separator(_), Component::TextDisplay(_), Component::Separator(_), Component::TextDisplay(_), Component::ActionRow(_)]));
        assert!(matches!(parts(7).as_slice(), [Component::TextDisplay(_)]));
        // profile: the summary beside the avatar, a rule above each list and the footer, the menu last; the text fits.
        let mut e = s[0].1.clone();
        e.title = Some("Profile · Ana".into());
        e.description = Some("d".repeat(TEXT * 2));
        e.fields = vec![EmbedField { inline: false, name: "Top artists".into(), value: "a".repeat(1000) }; 2];
        let Component::Container(c) = &card(&e, &s[8].2)[0] else { panic!() };
        let [Component::Section(top), rest @ ..] = c.components.as_slice() else { panic!() };
        assert_eq!(alt_text(&e).as_deref(), Some("Profile · Ana"));
        let tail = &rest[rest.len() - 7..];
        assert!(matches!(tail, [Component::Separator(_), Component::TextDisplay(_), Component::Separator(_), Component::TextDisplay(_), Component::Separator(_), Component::TextDisplay(_), Component::ActionRow(_)]));
        let chars = |c: &Component| if let Component::TextDisplay(t) = c { t.content.chars().count() } else { 0 };
        assert!(top.components.iter().chain(rest).map(chars).sum::<usize>() <= MESSAGE_TEXT);
    }

    #[test]
    fn pictures_have_alt_text() {
        let s = samples();
        let np = card(&s[0].1, &s[0].2);
        let Component::Container(c) = &np[0] else { panic!() };
        let Component::Section(sec) = &c.components[0] else { panic!() };
        let Component::Thumbnail(t) = sec.accessory.as_ref() else { panic!() };
        assert_eq!(t.description.clone().flatten().as_deref(), Some("Paranoid Android - Radiohead · OK Computer"));
        assert_eq!(alt_text(&s[4].1).as_deref(), Some("Your iceberg · all time"));
        assert_eq!(alt_text(&EmbedBuilder::new().title("Sun_Ra [Live]").build()).as_deref(), Some("Sun_Ra [Live]"));
        assert_eq!(plain(r"a\_b [x (y)](https://u.org/a_(b)) **c**"), "a_b x (y) c");
    }

    #[test]
    fn linked_titles_are_not_escaped() {
        let e = EmbedBuilder::new().title("Vignette (Live) [Remix]").url("https://x.org/").description("d").build();
        let plain = EmbedBuilder::new().title("a_b (c)").description("d").build();
        let first = |e: &Embed| match &card(e, &[])[0] {
            Component::Container(c) => match &c.components[0] {
                Component::TextDisplay(t) => t.content.clone(),
                _ => panic!(),
            },
            _ => panic!(),
        };
        assert_eq!(first(&e), "### [Vignette (Live) (Remix)](https://x.org/)");
        assert_eq!(first(&plain), "### a\\_b \\(c\\)");
        let emoji = EmbedBuilder::new().title("❤️ Loved tracks · zoltron").url("https://x.org/").description("d").build();
        assert_eq!(first(&emoji), "### ❤️ [Loved tracks · zoltron](https://x.org/)");
    }

    #[test]
    fn chunks_split_between_paragraphs() {
        let day = format!("{}\n", "x".repeat(99)).repeat(9);
        let text = [day.trim_end(); 4].join("\n\n");
        let c = chunks(&text, 4000);
        assert_eq!(c.len(), 2);
        assert!(c.iter().all(|t| t.chars().count() <= TEXT && !t.starts_with('\n')));
        assert_eq!(c.join("\n\n"), text);
        assert!(chunks(&"ab\n".repeat(100), 10).concat().chars().count() <= 10);

        let spaced = format!("{}\nrest", " ".repeat(2005));
        let clean = chunks(&spaced, 4000);
        assert!(clean.iter().all(|c| !c.trim().is_empty()));
        assert_eq!(clean, ["rest"]);
    }

    #[test]
    fn reexport_section_renders_for_owner_and_passes_v2_validation() {
        let footer = format!("bob has 5,000 plays all time\n{}", crate::db::REEXPORT_NOTE);
        let chart_embed = EmbedBuilder::new()
            .title("3x3 all time album chart for bob")
            .image(ImageSource::attachment("chart.jpg").unwrap())
            .footer(EmbedFooterBuilder::new(&footer))
            .build();
        let edit_row = row(vec![button("Edit", "edit", false)]);

        // Another user's card keeps the neutral footer note and adds no Re-sync button.
        let other = card_with_reexport(&chart_embed, std::slice::from_ref(&edit_row), None);
        twilight_validate::message::components(&other, true).unwrap();
        let Component::Container(c) = &other[0] else { panic!() };
        assert_eq!(c.components.iter().filter(|comp| matches!(comp, Component::Section(_))).count(), 1);

        // Owner's chart keeps Edit beside the chart footer AND renders a separate Section with Re-sync.
        let own_chart = card_with_reexport(&chart_embed, std::slice::from_ref(&edit_row), Some(42));
        twilight_validate::message::components(&own_chart, true).unwrap();
        let Component::Container(c) = &own_chart[0] else { panic!() };
        let sections: Vec<_> = c.components.iter().filter_map(|comp| match comp {
            Component::Section(s) => Some(s),
            _ => None,
        }).collect();
        assert_eq!(sections.len(), 2);
        assert!(matches!(sections[0].accessory.as_ref(), Component::Button(b) if b.custom_id.as_deref() == Some("edit")));
        assert!(matches!(sections[1].accessory.as_ref(), Component::Button(b) if b.custom_id.as_deref() == Some("reexp:c:42")));

        // Owner's paginated card keeps footer text, adds Re-sync Section, and leaves pager ActionRow intact.
        let paged_embed = EmbedBuilder::new()
            .author(EmbedAuthorBuilder::new("Top artists for bob"))
            .description("1. Radiohead · 500 plays")
            .footer(EmbedFooterBuilder::new(format!("Page 1/3 · 500 plays\n{}", crate::db::REEXPORT_NOTE)))
            .build();
        let pager = row(vec![button("Prev", "prev", false), button("Next", "next", false)]);
        let own_paged = card_with_reexport(&paged_embed, &[pager], Some(42));
        twilight_validate::message::components(&own_paged, true).unwrap();
        let Component::Container(c) = &own_paged[0] else { panic!() };
        assert!(c.components.iter().any(|comp| matches!(
            comp,
            Component::Section(s) if matches!(s.accessory.as_ref(), Component::Button(b) if b.custom_id.as_deref() == Some("reexp:c:42"))
        )));
        assert!(matches!(c.components.last(), Some(Component::ActionRow(r)) if r.components.len() == 2));

        // Owner's reply with ONLY the drift note in the footer and a huge body stays within Discord's 4000-char budget.
        let big = EmbedBuilder::new()
            .description("a".repeat(4500))
            .footer(EmbedFooterBuilder::new(crate::db::REEXPORT_NOTE))
            .build();
        let own_big = card_with_reexport(&big, &[], Some(42));
        twilight_validate::message::components(&own_big, true).unwrap();
        assert!(all_text(&own_big[0]) <= MESSAGE_TEXT);
    }

    #[test]
    fn thumbnail_size_and_overflow_menu_are_patched() {
        let s = samples();
        let np_card = card(&s[0].1, &s[0].2);
        let np_json = serde_json::to_vec(&serde_json::json!({ "components": &np_card })).unwrap();
        let patched = patch_payload(&np_json, None).expect("np has a thumbnail");
        let parsed: serde_json::Value = serde_json::from_slice(&patched).unwrap();
        assert_eq!(parsed["components"][0]["components"][0]["accessory"]["type"], 11);
        assert_eq!(parsed["components"][0]["components"][0]["accessory"]["size"], THUMBNAIL_SIZE_LARGE);

        // Nested InteractionResponse shape (`data.components`) is patched identically.
        let resp_json = serde_json::to_vec(&serde_json::json!({ "type": 4, "data": { "components": &np_card } })).unwrap();
        let patched_resp: serde_json::Value = serde_json::from_slice(&patch_payload(&resp_json, None).unwrap()).unwrap();
        assert_eq!(patched_resp["data"]["components"][0]["components"][0]["accessory"]["size"], THUMBNAIL_SIZE_LARGE);

        // Cards without thumbnails pass through without reparsing.
        let reply_json = serde_json::to_vec(&serde_json::json!({ "components": card(&s[7].1, &s[7].2) })).unwrap();
        assert!(patch_payload(&reply_json, None).is_none());

        // Overflow Menu is injected into the last top-level Action Row (and works in InteractionResponse too).
        let menu = OverflowMenu {
            kind: OVERFLOW_MENU_TYPE,
            groups: vec![OverflowMenuGroup {
                label: Some("Listen on".into()),
                components: vec![
                    MenuActionItem {
                        kind: MENU_ACTION_ITEM_TYPE,
                        label: "Spotify".into(),
                        style: MENU_ACTION_ITEM_STYLE_LINK,
                        url: "https://open.spotify.com/track/abc".into(),
                        emoji: Some(MenuEmoji { id: Some("123".into()), name: Some("spotify".into()), animated: Some(false) }),
                    },
                    MenuActionItem {
                        kind: MENU_ACTION_ITEM_TYPE,
                        label: "Apple Music".into(),
                        style: MENU_ACTION_ITEM_STYLE_LINK,
                        url: "https://music.apple.com/us/song/1".into(),
                        emoji: None,
                    },
                ],
            }],
        };
        let mut with_row = np_card.clone();
        with_row.push(crate::social::np_feedback_row(42, "9f24c0f7-a644-4074-8fbd-a1dba03de129", None));
        let msg_json = serde_json::to_vec(&serde_json::json!({ "components": &with_row })).unwrap();
        let patched_msg: serde_json::Value = serde_json::from_slice(&patch_payload(&msg_json, Some(&menu)).unwrap()).unwrap();
        assert_eq!(patched_msg["components"][1]["type"], 1);
        assert_eq!(patched_msg["components"][1]["components"].as_array().unwrap().len(), 3);
        assert_eq!(patched_msg["components"][1]["components"][2]["type"], OVERFLOW_MENU_TYPE);
        assert_eq!(patched_msg["components"][1]["components"][2]["groups"][0]["label"], "Listen on");
        assert_eq!(patched_msg["components"][1]["components"][2]["groups"][0]["components"][0]["style"], MENU_ACTION_ITEM_STYLE_LINK);

        let cb_json = serde_json::to_vec(&serde_json::json!({ "type": 4, "data": { "components": &np_card } })).unwrap();
        let patched_cb: serde_json::Value = serde_json::from_slice(&patch_payload(&cb_json, Some(&menu)).unwrap()).unwrap();
        assert_eq!(patched_cb["data"]["components"][1]["type"], 1);
        assert_eq!(patched_cb["data"]["components"][1]["components"][0]["type"], OVERFLOW_MENU_TYPE);

        // Never mix an Overflow Menu into an Action Row containing a Select Menu.
        let select_row_json = serde_json::to_vec(&serde_json::json!({
            "components": [{ "type": 1, "components": [{ "type": 3, "custom_id": "pick", "options": [] }] }]
        })).unwrap();
        let patched_sel: serde_json::Value = serde_json::from_slice(&patch_payload(&select_row_json, Some(&menu)).unwrap()).unwrap();
        assert_eq!(patched_sel["components"].as_array().unwrap().len(), 2);
        assert_eq!(patched_sel["components"][1]["components"][0]["type"], OVERFLOW_MENU_TYPE);
    }

    #[test]
    fn color_picker_modal_and_submit_extraction() {
        let modal = color_picker_modal_json("explore_color", "Albums by Color", 0xEC6544);
        assert_eq!(modal["type"], 9);
        assert_eq!(modal["data"]["custom_id"], "explore_color");
        assert_eq!(modal["data"]["components"][0]["type"], 18);
        assert_eq!(modal["data"]["components"][0]["component"]["type"], COLOR_PICKER_TYPE);
        assert_eq!(modal["data"]["components"][0]["component"]["default"], 0xEC6544);

        let submit = serde_json::json!({
            "t": "INTERACTION_CREATE",
            "d": {
                "type": 5,
                "data": {
                    "custom_id": "explore_color",
                    "components": [
                        {
                            "type": 18,
                            "id": 1,
                            "component": {
                                "type": 28,
                                "id": 2,
                                "custom_id": "color",
                                "value": 5793266
                            }
                        },
                        {
                            "type": 18,
                            "id": 3,
                            "component": {
                                "type": 28,
                                "id": 4,
                                "custom_id": "optional_color",
                                "value": null
                            }
                        }
                    ]
                }
            }
        });
        let extracted = extract_color_picker_values(&submit.to_string());
        assert_eq!(extracted.get("color"), Some(&Some(0x5865F2)));
        assert_eq!(extracted.get("optional_color"), Some(&None));
        assert!(extract_color_picker_values(r#"{"t":"MESSAGE_CREATE","d":{}}"#).is_empty());
    }

    #[test]
    fn card_edges_pass_v2_validation() {
        let long_author = EmbedBuilder::new()
            .author(EmbedAuthorBuilder::new("Reader · recent"))
            .description("x".repeat(2000))
            .build();
        let long_link = EmbedBuilder::new()
            .title("Track")
            .url(format!("https://musicbrainz.org/search?query={}", "a".repeat(2100)))
            .description("body")
            .build();
        for (name, e) in [("untitled-2000", long_author), ("long-url", long_link)] {
            let c = card(&e, &[]);
            twilight_validate::message::components(&c, true).unwrap_or_else(|err| panic!("{name}: {err}"));
            assert!(all_text(&c[0]) <= MESSAGE_TEXT, "{name}");
        }
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(128))]
        #[test]
        fn prop_card_always_valid_and_within_limits(
            author in proptest::option::of(".{0,2200}"),
            title in proptest::option::of(".{0,2200}"),
            desc in proptest::option::of(".{0,4500}"),
            footer in proptest::option::of(".{0,2200}"),
        ) {
            let mut b = EmbedBuilder::new();
            if let Some(a) = author.filter(|s| !s.is_empty()) {
                b = b.author(EmbedAuthorBuilder::new(a));
            }
            if let Some(t) = title.filter(|s| !s.is_empty()) {
                b = b.title(t);
            }
            if let Some(d) = desc.filter(|s| !s.is_empty()) {
                b = b.description(d);
            }
            if let Some(f) = footer.filter(|s| !s.is_empty()) {
                b = b.footer(twilight_util::builder::embed::EmbedFooterBuilder::new(f));
            }
            let e = b.build();
            let c = card(&e, &[]);
            proptest::prop_assert!(all_text(&c[0]) <= MESSAGE_TEXT);
            if let Component::Container(ref container) = c[0] {
                for comp in &container.components {
                    if let Component::TextDisplay(td) = comp {
                        proptest::prop_assert!(td.content.chars().count() <= TEXT);
                    }
                }
                if !container.components.is_empty() {
                    proptest::prop_assert!(twilight_validate::message::components(&c, true).is_ok());
                }
            }
        }
    }
}
