use rune::{
    ImageLimits, Lottie, LottieCache, LottieCacheConfig, LottieControl, Pixels, SurfaceFit, Waker,
    raster_rgba_contain, raster_rgba_cover,
};
use tlottie::{CPURenderer, Composition, Limits, RenderOptions};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// Grid showcase: total animation plays per profile visit and pause between them.
#[allow(dead_code)]
const SHOWCASE_PLAYS: usize = 3;
#[allow(dead_code)]
const SHOWCASE_PAUSE: Duration = Duration::from_secs(3);
/// Maximum number of parsed animations kept in memory; off-screen ones are evicted.
const MAX_LOTTIE_HANDLES: usize = 16;
/// Gifts include heavy 512x512 Lottie models; default limit (131072) rejects some of them.
const GIFT_MAX_TOTAL_VERTICES: usize = 524_288;
/// Rasterized gift frame max side (px) and playback cadence per context.
const RASTER_GRID_SIDE: f32 = 128.0;
const RASTER_MODAL_SIDE: f32 = 256.0;
const RASTER_GRID_FPS: f32 = 24.0;
const RASTER_MODAL_FPS: f32 = 30.0;

enum RasterMsg {
    Ready(PathBuf, f32),
    Failed(PathBuf),
}

#[allow(dead_code)]
enum ShowcasePhase {
    Idle,
    Playing { path: PathBuf, until: Option<Instant> },
    Pause { until: Instant },
    Done,
}

#[allow(dead_code)]
struct Showcase {
    phase: ShowcasePhase,
    plays: usize,
    last: Option<PathBuf>,
}

impl Default for Showcase {
    fn default() -> Self {
        Self {
            phase: ShowcasePhase::Idle,
            plays: 0,
            last: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum RasterKind {
    Grid,
    Modal,
}

struct RenderedAnim {
    frames: Vec<Option<Arc<[u8]>>>,
    dims: Option<(u32, u32)>,
}

type RasterCacheKey = (PathBuf, RasterKind);
/// Persistent LRU cache of rendered gift loops (survives closing/reopening the profile).
/// Weighted budget: a grid loop (64px, ~1.1 MB) costs 1, a modal loop (128px, ~4.6 MB) costs 4.
const MAX_CACHE_WEIGHT: usize = 12;

struct RasterWorker {
    stop: Arc<AtomicBool>,
    kind: RasterKind,
}

pub struct LottieStore {
    cache: Option<LottieCache>,
    handles: HashMap<PathBuf, Lottie>,
    controls: HashMap<PathBuf, LottieControl>,
    handle_order: Vec<PathBuf>,
    pending_tgs: HashSet<PathBuf>,
    failed: HashSet<PathBuf>,
    tgs_tx: mpsc::Sender<PathBuf>,
    tgs_rx: mpsc::Receiver<Result<(PathBuf, Vec<u8>), PathBuf>>,
    waker_slot: Arc<Mutex<Option<Waker>>>,
    start_instant: std::time::Instant,
    last_step: Option<std::time::Instant>,
    /// Gift sticker paths mounted by the last view build (visible virtual rows).
    visible: Mutex<Vec<PathBuf>>,
    /// Paths currently stepped and rendered live.
    live: Vec<PathBuf>,
    /// Whether each live handle is parsed and ready to render (aligned with `live`).
    live_ready: Vec<bool>,
    /// Rasterized animation frames (Rune Pixels updated from worker threads).
    raster_pixels: HashMap<PathBuf, Pixels>,
    raster_ready: HashSet<PathBuf>,
    raster_failed: HashSet<PathBuf>,
    raster_workers: HashMap<PathBuf, RasterWorker>,
    raster_cache: HashMap<RasterCacheKey, Arc<Mutex<Option<RenderedAnim>>>>,
    raster_cache_order: Vec<RasterCacheKey>,
    showcase: Showcase,
    raster_tx: mpsc::Sender<RasterMsg>,
    raster_rx: mpsc::Receiver<RasterMsg>,
}

impl Default for LottieStore {
    fn default() -> Self {
        let (tgs_tx, job_rx) = mpsc::channel::<PathBuf>();
        let (res_tx, tgs_rx) = mpsc::channel::<Result<(PathBuf, Vec<u8>), PathBuf>>();
        let (raster_tx, raster_rx) = mpsc::channel::<RasterMsg>();
        let waker_slot: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));
        let worker_waker = Arc::clone(&waker_slot);

        std::thread::spawn(move || {
            while let Ok(path) = job_rx.recv() {
                let res = match std::fs::read(&path) {
                    Ok(raw) => {
                        if raw.len() >= 2 && raw[0] == 0x1F && raw[1] == 0x8B {
                            match rune_deflate::decompress_gzip_limit(&raw, 4 * 1024 * 1024) {
                                Ok(json) => Ok((path, json)),
                                Err(_) => Err(path),
                            }
                        } else {
                            Ok((path, raw))
                        }
                    }
                    Err(_) => Err(path),
                };
                if res_tx.send(res).is_err() {
                    break;
                }
                if let Some(w) = worker_waker.lock().ok().and_then(|g| g.clone()) {
                    w();
                }
            }
        });

        Self {
            cache: None,
            handles: HashMap::new(),
            controls: HashMap::new(),
            handle_order: Vec::new(),
            pending_tgs: HashSet::new(),
            failed: HashSet::new(),
            tgs_tx,
            tgs_rx,
            waker_slot,
            start_instant: std::time::Instant::now(),
            last_step: None,
            visible: Mutex::new(Vec::new()),
            live: Vec::new(),
            live_ready: Vec::new(),
            raster_pixels: HashMap::new(),
            raster_ready: HashSet::new(),
            raster_failed: HashSet::new(),
            raster_workers: HashMap::new(),
            raster_cache: HashMap::new(),
            raster_cache_order: Vec::new(),
            showcase: Showcase::default(),
            raster_tx,
            raster_rx,
        }
    }
}

impl LottieStore {
    /// `(parsed handles, rasterized gifts, live handles)` for memory telemetry.
    #[cfg(feature = "mem-bench")]
    pub fn stats(&self) -> (usize, usize, usize) {
        (self.handles.len(), self.raster_pixels.len(), self.live.len())
    }

