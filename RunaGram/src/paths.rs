use std::path::PathBuf;

/// Per-user data folder (`%APPDATA%\TelegGo` on Windows).
pub fn user_data_root() -> PathBuf {
    if let Ok(app_data) = std::env::var("APPDATA") {
        PathBuf::from(app_data).join("TelegGo")
    } else if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        PathBuf::from(home).join(".teleggo")
    } else {
        PathBuf::from(".")
    }
}

/// Folders where shipped resources (DLLs, tdlib.config.json) are looked up, in order:
/// `TELEGGO_RESOURCE_DIR` override, exe dir, cwd, repo sibling `teleggo/` (dev runs),
/// user data dir.
pub fn resource_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(dir) = std::env::var("TELEGGO_RESOURCE_DIR") {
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
        // target/debug/runagram.exe -> <repo>/teleggo
        dirs.push(dir.join("../../../teleggo"));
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
    dirs.push(PathBuf::from("../teleggo"));
    dirs.push(user_data_root());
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
