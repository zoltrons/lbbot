//! Chart cover downloads: a shared byte-capped cache of decoded covers, and rounds that fetch a ranked list of
//! candidates in parallel within a deadline, keeping each tile's rank.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use fast_image_resize::{PixelType, ResizeAlg, ResizeOptions, Resizer, FilterType, images::{Image, ImageRef}};
use resvg::tiny_skia::{FilterQuality, IntRect, IntSize, Pixmap, PixmapPaint};
use futures_util::{Stream, StreamExt as _, stream};
use anyhow::Result;
use tokio::sync::OnceCell;

use crate::{chart::*, lb::thumb};

pub(crate) const COVER_BYTES: usize = 512 * 1024;
pub(crate) const COVER_CONCURRENCY: usize = 24;
pub(crate) const PHOTO_LOOKUP_LIMIT: Duration = Duration::from_secs(2);
pub(crate) const COVER_ATTEMPT_LIMIT: Duration = Duration::from_secs(1);
/// The retry's limit; it joins the download the first attempt left running.
pub(crate) const COVER_TIMEOUT: Duration = Duration::from_secs(3);
/// Compressed covers (~50 KB each at 500 px) plus the decoded tiles still held; tiles go first when it fills.
pub(crate) const COVER_CACHE_BYTES: usize = 48 << 20;
const COVER_ENTRIES: usize = 1024;

pub(crate) struct CoverImage {
    pub(crate) pixels: Pixmap,
    pub(crate) opaque: bool,
    pub(crate) color: [f32; 3],
}

pub(crate) const COVER_PAINT: PixmapPaint = PixmapPaint {
    opacity: 1.0, blend_mode: resvg::tiny_skia::BlendMode::SourceOver, quality: FilterQuality::Bilinear,
};

impl CoverImage {
    pub(crate) fn new(image: Pixmap, max_edge: u32) -> Arc<Self> {
        let edge = image.width().min(image.height());
        let x = (image.width() - edge) / 2;
        let y = (image.height() - edge) / 2;
        let size = edge.min(max_edge);
        let pixels = if size == image.width() && size == image.height() {
            image
        } else if size == edge {
            let rect = IntRect::from_xywh(x as i32, y as i32, size, size).unwrap();
            image.clone_rect(rect).unwrap()
        } else {
            // Pixmap stores premultiplied RGBA; resizing directly with `use_alpha(false)` is exact and avoids alpha premul/unpremul passes.
            let src = ImageRef::new(image.width(), image.height(), image.data(), PixelType::U8x4)
                .expect("valid decoded cover dimensions");
            let mut dst = Image::new(size, size, PixelType::U8x4);
            let options = ResizeOptions::new()
                .crop(f64::from(x), f64::from(y), f64::from(edge), f64::from(edge))
                .resize_alg(ResizeAlg::Convolution(FilterType::Mitchell))
                .use_alpha(false);
            thread_local! {
                static RESIZER: RefCell<Resizer> = RefCell::new(Resizer::new());
            }
            RESIZER.with(|r| r.borrow_mut().resize(&src, &mut dst, &options))
                .expect("valid cover crop and resize");
            // Mitchell has negative lobes; clamp color channels to alpha on semi-transparent pixels so tiny_skia's
            // premultiplied RGBA invariant (r, g, b <= a) always holds.
            let mut raw = dst.into_vec();
            for px in raw.as_chunks_mut::<4>().0 {
                let a = px[3];
                if a < 255 {
                    px[0] = px[0].min(a);
                    px[1] = px[1].min(a);
                    px[2] = px[2].min(a);
                }
            }
            Pixmap::from_vec(raw, IntSize::from_wh(size, size).expect("non-zero cover size"))
                .expect("valid resized cover buffer")
        };
        let color = average(&pixels);
        let opaque = pixels.pixels().iter().all(|pixel| pixel.alpha() == 255);
        Arc::new(Self { pixels, opaque, color })
    }
}

pub(crate) enum CoverResult<T = CoverImage> {
    Image(Arc<T>),
    Missing,
    Unavailable,
}

pub(crate) struct CoverSource {
    pub(crate) kind: String,
    pub(crate) bytes: Vec<u8>,
    // The last prepared size, for repeated charts; dropped before the bytes when the cache fills.
    pub(crate) tile: Mutex<Option<(u32, Arc<CoverImage>)>>,
    pub(crate) resize: Arc<tokio::sync::Mutex<()>>,
}

