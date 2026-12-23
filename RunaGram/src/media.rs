use rune::{
    ImageLimits, Lottie, LottieCache, LottieCacheConfig, LottieControl, Pixels, Waker,
    raster_rgba_contain, raster_rgba_cover,
};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};

pub struct LottieStore {
    cache: Option<LottieCache>,
    handles: HashMap<PathBuf, Lottie>,
    pending_tgs: HashSet<PathBuf>,
    failed: HashSet<PathBuf>,
    tgs_tx: mpsc::Sender<PathBuf>,
    tgs_rx: mpsc::Receiver<Result<(PathBuf, Vec<u8>), PathBuf>>,
    waker_slot: Arc<Mutex<Option<Waker>>>,
    start_instant: std::time::Instant,
    last_step: Option<std::time::Instant>,
}

impl Default for LottieStore {
    fn default() -> Self {
        let (tgs_tx, job_rx) = mpsc::channel::<PathBuf>();
        let (res_tx, tgs_rx) = mpsc::channel::<Result<(PathBuf, Vec<u8>), PathBuf>>();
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
            pending_tgs: HashSet::new(),
            failed: HashSet::new(),
            tgs_tx,
            tgs_rx,
            waker_slot,
            start_instant: std::time::Instant::now(),
            last_step: None,
        }
    }
}

impl LottieStore {
    pub fn set_waker(&mut self, waker: Waker) {
        if let Ok(mut g) = self.waker_slot.lock() {
            *g = Some(waker.clone());
        }
        if self.cache.is_none() {
            let mut cfg = LottieCacheConfig::default();
            cfg.max_entries = 48;
            cfg.max_bytes = 24 * 1024 * 1024;
            self.cache = Some(LottieCache::with_config(waker, cfg));
        }
    }

    pub fn request(&mut self, path: PathBuf) {
        if self.handles.contains_key(&path)
            || self.pending_tgs.contains(&path)
            || self.failed.contains(&path)
        {
            return;
        }
        // Always inspect magic bytes off the UI thread so `.tgs` files without
        // a `.tgs` extension are still gzip-decompressed before Lottie loading.
        self.pending_tgs.insert(path.clone());
        let _ = self.tgs_tx.send(path);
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
        changed
    }

    pub fn control(&self, path: &Path) -> Option<LottieControl> {
        let ctrl = self.handles.get(path).and_then(Lottie::control)?;
        ctrl.set_looping(true);
        ctrl.set_fps(30.0);
        Some(ctrl)
    }

    pub fn trim_unused(&self) {
        if let Some(cache) = &self.cache {
            cache.trim_unused();
        }
    }

    pub fn animation(&self, path: &Path) -> Option<Arc<rune::LottieAnimation>> {
        self.handles.get(path).and_then(Lottie::animation).cloned()
    }

    /// Steps only the currently visible Lottie animations at ~30 FPS using monotonic time.
    /// `LottieControl::step` bumps `rev` directly so `canvas_with_live` repaints without
    /// triggering a full UI tree rebuild.
    pub fn step_visible<'a>(&mut self, paths: impl Iterator<Item = &'a Path>) {
        let now_inst = std::time::Instant::now();
        if let Some(prev) = self.last_step
            && now_inst.duration_since(prev).as_millis() < 33
        {
            return;
        }
        self.last_step = Some(now_inst);
        let elapsed = now_inst.duration_since(self.start_instant).as_secs_f64();
        for p in paths {
            if let Some(ctrl) = self.handles.get(p).and_then(Lottie::control) {
                ctrl.set_looping(true);
                ctrl.set_fps(30.0);
                ctrl.step(elapsed, false, true);
            }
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

pub struct ImageCache {
    avatars: HashMap<PathBuf, DecodedImage>,
    photos: HashMap<PathBuf, DecodedImage>,
    pending: HashSet<Job>,
    failed: HashSet<Job>,
    job_tx: mpsc::Sender<Job>,
    res_rx: mpsc::Receiver<JobResult>,
    waker_slot: Arc<Mutex<Option<Waker>>>,
}

impl Default for ImageCache {
    fn default() -> Self {
        let (job_tx, job_rx) = mpsc::channel::<Job>();
        let (res_tx, res_rx) = mpsc::channel::<JobResult>();
        let waker_slot: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));
        let worker_waker = Arc::clone(&waker_slot);

        // Single background decoder worker avoids CPU spikes when dozens of
        // avatars arrive simultaneously on startup.
        std::thread::spawn(move || {
            while let Ok((path, is_avatar)) = job_rx.recv() {
                let res = match decode_file(&path, is_avatar) {
                    Some(img) => Ok(img),
                    None => Err((path, is_avatar)),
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
            avatars: HashMap::new(),
            photos: HashMap::new(),
            pending: HashSet::new(),
            failed: HashSet::new(),
            job_tx,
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
        self.pending.insert(key.clone());
        let _ = self.job_tx.send(key);
    }

    pub fn drain(&mut self) -> bool {
        let mut changed = false;
        while let Ok(item) = self.res_rx.try_recv() {
            match item {
                Ok(img) => {
                    let key = (img.path.clone(), img.is_avatar);
                    self.pending.remove(&key);
                    if img.is_avatar {
                        self.avatars.insert(img.path.clone(), img);
                    } else {
                        self.photos.insert(img.path.clone(), img);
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
        let (w, h, rgba) = raster_rgba_contain(&bytes, 960, 780, limits).ok()?;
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
