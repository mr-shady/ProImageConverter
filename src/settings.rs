//! Persistent per-user settings compatible with legacy Python settings.json.

use std::env;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::converter::{OutputFormat, DEFAULT_NAME_PATTERN};

pub const SETTINGS_SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub schema_version: u32,
    pub input_folder: String,
    pub output_folder: String,
    pub output_format: String,
    pub quality: u8,
    pub include_subfolders: bool,
    pub preserve_structure: bool,
    pub overwrite: bool,
    pub replace_original: bool,
    pub preserve_metadata: bool,
    pub strip_metadata: bool,
    pub preserve_timestamps: bool,
    pub preserve_animation: bool,
    pub resize_enabled: bool,
    pub allow_upscale: bool,
    pub max_width: String,
    pub max_height: String,
    pub background_color: String,
    pub theme: String,
    pub settings_tab: String,
    pub language: String,
    pub rename_enabled: bool,
    pub name_pattern: String,
    pub window_geometry: String,
    pub worker_threads: usize,
    pub check_updates_on_start: bool,
    pub context_menu_enabled: bool,
    pub sort_by: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            input_folder: String::new(),
            output_folder: String::new(),
            output_format: "WEBP".into(),
            quality: 90,
            include_subfolders: true,
            preserve_structure: true,
            overwrite: false,
            replace_original: false,
            preserve_metadata: true,
            strip_metadata: false,
            preserve_timestamps: true,
            preserve_animation: true,
            resize_enabled: false,
            allow_upscale: false,
            max_width: "1920".into(),
            max_height: String::new(),
            background_color: "#FFFFFF".into(),
            theme: "dark".into(),
            settings_tab: "output".into(),
            language: "en".into(),
            rename_enabled: false,
            name_pattern: DEFAULT_NAME_PATTERN.into(),
            window_geometry: String::new(),
            worker_threads: 0,
            check_updates_on_start: true,
            context_menu_enabled: false,
            sort_by: "name".into(),
        }
    }
}

impl AppSettings {
    pub fn normalize(&mut self) {
        self.schema_version = SETTINGS_SCHEMA_VERSION;
        self.quality = self.quality.clamp(1, 100);
        self.output_format = OutputFormat::from_str_lossy(&self.output_format)
            .unwrap_or(OutputFormat::Webp)
            .as_str()
            .to_string();
        self.theme = match self.theme.trim() {
            "روشن" | "light" | "Light" => "light".into(),
            "سیستم" | "system" | "System" => "system".into(),
            _ => "dark".into(),
        };
        self.settings_tab = match self.settings_tab.trim() {
            "پردازش" | "process" => "process".into(),
            "اندازه" | "size" => "size".into(),
            "app" | "general" | "برنامه" => "app".into(),
            "about" | "درباره" => "about".into(),
            _ => "output".into(),
        };
        self.language = if self.language.trim().eq_ignore_ascii_case("fa") {
            "fa".into()
        } else {
            "en".into()
        };
        self.sort_by = match self.sort_by.trim() {
            "size" | "date" => self.sort_by.trim().to_string(),
            _ => "name".into(),
        };
        self.worker_threads = self.worker_threads.min(32);
        if self.strip_metadata {
            self.preserve_metadata = false;
        }
        if self.background_color.trim().is_empty() {
            self.background_color = "#FFFFFF".into();
        }
    }
}

pub fn settings_file_path() -> PathBuf {
    let base = if let Some(override_dir) = env::var_os("PRO_IMAGE_CONVERTER_CONFIG_DIR") {
        PathBuf::from(override_dir)
    } else if cfg!(windows) {
        env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Roaming")))
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."))
    };
    base.join("ProImageConverter").join("settings.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_file_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppSettings::default();
    };
    let mut settings: AppSettings = serde_json::from_str(&raw).unwrap_or_default();
    settings.normalize();
    settings
}

pub fn save_settings(settings: &AppSettings) -> Result<PathBuf, String> {
    let path = settings_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let mut clean = settings.clone();
    clean.normalize();
    let json = serde_json::to_string_pretty(&clean)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, json).map_err(|e| format!("Failed to write temp settings: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to replace settings file: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn normalizes_legacy_persian_settings_and_persists() {
        let uniq = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("pic-settings-{uniq}"));
        env::set_var("PRO_IMAGE_CONVERTER_CONFIG_DIR", &dir);

        let legacy = r#"{
            "theme": "روشن",
            "settings_tab": "اندازه",
            "output_format": "HEIC",
            "strip_metadata": true,
            "max_width": "900",
            "language": "fa"
        }"#;
        fs::create_dir_all(dir.join("ProImageConverter"))
            .unwrap_or_else(|e| panic!("create_dir_all({dir:?}): {e}"));
        fs::write(dir.join("ProImageConverter").join("settings.json"), legacy).unwrap();

        let loaded = load_settings();
        assert_eq!(loaded.theme, "light");
        assert_eq!(loaded.settings_tab, "size");
        assert_eq!(loaded.output_format, "WEBP");
        assert!(loaded.strip_metadata);
        assert!(!loaded.preserve_metadata);
        assert_eq!(loaded.max_width, "900");
        assert_eq!(loaded.language, "fa");

        let _ = fs::remove_dir_all(&dir);
        env::remove_var("PRO_IMAGE_CONVERTER_CONFIG_DIR");
    }
}