    pub fn set_waker(&mut self, waker: Waker) {
        if let Ok(mut g) = self.waker_slot.lock() {
            *g = Some(waker.clone());
        }
        if self.cache.is_none() {
            let mut cfg = LottieCacheConfig {
                max_entries: 24,
                max_bytes: 24 * 1024 * 1024,
                ..Default::default()
            };
            cfg.limits.lottie.max_total_vertices = GIFT_MAX_TOTAL_VERTICES;
            self.cache = Some(LottieCache::with_config(waker, cfg));
        }
    }

    pub fn drain(&mut self) -> bool {
        let mut changed = false;
        while let Ok(res) = self.tgs_rx.try_recv() {
            match res {
                Ok((path, json)) => {
                    self.pending_tgs.remove(&path);
                    if let Some(cache) = &self.cache {
                        let handle = cache.load(json);
                        if let Some(ctrl) = handle.control() {
                            ctrl.set_looping(true);
                            ctrl.set_fps(30.0);
                        }
                        if !self.handles.contains_key(&path) {
                            self.handle_order.push(path.clone());
                        }
                        self.handles.insert(path, handle);
                        changed = true;
                    }
                }
                Err(path) => {
                    self.pending_tgs.remove(&path);
                    self.failed.insert(path);
                }
            }
        }
        while let Ok(msg) = self.raster_rx.try_recv() {
            match msg {
                RasterMsg::Ready(p, dur) => {
                    if self.live.contains(&p) && self.raster_pixels.contains_key(&p) {
                        self.raster_ready.insert(p.clone());
                        if let ShowcasePhase::Playing { path, until } = &mut self.showcase.phase
                            && *path == p
                            && until.is_none()
                        {
                            *until = Some(Instant::now() + Duration::from_secs_f32(dur.max(0.1)));
                        }
                        changed = true;
                    }
                }
                RasterMsg::Failed(p) => {
                    let was_live = self.live.contains(&p);
                    self.raster_ready.remove(&p);
                    self.raster_failed.insert(p);
                    if was_live {
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// Returns the persistent playback controller for `path` (created once the animation is
    /// parsed). `Lottie::control()` makes a fresh player on every call, so it must be cached.
    pub fn control(&self, path: &Path) -> Option<LottieControl> {
        self.controls.get(path).cloned()
    }

    /// Resets the list of mounted gift cards. Called at the start of `gifts_grid`.
    pub fn begin_visible_frame(&self) {
        if let Ok(mut g) = self.visible.lock() {
            g.clear();
        }
    }

    /// Records a gift card built by the virtualized grid (visible rows only).
    pub fn note_visible(&self, path: &Path) {
        if let Ok(mut g) = self.visible.lock()
            && !g.iter().any(|p| p == path)
        {
            g.push(path.to_path_buf());
        }
    }

    /// Rasterized frames for `path` once the first frame has been produced.
    pub fn pixels(&self, path: &Path) -> Option<&Pixels> {
        if self.raster_ready.contains(path) {
            self.raster_pixels.get(path)
        } else {
            None
        }
    }

    pub fn is_raster_failed(&self, path: &Path) -> bool {
        self.raster_failed.contains(path)
    }

    fn start_raster(&mut self, path: &Path, kind: RasterKind, max_side: f32, target_fps: f32, looping: bool) {
        if self.raster_failed.contains(path) {
            return;
        }
        if let Some(existing) = self.raster_workers.get(path) {
            if existing.kind == kind {
                return;
            }
            // Grid cards play once, modal animations loop at a higher resolution. Switching
            // kinds (opening/closing the gift modal) must restart the worker with the new
            // profile, otherwise the modal would show the finished grid animation frozen.
            if let Some(old) = self.raster_workers.remove(path) {
                old.stop.store(true, Ordering::Relaxed);
            }
            self.raster_ready.remove(path);
            self.raster_pixels.remove(path);
        } else if self.raster_ready.contains(path) || self.raster_pixels.contains_key(path) {
            // Stale state from a finished worker: restart from frame 0.
            self.raster_ready.remove(path);
            self.raster_pixels.remove(path);
        }
        let key: RasterCacheKey = (path.to_path_buf(), kind);
        self.raster_cache_order.retain(|k| k != &key);
        self.raster_cache_order.push(key.clone());
        let entry = self
            .raster_cache
            .entry(key.clone())
            .or_insert_with(|| Arc::new(Mutex::new(None)))
            .clone();
        // Evict least-recently-used cached loops that are not being played right now.
        let weight = |k: &RasterCacheKey| if k.1 == RasterKind::Modal { 4 } else { 1 };
        let mut total: usize = self.raster_cache_order.iter().map(weight).sum();
        let mut i = 0;
        while total > MAX_CACHE_WEIGHT && i < self.raster_cache_order.len() {
            let k = &self.raster_cache_order[i];
            let in_use = self
                .raster_workers
                .get(&k.0)
                .is_some_and(|w| w.kind == k.1);
            if in_use {
                i += 1;
            } else {
                let evicted = self.raster_cache_order.remove(i);
                total = total.saturating_sub(weight(&evicted));
                self.raster_cache.remove(&evicted);
            }
        }
        let pixels = Pixels::new();
        self.raster_pixels.insert(path.to_path_buf(), pixels.clone());
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);
        let path_owned = path.to_path_buf();
        let tx = self.raster_tx.clone();
        let waker_slot = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            raster_worker(
                &path_owned,
                &pixels,
                &stop_thread,
                &tx,
                &waker_slot,
                entry,
                max_side,
                target_fps,
                looping,
            );
        });
        self.raster_workers.insert(
            path.to_path_buf(),
            RasterWorker { stop, kind },
        );
    }

    pub fn trim_unused(&self) {
        if let Some(cache) = &self.cache {
            cache.trim_unused();
        }
    }

    #[allow(dead_code)]
    fn pick_next_visible(&self) -> Option<PathBuf> {
        let g = self.visible.lock().ok()?;
        if g.is_empty() {
            return None;
        }
        let start = self
            .showcase
            .last
            .as_ref()
            .and_then(|last| g.iter().position(|p| p == last).map(|i| i + 1))
            .unwrap_or(0)
            % g.len();
        Some(g[start].clone())
    }

    /// Drives the gift showcase. With an open modal its animation loops continuously;
    /// otherwise visible grid cards play one at a time: at most `SHOWCASE_PLAYS` full loops
    /// per profile visit with a `SHOWCASE_PAUSE` gap between them.
    /// Returns `(changed, wake)`: `wake` schedules the next poll at the play/pause boundary.
    pub fn sync_and_step(&mut self, modal: Option<PathBuf>) -> (bool, Option<Duration>) {
        let now = Instant::now();
        let modal_active = modal.is_some();
        let mut desired: Vec<PathBuf> = Vec::new();
        let mut changed = false;
        let mut wake: Option<Duration> = None;

        if let Some(m) = modal {
            desired.push(m);
        } else {
            // Animate every currently visible gift card once (grid is already virtualized via
            // `.virtual_rows`, so off-screen gifts are never queued even with 10,000+ items).
            const MAX_VISIBLE_GIFTS: usize = 15;
            if let Ok(g) = self.visible.lock() {
                for p in g.iter().take(MAX_VISIBLE_GIFTS) {
                    if !desired.iter().any(|d| d == p) {
                        desired.push(p.clone());
                    }
                }
            }
            let _ = now;
        }

        changed |= desired != self.live;
        if desired != self.live {
            let stale: Vec<PathBuf> = self
                .raster_workers
                .keys()
                .filter(|p| !desired.iter().any(|d| d == *p))
                .cloned()
                .collect();
            for p in stale {
                if let Some(w) = self.raster_workers.remove(&p) {
                    w.stop.store(true, Ordering::Relaxed);
                }
                self.raster_ready.remove(&p);
                self.raster_pixels.remove(&p);
            }
            self.live = desired;
            self.live_ready = vec![false; self.live.len()];
        }
        let live_snapshot = self.live.clone();
        let (kind, side, fps) = if modal_active {
            (RasterKind::Modal, RASTER_MODAL_SIDE, RASTER_MODAL_FPS)
        } else {
            (RasterKind::Grid, RASTER_GRID_SIDE, RASTER_GRID_FPS)
        };
        for p in &live_snapshot {
            if self.raster_failed.contains(p) {
                // Vector fallback is only worth its CPU for the single modal gift.
                if modal_active
                    && !self.handles.contains_key(p)
                    && !self.pending_tgs.contains(p)
                    && !self.failed.contains(p)
                {
                    self.pending_tgs.insert(p.clone());
                    let _ = self.tgs_tx.send(p.clone());
                }
            } else {
                self.start_raster(p, kind, side, fps, modal_active);
            }
        }
        for p in &live_snapshot {
            if modal_active
                && self.raster_failed.contains(p)
                && !self.controls.contains_key(p)
                && let Some(ctrl) = self.handles.get(p).and_then(Lottie::control)
            {
                ctrl.set_looping(true);
                ctrl.set_fps(30.0);
                self.controls.insert(p.clone(), ctrl);
            }
        }
        let ready_now: Vec<bool> = self
            .live
            .iter()
            .map(|p| {
                if self.raster_failed.contains(p) {
                    self.controls.contains_key(p)
                } else {
                    self.raster_ready.contains(p)
                }
            })
            .collect();
        if ready_now != self.live_ready {
            self.live_ready = ready_now;
            changed = true;
        }
        let fallback_active = modal_active
            && self.live.iter().any(|p| {
                self.raster_failed.contains(p)
                    && (self.controls.contains_key(p)
                        || self.pending_tgs.contains(p)
                        || self.handles.get(p).is_some_and(|h| h.is_pending()))
            });
        if fallback_active {
            wake = Some(Duration::from_millis(33));
        }
        self.evict_handles();
        self.step_live();
        (changed, wake)
    }

    /// Stops all animations and drops parsed handles when the Gifts tab is closed.
    pub fn clear_live(&mut self) -> bool {
        let changed = !self.live.is_empty()
            || !self.handles.is_empty()
            || !self.raster_workers.is_empty()
            || !self.raster_ready.is_empty();
        self.live.clear();
        self.live_ready.clear();
        self.showcase = Showcase::default();
        if let Ok(mut g) = self.visible.lock() {
            g.clear();
        }
        for (_, w) in self.raster_workers.drain() {
            w.stop.store(true, Ordering::Relaxed);
        }
        self.raster_ready.clear();
        self.raster_pixels.clear();
        self.controls.clear();
        if !self.handles.is_empty() {
            if let Some(cache) = &self.cache {
                for h in self.handles.values() {
                    cache.evict(h.id());
                }
            }
            self.handles.clear();
            self.handle_order.clear();
        }
        changed
    }

    fn evict_handles(&mut self) {
        if self.handles.len() <= MAX_LOTTIE_HANDLES {
            return;
        }
        let mut keep: Vec<PathBuf> = self
            .live
            .iter()
            .filter(|p| self.handles.contains_key(*p))
            .cloned()
            .collect();
        for p in self.handle_order.iter().rev() {
            if keep.len() >= MAX_LOTTIE_HANDLES {
                break;
            }
            if self.handles.contains_key(p) && !keep.iter().any(|k| k == p) {
                keep.push(p.clone());
            }
        }
        let removed: Vec<PathBuf> = self
            .handles
            .keys()
            .filter(|p| !keep.iter().any(|k| k == *p))
            .cloned()
            .collect();
        for p in removed {
            self.controls.remove(&p);
            if let Some(h) = self.handles.remove(&p)
                && let Some(cache) = &self.cache
            {
                cache.evict(h.id());
            }
        }
        self.handle_order.retain(|p| self.handles.contains_key(p));
    }

    /// Steps the live animations at ~30 FPS using monotonic time. `LottieControl::step` bumps
    /// `rev` directly so `canvas_with_live` repaints without triggering a full UI tree rebuild.
    fn step_live(&mut self) {
        if self.live.is_empty() {
            return;
        }
        let now_inst = std::time::Instant::now();
        if let Some(prev) = self.last_step
            && now_inst.duration_since(prev).as_millis() < 33
        {
            return;
        }
        self.last_step = Some(now_inst);
        let elapsed = now_inst.duration_since(self.start_instant).as_secs_f64();
        for p in &self.live {
            if let Some(ctrl) = self.controls.get(p) {
                ctrl.step(elapsed, false, true);
            }
        }
    }
}

/// Lightweight background `.tgs` player for Telegram animated emoji in chats and reactions.
/// Separate from `LottieStore` so closing the Gifts tab never interrupts chat animations.
pub struct EmojiAnimStore {
    pixels: HashMap<PathBuf, Pixels>,
    ready: HashSet<PathBuf>,
    failed: HashSet<PathBuf>,
    workers: HashMap<PathBuf, AtomicStop>,
    cache: HashMap<PathBuf, Arc<Mutex<Option<RenderedAnim>>>>,
    order: Vec<PathBuf>,
    waker_slot: Arc<Mutex<Option<Waker>>>,
    tx: mpsc::Sender<RasterMsg>,
    rx: mpsc::Receiver<RasterMsg>,
}

struct AtomicStop(Arc<AtomicBool>);

impl EmojiAnimStore {
    /// `(cached animated emoji, raster cache entries)` for memory telemetry.
    #[cfg(feature = "mem-bench")]
    pub fn stats(&self) -> (usize, usize) {
        (self.pixels.len(), self.cache.len())
    }
}

impl Default for EmojiAnimStore {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            pixels: HashMap::new(),
            ready: HashSet::new(),
            failed: HashSet::new(),
            workers: HashMap::new(),
            cache: HashMap::new(),
            order: Vec::new(),
            waker_slot: Arc::new(Mutex::new(None)),
            tx,
            rx,
        }
    }
}

impl EmojiAnimStore {
    pub fn set_waker(&mut self, waker: Waker) {
        if let Ok(mut g) = self.waker_slot.lock() {
            *g = Some(waker);
        }
    }

