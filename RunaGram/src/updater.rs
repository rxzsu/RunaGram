//! In-app chunked delta updater for RunaGram (Windows x64).
//!
//! Uses `update-manifest.json` published alongside each GitHub Release:
//! - Compares 256 KiB SHA-256 chunks of the running `runagram.exe` against the manifest.
//! - Downloads **only changed chunks** via HTTP Range (`curl.exe --range`).
//! - Verifies the full SHA-256 of the reconstructed `runagram.exe.new` (with automatic
//!   fallback to full standalone `runagram.exe` or `setup.exe` if TDLib changed).
//! - Performs safe atomic rename replacement on Windows (`exe -> .old`, `.new -> exe`).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::Sender;

pub const DEFAULT_MANIFEST_URL: &str =
    "https://github.com/rxzsu/RunaGram/releases/latest/download/update-manifest.json";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_CHUNK_SIZE: usize = 256 * 1024;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkInfo {
    pub offset: u64,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub version: String,
    pub tag: String,
    pub exe_url: String,
    pub exe_sha256: String,
    pub exe_size: u64,
    #[serde(default)]
    pub tdlib_sha256: String,
    #[serde(default)]
    pub setup_url: String,
    #[serde(default)]
    pub setup_sha256: String,
    #[serde(default = "default_chunk_size")]
    pub chunk_size: usize,
    #[serde(default)]
    pub chunks: Vec<ChunkInfo>,
}

fn default_chunk_size() -> usize {
    DEFAULT_CHUNK_SIZE
}

#[derive(Debug, Clone)]
pub struct UpdatePlan {
    pub manifest: UpdateManifest,
    pub need_full_setup: bool,
    pub changed_chunks: usize,
    pub total_chunks: usize,
    pub download_bytes: u64,
    pub full_bytes: u64,
}

#[derive(Debug, Clone)]
pub enum UpdaterEvent {
    UpToDate(String),
    UpdateAvailable(UpdatePlan),
    Progress {
        stage: String,
        done_bytes: u64,
        total_bytes: u64,
    },
    ReadyToRestart {
        version: String,
        staged_exe: Option<PathBuf>,
        setup_installer: Option<PathBuf>,
    },
    Error(String),
}

#[derive(Debug, Clone, Default)]
pub struct UpdaterUiState {
    pub checking: bool,
    pub downloading: bool,
    pub status: String,
    pub error: Option<String>,
    pub plan: Option<UpdatePlan>,
    pub progress_done: u64,
    pub progress_total: u64,
    pub ready_version: Option<String>,
    pub staged_exe: Option<PathBuf>,
    pub setup_installer: Option<PathBuf>,
}

/// Remove leftover `runagram.exe.old` from a previous in-app update.
pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let old = exe.with_extension("exe.old");
        if old.exists() {
            let _ = fs::remove_file(old);
        }
        let new_tmp = exe.with_extension("exe.new");
        if new_tmp.exists() {
            let _ = fs::remove_file(new_tmp);
        }
    }
}

/// Spawn a background check against GitHub Releases latest `update-manifest.json`.
pub fn spawn_check(tx: Sender<UpdaterEvent>, waker: Option<rune::Waker>) {
    std::thread::spawn(move || {
        let res = check_blocking();
        let _ = tx.send(res);
        if let Some(w) = waker {
            w();
        }
    });
}

/// Spawn a background delta download & verification.
pub fn spawn_download(plan: UpdatePlan, tx: Sender<UpdaterEvent>, waker: Option<rune::Waker>) {
    std::thread::spawn(move || {
        let res = download_and_stage(&plan, &tx, waker.as_ref());
        let _ = tx.send(res);
        if let Some(w) = waker {
            w();
        }
    });
}

/// Atomically replace the running `runagram.exe` with the verified staged binary and restart.
pub fn apply_and_restart(staged_exe: Option<&Path>, setup_installer: Option<&Path>) -> Result<(), String> {
    if let Some(setup) = setup_installer {
        Command::new(setup)
            .spawn()
            .map_err(|e| format!("Не удалось запустить установщик: {e}"))?;
        std::process::exit(0);
    }
    let Some(new_path) = staged_exe else {
        return Err("Файл обновления не найден.".into());
    };
    let cur = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let old = cur.with_extension("exe.old");
    if old.exists() {
        let _ = fs::remove_file(&old);
    }
    fs::rename(&cur, &old)
        .map_err(|e| format!("Не удалось переименовать текущий файл: {e}"))?;
    if let Err(e) = fs::rename(new_path, &cur) {
        let _ = fs::rename(&old, &cur);
        return Err(format!("Не удалось подменить бинарник: {e}"));
    }
    Command::new(&cur)
        .spawn()
        .map_err(|e| format!("Обновление применено, но не удалось перезапустить: {e}"))?;
    std::process::exit(0);
}

