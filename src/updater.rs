//! GitHub Releases updater with safe self-replacement on Windows.

use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::converter::APP_VERSION;

const API_LATEST_URL: &str =
    "https://api.github.com/repos/mr-shady/ProImageConverter/releases/latest";
const USER_AGENT: &str = concat!("ProImageConverter/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Debug, Deserialize)]
struct LatestRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub notes: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: u64,
}

fn parse_version_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split(['-', '+']).next().unwrap_or(cleaned);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_version_tuple(current), parse_version_tuple(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

fn http_agent(timeout_secs: u64) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .build();
    let config = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(Duration::from_secs(timeout_secs)))
        .build();
    config.into()
}

pub fn check_for_updates() -> Result<UpdateInfo, String> {
    let agent = http_agent(20);
    let mut resp = agent
        .get(API_LATEST_URL)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Could not reach GitHub: {e}"))?;

    let release: LatestRelease = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("Invalid response from GitHub: {e}"))?;

    let latest_version = release.tag_name.trim_start_matches(['v', 'V']).to_string();
    let has_update = is_newer_version(APP_VERSION, &latest_version);

    let preferred_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("ProImageConverter.exe"))
        .or_else(|| {
            release.assets.iter().find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.ends_with(".exe") && !lower.contains("setup")
            })
        });

    let notes = release
        .body
        .unwrap_or_default()
        .lines()
        .take(16)
        .collect::<Vec<_>>()
        .join("\n");

    Ok(UpdateInfo {
        current_version: APP_VERSION.to_string(),
        latest_version,
        has_update,
        release_url: release.html_url,
        notes,
        download_url: preferred_asset.map(|a| a.browser_download_url.clone()),
        asset_name: preferred_asset.map(|a| a.name.clone()),
        asset_size: preferred_asset.map(|a| a.size).unwrap_or(0),
    })
}

/// Remove any leftover `.old` executable from a previous self-update.
pub fn cleanup_old_binary() {
    if let Ok(exe) = env::current_exe() {
        let old = backup_path(&exe);
        if old.exists() {
            let _ = fs::remove_file(old);
        }
    }
}

fn backup_path(exe: &Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    exe.with_file_name(name)
}

/// Download a GitHub release `.exe`, validate its PE header, swap it in place, and relaunch.
pub fn download_and_install<F>(download_url: &str, expected_size: u64, on_progress: F) -> Result<(), String>
where
    F: Fn(u64, u64),
{
    if !download_url.starts_with("https://") {
        return Err("Update URL must use HTTPS.".into());
    }

    let current_exe = env::current_exe().map_err(|e| format!("Cannot locate running EXE: {e}"))?;
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| "Invalid executable directory.".to_string())?;
    let tmp_path = exe_dir.join(".ProImageConverter.update.tmp");

    let agent = http_agent(180);

    let resp = agent
        .get(download_url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let content_len = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(expected_size);

    let mut reader = resp.into_body().into_reader();
    let mut out = File::create(&tmp_path).map_err(|e| {
        format!("Cannot write update next to app ({e}). Try downloading from GitHub.")
    })?;

    let mut buf = [0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let mut header = [0u8; 2];
    let mut header_len = 0usize;
    let mut last_reported = 0u64;

    loop {
        let n = reader.read(&mut buf).map_err(|e| {
            let _ = fs::remove_file(&tmp_path);
            format!("Download interrupted: {e}")
        })?;
        if n == 0 {
            break;
        }
        if header_len < 2 {
            let take = (2 - header_len).min(n);
            header[header_len..header_len + take].copy_from_slice(&buf[..take]);
            header_len += take;
        }
        out.write_all(&buf[..n]).map_err(|e| {
            let _ = fs::remove_file(&tmp_path);
            format!("Failed writing update file: {e}")
        })?;
        downloaded += n as u64;
        if downloaded - last_reported >= 64 * 1024 || downloaded == content_len {
            on_progress(downloaded, content_len);
            last_reported = downloaded;
        }
    }
    out.flush().map_err(|e| format!("Flush failed: {e}"))?;
    drop(out);

    // Reject truncated or non-PE responses before touching the running binary.
    if downloaded < 100 * 1024 || header != *b"MZ" {
        let _ = fs::remove_file(&tmp_path);
        return Err("Downloaded file is not a valid Windows executable.".into());
    }

    let old_path = backup_path(&current_exe);
    let _ = fs::remove_file(&old_path);
    fs::rename(&current_exe, &old_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("Cannot replace running executable: {e}")
    })?;

    if let Err(e) = fs::rename(&tmp_path, &current_exe) {
        let _ = fs::rename(&old_path, &current_exe);
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed moving new executable into place: {e}"));
    }

    Command::new(&current_exe)
        .spawn()
        .map_err(|e| format!("Update installed, but failed to relaunch: {e}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer_version("1.4.0", "2.0.0"));
        assert!(is_newer_version("2.0.0", "v2.0.1"));
        assert!(is_newer_version("2.0.0", "2.1.0-beta.1"));
        assert!(!is_newer_version("2.0.0", "2.0.0"));
        assert!(!is_newer_version("2.0.1", "2.0.0"));
        assert!(!is_newer_version("2.0.0", "invalid"));
    }
}