    pub fn drain(&mut self) -> bool {
        let mut changed = false;
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                RasterMsg::Ready(p, _) => {
                    if self.pixels.contains_key(&p) && self.ready.insert(p) {
                        changed = true;
                    }
                }
                RasterMsg::Failed(p) => {
                    self.ready.remove(&p);
                    self.workers.remove(&p);
                    self.pixels.remove(&p);
                    self.failed.insert(p);
                }
            }
        }
        changed
    }

    pub fn ensure_playing(&mut self, path: &Path) {
        let is_tgs = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("tgs"));
        if !is_tgs || self.workers.contains_key(path) || self.failed.contains(path) || !path.exists() {
            return;
        }
        const MAX_EMOJI_ANIMS: usize = 24;
        while self.order.len() >= MAX_EMOJI_ANIMS {
            let old = self.order.remove(0);
            if let Some(stop) = self.workers.remove(&old) {
                stop.0.store(true, Ordering::Relaxed);
            }
            self.ready.remove(&old);
            self.pixels.remove(&old);
            self.cache.remove(&old);
        }
        let pb = path.to_path_buf();
        let entry = self
            .cache
            .entry(pb.clone())
            .or_insert_with(|| Arc::new(Mutex::new(None)))
            .clone();
        let pixels = Pixels::new();
        self.pixels.insert(pb.clone(), pixels.clone());
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);
        let tx = self.tx.clone();
        let waker_slot = Arc::clone(&self.waker_slot);
        let path_owned = pb.clone();
        std::thread::spawn(move || {
            raster_worker(
                &path_owned,
                &pixels,
                &stop_thread,
                &tx,
                &waker_slot,
                entry,
                96.0,
                24.0,
                false,
            );
        });
        self.order.retain(|p| p != &pb);
        self.order.push(pb.clone());
        self.workers.insert(pb, AtomicStop(stop));
    }

    /// Replays a cached emoji animation once from frame 0 (e.g. when clicking a reaction).
    pub fn replay(&mut self, path: &Path) {
        if self.failed.contains(path) || !path.exists() {
            return;
        }
        if let Some(old) = self.workers.remove(path) {
            old.0.store(true, Ordering::Relaxed);
        }
        self.ensure_playing(path);
    }

    pub fn pixels(&self, path: &Path) -> Option<&Pixels> {
        if self.ready.contains(path) {
            self.pixels.get(path)
        } else {
            None
        }
    }
}