fn check_blocking() -> UpdaterEvent {
    let bytes = match curl_bytes(DEFAULT_MANIFEST_URL, None) {
        Ok(b) => b,
        Err(e) => return UpdaterEvent::Error(format!("Не удалось проверить обновления: {e}")),
    };
    let manifest: UpdateManifest = match serde_json::from_slice(&bytes) {
        Ok(m) => m,
        Err(e) => return UpdaterEvent::Error(format!("Неверный манифест обновления: {e}")),
    };
    if !is_newer_version(CURRENT_VERSION, &manifest.version) {
        return UpdaterEvent::UpToDate(manifest.version);
    }
    let cur_exe = std::env::current_exe().ok();
    let local_exe_hashes = cur_exe
        .as_deref()
        .and_then(|p| hash_file_chunks(p, manifest.chunk_size).ok())
        .unwrap_or_default();
    let local_tdlib_sha = cur_exe
        .as_deref()
        .and_then(|p| p.parent())
        .map(|dir| dir.join("libtdjson.dll"))
        .filter(|p| p.exists())
        .and_then(|p| sha256_file_hex(&p).ok());

    let plan = plan_update(manifest, &local_exe_hashes, local_tdlib_sha.as_deref());
    UpdaterEvent::UpdateAvailable(plan)
}

pub fn plan_update(
    manifest: UpdateManifest,
    local_hashes: &HashMap<String, u64>,
    local_tdlib_sha: Option<&str>,
) -> UpdatePlan {
    let need_full_setup = !manifest.tdlib_sha256.is_empty()
        && !manifest.setup_url.is_empty()
        && local_tdlib_sha.is_some_and(|l| !l.eq_ignore_ascii_case(&manifest.tdlib_sha256));

    if need_full_setup {
        return UpdatePlan {
            full_bytes: manifest.exe_size,
            download_bytes: manifest.exe_size,
            changed_chunks: 0,
            total_chunks: 0,
            need_full_setup: true,
            manifest,
        };
    }

    if manifest.chunks.is_empty() {
        return UpdatePlan {
            full_bytes: manifest.exe_size,
            download_bytes: manifest.exe_size,
            changed_chunks: 0,
            total_chunks: 0,
            need_full_setup: false,
            manifest,
        };
    }

    let mut changed_chunks = 0usize;
    let mut download_bytes = 0u64;
    for c in &manifest.chunks {
        if !local_hashes.contains_key(&c.sha256.to_ascii_lowercase()) {
            changed_chunks += 1;
            download_bytes += c.size;
        }
    }
    UpdatePlan {
        full_bytes: manifest.exe_size,
        download_bytes: download_bytes.min(manifest.exe_size),
        changed_chunks,
        total_chunks: manifest.chunks.len(),
        need_full_setup: false,
        manifest,
    }
}

