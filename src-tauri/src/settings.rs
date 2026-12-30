//! Persistent user settings and customizable voice profiles for Kora Mic.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::audio::dsp::DspParams;
use crate::audio::engine::DeviceList;

fn default_theme() -> String {
    "light".to_string()
}

fn default_window_size() -> String {
    "normal".to_string()
}

pub fn window_size_dims(preset: &str) -> (f64, f64) {
    match preset {
        "compact" => (984.0, 600.0),
        "large" => (1280.0, 760.0),
        _ => (1120.0, 680.0),
    }
}

fn default_true() -> bool {
    true
}

fn default_hotkey_mute() -> String {
    "Ctrl+Shift+M".to_string()
}

fn default_hotkey_profile() -> String {
    "Ctrl+Shift+P".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoProfileRule {
    pub process_name: String,
    #[serde(default)]
    pub display_name: String,
    pub profile_id: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

pub fn default_auto_profile_rules() -> Vec<AutoProfileRule> {
    vec![
        AutoProfileRule {
            process_name: "discord.exe".to_string(),
            display_name: "Discord".to_string(),
            profile_id: "discord".to_string(),
            enabled: true,
        },
        AutoProfileRule {
            process_name: "zoom.exe".to_string(),
            display_name: "Zoom".to_string(),
            profile_id: "meeting".to_string(),
            enabled: true,
        },
        AutoProfileRule {
            process_name: "ms-teams.exe".to_string(),
            display_name: "Microsoft Teams".to_string(),
            profile_id: "meeting".to_string(),
            enabled: true,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetDef {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub dsp: DspParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub input_device: String,
    pub main_output_device: String,
    pub monitor_output_device: String,
    pub monitor_enabled: bool,
    pub active_preset: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_window_size")]
    pub window_size: String,
    #[serde(default)]
    pub guide_mode: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub hotkeys_enabled: bool,
    #[serde(default = "default_hotkey_mute")]
    pub hotkey_mute: String,
    #[serde(default = "default_hotkey_profile")]
    pub hotkey_profile: String,
    #[serde(default)]
    pub profile_hotkeys: BTreeMap<String, String>,
    #[serde(default)]
    pub auto_profile_enabled: bool,
    #[serde(default = "default_true")]
    pub auto_profile_revert: bool,
    #[serde(default)]
    pub auto_profile_base_profile: Option<String>,
    #[serde(default = "default_auto_profile_rules")]
    pub auto_profile_rules: Vec<AutoProfileRule>,
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default = "builtin_presets")]
    pub profiles: Vec<PresetDef>,
    pub dsp: DspParams,
}

impl Default for AppSettings {
    fn default() -> Self {
        let profiles = builtin_presets();
        let initial_dsp = profiles
            .first()
            .map(|p| p.dsp.clone())
            .unwrap_or_default();
        Self {
            input_device: "default".to_string(),
            main_output_device: "none".to_string(),
            monitor_output_device: "default".to_string(),
            monitor_enabled: false,
            active_preset: "my-voice".to_string(),
            theme: "light".to_string(),
            window_size: default_window_size(),
            guide_mode: false,
            close_to_tray: true,
            hotkeys_enabled: true,
            hotkey_mute: default_hotkey_mute(),
            hotkey_profile: default_hotkey_profile(),
            profile_hotkeys: BTreeMap::new(),
            auto_profile_enabled: false,
            auto_profile_revert: true,
            auto_profile_base_profile: None,
            auto_profile_rules: default_auto_profile_rules(),
            onboarding_completed: false,
            profiles,
            dsp: initial_dsp,
        }
    }
}

pub fn builtin_presets() -> Vec<PresetDef> {
    vec![
        PresetDef {
            id: "my-voice".to_string(),
            name: "Mi voz".to_string(),
            subtitle: "Tono cálido y presente equilibrado para uso diario".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: -1.1,
                gate_enabled: true,
                gate_threshold_db: -48.0,
                gate_release_ms: 260.0,
                tone_x: -0.28,
                tone_y: 0.22,
                eq_bass_db: 1.5,
                eq_mid_db: 0.0,
                eq_high_db: 1.0,
                comp_amount: 0.40,
                drive_amount: 0.08,
                bass_body: 0.14,
                radio_mode: false,
                limiter_enabled: true,
                rnnoise_enabled: false,
                rnnoise_amount: 0.85,
                bus_b_enabled: true,
                bus_a_gain_db: 0.0,
                bus_b_gain_db: 0.0,
                ..Default::default()
            },
        },
        PresetDef {
            id: "natural".to_string(),
            name: "Natural".to_string(),
            subtitle: "Voz limpia y transparente con limitador de seguridad".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 0.0,
                gate_enabled: false,
                gate_threshold_db: -52.0,
                gate_release_ms: 300.0,
                tone_x: 0.0,
                tone_y: 0.0,
                eq_bass_db: 0.0,
                eq_mid_db: 0.0,
                eq_high_db: 0.0,
                comp_amount: 0.10,
                drive_amount: 0.0,
                bass_body: 0.0,
                radio_mode: false,
                limiter_enabled: true,
                rnnoise_enabled: false,
                rnnoise_amount: 0.70,
                bus_b_enabled: true,
                bus_a_gain_db: 0.0,
                bus_b_gain_db: 0.0,
                ..Default::default()
            },
        },
        PresetDef {
            id: "discord".to_string(),
            name: "Discord".to_string(),
            subtitle: "Gate firme contra teclado y claridad sobre el juego".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 1.5,
                gate_enabled: true,
                gate_threshold_db: -42.0,
                gate_release_ms: 220.0,
                tone_x: 0.18,
                tone_y: 0.45,
                eq_bass_db: -1.5,
                eq_mid_db: 2.5,
                eq_high_db: 2.0,
                comp_amount: 0.55,
                drive_amount: 0.05,
                bass_body: 0.10,
                radio_mode: false,
                limiter_enabled: true,
                rnnoise_enabled: true,
                rnnoise_amount: 0.90,
                bus_b_enabled: true,
                bus_a_gain_db: 0.0,
                bus_b_gain_db: 0.0,
                ..Default::default()
            },
        },
        PresetDef {
            id: "meeting".to_string(),
            name: "Reunión".to_string(),
            subtitle: "Volumen estable y máxima nitidez al hablar".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 2.0,
                gate_enabled: true,
                gate_threshold_db: -46.0,
                gate_release_ms: 320.0,
                tone_x: 0.25,
                tone_y: 0.35,
                eq_bass_db: -2.5,
                eq_mid_db: 2.5,
                eq_high_db: 1.5,
                comp_amount: 0.45,
                drive_amount: 0.0,
                bass_body: 0.0,
                radio_mode: false,
                limiter_enabled: true,
                rnnoise_enabled: true,
                rnnoise_amount: 0.80,
                bus_b_enabled: true,
                bus_a_gain_db: 0.0,
                bus_b_gain_db: 0.0,
                ..Default::default()
            },
        },
        PresetDef {
            id: "radio".to_string(),
            name: "Radio".to_string(),
            subtitle: "Cuerpo profundo, calidez armónica y voz de locución".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 1.0,
                gate_enabled: true,
                gate_threshold_db: -45.0,
                gate_release_ms: 360.0,
                tone_x: -0.45,
                tone_y: 0.35,
                eq_bass_db: 5.5,
                eq_mid_db: -1.5,
                eq_high_db: 3.0,
                comp_amount: 0.68,
                drive_amount: 0.32,
                bass_body: 0.48,
                radio_mode: false,
                limiter_enabled: true,
                rnnoise_enabled: false,
                rnnoise_amount: 0.80,
                bus_b_enabled: true,
                bus_a_gain_db: 0.0,
                bus_b_gain_db: 0.0,
                ..Default::default()
            },
        },
    ]
}