/// tiny-skia produces premultiplied RGBA; Rune's `Pixels::set` expects straight alpha.
fn unpremultiply_rgba(px: &mut [u8]) {
    for p in px.as_chunks_mut::<4>().0 {
        let a = p[3] as u32;
        if a == 0 {
            p[0] = 0;
            p[1] = 0;
            p[2] = 0;
        } else if a < 255 {
            p[0] = ((p[0] as u32 * 255 + a / 2) / a).min(255) as u8;
            p[1] = ((p[1] as u32 * 255 + a / 2) / a).min(255) as u8;
            p[2] = ((p[2] as u32 * 255 + a / 2) / a).min(255) as u8;
        }
    }
}

/// Renders one gift TGS into RGBA frames on a background thread and streams them into `Pixels`.
/// Rendered frames are cached per loop in `entry`, so subsequent loops and re-opens of the
/// same gift publish buffers zero-copy without rendering.
#[allow(clippy::too_many_arguments)]
fn raster_worker(
    path: &Path,
    pixels: &Pixels,
    stop: &AtomicBool,
    tx: &mpsc::Sender<RasterMsg>,
    waker_slot: &Arc<Mutex<Option<Waker>>>,
    entry: Arc<Mutex<Option<RenderedAnim>>>,
    max_side: f32,
    target_fps: f32,
    looping: bool,
) {
    let wake = || {
        if let Some(w) = waker_slot.lock().ok().and_then(|g| g.clone()) {
            w();
        }
    };
    let fail = || {
        let _ = tx.send(RasterMsg::Failed(path.to_path_buf()));
        wake();
    };
    let mut first = true;
    let start = std::time::Instant::now();

    // Fast path: the whole loop is already cached — skip file read/parse/prepare.
    #[allow(clippy::type_complexity)]
    let complete: Option<(Vec<Option<Arc<[u8]>>>, (u32, u32))> = {
        let g = entry.lock().unwrap_or_else(|e| e.into_inner());
        match &*g {
            Some(r) if r.dims.is_some() && r.frames.iter().all(|f| f.is_some()) => {
                Some((r.frames.clone(), r.dims.unwrap()))
            }
            _ => None,
        }
    };
    if let Some((frames, (w, h))) = complete {
        let loop_frames = frames.len().max(1);
        loop {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let elapsed = start.elapsed().as_secs_f32();
            let tick = (elapsed * target_fps).floor() as u64;
            let finished = !looping && (tick as usize) >= loop_frames.saturating_sub(1);
            let idx = if finished {
                loop_frames - 1
            } else {
                (tick as usize) % loop_frames
            };
            if let Some(Some(buf)) = frames.get(idx) {
                pixels.set_shared(w, h, Arc::clone(buf));
                if first {
                    first = false;
                    let _ = tx.send(RasterMsg::Ready(
                        path.to_path_buf(),
                        loop_frames as f32 / target_fps,
                    ));
                    wake();
                }
            }
            if finished {
                return;
            }
            let target = (tick + 1) as f32 / target_fps;
            let wait = target - start.elapsed().as_secs_f32();
            if wait > 0.0 {
                std::thread::sleep(Duration::from_secs_f32(wait.min(0.042)));
            }
        }
    }

    let Ok(raw) = std::fs::read(path) else {
        fail();
        return;
    };
    let json = if raw.len() >= 2 && raw[0] == 0x1F && raw[1] == 0x8B {
        match rune_deflate::decompress_gzip_limit(&raw, 4 * 1024 * 1024) {
            Ok(j) => j,
            Err(_) => {
                fail();
                return;
            }
        }
    } else {
        raw
    };
    let Ok(comp) = Composition::parse(&json, &Limits::default()) else {
        fail();
        return;
    };
    let duration_secs = comp.duration_secs();
    if duration_secs <= 0.0 {
        fail();
        return;
    }
    let is_static = comp.is_static();
    let in_point = comp.in_point;
    let out_point = comp.out_point;
    let native_side = comp.width.max(comp.height).max(1) as f32;
    let scale = (max_side / native_side).min(1.0);
    let w = ((comp.width as f32 * scale).round() as u32).max(1);
    let h = ((comp.height as f32 * scale).round() as u32).max(1);
    let fps = if comp.frame_rate > 0.0 {
        comp.frame_rate
    } else {
        target_fps
    };
    let mut renderer = CPURenderer::new(comp);
    let mut u32_buf = vec![0u32; (w * h) as usize];
    let mut rgba_scratch = vec![0u8; u32_buf.len() * 4];
    // Fine curve tolerance eliminates edge rippling/aliasing on curved sticker outlines.
    let render_opts = RenderOptions {
        curve_tolerance: 0.1,
        ..RenderOptions::default()
    };
    let loop_frames = if is_static {
        1
    } else {
        ((duration_secs * target_fps).round() as usize).clamp(1, 600)
    };
    {
        let mut g = entry.lock().unwrap_or_else(|e| e.into_inner());
        match &mut *g {
            Some(r) if r.frames.len() == loop_frames => {}
            _ => {
                *g = Some(RenderedAnim {
                    frames: vec![None; loop_frames],
                    dims: None,
                });
            }
        }
    }
    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let elapsed = start.elapsed().as_secs_f32();
        let tick = (elapsed * target_fps).floor() as u64;
        let finished = !looping && (tick as usize) >= loop_frames.saturating_sub(1);
        let idx = if finished {
            loop_frames - 1
        } else {
            (tick as usize) % loop_frames
        };
        let cached = {
            let g = entry.lock().unwrap_or_else(|e| e.into_inner());
            g.as_ref()
                .and_then(|r| r.dims.map(|d| (d, r.frames.get(idx).and_then(|f| f.clone()))))
        };
        let mut published = false;
        if let Some(((w, h), Some(buf))) = cached {
            pixels.set_shared(w, h, buf);
            published = true;
        }
        if !published {
            let phase = idx as f32 / target_fps;
            let frame = (in_point + phase * fps)
                .clamp(in_point, (out_point - 0.001).max(in_point));
            match renderer.render(frame, &mut u32_buf, w, h, render_opts) {
                Ok(()) => {
                    for (dst, px) in rgba_scratch.as_chunks_mut::<4>().0.iter_mut().zip(&u32_buf) {
                        dst.copy_from_slice(&px.to_le_bytes());
                    }
                    unpremultiply_rgba(&mut rgba_scratch);
                    let buf: Arc<[u8]> = Arc::from(rgba_scratch.as_slice());
                    {
                        let mut g = entry.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(r) = g.as_mut()
                            && r.frames.len() == loop_frames
                        {
                            r.frames[idx] = Some(Arc::clone(&buf));
                            r.dims = Some((w, h));
                        }
                    }
                    pixels.set_shared(w, h, buf);
                    published = true;
                }
                Err(_) => {
                    if first {
                        fail();
                    }
                    return;
                }
            }
        }
        if published && first {
            first = false;
            let _ = tx.send(RasterMsg::Ready(
                path.to_path_buf(),
                loop_frames as f32 / target_fps,
            ));
            wake();
        }
        if finished || is_static {
            return;
        }
        let target = (tick + 1) as f32 / target_fps;
        let wait = target - start.elapsed().as_secs_f32();
        if wait > 0.0 {
            std::thread::sleep(Duration::from_secs_f32(wait.min(0.042)));
        }
    }
}

