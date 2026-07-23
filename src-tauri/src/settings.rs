use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    #[serde(default = "default_auto_start")]
    pub auto_start: bool,

    #[serde(default)]
    pub remote_config: RemoteConfig,

    #[serde(default = "default_theme")]
    pub theme: String,

    #[serde(default = "default_show_shutdown_tip")]
    pub show_shutdown_tip: bool,

    #[serde(default)]
    pub close_strategy: u8,

    #[serde(default = "default_show_hide_shortcut")]
    pub show_hide_shortcut: String,

    #[serde(default = "default_start_show_window")]
    pub start_show_window: bool,

    #[serde(default = "default_window_size")]
    pub window_size: WindowSize,

    #[serde(default = "default_auto_checked")]
    pub auto_checked: bool,

    #[serde(default = "default_skip_pre_release")]
    pub skip_pre_release: bool,

    #[serde(default)]
    pub dock: DockSettings,

    #[serde(default)]
    pub log: LogSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default = "default_shared_remote_url")]
    pub url: String,

    #[serde(default)]
    pub personal_url: String,
}

impl Default for RemoteConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            url: default_shared_remote_url(),
            personal_url: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSize {
    #[serde(default = "default_width")]
    pub width: u32,

    #[serde(default = "default_height")]
    pub height: u32,
}

impl Default for WindowSize {
    fn default() -> Self {
        Self {
            width: default_width(),
            height: default_height(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockSettings {
    #[serde(default)]
    pub hide_when_win_close: bool,
}

impl Default for DockSettings {
    fn default() -> Self {
        Self {
            hide_when_win_close: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogSettings {
    #[serde(default = "default_log_file_save_path")]
    pub file_save_path: String,

    #[serde(default = "default_keep_log_file_count")]
    pub keep_file_count: u32,

    #[serde(default = "default_max_log_file_size")]
    pub max_file_size: f64,

    #[serde(default = "default_max_log_file_size_unit")]
    pub max_file_size_unit: String,
}

impl Default for LogSettings {
    fn default() -> Self {
        Self {
            file_save_path: default_log_file_save_path(),
            keep_file_count: default_keep_log_file_count(),
            max_file_size: default_max_log_file_size(),
            max_file_size_unit: default_max_log_file_size_unit(),
        }
    }
}

fn default_auto_start() -> bool { false }
fn default_theme() -> String { "dark".to_string() }
fn default_show_shutdown_tip() -> bool { true }
fn default_show_hide_shortcut() -> String { "Alt + S".to_string() }
fn default_start_show_window() -> bool { true }
fn default_auto_checked() -> bool { true }
fn default_skip_pre_release() -> bool { true }
fn default_true() -> bool { true }
fn default_width() -> u32 { 900 }
fn default_height() -> u32 { 750 }
fn default_shared_remote_url() -> String {
    "https://raw.giteeusercontent.com/wangliang181230/dev-sidecar-config/raw/main/remote_config.json".to_string()
}
fn default_window_size() -> WindowSize {
    WindowSize::default()
}
fn default_log_file_save_path() -> String {
    dirs::home_dir()
        .map(|h| h.join(".dev-sidecar").join("logs").to_string_lossy().to_string())
        .unwrap_or_else(|| "./logs".to_string())
}
fn default_keep_log_file_count() -> u32 { 15 }
fn default_max_log_file_size() -> f64 { 1.0 }
fn default_max_log_file_size_unit() -> String { "GB".to_string() }

fn get_settings_path() -> PathBuf {
    dirs::home_dir()
        .expect("Failed to get home directory")
        .join(".dev-sidecar")
        .join("settings.toml")
}

pub fn read_settings() -> Result<AppSettings, String> {
    let path = get_settings_path();

    if !path.exists() {
        let settings = AppSettings::default();
        write_settings(&settings)?;
        return Ok(settings);
    }

    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read settings file: {}", e))?;

    let settings: AppSettings = toml::from_str(&content)
        .map_err(|e| format!("Failed to parse settings file: {}", e))?;

    Ok(settings)
}

pub fn write_settings(settings: &AppSettings) -> Result<(), String> {
    let path = get_settings_path();

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create settings directory: {}", e))?;
    }

    let content = toml::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {}", e))?;

    fs::write(&path, content)
        .map_err(|e| format!("Failed to write settings file: {}", e))?;

    Ok(())
}