impl CoverSource {
    pub(crate) fn prepared_tile(&self, px: u32) -> Option<Arc<CoverImage>> {
        let (size, tile) = self.tile.lock().unwrap().clone()?;
        (size == px || (tile.pixels.width() < size && tile.pixels.width() <= px)).then_some(tile)
    }

    fn tile_bytes(&self) -> usize {
        self.tile.lock().unwrap().as_ref().map_or(0, |(_, tile)| tile.pixels.data().len())
    }

    pub(crate) fn stored_bytes(&self) -> usize {
        self.bytes.len() + self.tile_bytes()
    }
}

#[derive(Default)]
pub(crate) struct CoverEntry {
    pub(crate) result: OnceCell<(Instant, CoverResult<CoverSource>)>,
    pub(crate) load: Arc<tokio::sync::Mutex<()>>,
}

pub(crate) type Cover = Arc<CoverEntry>;

#[derive(Clone)]
pub(crate) struct CoverCache(pub(crate) Arc<Mutex<HashMap<String, Cover>>>, Arc<tokio::sync::Semaphore>);

impl Default for CoverCache {
    fn default() -> Self {
        let decode_slots = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 4));
        Self(Default::default(), Arc::new(tokio::sync::Semaphore::new(decode_slots)))
    }
}

impl CoverCache {
    pub(crate) async fn get(&self, lb: &crate::lb::Lb, url: String, px: u32) -> CoverResult {
        let cell = {
            let mut cache = self.0.lock().unwrap();
            if cache.len() >= COVER_ENTRIES {
                cache.retain(|_, cell| cell.result.get().is_some() || Arc::strong_count(cell) > 1);
            }
            let cell = cache.entry(url.clone()).or_default();
            if let Some((at, image)) = cell.result.get() {
                let ttl = match image {
                    CoverResult::Image(_) => Duration::from_secs(6 * 3600),
                    CoverResult::Missing => Duration::from_secs(30),
                    CoverResult::Unavailable => Duration::ZERO,
                };
                if at.elapsed() >= ttl {
                    *cell = Arc::default();
                }
            }
            cell.clone()
        };
        if cell.result.get().is_none() {
            let (cache, cell, url, fetch) = (self.clone(), cell.clone(), url.clone(), lb.image_bytes(&url, COVER_BYTES));
            let load = async move {
                let guard = cell.load.clone().lock_owned().await;
                if cell.result.get().is_some() {
                    return;
                }
                match fetch.await {
                    Ok((kind, bytes)) => {
                        if let Ok(permit) = cache.1.clone().acquire_owned().await {
                            let entry = cell.clone();
                            let _ = tokio::task::spawn_blocking(move || {
                                let (_guard, _permit) = (guard, permit);
                                let image = crate::draw::decode_cover(&kind, &bytes)
                                    .map(|image| Arc::new(CoverSource {
                                        kind, bytes, tile: Mutex::new(Some((px, CoverImage::new(image, px)))), resize: Default::default(),
                                    }))
                                    .map_err(crate::lb::ImageFetchError::Invalid);
                                cache.publish_cover(&url, &entry, image);
                            }).await;
                        }
                    }
                    Err(error) => cache.publish_cover(&url, &cell, Err(error)),
                }
            };
            // Cover hosts often take 3-4 s; a caller that stops waiting must not cancel the download, so its retry
            // (or the next chart) joins it instead of starting over. reqwest's own timeout bounds the task.
            // A child span, so the download shows under the command that started it (body included) without the
            // command counting as busy while it finishes.
            let span = tracing::info_span!("cover");
            if tokio::time::timeout(COVER_TIMEOUT, tokio::spawn(tracing::Instrument::instrument(load, span))).await.is_err() {
                return CoverResult::Unavailable;
            }
        }
        let Some((_, image)) = cell.result.get() else { return CoverResult::Unavailable };
        let source = match image {
            CoverResult::Image(source) => source,
            CoverResult::Missing => return CoverResult::Missing,
            CoverResult::Unavailable => return CoverResult::Unavailable,
        };
        if let Some(tile) = source.prepared_tile(px) {
            return CoverResult::Image(tile);
        }
        let resize = async {
            let guard = source.resize.clone().lock_owned().await;
            if let Some(tile) = source.prepared_tile(px) {
                return Ok(tile);
            }
            let permit = self.1.clone().acquire_owned().await?;
            let source = source.clone();
            let cache = self.clone();
            tokio::task::spawn_blocking(move || -> Result<_> {
                // The resize and its result survive a caller timing out or canceling.
                let (_guard, _permit) = (guard, permit);
                let image = crate::draw::decode_cover(&source.kind, &source.bytes)?;
                let tile = CoverImage::new(image, px);
                let mut entries = cache.0.lock().unwrap();
                *source.tile.lock().unwrap() = Some((px, tile.clone()));
                Self::prune(&mut entries);
                Ok(tile)
            }).await?
        };
        match tokio::time::timeout(COVER_TIMEOUT, resize).await {
            Ok(Ok(tile)) => CoverResult::Image(tile),
            _ => CoverResult::Unavailable,
        }
    }