pub struct DecodedImage {
    pub path: PathBuf,
    pub is_avatar: bool,
    pub width: u32,
    pub height: u32,
    pub pixels: Pixels,
}

type Job = (PathBuf, bool);
type JobResult = Result<DecodedImage, Job>;

const MAX_CACHED_PHOTOS: usize = 64;
const MAX_CACHED_AVATARS: usize = 512;

pub struct ImageCache {
    avatars: HashMap<PathBuf, DecodedImage>,
    avatar_order: std::collections::VecDeque<PathBuf>,
    photos: HashMap<PathBuf, DecodedImage>,
    photo_order: std::collections::VecDeque<PathBuf>,
    pinned_photos: HashSet<PathBuf>,
    pending: HashSet<Job>,
    failed: HashSet<Job>,
    avatar_tx: mpsc::Sender<PathBuf>,
    photo_tx: mpsc::Sender<PathBuf>,
    res_rx: mpsc::Receiver<JobResult>,
    waker_slot: Arc<Mutex<Option<Waker>>>,
}

impl ImageCache {
    /// `(cached photos, cached avatars, pending decodes)` for memory telemetry.
    #[cfg(feature = "mem-bench")]
    pub fn stats(&self) -> (usize, usize, usize) {
        (self.photos.len(), self.avatars.len(), self.pending.len())
    }
}

