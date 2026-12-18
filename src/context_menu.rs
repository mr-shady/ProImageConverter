//! Per-user Windows Explorer context menu registration and multi-select batch coordination.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const KEY_CONVERT: &str =
    r"HKCU\Software\Classes\SystemFileAssociations\image\shell\ProImageConverter.Convert";
const KEY_RESIZE: &str =
    r"HKCU\Software\Classes\SystemFileAssociations\image\shell\ProImageConverter.Resize";

#[cfg(windows)]
fn run_reg(args: &[&str]) -> Result<(), String> {
    let output = Command::new("reg.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to run reg.exe: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            format!("reg.exe exited with {}", output.status)
        } else {
            err
        })
    }
}

#[cfg(windows)]
pub fn is_registered() -> bool {
    Command::new("reg.exe")
        .args(["query", KEY_CONVERT])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(not(windows))]
pub fn is_registered() -> bool {
    false
}

#[cfg(windows)]
pub fn register(exe_path: &Path) -> Result<(), String> {
    let exe = exe_path.to_string_lossy();
    let icon = format!("{exe},0");
    let cmd = format!("\"{exe}\" --quick-convert \"%1\"");
    let cmd_key = format!(r"{KEY_CONVERT}\command");

    // Clean up legacy Resize verb from older v2.0 builds if present.
    let _ = run_reg(&["delete", KEY_RESIZE, "/f"]);

    run_reg(&["add", KEY_CONVERT, "/ve", "/d", "Convert with Pro Image Converter", "/f"])?;
    run_reg(&["add", KEY_CONVERT, "/v", "Icon", "/d", &icon, "/f"])?;
    run_reg(&["add", KEY_CONVERT, "/v", "MultiSelectModel", "/d", "Player", "/f"])?;
    run_reg(&["add", &cmd_key, "/ve", "/d", &cmd, "/f"])?;
    Ok(())
}

#[cfg(not(windows))]
pub fn register(_exe_path: &Path) -> Result<(), String> {
    Err("Windows Explorer context menu is only available on Windows.".into())
}

#[cfg(windows)]
pub fn unregister() -> Result<(), String> {
    for key in [KEY_RESIZE, KEY_CONVERT] {
        // Ignore missing keys cleanly during uninstall or disable.
        let _ = run_reg(&["delete", key, "/f"]);
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn unregister() -> Result<(), String> {
    Ok(())
}

struct LockGuard(PathBuf);
impl Drop for LockGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn try_create_lock(path: &Path, stale_after: Duration) -> Option<LockGuard> {
    if let Ok(meta) = fs::metadata(path) {
        if let Ok(modified) = meta.modified() {
            if SystemTime::now()
                .duration_since(modified)
                .unwrap_or_default()
                > stale_after
            {
                let _ = fs::remove_file(path);
            }
        }
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .ok()
        .map(|_| LockGuard(path.to_path_buf()))
}

fn append_to_queue(queue_path: &Path, lock_path: &Path, files: &[PathBuf]) {
    let mut guard = None;
    for _ in 0..40 {
        if let Some(g) = try_create_lock(lock_path, Duration::from_secs(5)) {
            guard = Some(g);
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(queue_path) {
        for p in files {
            let _ = writeln!(f, "{}", p.to_string_lossy());
        }
        let _ = f.flush();
    }
    drop(guard);
}

fn drain_queue(queue_path: &Path, lock_path: &Path) -> Vec<PathBuf> {
    let mut guard = None;
    for _ in 0..40 {
        if let Some(g) = try_create_lock(lock_path, Duration::from_secs(5)) {
            guard = Some(g);
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let out = match fs::read_to_string(queue_path) {
        Ok(content) => {
            let _ = fs::remove_file(queue_path);
            content
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect()
        }
        Err(_) => Vec::new(),
    };
    drop(guard);
    out
}

/// Coalesce multi-selected Explorer launches (Windows spawns one process per file) into one batch.
/// Returns `Some(paths)` for the coordinator instance and `None` for secondary instances.
pub fn coordinate_quick_batch(mode: &str, initial_files: Vec<PathBuf>) -> Option<Vec<PathBuf>> {
    let dir = std::env::temp_dir().join(format!("ProImageConverter-ctx-{mode}"));
    let _ = fs::create_dir_all(&dir);
    let queue_path = dir.join("queue.txt");
    let queue_lock = dir.join("queue.lock");
    let runner_lock = dir.join("runner.lock");

    append_to_queue(&queue_path, &queue_lock, &initial_files);

    let _guard = try_create_lock(&runner_lock, Duration::from_secs(30))?;

    // Wait briefly so sibling instances spawned by Explorer finish appending their paths.
    let mut collected = Vec::new();
    let mut seen = HashSet::new();
    let mut idle_rounds = 0u32;

    thread::sleep(Duration::from_millis(220));
    loop {
        let batch = drain_queue(&queue_path, &queue_lock);
        if batch.is_empty() {
            idle_rounds += 1;
            if idle_rounds >= 2 {
                break;
            }
        } else {
            idle_rounds = 0;
            for p in batch {
                let key = p.to_string_lossy().to_lowercase();
                if p.exists() && seen.insert(key) {
                    collected.push(p);
                }
            }
        }
        thread::sleep(Duration::from_millis(90));
    }

    if collected.is_empty() {
        return None;
    }
    Some(collected)
}