    pub(crate) fn publish_cover(&self, url: &str, cell: &Cover, result: Result<Arc<CoverSource>, crate::lb::ImageFetchError>) {
        use crate::lb::ImageFetchError;
        let result = match result {
            Ok(source) => CoverResult::Image(source),
            Err(error) => {
                tracing::debug!(error = %crate::bot::redacted(&error), "chart cover failed");
                match error {
                    ImageFetchError::Unavailable(_) => CoverResult::Unavailable,
                    ImageFetchError::Missing(_) | ImageFetchError::Invalid(_) => CoverResult::Missing,
                }
            }
        };
        let unavailable = matches!(result, CoverResult::Unavailable);
        let mut cache = self.0.lock().unwrap();
        let published = cell.result.set((Instant::now(), result));
        debug_assert!(published.is_ok());
        if unavailable && cache.get(url).is_some_and(|cached| Arc::ptr_eq(cached, cell)) {
            cache.remove(url);
        }
        Self::prune(&mut cache);
    }

    pub(crate) fn prune(cache: &mut HashMap<String, Cover>) {
        let mut bytes = cache.values().filter_map(|cell| match &cell.result.get()?.1 {
            CoverResult::Image(source) => Some(source.stored_bytes()),
            _ => None,
        }).sum::<usize>();
        if bytes <= COVER_CACHE_BYTES && cache.len() <= COVER_ENTRIES {
            return;
        }
        let source = |cell: &Cover| match &cell.result.get()?.1 {
            CoverResult::Image(source) => Some(source.clone()),
            _ => None,
        };
        // Decoding a cached JPEG takes milliseconds; downloading it again takes seconds.
        let mut tiles: Vec<_> = cache.values().filter_map(|cell| Some((cell.result.get()?.0, source(cell)?)))
            .filter(|(_, source)| source.tile_bytes() > 0).collect();
        tiles.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        while bytes > COVER_CACHE_BYTES && let Some((_, source)) = tiles.pop() {
            bytes -= source.tile_bytes();
            *source.tile.lock().unwrap() = None;
        }
        if bytes > COVER_CACHE_BYTES || cache.len() > COVER_ENTRIES {
            let mut entries: Vec<_> = cache
                .iter()
                .filter_map(|(url, cell)| Some((cell.result.get()?.0, url.clone())))
                .collect();
            entries.sort_unstable_by_key(|(at, _)| std::cmp::Reverse(*at));
            while (bytes > COVER_CACHE_BYTES || cache.len() > COVER_ENTRIES)
                && let Some((_, oldest)) = entries.pop()
            {
                if let Some(old) = cache.remove(&oldest)
                    && let Some((_, CoverResult::Image(source))) = old.result.get()
                {
                    bytes = bytes.saturating_sub(source.stored_bytes());
                }
            }
        }
    }
}

pub(crate) struct CoverCandidate<F> {
    pub(crate) tile: Tile,
    pub(crate) photo: Option<F>,
    pub(crate) urls: VecDeque<(String, bool)>,
    pub(crate) failed: bool,
}

impl<F> CoverCandidate<F> {
    pub(crate) fn new<const N: usize>(tile: Tile, photo: F, covers: [Option<String>; N], px: u32) -> Self {
        let mut urls = VecDeque::new();
        for url in covers.into_iter().flatten().map(|url| thumb(&url, px)) {
            if !urls.iter().any(|(candidate, _)| candidate == &url) {
                urls.push_back((url, false));
            }
        }
        Self { tile, photo: Some(photo), urls, failed: false }
    }

