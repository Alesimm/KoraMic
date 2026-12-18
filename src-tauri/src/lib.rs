pub mod audio;
pub mod settings;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;
use serde::Serialize;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};

use audio::dsp::{AtomicDspParams, DspParams};
use audio::engine::{list_devices, AudioEngine, DeviceList, MeterSnapshot};
use settings::{
    builtin_presets, load_or_init_settings, preset_by_id, save_settings, AppSettings, PresetDef,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IconOptionInfo {
    pub id: String,
    pub name: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialStatePayload {
    pub devices: DeviceList,
    pub settings: AppSettings,
    pub presets: Vec<PresetDef>,
    pub icon_options: Vec<IconOptionInfo>,
    pub status_message: String,
    pub app_version: String,
}

struct AppState {
    engine: AudioEngine,
    settings: Mutex<AppSettings>,
    is_quitting: AtomicBool,
    tray_icon: Mutex<Option<TrayIcon>>,
    tray_mute_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    tray_mon_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
}

fn icon_catalog() -> Vec<IconOptionInfo> {
    vec![
        IconOptionInfo {
            id: "hw-dial".to_string(),
            name: "Hardware Dial".to_string(),
            subtitle: "Aluminio anodizado + dial físico naranja (estilo Braun)".to_string(),
        },
        IconOptionInfo {
            id: "monolith-grille".to_string(),
            name: "Monolith Grille".to_string(),
            subtitle: "Titanio oscuro cepillado con rejilla acústica y LED".to_string(),
        },
        IconOptionInfo {
            id: "swiss-signal".to_string(),
            name: "Swiss VU".to_string(),
            subtitle: "Vúmetro analógico editorial en hueso, carbón y bermellón".to_string(),
        },
        IconOptionInfo {
            id: "kora-aperture".to_string(),
            name: "Kora Architectural".to_string(),
            subtitle: "Monograma K geométrico en pizarra, marfil y cobre".to_string(),
        },
    ]
}

fn resolve_icon_ico_path(app: &AppHandle, option_id: &str) -> Option<PathBuf> {
    let filename = format!("{option_id}.ico");
    let mut candidates = Vec::new();
    if let Ok(exe_dir) = std::env::current_exe() {
        if let Some(parent) = exe_dir.parent() {
            candidates.push(parent.join("icons").join("variants").join(&filename));
            candidates.push(parent.join("icons").join(&filename));
        }
    }
    if let Ok(res_dir) = app.path().resource_dir() {
        candidates.push(res_dir.join("icons").join("variants").join(&filename));
        candidates.push(res_dir.join(&filename));
    }
    // Dev fallback
    candidates.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("icons")
            .join("variants")
            .join(&filename),
    );
    candidates.into_iter().find(|p| p.exists())
}

fn load_variant_image(app: &AppHandle, option_id: &str) -> Option<Image<'static>> {
    let path = resolve_icon_ico_path(app, option_id)?;
    let bytes = std::fs::read(path).ok()?;
    Image::from_bytes(&bytes).ok().map(|img| img.to_owned())
}

fn apply_window_and_tray_icon(app: &AppHandle, option_id: &str) {
    if let Some(img) = load_variant_image(app, option_id) {
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.set_icon(img.clone());
        }
        let state = app.state::<AppState>();
        if let Some(tray) = state.tray_icon.lock().as_ref() {
            let _ = tray.set_icon(Some(img));
        };
    }
}

fn show_or_recreate_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return;
    }

    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("KoraMic")
        .inner_size(500.0, 780.0)
        .min_inner_size(430.0, 640.0)
        .resizable(true)
        .center();

    if let Ok(win) = builder.build() {
        let option_id = app.state::<AppState>().settings.lock().icon_option.clone();
        if let Some(img) = load_variant_image(app, &option_id) {
            let _ = win.set_icon(img);
        }
        let _ = win.set_focus();
    }
}

fn sync_tray_checks(state: &AppState) {
    let s = state.settings.lock().clone();
    if let Some(item) = state.tray_mute_item.lock().as_ref() {
        let _ = item.set_checked(s.dsp.muted);
    }
    if let Some(item) = state.tray_mon_item.lock().as_ref() {
        let _ = item.set_checked(s.monitor_enabled);
    }
}