pub fn config_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.json"))
}

pub fn config_dir() -> Option<PathBuf> {
    // Development builds can run next to the installed app without touching its settings
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("KORAMIC_CONFIG_DIR") {
        return Some(PathBuf::from(dir));
    }
    ProjectDirs::from("com", "koramic", "KoraMic").map(|dirs| dirs.config_dir().to_path_buf())
}

pub fn load_saved_settings_fast() -> (AppSettings, bool) {
    match config_path() {
        Some(path) => load_from(&path),
        None => (AppSettings::default(), false),
    }
}

fn load_from(path: &Path) -> (AppSettings, bool) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (AppSettings::default(), false);
    };
    // Notepad may prepend a BOM, which serde_json rejects
    let Ok(mut parsed) = serde_json::from_str::<AppSettings>(raw.trim_start_matches('\u{feff}'))
    else {
        // Keep the unreadable file so the user's profiles are not lost on the next save
        let _ = fs::copy(path, path.with_extension("corrupto.json"));
        return (AppSettings::default(), false);
    };
    let mut changed = false;
    if parsed.theme != "light" && parsed.theme != "dark" {
        parsed.theme = "light".to_string();
        changed = true;
    }
    if parsed.profiles.is_empty() {
        parsed.profiles = builtin_presets();
        changed = true;
    }
    if changed {
        let _ = save_to(path, &parsed);
    }
    (parsed, true)
}