fn download_and_stage(
    plan: &UpdatePlan,
    tx: &Sender<UpdaterEvent>,
    waker: Option<&rune::Waker>,
) -> UpdaterEvent {
    let cur = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => return UpdaterEvent::Error(format!("current_exe: {e}")),
    };
    let dir = cur.parent().unwrap_or_else(|| Path::new("."));

    if plan.need_full_setup && !plan.manifest.setup_url.is_empty() {
        let setup_path = dir.join(format!("RunaGram-{}-setup.exe", plan.manifest.tag));
        let _ = tx.send(UpdaterEvent::Progress {
            stage: "Загрузка установщика (обновился TDLib)…".into(),
            done_bytes: 0,
            total_bytes: plan.full_bytes,
        });
        if let Some(w) = waker {
            w();
        }
        if let Err(e) = curl_to_file(&plan.manifest.setup_url, &setup_path) {
            return UpdaterEvent::Error(format!("Ошибка загрузки установщика: {e}"));
        }
        if !plan.manifest.setup_sha256.is_empty() {
            match sha256_file_hex(&setup_path) {
                Ok(h) if h.eq_ignore_ascii_case(&plan.manifest.setup_sha256) => {}
                _ => {
                    let _ = fs::remove_file(&setup_path);
                    return UpdaterEvent::Error("Контрольная сумма установщика не совпала.".into());
                }
            }
        }
        return UpdaterEvent::ReadyToRestart {
            version: plan.manifest.version.clone(),
            staged_exe: None,
            setup_installer: Some(setup_path),
        };
    }

    let staged = cur.with_extension("exe.new");
    let use_delta = !plan.manifest.chunks.is_empty() && plan.download_bytes < plan.full_bytes;

    if use_delta {
        let delta_ok = try_delta_reconstruct(&cur, &staged, plan, tx, waker);
        if delta_ok.is_ok() {
            return UpdaterEvent::ReadyToRestart {
                version: plan.manifest.version.clone(),
                staged_exe: Some(staged),
                setup_installer: None,
            };
        }
        let _ = fs::remove_file(&staged);
    }

    // Fallback: download standalone runagram.exe (still skips TDLib).
    let _ = tx.send(UpdaterEvent::Progress {
        stage: "Загрузка обновления runagram.exe…".into(),
        done_bytes: 0,
        total_bytes: plan.full_bytes,
    });
    if let Some(w) = waker {
        w();
    }
    if let Err(e) = curl_to_file(&plan.manifest.exe_url, &staged) {
        return UpdaterEvent::Error(format!("Ошибка загрузки обновления: {e}"));
    }
    match sha256_file_hex(&staged) {
        Ok(h) if h.eq_ignore_ascii_case(&plan.manifest.exe_sha256) => {
            UpdaterEvent::ReadyToRestart {
                version: plan.manifest.version.clone(),
                staged_exe: Some(staged),
                setup_installer: None,
            }
        }
        _ => {
            let _ = fs::remove_file(&staged);
            UpdaterEvent::Error("SHA-256 скачанного файла не совпал.".into())
        }
    }
}

fn try_delta_reconstruct(
    cur_exe: &Path,
    staged: &Path,
    plan: &UpdatePlan,
    tx: &Sender<UpdaterEvent>,
    waker: Option<&rune::Waker>,
) -> Result<(), String> {
    let local_hashes = hash_file_chunks(cur_exe, plan.manifest.chunk_size)?;
    let mut src = File::open(cur_exe).map_err(|e| format!("open cur: {e}"))?;
    let mut out = File::create(staged).map_err(|e| format!("create staged: {e}"))?;
    let mut done_bytes = 0u64;
    let total_bytes = plan.download_bytes.max(1);
    let mut buf = vec![0u8; plan.manifest.chunk_size];

    for chunk in &plan.manifest.chunks {
        let key = chunk.sha256.to_ascii_lowercase();
        if let Some(&local_off) = local_hashes.get(&key) {
            src.seek(SeekFrom::Start(local_off))
                .map_err(|e| format!("seek: {e}"))?;
            let n = chunk.size as usize;
            if buf.len() < n {
                buf.resize(n, 0);
            }
            src.read_exact(&mut buf[..n])
                .map_err(|e| format!("read local chunk: {e}"))?;
            out.write_all(&buf[..n])
                .map_err(|e| format!("write local chunk: {e}"))?;
        } else {
            let end = chunk.offset + chunk.size.saturating_sub(1);
            let range = format!("{}-{end}", chunk.offset);
            let data = curl_bytes(&plan.manifest.exe_url, Some(&range))?;
            if data.len() as u64 != chunk.size {
                return Err("range chunk size mismatch".into());
            }
            let actual = sha256_hex(&data);
            if !actual.eq_ignore_ascii_case(&chunk.sha256) {
                return Err("range chunk sha256 mismatch".into());
            }
            out.write_all(&data)
                .map_err(|e| format!("write remote chunk: {e}"))?;
            done_bytes += chunk.size;
            let _ = tx.send(UpdaterEvent::Progress {
                stage: "Дельта-загрузка изменённых блоков…".into(),
                done_bytes,
                total_bytes,
            });
            if let Some(w) = waker {
                w();
            }
        }
    }
    out.flush().map_err(|e| format!("flush: {e}"))?;
    drop(out);

    let full_sha = sha256_file_hex(staged)?;
    if !full_sha.eq_ignore_ascii_case(&plan.manifest.exe_sha256) {
        return Err("reconstructed exe sha256 mismatch".into());
    }
    Ok(())
}

