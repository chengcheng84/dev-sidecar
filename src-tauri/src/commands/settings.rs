use crate::settings::{AppSettings, read_settings, write_settings};

#[tauri::command]
pub fn get_settings() -> Result<AppSettings, String> {
    read_settings()
}

#[tauri::command]
pub fn save_settings(settings: AppSettings) -> Result<(), String> {
    write_settings(&settings)
}

#[tauri::command]
pub fn reset_settings() -> Result<AppSettings, String> {
    let settings = AppSettings::default();
    write_settings(&settings)?;
    Ok(settings)
}