pub fn apply_smart_device_defaults(settings: &mut AppSettings, devices: &DeviceList) {
    if settings.input_device == "default" {
        if let Some(def) = devices.inputs.iter().find(|d| d.is_default) {
            settings.input_device = def.name.clone();
        }
    }

    if settings.main_output_device == "none" {
        if let Some(virt) = devices.outputs.iter().find(|d| {
            let l = d.name.to_lowercase();
            l.contains("korabus")
                || l.contains("kora mic")
                || l.contains("cable input")
                || l.contains("vb-audio virtual cable")
        }) {
            settings.main_output_device = virt.name.clone();
        }
    }

    if settings.monitor_output_device == "default" {
        if let Some(phones) = devices.outputs.iter().find(|d| {
            let l = d.name.to_lowercase();
            l.contains("auriculares") || l.contains("headphones")
        }) {
            settings.monitor_output_device = phones.name.clone();
        } else if let Some(def) = devices.outputs.iter().find(|d| d.is_default) {
            settings.monitor_output_device = def.name.clone();
        }
    }

    let _ = save_settings(settings);
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let Some(path) = config_path() else {
        return Err("No se pudo resolver la ruta de configuración".to_string());
    };
    save_to(&path, settings)
}

/// Write to a temporary file and rename over the old one, so a power cut never leaves a
/// half-written settings file.
fn save_to(path: &Path, settings: &AppSettings) -> Result<(), String> {
    static WRITE_LOCK: Mutex<()> = Mutex::new(());
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Error creando carpeta config: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Error serializando configuración: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    let write = || -> std::io::Result<()> {
        use std::io::Write;
        let mut file = fs::File::create(&tmp)?;
        file.write_all(json.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    };
    write().map_err(|e| format!("Error guardando configuración: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("koramic-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("settings.json")
    }

    #[test]
    fn settings_round_trip_and_overwrite() {
        let path = temp_file("roundtrip");
        let mut cfg = AppSettings { theme: "dark".to_string(), ..Default::default() };
        save_to(&path, &cfg).unwrap();
        cfg.window_size = "large".to_string();
        save_to(&path, &cfg).unwrap();

        let (loaded, had_file) = load_from(&path);
        assert!(had_file);
        assert_eq!((loaded.theme.as_str(), loaded.window_size.as_str()), ("dark", "large"));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn partial_file_with_bom_keeps_the_values_it_has() {
        let path = temp_file("partial");
        fs::write(&path, "\u{feff}{\"theme\":\"dark\",\"dsp\":{\"gainDb\":3.0}}").unwrap();

        let (loaded, had_file) = load_from(&path);
        assert!(had_file);
        assert_eq!(loaded.theme, "dark");
        assert_eq!(loaded.dsp.gain_db, 3.0);
        assert!(!loaded.profiles.is_empty());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn corrupt_file_is_backed_up() {
        let path = temp_file("corrupt");
        fs::write(&path, "{ roto").unwrap();

        let (_, had_file) = load_from(&path);
        assert!(!had_file);
        let backup = path.with_extension("corrupto.json");
        assert_eq!(fs::read_to_string(backup).unwrap(), "{ roto");
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