#[tauri::command]
fn get_initial_state(state: tauri::State<'_, AppState>) -> InitialStatePayload {
    let devices = list_devices();
    let settings = state.settings.lock().clone();
    let meters = state.engine.get_meters();
    InitialStatePayload {
        devices,
        settings,
        presets: builtin_presets(),
        icon_options: icon_catalog(),
        status_message: meters.status_message,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command]
fn refresh_devices() -> DeviceList {
    list_devices()
}

#[tauri::command]
fn set_devices(
    state: tauri::State<'_, AppState>,
    input_device: String,
    main_output_device: String,
    monitor_output_device: String,
    monitor_enabled: bool,
) -> Result<String, String> {
    {
        let mut s = state.settings.lock();
        s.input_device = input_device.clone();
        s.main_output_device = main_output_device.clone();
        s.monitor_output_device = monitor_output_device.clone();
        s.monitor_enabled = monitor_enabled;
        save_settings(&s)?;
    }
    sync_tray_checks(&state);
    state.engine.start_routing(
        Some(&input_device),
        Some(&main_output_device),
        Some(&monitor_output_device),
        monitor_enabled,
    )
}

#[tauri::command]
fn update_dsp(
    state: tauri::State<'_, AppState>,
    dsp: DspParams,
    active_preset: Option<String>,
) -> Result<(), String> {
    state.engine.params.update(&dsp);
    {
        let mut s = state.settings.lock();
        s.dsp = dsp;
        if let Some(preset) = active_preset {
            s.active_preset = preset;
        } else {
            s.active_preset = "custom".to_string();
        }
        save_settings(&s)?;
    }
    sync_tray_checks(&state);
    Ok(())
}

#[tauri::command]
fn apply_preset(state: tauri::State<'_, AppState>, preset_id: String) -> Result<DspParams, String> {
    let preset = preset_by_id(&preset_id)
        .ok_or_else(|| format!("Preset '{preset_id}' no encontrado"))?;
    let mut new_dsp = preset.dsp;
    // Preserve current mute state when switching presets
    let was_muted = state.settings.lock().dsp.muted;
    new_dsp.muted = was_muted;

    state.engine.params.update(&new_dsp);
    {
        let mut s = state.settings.lock();
        s.dsp = new_dsp.clone();
        s.active_preset = preset_id;
        save_settings(&s)?;
    }
    Ok(new_dsp)
}

#[tauri::command]
fn reset_clip(state: tauri::State<'_, AppState>) {
    state.engine.meters.reset_clip();
}

#[tauri::command]
fn set_app_icon(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    option_id: String,
) -> Result<String, String> {
    if !icon_catalog().iter().any(|o| o.id == option_id) {
        return Err("Opción de ícono inválida".to_string());
    }
    {
        let mut s = state.settings.lock();
        s.icon_option = option_id.clone();
        save_settings(&s)?;
    }
    apply_window_and_tray_icon(&app, &option_id);

    // Best-effort update of Desktop shortcut icon if present
    #[cfg(target_os = "windows")]
    if let Some(ico_path) = resolve_icon_ico_path(&app, &option_id) {
        let script = format!(
            "$lnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'KoraMic.lnk'; \
             if (Test-Path $lnk) {{ \
               $ws = New-Object -ComObject WScript.Shell; \
               $sc = $ws.CreateShortcut($lnk); \
               $sc.IconLocation = '{}'; \
               $sc.Save() \
             }}",
            ico_path.display().to_string().replace('\'', "''")
        );
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .spawn();
    }

    Ok(option_id)
}

#[tauri::command]
fn minimize_to_tray(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        // Destroying the WebviewWindow frees WebView2 RAM while Rust engine stays alive
        win.destroy().map_err(|e| format!("No se pudo pasar a bandeja: {e}"))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let devices = list_devices();
    let initial_settings = load_or_init_settings(&devices);
    let atomic_params = Arc::new(AtomicDspParams::from_params(&initial_settings.dsp));
    let engine = AudioEngine::new(atomic_params);

    let _ = engine.start_routing(
        Some(&initial_settings.input_device),
        Some(&initial_settings.main_output_device),
        Some(&initial_settings.monitor_output_device),
        initial_settings.monitor_enabled,
    );

    let state = AppState {
        engine,
        settings: Mutex::new(initial_settings.clone()),
        is_quitting: AtomicBool::new(false),
        tray_icon: Mutex::new(None),
        tray_mute_item: Mutex::new(None),
        tray_mon_item: Mutex::new(None),
    };

    let app = tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            refresh_devices,
            set_devices,
            update_dsp,
            apply_preset,
            reset_clip,
            set_app_icon,
            minimize_to_tray,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();

            let open_item = MenuItem::with_id(&handle, "open", "Abrir KoraMic", true, None::<&str>)?;
            let mute_item = CheckMenuItem::with_id(
                &handle,
                "toggle_mute",
                "Silenciar micrófono",
                true,
                initial_settings.dsp.muted,
                None::<&str>,
            )?;
            let mon_item = CheckMenuItem::with_id(
                &handle,
                "toggle_monitor",
                "Escucharme (Monitoreo)",
                true,
                initial_settings.monitor_enabled,
                None::<&str>,
            )?;
            let sep = PredefinedMenuItem::separator(&handle)?;
            let quit_item = MenuItem::with_id(&handle, "quit", "Salir de KoraMic", true, None::<&str>)?;

            let menu = Menu::with_items(&handle, &[&open_item, &mute_item, &mon_item, &sep, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::with_id("koramic-tray")
                .menu(&menu)
                .tooltip("KoraMic — Motor de voz activo")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    let state = app.state::<AppState>();
                    match event.id.as_ref() {
                        "open" => show_or_recreate_main_window(app),
                        "toggle_mute" => {
                            let mut s = state.settings.lock();
                            s.dsp.muted = !s.dsp.muted;
                            state.engine.params.update(&s.dsp);
                            let _ = save_settings(&s);
                            drop(s);
                            sync_tray_checks(&state);
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.emit("settings-sync", state.settings.lock().clone());
                            }
                        }
                        "toggle_monitor" => {
                            let (in_dev, main_dev, mon_dev, mon_on) = {
                                let mut s = state.settings.lock();
                                s.monitor_enabled = !s.monitor_enabled;
                                let _ = save_settings(&s);
                                (
                                    s.input_device.clone(),
                                    s.main_output_device.clone(),
                                    s.monitor_output_device.clone(),
                                    s.monitor_enabled,
                                )
                            };
                            let _ = state.engine.start_routing(
                                Some(&in_dev),
                                Some(&main_dev),
                                Some(&mon_dev),
                                mon_on,
                            );
                            sync_tray_checks(&state);
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.emit("settings-sync", state.settings.lock().clone());
                            }
                        }
                        "quit" => {
                            state.is_quitting.store(true, Ordering::SeqCst);
                            state.engine.stop();
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_or_recreate_main_window(tray.app_handle());
                    }
                });

            if let Some(img) = load_variant_image(&handle, &initial_settings.icon_option)
                .or_else(|| app.default_window_icon().cloned())
            {
                tray_builder = tray_builder.icon(img);
            }

            let tray = tray_builder.build(&handle)?;
            {
                let state = app.state::<AppState>();
                *state.tray_icon.lock() = Some(tray);
                *state.tray_mute_item.lock() = Some(mute_item);
                *state.tray_mon_item.lock() = Some(mon_item);
            }

            apply_window_and_tray_icon(&handle, &initial_settings.icon_option);

            // Background meter broadcaster: emits ~30 FPS ONLY while main window exists
            let meter_app = handle.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(33));
                if let Some(win) = meter_app.get_webview_window("main") {
                    let meters: MeterSnapshot = meter_app.state::<AppState>().engine.get_meters();
                    let _ = win.emit("meter-update", meters);
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Error building KoraMic Tauri application");

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            let state = app_handle.state::<AppState>();
            if !state.is_quitting.load(Ordering::SeqCst) {
                // Keep Rust audio engine alive in system tray with zero WebView overhead
                api.prevent_exit();
            }
        }
    });
}