    pub(crate) fn has_fallback(&self) -> bool {
        self.tile.image.is_none() && !self.urls.is_empty()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CoverPlan {
    pub(crate) px: u32,
    pub(crate) skip_missing: bool,
    pub(crate) needed: usize,
    pub(crate) deadline: tokio::time::Instant,
}

pub(crate) async fn cover_round<F: Future<Output = Option<String>>>(
    lb: &crate::lb::Lb, cache: &CoverCache, candidates: impl Stream<Item = CoverCandidate<F>>, plan: CoverPlan,
) -> Vec<CoverCandidate<F>> {
    let CoverPlan { px, skip_missing, needed, deadline } = plan;
    let downloads = candidates.enumerate().map(|(index, mut candidate)| async move {
        if candidate.tile.image.is_none() {
            if let Some(photo) = candidate.photo.take() {
                let photo_deadline = deadline.min(tokio::time::Instant::now() + PHOTO_LOOKUP_LIMIT);
                match tokio::time::timeout_at(photo_deadline, photo).await {
                    Ok(Some(source)) => {
                        let url = thumb(&source, px);
                        candidate.urls.retain(|(other, _)| other != &url);
                        candidate.urls.push_front((url, false));
                    }
                    Ok(None) => {}
                    Err(_) => candidate.failed = true,
                }
            }
            if let Some((url, retry)) = candidate.urls.pop_front() {
                let limit = if retry { COVER_TIMEOUT } else { COVER_ATTEMPT_LIMIT };
                let attempt_deadline = deadline.min(tokio::time::Instant::now() + limit);
                match tokio::time::timeout_at(attempt_deadline, cache.get(lb, url.clone(), px)).await {
                    Ok(CoverResult::Image(image)) => candidate.tile.image = Some(image),
                    Ok(CoverResult::Missing) => {}
                    Ok(CoverResult::Unavailable) => candidate.failed = true,
                    Err(_) => {
                        candidate.failed = true;
                        // Fallbacks before the retry: a slow cover that ends up failing must not use up the deadline
                        // its fallbacks need. shortcut: a slow cover that does arrive was fetched twice (prod, Dec
                        // 2026: 169 requests for ~85 cold tiles); retry first only if the deadline can cover both.
                        if !retry {
                            candidate.urls.push_back((url, true));
                        }
                    }
                }
            }
        }
        (index, candidate)
    }).buffer_unordered(COVER_CONCURRENCY);
    tokio::pin!(downloads);
    let mut ready = BTreeMap::new();
    let mut finished = Vec::new();
    let mut confirmed = 0;
    let mut pending = false;
    while let Some((index, candidate)) = downloads.next().await {
        ready.insert(index, candidate);
        while let Some(candidate) = ready.remove(&finished.len()) {
            pending |= candidate.has_fallback();
            if !pending && (!skip_missing || candidate.tile.image.is_some()) {
                confirmed += 1;
            }
            finished.push(candidate);
            if confirmed == needed {
                return finished;
            }
        }
    }
    finished
}

pub(crate) async fn finish_covers<F: Future<Output = Option<String>>>(
    lb: &crate::lb::Lb, cache: &CoverCache, candidates: Vec<CoverCandidate<F>>,
    next: impl Future<Output = Vec<CoverCandidate<F>>>, plan: CoverPlan,
) -> (Vec<Tile>, bool) {
    // Advance metadata even while every download slot is busy. Both batches share the same slots.
    let (send, receive) = tokio::sync::oneshot::channel();
    let next_batch = stream::once(async { receive.await.unwrap_or_default() }).flat_map(stream::iter);
    let queue = stream::iter(candidates).chain(next_batch);
    let (mut candidates, _) = tokio::join!(
        cover_round(lb, cache, queue, plan),
        async { let _ = send.send(next.await); },
    );
    while candidates.iter().any(CoverCandidate::has_fallback) && tokio::time::Instant::now() < plan.deadline {
        candidates = cover_round(lb, cache, stream::iter(candidates), plan).await;
    }
    let mut unavailable = false;
    let tiles = candidates.into_iter().filter_map(|candidate| {
        if candidate.tile.image.is_none() {
            unavailable |= candidate.failed || candidate.has_fallback();
        }
        (!plan.skip_missing || candidate.tile.image.is_some()).then_some(candidate.tile)
    }).take(plan.needed).collect();
    (tiles, unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downscaling_semi_transparent_cover_keeps_premultiplied_rgba_valid() {
        let mut src = Pixmap::new(64, 64).unwrap();
        let data = src.data_mut();
        // Alternating opaque black and semi-transparent bright white stripes trigger Mitchell negative lobes.
        for y in 0..64 {
            for x in 0..64 {
                let i = (y * 64 + x) * 4;
                if (x / 2) % 2 == 0 {
                    data[i..i + 4].copy_from_slice(&[100, 100, 100, 100]);
                } else {
                    data[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
                }
            }
        }
        let tile = CoverImage::new(src, 16);
        assert!(!tile.opaque);
        for px in tile.pixels.data().as_chunks::<4>().0 {
            assert!(px[0] <= px[3] && px[1] <= px[3] && px[2] <= px[3], "invalid premultiplied pixel {px:?}");
        }
    }
}
