use std::path::{Path, PathBuf};
use std::sync::Once;

/// Folder name for per-user data on Windows (`%APPDATA%\<APP_DIR>`).
const APP_DIR: &str = "RunaGram";
/// Legacy folder name used by TelegGo; migrated automatically on first launch.
const LEGACY_APP_DIR: &str = "TelegGo";
const HOME_DIR: &str = ".runagram";
const LEGACY_HOME_DIR: &str = ".teleggo";

/// Read an environment variable, falling back to its legacy `TELEGGO_*` name.
pub fn env_override(primary: &str, legacy: &str) -> Option<String> {
    std::env::var(primary)
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var(legacy).ok().filter(|v| !v.is_empty()))
}

fn app_data_dir(name: &str, home_name: &str) -> PathBuf {
    if let Ok(app_data) = std::env::var("APPDATA") {
        PathBuf::from(app_data).join(name)
    } else if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        PathBuf::from(home).join(home_name)
    } else {
        PathBuf::from(".")
    }
}

fn legacy_user_data_root() -> PathBuf {
    app_data_dir(LEGACY_APP_DIR, LEGACY_HOME_DIR)
}

/// Recursively copies `src` into `dst` (creating directories as needed).
fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Moves the legacy `TelegGo` data folder to `RunaGram` once.
///
/// Prefers an atomic rename; if that fails (cross-volume, locked file) copies the
/// tree and leaves the legacy folder in place as a backup. Never overwrites an
/// existing `RunaGram` folder.
fn migrate_legacy_data(new_root: &Path) {
    if new_root.exists() {
        return;
    }
    let legacy = legacy_user_data_root();
    if legacy == new_root || !legacy.exists() {
        return;
    }
    if let Some(parent) = new_root.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::rename(&legacy, new_root).is_ok() {
        return;
    }
    if copy_dir_recursive(&legacy, new_root).is_err() {
        // Remove the partial copy so the next launch retries cleanly; legacy is untouched.
        let _ = std::fs::remove_dir_all(new_root);
    }
}

/// Per-user data folder (`%APPDATA%\RunaGram` on Windows, `~/.runagram` otherwise).
/// Migrates the legacy `TelegGo` folder on first access.
pub fn user_data_root() -> PathBuf {
    let root = app_data_dir(APP_DIR, HOME_DIR);
    static MIGRATE: Once = Once::new();
    MIGRATE.call_once(|| migrate_legacy_data(&root));
    root
}

/// Folders where shipped resources (DLLs, tdlib.config.json) are looked up, in order:
/// `RUNAGRAM_RESOURCE_DIR` (or legacy `TELEGGO_RESOURCE_DIR`), exe dir, cwd, `RunaGram/`,
/// user data dir, legacy user data dir.
pub fn resource_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = env_override("RUNAGRAM_RESOURCE_DIR", "TELEGGO_RESOURCE_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        dirs.push(dir.to_path_buf());
        // target/debug/runagram.exe -> RunaGram/vendor/tdlib/*/bin (prefer newest local build)
        let tdlib_root = dir.join("../../vendor/tdlib");
        if let Ok(entries) = std::fs::read_dir(&tdlib_root) {
            for entry in entries.flatten() {
                let bin = entry.path().join("bin");
                if bin.is_dir() {
                    dirs.push(bin);
                }
            }
        }
        // target/debug/runagram.exe -> RunaGram/
        dirs.push(dir.join("../.."));
    }
    if let Ok(entries) = std::fs::read_dir("vendor/tdlib") {
        for entry in entries.flatten() {
            let bin = entry.path().join("bin");
            if bin.is_dir() {
                dirs.push(bin);
            }
        }
    }
    dirs.push(PathBuf::from("."));
    dirs.push(PathBuf::from("RunaGram"));
    dirs.push(user_data_root());
    let legacy = legacy_user_data_root();
    if legacy != user_data_root() && legacy.is_dir() {
        dirs.push(legacy);
    }
    dirs
}

/// Find the first existing file among `names` in `resource_dirs()`.
pub fn find_resource(names: &[&str]) -> Option<PathBuf> {
    for dir in resource_dirs() {
        for name in names {
            let p = dir.join(name);
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}
