//! Shared by the pictures (`.iceberg`, charts): bundled fonts and SVG → PNG with resvg.

use std::sync::{Arc, OnceLock, atomic::{AtomicU64, Ordering}};

use anyhow::{Context, Result};
use moka::sync::Cache;
use resvg::{tiny_skia, usvg};

/// Bundled fonts (assets/fonts, OFL) first; system fonts cover what they lack, such as CJK.
pub const FALLBACK: &str = "DejaVu Sans, Noto Sans CJK JP, WenQuanYi Zen Hei, sans-serif";
pub const DISPLAY: &str = "Bricolage Grotesque";
pub const SANS: &str = "Inter";
pub const MONO: &str = "JetBrains Mono";
const BUNDLED: [&[u8]; 3] = [
    include_bytes!("../assets/fonts/BricolageGrotesque-ExtraBold.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
];

/// Loaded once. The Docker image installs DejaVu and a CJK font; glyphs no font has render as nothing.
static FONTS: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();

pub(crate) fn fonts() -> &'static Arc<usvg::fontdb::Database> {
    FONTS.get_or_init(|| {
        let mut db = usvg::fontdb::Database::new();
        for font in BUNDLED {
            db.load_font_data(font.to_vec());
        }
        db.load_system_fonts();
        Arc::new(db)
    })
}

type FontId = usvg::fontdb::ID;
type FallbackCache = Cache<(char, Vec<FontId>), Option<FontId>>;
static FALLBACKS: OnceLock<FallbackCache> = OnceLock::new();
static FALLBACK_HITS: AtomicU64 = AtomicU64::new(0);
static FALLBACK_MISSES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn fallback_cache_stats() -> serde_json::Value {
    let entries = FALLBACKS.get().map_or(0, |c| {
        c.run_pending_tasks();
        c.entry_count()
    });
    let hits = FALLBACK_HITS.load(Ordering::Relaxed);
    let misses = FALLBACK_MISSES.load(Ordering::Relaxed);
    serde_json::json!({
        "entries": entries,
        "max_capacity": 4096,
        "hits": hits,
        "misses": misses,
        "hit_rate": crate::telemetry::hit_rate(hits, misses),
    })
}

fn svg_tree(svg: &str) -> Result<usvg::Tree> {
    let _span = tracing::info_span!("render", label = "svg_tree", svg_bytes = svg.len()).entered();
    let cache = FALLBACKS.get_or_init(|| Cache::new(4096));
    let fallback = usvg::FontResolver::default_fallback_selector();
    let opt = usvg::Options {
        font_family: SANS.into(),
        fontdb: fonts().clone(),
        font_resolver: usvg::FontResolver {
            select_font: usvg::FontResolver::default_font_selector(),
            select_fallback: Box::new(move |ch, used, db| {
                let key = (ch, used.to_vec());
                let mut missed = false;
                let out = cache.get_with(key, || {
                    missed = true;
                    fallback(ch, used, db)
                });
                let counter = if missed { &FALLBACK_MISSES } else { &FALLBACK_HITS };
                counter.fetch_add(1, Ordering::Relaxed);
                out
            }),
        },
        ..Default::default()
    };
    Ok(usvg::Tree::from_str(svg, &opt)?)
}

pub fn paint(svg: &str, pixmap: &mut tiny_skia::PixmapMut<'_>) -> Result<()> {
    let tree = svg_tree(svg)?;
    let _span = tracing::info_span!("render", label = "resvg").entered();
    resvg::render(&tree, tiny_skia::Transform::default(), pixmap);
    Ok(())
}

pub fn pixmap(svg: &str) -> Result<tiny_skia::Pixmap> {
    let tree = svg_tree(svg)?;
    let size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height()).context("empty image")?;
    let _span = tracing::info_span!("render", label = "resvg").entered();
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    Ok(pixmap)
}

pub fn png(svg: &str) -> Result<Vec<u8>> {
    encode_opaque_png(pixmap(svg)?)
}

