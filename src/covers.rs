//! Chart cover downloads: a shared byte-capped cache of decoded covers, and rounds that fetch a ranked list of
//! candidates in parallel within a deadline, keeping each tile's rank.

use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use resvg::tiny_skia::{FilterQuality, IntRect, Pixmap, PixmapPaint, Transform};
use futures_util::{Stream, StreamExt as _, stream};
use anyhow::Result;
use tokio::sync::OnceCell;

use crate::{chart::*, lb::thumb};

pub(crate) const COVER_BYTES: usize = 512 * 1024;
pub(crate) const COVER_CONCURRENCY: usize = 24;
pub(crate) const PHOTO_LOOKUP_LIMIT: Duration = Duration::from_secs(2);
pub(crate) const COVER_ATTEMPT_LIMIT: Duration = Duration::from_secs(1);
pub(crate) const COVER_TIMEOUT: Duration = Duration::from_secs(3);
pub(crate) const COVER_CACHE_BYTES: usize = 16 << 20;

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
        let color = average(&image);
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
            let mut pixels = Pixmap::new(size, size).expect("valid decoded cover dimensions");
            let scale = size as f32 / edge as f32;
            let transform = Transform::from_row(scale, 0., 0., scale, -(x as f32) * scale, -(y as f32) * scale);
            pixels.draw_pixmap(0, 0, image.as_ref(), &COVER_PAINT, transform, None);
            pixels
        };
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
    // Keep the last prepared size for repeated charts without holding a bitmap for every grid size.
    pub(crate) tile: Mutex<(u32, Arc<CoverImage>)>,
    pub(crate) resize: Arc<tokio::sync::Mutex<()>>,
}

impl CoverSource {
    pub(crate) fn prepared_tile(&self, px: u32) -> Option<Arc<CoverImage>> {
        let (size, tile) = &*self.tile.lock().unwrap();
        (*size == px || (tile.pixels.width() < *size && tile.pixels.width() <= px)).then(|| tile.clone())
    }

    pub(crate) fn stored_bytes(&self) -> usize {
        self.bytes.len() + self.tile.lock().unwrap().1.pixels.data().len()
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
            if cache.len() >= 256 {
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
            let load = async {
                let guard = cell.load.clone().lock_owned().await;
                if cell.result.get().is_some() {
                    return;
                }
                match lb.image_bytes(&url, COVER_BYTES).await {
                    Ok((kind, bytes)) => {
                        if let Ok(permit) = self.1.clone().acquire_owned().await {
                            let cache = self.clone();
                            let entry = cell.clone();
                            let url = url.clone();
                            // Once downloaded, publish from the worker even if the chart stops waiting.
                            let _ = tokio::task::spawn_blocking(move || {
                                let (_guard, _permit) = (guard, permit);
                                let image = crate::draw::decode_cover(&kind, &bytes)
                                    .map(|image| Arc::new(CoverSource {
                                        kind, bytes, tile: Mutex::new((px, CoverImage::new(image, px))), resize: Default::default(),
                                    }))
                                    .map_err(crate::lb::ImageFetchError::Invalid);
                                cache.publish_cover(&url, &entry, image);
                            }).await;
                        }
                    }
                    Err(error) => self.publish_cover(&url, &cell, Err(error)),
                }
            };
            if tokio::time::timeout(COVER_TIMEOUT, load).await.is_err() {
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
                *source.tile.lock().unwrap() = (px, tile.clone());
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
                tracing::debug!(?error, "chart cover failed");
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
        while bytes > COVER_CACHE_BYTES || cache.len() > 256 {
            let Some(oldest) = cache.iter().filter_map(|(url, cell)| Some((cell.result.get()?.0, url)))
                .min_by_key(|(at, _)| *at).map(|(_, url)| url.clone()) else { break };
            if let Some(old) = cache.remove(&oldest)
                && let Some((_, CoverResult::Image(source))) = old.result.get()
            {
                bytes = bytes.saturating_sub(source.stored_bytes());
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
