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
    apply_smart_device_defaults, builtin_presets, load_saved_settings_fast, preset_by_id,
    save_settings, AppSettings, PresetDef,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevicesReadyPayload {
    pub devices: DeviceList,
    pub settings: AppSettings,
    pub status_message: String,
}

struct AppState {
    engine: AudioEngine,
    settings: Mutex<AppSettings>,
    devices_cache: Mutex<DeviceList>,
    is_quitting: AtomicBool,
    tray_icon: Mutex<Option<TrayIcon>>,
    tray_mute_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    tray_mon_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
}

fn icon_catalog() -> Vec<IconOptionInfo> {
    vec![
        IconOptionInfo {
            id: "kora-ink-mic".to_string(),
            name: "Kora Estudio".to_string(),
            subtitle: "Grabado en tinta con micrófono clásico, ondas y sello K rojo".to_string(),
        },
        IconOptionInfo {
            id: "kora-ink-wave".to_string(),
            name: "Kora Resonancia".to_string(),
            subtitle: "Arcos acústicos y ondas en tinta marfil con sello K rojo".to_string(),
        },
        IconOptionInfo {
            id: "kora-ink-crest".to_string(),
            name: "Kora Creciente".to_string(),
            subtitle: "Media luna sonora con barras vocales y sello K rojo".to_string(),
        },
        IconOptionInfo {
            id: "kora-ink-pulse".to_string(),
            name: "Kora Pulso".to_string(),
            subtitle: "Círculo Zen con pulso de voz y sello K rojo".to_string(),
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
        .title("Kora Mic")
        .inner_size(984.0, 598.0)
        .min_inner_size(960.0, 580.0)
        .resizable(false)
        .decorations(false)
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
    // Returns cached devices instantly so UI paints in < 50ms
    let devices = state.devices_cache.lock().clone();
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
fn refresh_devices(state: tauri::State<'_, AppState>) -> DeviceList {
    let devs = list_devices();
    *state.devices_cache.lock() = devs.clone();
    devs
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

/// Ultra-fast atomic update (zero disk I/O) for smooth 60 FPS knob/fader dragging.
#[tauri::command]
fn update_dsp_live(
    state: tauri::State<'_, AppState>,
    dsp: DspParams,
    active_preset: Option<String>,
) {
    state.engine.params.update(&dsp);
    {
        let mut s = state.settings.lock();
        s.dsp = dsp;
        if let Some(preset) = active_preset {
            s.active_preset = preset;
        } else {
            s.active_preset = "custom".to_string();
        }
    }
    sync_tray_checks(&state);
}

#[tauri::command]
fn persist_settings(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let s = state.settings.lock().clone();
    save_settings(&s)
}

#[tauri::command]
fn update_preferences(
    state: tauri::State<'_, AppState>,
    theme: String,
    guide_mode: bool,
    close_to_tray: bool,
) -> Result<(), String> {
    let mut s = state.settings.lock();
    s.theme = if theme == "dark" { "dark".to_string() } else { "light".to_string() };
    s.guide_mode = guide_mode;
    s.close_to_tray = close_to_tray;
    save_settings(&s)
}

#[tauri::command]
fn apply_preset(state: tauri::State<'_, AppState>, preset_id: String) -> Result<DspParams, String> {
    let preset = preset_by_id(&preset_id)
        .ok_or_else(|| format!("Preset '{preset_id}' no encontrado"))?;
    let mut new_dsp = preset.dsp;
    {
        let s = state.settings.lock();
        new_dsp.muted = s.dsp.muted;
        new_dsp.bus_b_enabled = s.dsp.bus_b_enabled;
        new_dsp.bus_a_gain_db = s.dsp.bus_a_gain_db;
        new_dsp.bus_b_gain_db = s.dsp.bus_b_gain_db;
    }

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
        win.destroy().map_err(|e| format!("No se pudo pasar a bandeja: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn handle_close_action(app: AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let to_tray = state.settings.lock().close_to_tray;
    if to_tray {
        if let Some(win) = app.get_webview_window("main") {
            win.destroy().map_err(|e| format!("Error cerrando ventana: {e}"))?;
        }
    } else {
        state.is_quitting.store(true, Ordering::SeqCst);
        state.engine.stop();
        app.exit(0);
    }
    Ok(())
}

#[tauri::command]
fn window_minimize(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        win.minimize().map_err(|e| format!("No se pudo minimizar: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn quit_app(app: AppHandle, state: tauri::State<'_, AppState>) {
    state.is_quitting.store(true, Ordering::SeqCst);
    state.engine.stop();
    app.exit(0);
}

#[tauri::command]
fn open_windows_sound_panel() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("control")
            .args(["mmsys.cpl", "sounds"])
            .spawn()
            .map_err(|e| format!("No se pudo abrir el panel de sonido: {e}"))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Fast non-blocking load so window opens instantaneously
    let (initial_settings, had_saved_file) = load_saved_settings_fast();
    let atomic_params = Arc::new(AtomicDspParams::from_params(&initial_settings.dsp));
    let engine = AudioEngine::new(atomic_params);

    let state = AppState {
        engine,
        settings: Mutex::new(initial_settings.clone()),
        devices_cache: Mutex::new(DeviceList {
            inputs: Vec::new(),
            outputs: Vec::new(),
        }),
        is_quitting: AtomicBool::new(false),
        tray_icon: Mutex::new(None),
        tray_mute_item: Mutex::new(None),
        tray_mon_item: Mutex::new(None),
    };

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_or_recreate_main_window(app);
        }))
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            refresh_devices,
            set_devices,
            update_dsp_live,
            persist_settings,
            update_preferences,
            apply_preset,
            reset_clip,
            set_app_icon,
            minimize_to_tray,
            handle_close_action,
            window_minimize,
            quit_app,
            open_windows_sound_panel,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();

            let open_item = MenuItem::with_id(&handle, "open", "Abrir Kora Mic", true, None::<&str>)?;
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
                "Oír en A (Auriculares)",
                true,
                initial_settings.monitor_enabled,
                None::<&str>,
            )?;
            let sep = PredefinedMenuItem::separator(&handle)?;
            let quit_item = MenuItem::with_id(&handle, "quit", "Salir por completo", true, None::<&str>)?;

            let menu = Menu::with_items(&handle, &[&open_item, &mute_item, &mon_item, &sep, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::with_id("koramic-tray")
                .menu(&menu)
                .tooltip("Kora Mic — Activo en segundo plano")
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

            // Async background audio startup so the UI opens immediately without blocking
            let boot_app = handle.clone();
            std::thread::spawn(move || {
                let devs = list_devices();
                let state = boot_app.state::<AppState>();
                *state.devices_cache.lock() = devs.clone();

                let cfg = {
                    let mut s = state.settings.lock();
                    if !had_saved_file || s.input_device == "default" {
                        apply_smart_device_defaults(&mut s, &devs);
                    }
                    s.clone()
                };

                let status_message = state
                    .engine
                    .start_routing(
                        Some(&cfg.input_device),
                        Some(&cfg.main_output_device),
                        Some(&cfg.monitor_output_device),
                        cfg.monitor_enabled,
                    )
                    .unwrap_or_else(|e| e);

                if let Some(win) = boot_app.get_webview_window("main") {
                    let _ = win.emit(
                        "devices-ready",
                        DevicesReadyPayload {
                            devices: devs,
                            settings: cfg,
                            status_message,
                        },
                    );
                }
            });

            // 30 FPS meter broadcaster ONLY while UI window exists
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
                api.prevent_exit();
            }
        }
    });
}