impl Default for ImageCache {
    fn default() -> Self {
        let (avatar_tx, avatar_rx) = mpsc::channel::<PathBuf>();
        let (photo_tx, photo_rx) = mpsc::channel::<PathBuf>();
        let (res_tx, res_rx) = mpsc::channel::<JobResult>();
        let waker_slot: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));

        // Dedicated fast worker for small 88x88 avatars so they are never
        // blocked behind heavy photo/image decodes on startup.
        let avatar_res_tx = res_tx.clone();
        let avatar_waker = Arc::clone(&waker_slot);
        std::thread::spawn(move || {
            while let Ok(path) = avatar_rx.recv() {
                let res = match decode_file(&path, true) {
                    Some(img) => Ok(img),
                    None => Err((path, true)),
                };
                if avatar_res_tx.send(res).is_err() {
                    break;
                }
                if let Some(w) = avatar_waker.lock().ok().and_then(|g| g.clone()) {
                    w();
                }
            }
        });

        let photo_waker = Arc::clone(&waker_slot);
        std::thread::spawn(move || {
            while let Ok(path) = photo_rx.recv() {
                let res = match decode_file(&path, false) {
                    Some(img) => Ok(img),
                    None => Err((path, false)),
                };
                if res_tx.send(res).is_err() {
                    break;
                }
                if let Some(w) = photo_waker.lock().ok().and_then(|g| g.clone()) {
                    w();
                }
            }
        });

        Self {
            avatars: HashMap::new(),
            avatar_order: std::collections::VecDeque::new(),
            photos: HashMap::new(),
            photo_order: std::collections::VecDeque::new(),
            pinned_photos: HashSet::new(),
            pending: HashSet::new(),
            failed: HashSet::new(),
            avatar_tx,
            photo_tx,
            res_rx,
            waker_slot,
        }
    }
}