pub fn encode_opaque_png(canvas: tiny_skia::Pixmap) -> Result<Vec<u8>> {
    let span = tracing::info_span!("render", label = "encode_png", bytes = tracing::field::Empty);
    let _entered = span.enter();
    let (width, height) = (canvas.width(), canvas.height());
    // Charts, graphs, and icebergs have opaque backgrounds; emit RGB without copying or unpremultiplying.
    let mut pixels = canvas.take();
    let count = width as usize * height as usize;
    let mut dst = 3;
    for src in (4..count * 4).step_by(4) {
        pixels[dst] = pixels[src];
        pixels[dst + 1] = pixels[src + 1];
        pixels[dst + 2] = pixels[src + 2];
        dst += 3;
    }
    pixels.truncate(count * 3);

    let mut output = Vec::new();
    let mut encoder = png::Encoder::new(&mut output, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_compression(png::Compression::Fastest);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    span.record("bytes", output.len() as u64);
    Ok(output)
}

/// Charts are mostly cover photos: JPEG at quality 90 is 4-5x smaller than PNG with no visible change
/// (measured Dec 2026: 5x5 chart 4.0 MB -> 0.86 MB, 38.5 dB PSNR), and Discord's upload time follows the size.
pub fn encode_jpeg(canvas: &tiny_skia::Pixmap) -> Result<Vec<u8>> {
    let span = tracing::info_span!("render", label = "encode_jpeg", bytes = tracing::field::Empty);
    let _entered = span.enter();
    let (width, height) = (u16::try_from(canvas.width())?, u16::try_from(canvas.height())?);
    let mut output = Vec::new();
    // The canvas is opaque, so its premultiplied RGBA is plain RGBA; the encoder ignores alpha.
    jpeg_encoder::Encoder::new(&mut output, 90).encode(canvas.data(), width, height, jpeg_encoder::ColorType::Rgba)?;
    span.record("bytes", output.len() as u64);
    Ok(output)
}

pub fn decode_png(bytes: &[u8], max_edge: u32) -> Result<tiny_skia::Pixmap> {
    let mut decoder = png::Decoder::new_with_limits(std::io::Cursor::new(bytes), png::Limits { bytes: 8 << 20 });
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let (width, height) = {
        let info = reader.info();
        anyhow::ensure!(
            (1..=max_edge).contains(&info.width) && (1..=max_edge).contains(&info.height),
            "unsupported PNG dimensions",
        );
        (info.width, info.height)
    };
    let buf_len = reader.output_buffer_size().context("invalid PNG output size")?;
    anyhow::ensure!(buf_len <= 16 << 20, "PNG frame buffer exceeds limit");
    let mut raw = vec![0u8; buf_len];
    let frame = reader.next_frame(&mut raw)?;
    let bytes_in = &raw[..frame.buffer_size()];
    anyhow::ensure!(frame.bit_depth == png::BitDepth::Eight, "unsupported PNG bit depth");
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    let premul = |c: u8, a: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
    match frame.color_type {
        png::ColorType::Rgba => {
            for &[r, g, b, a] in bytes_in.as_chunks::<4>().0 {
                rgba.extend_from_slice(&[premul(r, a), premul(g, a), premul(b, a), a]);
            }
        }
        png::ColorType::Rgb => {
            for &[r, g, b] in bytes_in.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for &[l, a] in bytes_in.as_chunks::<2>().0 {
                let g = premul(l, a);
                rgba.extend_from_slice(&[g, g, g, a]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in bytes_in {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
        png::ColorType::Indexed => anyhow::bail!("unexpected indexed PNG after expansion"),
    }
    let size = tiny_skia::IntSize::from_wh(width, height).context("invalid PNG size")?;
    tiny_skia::Pixmap::from_vec(rgba, size).context("invalid PNG pixel buffer")
}

pub fn clip(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if s.chars().count() <= max { s.to_owned() } else { format!("{}…", s.chars().take(max - 1).collect::<String>()) }
}

/// Escapes text for the SVG and drops control characters and XML non-characters.
pub fn xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}') {
            continue;
        }
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// A downloaded cover or photo, JPEG or PNG, at most 1200px on its longer side.
pub(crate) fn decode_cover(kind: &str, bytes: &[u8]) -> Result<resvg::tiny_skia::Pixmap> {
    use resvg::tiny_skia::{IntSize, Pixmap};
    const EDGE: u32 = 1200;
    if kind == "image/jpeg" {
        use zune_jpeg::zune_core::{colorspace::ColorSpace, options::DecoderOptions};
        let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA)
            .set_max_width(EDGE as usize).set_max_height(EDGE as usize);
        let mut decoder = zune_jpeg::JpegDecoder::new_with_options(std::io::Cursor::new(bytes), options);
        decoder.decode_headers()?;
        if decoder.output_colorspace() != Some(ColorSpace::RGBA) {
            anyhow::bail!("unsupported JPEG color space");
        }
        let pixels = decoder.decode()?;
        let info = decoder.info().context("missing JPEG dimensions")?;
        let size = IntSize::from_wh(info.width.into(), info.height.into()).context("invalid JPEG dimensions")?;
        return Pixmap::from_vec(pixels, size).context("invalid JPEG pixels");
    }
    decode_png(bytes, EDGE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_fallback_preserves_text_rendering() -> Result<()> {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="30">
            <text x="1" y="23" font-size="18">English · 한글 · 日本語</text>
        </svg>"#;
        let plain = usvg::Options { font_family: SANS.into(), fontdb: fonts().clone(), ..Default::default() };
        let tree = usvg::Tree::from_str(svg, &plain)?;
        let mut expected = tiny_skia::Pixmap::new(200, 30).unwrap();
        resvg::render(&tree, tiny_skia::Transform::default(), &mut expected.as_mut());
        assert_eq!(pixmap(svg)?.data(), expected.data());
        assert_eq!(pixmap(svg)?.data(), expected.data());
        Ok(())
    }

    #[test]
    fn xml_clip_and_png_roundtrip() -> Result<()> {
        assert_eq!(clip("abc", 0), "");
        let sanitized = xml("A\0\u{FFFE}\u{FFFF}<&\">B");
        assert_eq!(sanitized, "A&lt;&amp;&quot;&gt;B");
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"><text x="1" y="15">{sanitized}</text></svg>"#);
        let _ = pixmap(&svg)?;

        let encode = |color: png::ColorType, depth: png::BitDepth, palette: Option<&[u8]>, data: &[u8]| -> Vec<u8> {
            let mut out = Vec::new();
            let mut enc = png::Encoder::new(&mut out, 1, 1);
            enc.set_color(color);
            enc.set_depth(depth);
            if let Some(p) = palette {
                enc.set_palette(p);
            }
            let mut w = enc.write_header().unwrap();
            w.write_image_data(data).unwrap();
            w.finish().unwrap();
            out
        };
        let rgba = decode_png(&encode(png::ColorType::Rgba, png::BitDepth::Eight, None, &[200, 100, 50, 128]), 16)?;
        assert_eq!((rgba.pixel(0, 0).unwrap().red(), rgba.pixel(0, 0).unwrap().alpha()), (100, 128));
        let rgb = decode_png(&encode(png::ColorType::Rgb, png::BitDepth::Eight, None, &[10, 20, 30]), 16)?;
        assert_eq!((rgb.pixel(0, 0).unwrap().green(), rgb.pixel(0, 0).unwrap().alpha()), (20, 255));
        let indexed = decode_png(&encode(png::ColorType::Indexed, png::BitDepth::Eight, Some(&[42, 84, 126]), &[0]), 16)?;
        assert_eq!(indexed.pixel(0, 0).unwrap().red(), 42);
        let sixteen = decode_png(&encode(png::ColorType::Rgb, png::BitDepth::Sixteen, None, &[0xAB, 0x00, 0xCD, 0x00, 0xEF, 0x00]), 16)?;
        assert_eq!(sixteen.pixel(0, 0).unwrap().red(), 0xAB);
        let gray = decode_png(&encode(png::ColorType::Grayscale, png::BitDepth::Eight, None, &[77]), 16)?;
        assert_eq!(gray.pixel(0, 0).unwrap().blue(), 77);

        let mut huge = Vec::new();
        png::Encoder::new(&mut huge, 2000, 1).write_header().unwrap().write_image_data(&vec![0; 2000]).unwrap();
        assert!(decode_png(&huge, 1200).is_err());
        Ok(())
    }

    #[test]
    fn jpeg_keeps_the_colors() -> anyhow::Result<()> {
        let mut canvas = tiny_skia::Pixmap::new(64, 32).unwrap();
        canvas.fill(tiny_skia::Color::from_rgba8(200, 40, 90, 255));
        let decoded = decode_cover("image/jpeg", &encode_jpeg(&canvas)?)?;
        let pixel = decoded.pixel(10, 10).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (64, 32));
        assert!([(pixel.red(), 200), (pixel.green(), 40), (pixel.blue(), 90)].iter().all(|&(got, want)| got.abs_diff(want) <= 3), "{pixel:?}");
        Ok(())
    }

    #[test]
    fn decode_cover_formats_and_limits() -> anyhow::Result<()> {
        let mut indexed = Vec::new();
        let mut enc = png::Encoder::new(&mut indexed, 2, 2);
        enc.set_color(png::ColorType::Indexed);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_palette(&[10, 20, 30, 40, 50, 60]);
        let mut w = enc.write_header()?;
        w.write_image_data(&[0, 1, 1, 0])?;
        w.finish()?;
        assert_eq!(super::decode_cover("image/png", &indexed)?.pixel(0, 0).unwrap().red(), 10);

        let mut oversize = Vec::new();
        png::Encoder::new(&mut oversize, 1201, 1).write_header()?.write_image_data(&vec![0; 1201])?;
        assert!(super::decode_cover("image/png", &oversize).is_err());
        Ok(())
    }

    proptest::proptest! {
        #[test]
        fn prop_xml_and_clip_invariants(s in "\\PC*", max in 0usize..200) {
            let escaped = super::xml(&s);
            let has_bad = escaped.chars().any(|c| c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}'));
            proptest::prop_assert!(!has_bad);
            proptest::prop_assert!(!escaped.contains(['<', '>', '"', '\'']));
            let clipped = super::clip(&s, max);
            proptest::prop_assert!(clipped.chars().count() <= max);
        }
    }
}
