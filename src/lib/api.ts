import { invoke } from "@tauri-apps/api/core";

export interface RemoteConfig {
  enabled: boolean;
  url: string;
  personal_url: string;
}

export interface WindowSize {
  width: number;
  height: number;
}

export interface DockSettings {
  hide_when_win_close: boolean;
}

export interface LogSettings {
  file_save_path: string;
  keep_file_count: number;
  max_file_size: number;
  max_file_size_unit: string;
}

export interface AppSettings {
  auto_start: boolean;
  remote_config: RemoteConfig;
  theme: string;
  show_shutdown_tip: boolean;
  close_strategy: number;
  show_hide_shortcut: string;
  start_show_window: boolean;
  window_size: WindowSize;
  auto_checked: boolean;
  skip_pre_release: boolean;
  dock: DockSettings;
  log: LogSettings;
}

export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function saveSettings(settings: AppSettings): Promise<void> {
  return invoke("save_settings", { settings });
}

export async function resetSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("reset_settings");
}