impl ImageCache {
    pub fn set_waker(&mut self, waker: Waker) {
        if let Ok(mut g) = self.waker_slot.lock() {
            *g = Some(waker);
        }
    }

    pub fn get(&self, path: &Path, is_avatar: bool) -> Option<&DecodedImage> {
        if is_avatar {
            self.avatars.get(path)
        } else {
            self.photos.get(path)
        }
    }

    /// Requests a photo that must never be evicted from cache (e.g. active chat wallpapers).
    pub fn request_pinned(&mut self, path: PathBuf) {
        self.pinned_photos.insert(path.clone());
        self.request(path, false);
    }

    pub fn request(&mut self, path: PathBuf, is_avatar: bool) {
        let already_loaded = if is_avatar {
            self.avatars.contains_key(path.as_path())
        } else {
            self.photos.contains_key(path.as_path())
        };
        if already_loaded {
            return;
        }
        let key = (path.clone(), is_avatar);
        if self.pending.contains(&key) || self.failed.contains(&key) {
            return;
        }
        self.pending.insert(key);
        if is_avatar {
            let _ = self.avatar_tx.send(path);
        } else {
            let _ = self.photo_tx.send(path);
        }
    }

    pub fn drain(&mut self) -> bool {
        let mut changed = false;
        while let Ok(item) = self.res_rx.try_recv() {
            match item {
                Ok(img) => {
                    let key = (img.path.clone(), img.is_avatar);
                    self.pending.remove(&key);
                    if img.is_avatar {
                        let p = img.path.clone();
                        if !self.avatars.contains_key(&p) {
                            while self.avatar_order.len() >= MAX_CACHED_AVATARS {
                                if let Some(old) = self.avatar_order.pop_front() {
                                    self.avatars.remove(&old);
                                }
                            }
                            self.avatar_order.push_back(p.clone());
                        }
                        self.avatars.insert(p, img);
                    } else {
                        let p = img.path.clone();
                        if !self.photos.contains_key(&p) && !self.pinned_photos.contains(&p) {
                            let mut checked = 0usize;
                            while self.photo_order.len() >= MAX_CACHED_PHOTOS
                                && checked < self.photo_order.len()
                            {
                                if let Some(old) = self.photo_order.pop_front() {
                                    if self.pinned_photos.contains(&old) {
                                        self.photo_order.push_back(old);
                                        checked += 1;
                                    } else {
                                        self.photos.remove(&old);
                                        break;
                                    }
                                }
                            }
                            self.photo_order.push_back(p.clone());
                        }
                        self.photos.insert(p, img);
                    }
                    changed = true;
                }
                Err(key) => {
                    self.pending.remove(&key);
                    self.failed.insert(key);
                }
            }
        }
        changed
    }