fn curl_bytes(url: &str, range: Option<&str>) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new("curl.exe");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.args([
        "--location",
        "--fail",
        "--silent",
        "--show-error",
        "--connect-timeout",
        "10",
        "--max-time",
        "60",
    ]);
    if let Some(r) = range {
        cmd.args(["--range", r]);
    }
    cmd.arg(url);
    let out = cmd.output().map_err(|e| format!("curl.exe: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.trim().to_string());
    }
    Ok(out.stdout)
}

fn curl_to_file(url: &str, dest: &Path) -> Result<(), String> {
    let mut cmd = Command::new("curl.exe");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.args([
        "--location",
        "--fail",
        "--silent",
        "--show-error",
        "--connect-timeout",
        "10",
        "--max-time",
        "300",
        "-o",
    ]);
    cmd.arg(dest);
    cmd.arg(url);
    let out = cmd.output().map_err(|e| format!("curl.exe: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.trim().to_string());
    }
    Ok(())
}

fn hash_file_chunks(path: &Path, chunk_size: usize) -> Result<HashMap<String, u64>, String> {
    let mut f = File::open(path).map_err(|e| format!("open: {e}"))?;
    let mut buf = vec![0u8; chunk_size.max(1024)];
    let mut map = HashMap::new();
    let mut offset = 0u64;
    loop {
        let mut read = 0usize;
        while read < chunk_size {
            let n = f.read(&mut buf[read..chunk_size]).map_err(|e| format!("read: {e}"))?;
            if n == 0 {
                break;
            }
            read += n;
        }
        if read == 0 {
            break;
        }
        let h = sha256_hex(&buf[..read]);
        map.entry(h).or_insert(offset);
        offset += read as u64;
        if read < chunk_size {
            break;
        }
    }
    Ok(map)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn sha256_file_hex(path: &Path) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| format!("open: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("read: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    Ok(out)
}

pub fn is_newer_version(current: &str, remote: &str) -> bool {
    let parse = |s: &str| -> (u64, u64, u64) {
        let s = s.trim().trim_start_matches(['v', 'V']);
        let mut it = s.split(['.', '-', '+']);
        let maj = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let min = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let pat = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        (maj, min, pat)
    };
    parse(remote) > parse(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison() {
        assert!(is_newer_version("0.2.1", "0.2.2"));
        assert!(is_newer_version("0.2.1", "v0.3.0"));
        assert!(is_newer_version("0.2.1", "1.0.0"));
        assert!(!is_newer_version("0.2.1", "0.2.1"));
        assert!(!is_newer_version("0.2.2", "0.2.1"));
    }

    #[test]
    fn delta_plan_counts_only_changed_chunks() {
        let mut local = HashMap::new();
        local.insert("aaa".into(), 0);
        local.insert("ccc".into(), 512);
        let manifest = UpdateManifest {
            version: "0.2.2".into(),
            tag: "v0.2.2".into(),
            exe_url: "https://example.com/runagram.exe".into(),
            exe_sha256: "full".into(),
            exe_size: 768,
            tdlib_sha256: "same_td".into(),
            setup_url: "https://example.com/setup.exe".into(),
            setup_sha256: "setup".into(),
            chunk_size: 256,
            chunks: vec![
                ChunkInfo { offset: 0, size: 256, sha256: "aaa".into() },
                ChunkInfo { offset: 256, size: 256, sha256: "bbb".into() },
                ChunkInfo { offset: 512, size: 256, sha256: "ccc".into() },
            ],
        };
        let plan = plan_update(manifest, &local, Some("same_td"));
        assert!(!plan.need_full_setup);
        assert_eq!(plan.changed_chunks, 1);
        assert_eq!(plan.total_chunks, 3);
        assert_eq!(plan.download_bytes, 256);
    }

    #[test]
    fn delta_plan_switches_to_setup_when_tdlib_changes() {
        let manifest = UpdateManifest {
            version: "0.3.0".into(),
            tag: "v0.3.0".into(),
            exe_url: "https://example.com/runagram.exe".into(),
            exe_sha256: "full".into(),
            exe_size: 1000,
            tdlib_sha256: "new_td".into(),
            setup_url: "https://example.com/setup.exe".into(),
            setup_sha256: "setup".into(),
            chunk_size: 256,
            chunks: vec![],
        };
        let plan = plan_update(manifest, &HashMap::new(), Some("old_td"));
        assert!(plan.need_full_setup);
    }
}
