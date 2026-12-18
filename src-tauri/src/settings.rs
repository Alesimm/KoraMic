//! Persistent user settings and curated voice presets for KoraMic.

use std::fs;
use std::path::PathBuf;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::audio::dsp::DspParams;
use crate::audio::engine::DeviceList;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetDef {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub dsp: DspParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub input_device: String,
    pub main_output_device: String,
    pub monitor_output_device: String,
    pub monitor_enabled: bool,
    pub active_preset: String,
    pub icon_option: String,
    pub dsp: DspParams,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            input_device: "default".to_string(),
            main_output_device: "none".to_string(),
            monitor_output_device: "default".to_string(),
            monitor_enabled: false,
            active_preset: "my-voice".to_string(),
            icon_option: "hw-dial".to_string(),
            dsp: preset_by_id("my-voice")
                .map(|p| p.dsp)
                .unwrap_or_default(),
        }
    }
}

pub fn builtin_presets() -> Vec<PresetDef> {
    vec![
        PresetDef {
            id: "my-voice".to_string(),
            name: "Mi Voz (Cálida)".to_string(),
            subtitle: "Migrado y mejorado desde tu perfil real (cálido, presente, sin picos)".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: -1.15,
                gate_enabled: true,
                gate_threshold_db: -48.0,
                tone_x: -0.283,
                tone_y: 0.216,
                comp_amount: 0.40,
                drive_amount: 0.08,
                bass_body: 0.14,
                radio_mode: false,
                limiter_enabled: true,
            },
        },
        PresetDef {
            id: "natural".to_string(),
            name: "Natural".to_string(),
            subtitle: "Transparente con filtro anti-retumbo y limitador de seguridad".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 0.0,
                gate_enabled: false,
                gate_threshold_db: -52.0,
                tone_x: 0.0,
                tone_y: 0.0,
                comp_amount: 0.10,
                drive_amount: 0.0,
                bass_body: 0.0,
                radio_mode: false,
                limiter_enabled: true,
            },
        },
        PresetDef {
            id: "discord".to_string(),
            name: "Discord / Gaming".to_string(),
            subtitle: "Gate firme contra teclado + voz clara por encima del juego".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 1.5,
                gate_enabled: true,
                gate_threshold_db: -42.0,
                tone_x: 0.15,
                tone_y: 0.42,
                comp_amount: 0.52,
                drive_amount: 0.05,
                bass_body: 0.10,
                radio_mode: false,
                limiter_enabled: true,
            },
        },
        PresetDef {
            id: "meeting".to_string(),
            name: "Reunión Clara".to_string(),
            subtitle: "Nivel constante, menos graves molestos y máxima inteligibilidad".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 2.0,
                gate_enabled: true,
                gate_threshold_db: -46.0,
                tone_x: 0.25,
                tone_y: 0.35,
                comp_amount: 0.45,
                drive_amount: 0.0,
                bass_body: 0.0,
                radio_mode: false,
                limiter_enabled: true,
            },
        },
        PresetDef {
            id: "radio".to_string(),
            name: "Radio Estudio".to_string(),
            subtitle: "Cuerpo profundo, calidez armónica y compresión broadcast".to_string(),
            dsp: DspParams {
                muted: false,
                mono: true,
                low_cut: true,
                gain_db: 1.0,
                gate_enabled: true,
                gate_threshold_db: -45.0,
                tone_x: -0.35,
                tone_y: 0.30,
                comp_amount: 0.68,
                drive_amount: 0.28,
                bass_body: 0.42,
                radio_mode: false,
                limiter_enabled: true,
            },
        },
    ]
}

pub fn preset_by_id(id: &str) -> Option<PresetDef> {
    builtin_presets().into_iter().find(|p| p.id == id)
}

fn config_path() -> Option<PathBuf> {
    ProjectDirs::from("com", "koramic", "KoraMic")
        .map(|dirs| dirs.config_dir().join("settings.json"))
}

pub fn load_or_init_settings(devices: &DeviceList) -> AppSettings {
    if let Some(path) = config_path() {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(&raw) {
                let valid_icons = ["hw-dial", "monolith-grille", "swiss-signal", "kora-aperture"];
                if !valid_icons.contains(&parsed.icon_option.as_str()) {
                    parsed.icon_option = "hw-dial".to_string();
                    let _ = save_settings(&parsed);
                }
                return parsed;
            }
        }
    }

    // Smart first-launch defaults based on detected hardware
    let mut settings = AppSettings::default();
    if let Some(hyperx) = devices
        .inputs
        .iter()
        .find(|d| d.name.to_lowercase().contains("hyperx"))
    {
        settings.input_device = hyperx.name.clone();
    } else if let Some(def) = devices.inputs.iter().find(|d| d.is_default) {
        settings.input_device = def.name.clone();
    }

    if let Some(virt) = devices.outputs.iter().find(|d| {
        let l = d.name.to_lowercase();
        l.contains("cable input") || l.contains("voicemeeter input")
    }) {
        settings.main_output_device = virt.name.clone();
    }

    if let Some(phones) = devices
        .outputs
        .iter()
        .find(|d| d.name.to_lowercase().contains("auriculares") || d.name.to_lowercase().contains("headphones"))
    {
        settings.monitor_output_device = phones.name.clone();
    } else if let Some(def) = devices.outputs.iter().find(|d| d.is_default) {
        settings.monitor_output_device = def.name.clone();
    }

    let _ = save_settings(&settings);
    settings
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let Some(path) = config_path() else {
        return Err("No se pudo resolver la ruta de configuración".to_string());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Error creando carpeta config: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Error serializando configuración: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Error guardando configuración: {e}"))
}