    pub fn fit_size(&self, path: &Path, max_w: f32, max_h: f32) -> (f32, f32) {
        let Some(img) = self.photos.get(path) else {
            return (220.0, 160.0);
        };
        let iw = img.width.max(1) as f32;
        let ih = img.height.max(1) as f32;
        let scale = (max_w / iw).min(max_h / ih).min(1.0);
        ((iw * scale).max(60.0), (ih * scale).max(60.0))
    }

    /// Telegram-like adaptive photo sizing from real decoded dimensions.
    /// Returns `(width, height, fit)`:
    /// - small photos stay close to native size (only tiny thumbnails are lifted to a readable size);
    /// - landscape/portrait photos use the full available bubble budget;
    /// - extreme panoramas/screenshots are center-cropped (`SurfaceFit::Fill`) to a sane aspect
    ///   ratio instead of collapsing into a thin unreadable strip.
    pub fn adaptive_photo_size(&self, path: &Path, max_w: f32, max_h: f32) -> (f32, f32, SurfaceFit) {
        const MAX_ASPECT: f32 = 2.0;
        const MIN_ASPECT: f32 = 0.55;
        const MIN_SIDE: f32 = 120.0;
        let Some(img) = self.photos.get(path) else {
            return (max_w * 0.78, max_h * 0.78, SurfaceFit::ScaleDown);
        };
        let iw = img.width.max(1) as f32;
        let ih = img.height.max(1) as f32;
        let mut crop_w = iw;
        let mut crop_h = ih;
        let mut cropped = false;
        if iw / ih > MAX_ASPECT {
            crop_w = ih * MAX_ASPECT;
            cropped = true;
        } else if iw / ih < MIN_ASPECT {
            crop_h = iw / MIN_ASPECT;
            cropped = true;
        }
        let fit_scale = (max_w / crop_w).min(max_h / crop_h);
        let scale = if fit_scale < 1.0 {
            fit_scale
        } else if crop_w < MIN_SIDE || crop_h < MIN_SIDE {
            (MIN_SIDE / crop_w.max(crop_h)).min(fit_scale).min(2.0)
        } else {
            1.0
        };
        (
            (crop_w * scale).round().max(1.0),
            (crop_h * scale).round().max(1.0),
            if cropped { SurfaceFit::Fill } else { SurfaceFit::ScaleDown },
        )
    }
}

fn decode_file(path: &Path, is_avatar: bool) -> Option<DecodedImage> {
    let bytes = std::fs::read(path).ok()?;
    let limits = ImageLimits::default();
    if is_avatar {
        let px = 88u32;
        let rgba = raster_rgba_cover(&bytes, px, limits).ok()?;
        let pixels = Pixels::from_rgba(px, px, rgba);
        Some(DecodedImage {
            path: path.to_path_buf(),
            is_avatar: true,
            width: px,
            height: px,
            pixels,
        })
    } else {
        let (w, h, rgba) = raster_rgba_contain(&bytes, 720, 580, limits).ok()?;
        let pixels = Pixels::from_rgba(w, h, rgba);
        Some(DecodedImage {
            path: path.to_path_buf(),
            is_avatar: false,
            width: w,
            height: h,
            pixels,
        })
    }
}

#[cfg(test)]
mod adaptive_photo_tests {
    use super::*;

    fn cache_with(w: u32, h: u32) -> ImageCache {
        let mut cache = ImageCache::default();
        let path = PathBuf::from("adaptive-test.png");
        let pixels = Pixels::from_rgba(w, h, vec![0; (w * h * 4) as usize]);
        cache.photos.insert(
            path.clone(),
            DecodedImage {
                path,
                is_avatar: false,
                width: w,
                height: h,
                pixels,
            },
        );
        cache
    }

    #[test]
    fn small_photo_is_not_stretched_to_bubble_budget() {
        let cache = cache_with(200, 150);
        let (w, h, fit) = cache.adaptive_photo_size(Path::new("adaptive-test.png"), 460.0, 380.0);
        assert_eq!((w, h), (200.0, 150.0));
        assert_eq!(fit, SurfaceFit::ScaleDown);
    }

    #[test]
    fn tiny_photo_is_lifted_to_readable_size() {
        let cache = cache_with(60, 40);
        let (w, h, fit) = cache.adaptive_photo_size(Path::new("adaptive-test.png"), 460.0, 380.0);
        assert_eq!((w, h), (120.0, 80.0));
        assert_eq!(fit, SurfaceFit::ScaleDown);
    }

    #[test]
    fn panorama_is_capped_instead_of_becoming_a_thin_strip() {
        let cache = cache_with(960, 120);
        let (w, h, fit) = cache.adaptive_photo_size(Path::new("adaptive-test.png"), 460.0, 380.0);
        assert!(h >= 120.0 && w <= 460.0);
        assert!((w / h - 2.0).abs() < 0.05);
        assert_eq!(fit, SurfaceFit::Fill);
    }

    #[test]
    fn tall_photo_is_capped_and_cropped() {
        let cache = cache_with(180, 960);
        let (w, h, fit) = cache.adaptive_photo_size(Path::new("adaptive-test.png"), 460.0, 380.0);
        assert!(h <= 380.0 && w >= 100.0);
        assert!((h / w - 1.0 / 0.55).abs() < 0.05);
        assert_eq!(fit, SurfaceFit::Fill);
    }
}




