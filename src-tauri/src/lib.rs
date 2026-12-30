pub mod audio;
pub mod settings;
pub mod updater;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use parking_lot::Mutex;
use serde::Serialize;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use audio::dsp::{AtomicDspParams, DspParams};
use audio::engine::{list_devices, AudioEngine, CalibrationResult, DeviceList, MeterSnapshot};
use audio::mixer::{self, MixerSnapshot};
use settings::{
    apply_smart_device_defaults, builtin_presets, config_dir, load_saved_settings_fast,
    save_settings, window_size_dims, AppSettings, AutoProfileRule, PresetDef,
};

const TRAY_ICON_ICO: &[u8] = include_bytes!("../icons/tray.ico");

fn tray_icon_target_size() -> u32 {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXSMICON, SM_CYSMICON,
        };
        let w = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(0) as u32;
        let h = unsafe { GetSystemMetrics(SM_CYSMICON) }.max(0) as u32;
        let size = w.max(h);
        if size > 0 {
            return size.clamp(16, 256);
        }
    }
    32
}

/// Picks the best embedded frame bytes from a `.ico` buffer for `target` px:
/// prefers the smallest frame with size >= `target`, falling back to the largest.
fn pick_ico_frame(ico: &[u8], target: u32) -> Option<&[u8]> {
    if ico.len() < 6 {
        return None;
    }
    let reserved = u16::from_le_bytes([ico[0], ico[1]]);
    let ico_type = u16::from_le_bytes([ico[2], ico[3]]);
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if reserved != 0 || ico_type != 1 || count == 0 {
        return None;
    }
    let dir_end = 6usize.checked_add(count.checked_mul(16)?)?;
    if ico.len() < dir_end {
        return None;
    }

    let mut best_fit: Option<(u32, &[u8])> = None;
    let mut largest: Option<(u32, &[u8])> = None;

    for i in 0..count {
        let base = 6 + i * 16;
        let w = match ico[base] {
            0 => 256u32,
            v => v as u32,
        };
        let h = match ico[base + 1] {
            0 => 256u32,
            v => v as u32,
        };
        let dim = w.max(h);
        let len = u32::from_le_bytes([ico[base + 8], ico[base + 9], ico[base + 10], ico[base + 11]])
            as usize;
        let off = u32::from_le_bytes([
            ico[base + 12],
            ico[base + 13],
            ico[base + 14],
            ico[base + 15],
        ]) as usize;
        let end = off.checked_add(len)?;
        if end > ico.len() || len == 0 {
            continue;
        }
        let slice = &ico[off..end];
        if dim >= target && best_fit.is_none_or(|(best_dim, _)| dim < best_dim) {
            best_fit = Some((dim, slice));
        }
        if largest.is_none_or(|(max_dim, _)| dim > max_dim) {
            largest = Some((dim, slice));
        }
    }

    best_fit.or(largest).map(|(_, bytes)| bytes)
}

fn load_tray_icon() -> Option<Image<'static>> {
    let target = tray_icon_target_size();
    let frame = pick_ico_frame(TRAY_ICON_ICO, target).unwrap_or(TRAY_ICON_ICO);
    Image::from_bytes(frame)
        .or_else(|_| Image::from_bytes(TRAY_ICON_ICO))
        .ok()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialStatePayload {
    pub devices: DeviceList,
    pub settings: AppSettings,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfilesUpdatePayload {
    pub profiles: Vec<PresetDef>,
    pub active_preset: String,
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

fn theme_bg_color(theme: &str) -> tauri::window::Color {
    if theme == "dark" {
        tauri::window::Color(22, 23, 26, 255) // #16171a
    } else {
        tauri::window::Color(231, 231, 228, 255) // #e7e7e4
    }
}

fn show_or_recreate_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        let _ = win.emit("window-wake", ());
        return;
    }

    let (theme, win_size) = {
        let st = app.state::<AppState>();
        let s = st.settings.lock();
        (s.theme.clone(), s.window_size.clone())
    };
    let (w, h) = window_size_dims(&win_size);
    let url = format!("index.html?theme={theme}&wake=1");

    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(url.into()))
        .title("Kora Mic")
        .inner_size(w, h)
        .min_inner_size(960.0, 580.0)
        .resizable(false)
        .decorations(false)
        .background_color(theme_bg_color(&theme))
        .visible(false)
        .center();

    if builder.build().is_ok() {
        // Fallback reveal in case frontend signal is delayed
        let fallback_app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(450));
            if let Some(win) = fallback_app.get_webview_window("main") {
                if !win.is_visible().unwrap_or(true) {
                    let _ = win.center();
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
        });
    }
}

#[tauri::command]
fn reveal_main_window(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if !win.is_visible().unwrap_or(false) {
            let _ = win.center();
            let _ = win.show();
            let _ = win.unminimize();
            let _ = win.set_focus();
        }
    }
}

#[tauri::command]
fn set_window_size(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    window_size: String,
) -> Result<(), String> {
    let normalized = match window_size.as_str() {
        "compact" => "compact",
        "large" => "large",
        _ => "normal",
    };
    let (w, h) = window_size_dims(normalized);
    {
        let mut s = state.settings.lock();
        s.window_size = normalized.to_string();
        save_settings(&s)?;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(w, h)));
        let _ = win.center();
    }
    Ok(())
}

fn sync_tray_checks(state: &AppState) {
    let s = state.settings.lock().clone();
    if let Some(item) = state.tray_mute_item.lock().as_ref() {
        let _ = item.set_checked(s.dsp.muted);
    }
    if let Some(item) = state.tray_mon_item.lock().as_ref() {
        let _ = item.set_checked(s.monitor_enabled);
    }
    if let Some(tray) = state.tray_icon.lock().as_ref() {
        let profile_label = s
            .profiles
            .iter()
            .find(|p| p.id == s.active_preset)
            .map(|p| p.name.as_str())
            .unwrap_or("Personalizado");
        let tip = if s.dsp.muted {
            "Kora Mic — Micrófono silenciado".to_string()
        } else if s.monitor_enabled {
            format!("Kora Mic — {profile_label} · Escuchándote")
        } else {
            format!("Kora Mic — Perfil: {profile_label}")
        };
        let _ = tray.set_tooltip(Some(tip));
    }
}

/// Menu changes are marshalled to the main thread: doing them from a worker while holding the
/// tray locks can deadlock against `sync_tray_checks` running on the main thread.
fn rebuild_tray_menu(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || rebuild_tray_menu_now(&handle));
}

fn rebuild_tray_menu_now(app: &AppHandle) {
    let state = app.state::<AppState>();
    let s = state.settings.lock().clone();
    let Ok(open_item) = MenuItem::with_id(app, "open", "Abrir Kora Mic", true, None::<&str>) else {
        return;
    };
    let Ok(mute_item) = CheckMenuItem::with_id(
        app,
        "toggle_mute",
        "Silenciar micrófono",
        true,
        s.dsp.muted,
        None::<&str>,
    ) else {
        return;
    };
    let Ok(mon_item) = CheckMenuItem::with_id(
        app,
        "toggle_monitor",
        "Oír en A (Auriculares)",
        true,
        s.monitor_enabled,
        None::<&str>,
    ) else {
        return;
    };

    let Ok(prof_sub) = Submenu::new(app, "Perfiles de voz", true) else {
        return;
    };
    for p in &s.profiles {
        let id = format!("profile:{}", p.id);
        if let Ok(item) =
            CheckMenuItem::with_id(app, id, &p.name, true, s.active_preset == p.id, None::<&str>)
        {
            let _ = prof_sub.append(&item);
        }
    }

    let Ok(sep) = PredefinedMenuItem::separator(app) else {
        return;
    };
    let Ok(quit_item) =
        MenuItem::with_id(app, "quit", "Salir por completo", true, None::<&str>)
    else {
        return;
    };

    if let Ok(menu) = Menu::with_items(app, &[&open_item, &mute_item, &mon_item, &prof_sub, &sep, &quit_item]) {
        if let Some(tray) = state.tray_icon.lock().as_ref() {
            let _ = tray.set_menu(Some(menu));
        }
        *state.tray_mute_item.lock() = Some(mute_item);
        *state.tray_mon_item.lock() = Some(mon_item);
    }
    sync_tray_checks(&state);
}

#[tauri::command]
fn get_initial_state(state: tauri::State<'_, AppState>) -> InitialStatePayload {
    let devices = state.devices_cache.lock().clone();
    let settings = state.settings.lock().clone();
    let meters = state.engine.get_meters();
    InitialStatePayload {
        devices,
        settings,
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

fn save_current_settings(state: &AppState) {
    let s = state.settings.lock().clone();
    let _ = save_settings(&s);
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
fn set_monitor_enabled(
    state: tauri::State<'_, AppState>,
    monitor_output_device: String,
    monitor_enabled: bool,
) -> Result<String, String> {
    {
        let mut s = state.settings.lock();
        s.monitor_output_device = monitor_output_device.clone();
        s.monitor_enabled = monitor_enabled;
        save_settings(&s)?;
    }
    sync_tray_checks(&state);
    state.engine.cancel_voice_test();
    state
        .engine
        .set_monitor_enabled(Some(&monitor_output_device), monitor_enabled)
}

#[tauri::command]
fn update_dsp_live(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    dsp: DspParams,
    active_preset: Option<String>,
) {
    state.engine.params.update(&dsp);
    let preset_changed = {
        let mut s = state.settings.lock();
        s.dsp = dsp;
        let next = active_preset.unwrap_or_else(|| "custom".to_string());
        let changed = s.active_preset != next;
        s.active_preset = next;
        changed
    };
    if preset_changed {
        rebuild_tray_menu(&app);
    } else {
        sync_tray_checks(&state);
    }
}

#[tauri::command]
fn persist_settings(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let s = state.settings.lock().clone();
    save_settings(&s)
}

#[tauri::command]
fn update_preferences(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    theme: String,
    guide_mode: bool,
    close_to_tray: bool,
) -> Result<(), String> {
    let next_theme = if theme == "dark" { "dark" } else { "light" };
    {
        let mut s = state.settings.lock();
        s.theme = next_theme.to_string();
        s.guide_mode = guide_mode;
        s.close_to_tray = close_to_tray;
        save_settings(&s)?;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_background_color(Some(theme_bg_color(next_theme)));
    }
    Ok(())
}

/// Mute and bus controls belong to the current session, never to a voice profile.
fn keep_session_controls(next: &mut DspParams, current: &DspParams) {
    next.muted = current.muted;
    next.bus_b_enabled = current.bus_b_enabled;
    next.bus_a_gain_db = current.bus_a_gain_db;
    next.bus_b_gain_db = current.bus_b_gain_db;
}

/// Reset the factory profiles (first, in their original order) and keep the user's own.
fn restore_builtin_profiles(profiles: &mut Vec<PresetDef>) {
    let mut restored = builtin_presets();
    let custom: Vec<PresetDef> = profiles
        .drain(..)
        .filter(|p| !restored.iter().any(|b| b.id == p.id))
        .collect();
    restored.extend(custom);
    *profiles = restored;
}

#[tauri::command]
fn apply_preset(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    preset_id: String,
) -> Result<DspParams, String> {
    let mut s = state.settings.lock();
    let found = s
        .profiles
        .iter()
        .find(|p| p.id == preset_id)
        .cloned()
        .ok_or_else(|| format!("Perfil '{preset_id}' no encontrado"))?;

    let mut new_dsp = found.dsp;
    keep_session_controls(&mut new_dsp, &s.dsp);

    state.engine.params.update(&new_dsp);
    s.dsp = new_dsp.clone();
    s.active_preset = preset_id;
    save_settings(&s)?;
    drop(s);
    rebuild_tray_menu(&app);
    Ok(new_dsp)
}

#[tauri::command]
fn create_profile(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    name: String,
) -> Result<ProfilesUpdatePayload, String> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err("Escribe un nombre para el perfil".to_string());
    }
    let mut s = state.settings.lock();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let id = format!("custom-{ts}");
    let new_profile = PresetDef {
        id: id.clone(),
        name: clean.chars().take(28).collect(),
        subtitle: "Perfil personalizado guardado por ti".to_string(),
        dsp: s.dsp.clone(),
    };
    s.profiles.push(new_profile);
    s.active_preset = id.clone();
    save_settings(&s)?;
    let payload = ProfilesUpdatePayload {
        profiles: s.profiles.clone(),
        active_preset: id,
    };
    drop(s);
    rebuild_tray_menu(&app);
    Ok(payload)
}

#[tauri::command]
fn delete_profile(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    preset_id: String,
) -> Result<ProfilesUpdatePayload, String> {
    let mut s = state.settings.lock();
    if s.profiles.len() <= 1 {
        return Err("Debe quedar al menos un perfil".to_string());
    }
    s.profiles.retain(|p| p.id != preset_id);
    s.profile_hotkeys.remove(&preset_id);
    if s.auto_profile_base_profile.as_deref() == Some(preset_id.as_str()) {
        s.auto_profile_base_profile = None;
    }
    for rule in s.auto_profile_rules.iter_mut().filter(|r| r.profile_id == preset_id) {
        rule.enabled = false;
    }
    if s.active_preset == preset_id {
        s.active_preset = "custom".to_string();
    }
    save_settings(&s)?;
    let payload = ProfilesUpdatePayload {
        profiles: s.profiles.clone(),
        active_preset: s.active_preset.clone(),
    };
    drop(s);
    let _ = register_configured_shortcuts(&app);
    rebuild_tray_menu(&app);
    Ok(payload)
}

#[tauri::command]
fn reset_default_profiles(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<ProfilesUpdatePayload, String> {
    let mut s = state.settings.lock();
    restore_builtin_profiles(&mut s.profiles);
    s.active_preset = "my-voice".to_string();
    let mut dsp = s.profiles[0].dsp.clone();
    keep_session_controls(&mut dsp, &s.dsp);
    state.engine.params.update(&dsp);
    s.dsp = dsp;
    save_settings(&s)?;
    let payload = ProfilesUpdatePayload {
        profiles: s.profiles.clone(),
        active_preset: s.active_preset.clone(),
    };
    drop(s);
    rebuild_tray_menu(&app);
    Ok(payload)
}

#[tauri::command]
fn export_profile_json(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let s = state.settings.lock();
    let name = s
        .profiles
        .iter()
        .find(|p| p.id == s.active_preset)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Kora Profile".to_string());
    let export_obj = PresetDef {
        id: s.active_preset.clone(),
        name,
        subtitle: "Perfil exportado desde Kora Mic".to_string(),
        dsp: s.dsp.clone(),
    };
    serde_json::to_string_pretty(&export_obj)
        .map_err(|e| format!("Error exportando perfil: {e}"))
}

#[tauri::command]
fn import_profile_json(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    raw_json: String,
) -> Result<ProfilesUpdatePayload, String> {
    let mut parsed: PresetDef = serde_json::from_str(&raw_json)
        .map_err(|e| format!("Archivo JSON de perfil inválido: {e}"))?;
    let clean_name = parsed.name.trim();
    if clean_name.is_empty() {
        return Err("El perfil importado no tiene nombre".to_string());
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    parsed.id = format!("import-{ts}");
    parsed.name = clean_name.chars().take(28).collect();
    if parsed.subtitle.trim().is_empty() {
        parsed.subtitle = "Perfil importado desde JSON".to_string();
    }

    let mut s = state.settings.lock();
    keep_session_controls(&mut parsed.dsp, &s.dsp);
    state.engine.params.update(&parsed.dsp);
    let safe_dsp = state.engine.params.snapshot();
    parsed.dsp = safe_dsp.clone();
    s.dsp = safe_dsp;
    s.active_preset = parsed.id.clone();
    s.profiles.push(parsed);
    save_settings(&s)?;

    let payload = ProfilesUpdatePayload {
        profiles: s.profiles.clone(),
        active_preset: s.active_preset.clone(),
    };
    drop(s);
    rebuild_tray_menu(&app);
    Ok(payload)
}

#[tauri::command]
fn reset_clip(state: tauri::State<'_, AppState>) {
    state.engine.meters.reset_clip();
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
        save_current_settings(&state);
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
    save_current_settings(&state);
    state.engine.stop();
    app.exit(0);
}

#[tauri::command]
async fn check_for_updates() -> Result<updater::UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    tauri::async_runtime::spawn_blocking(move || updater::check_github_release(&current))
        .await
        .map_err(|e| format!("Error interno al comprobar actualizaciones: {e}"))?
}

#[tauri::command]
async fn install_update(
    app: AppHandle,
    download_url: Option<String>,
    sha256: Option<String>,
    release_url: String,
) -> Result<(), String> {
    // Without a published checksum the user is sent to the release page instead
    if let (Some(url), Some(hash)) = (download_url, sha256) {
        if !url.is_empty() {
            let dl_res = tauri::async_runtime::spawn_blocking(move || updater::spawn_self_update(&url, &hash))
                .await
                .map_err(|e| format!("Error iniciando actualización: {e}"))?;
            dl_res?;
            let state = app.state::<AppState>();
            state.is_quitting.store(true, Ordering::SeqCst);
            save_current_settings(&state);
            state.engine.stop();
            app.exit(0);
            return Ok(());
        }
    }
    updater::open_url(&release_url)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyToastPayload {
    pub title: String,
    pub subtitle: String,
}

fn toggle_mute_shared(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (muted, snapshot) = {
        let mut s = state.settings.lock();
        s.dsp.muted = !s.dsp.muted;
        state.engine.params.update(&s.dsp);
        let _ = save_settings(&s);
        (s.dsp.muted, s.clone())
    };
    sync_tray_checks(&state);
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.emit("settings-sync", snapshot);
        let _ = win.emit(
            "hotkey-toast",
            HotkeyToastPayload {
                title: if muted {
                    "Micrófono silenciado".to_string()
                } else {
                    "Micrófono activo".to_string()
                },
                subtitle: "Atajo global".to_string(),
            },
        );
    }
}

fn cycle_profile_shared(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (next_name, snapshot) = {
        let mut s = state.settings.lock();
        if s.profiles.is_empty() {
            return;
        }
        let cur_idx = s
            .profiles
            .iter()
            .position(|p| p.id == s.active_preset)
            .unwrap_or(s.profiles.len() - 1);
        let next_idx = (cur_idx + 1) % s.profiles.len();
        let next_prof = s.profiles[next_idx].clone();
        let mut next_dsp = next_prof.dsp;
        keep_session_controls(&mut next_dsp, &s.dsp);
        state.engine.params.update(&next_dsp);
        s.dsp = next_dsp;
        s.active_preset = next_prof.id;
        let _ = save_settings(&s);
        (next_prof.name, s.clone())
    };
    rebuild_tray_menu(app);
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.emit("settings-sync", snapshot);
        let _ = win.emit(
            "hotkey-toast",
            HotkeyToastPayload {
                title: format!("Perfil: {next_name}"),
                subtitle: "Cambiado con atajo global".to_string(),
            },
        );
    }
}

fn apply_profile_shared(app: &AppHandle, profile_id: &str, subtitle: &str) {
    let state = app.state::<AppState>();
    let applied = {
        let mut s = state.settings.lock();
        if let Some(prof) = s.profiles.iter().find(|p| p.id == profile_id).cloned() {
            let mut next_dsp = prof.dsp;
            keep_session_controls(&mut next_dsp, &s.dsp);
            state.engine.params.update(&next_dsp);
            s.dsp = next_dsp;
            s.active_preset = prof.id;
            let _ = save_settings(&s);
            Some((prof.name, s.clone()))
        } else {
            None
        }
    };
    if let Some((pname, snapshot)) = applied {
        rebuild_tray_menu(app);
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.emit("settings-sync", snapshot);
            let _ = win.emit(
                "hotkey-toast",
                HotkeyToastPayload {
                    title: format!("Perfil: {pname}"),
                    subtitle: subtitle.to_string(),
                },
            );
        }
    }
}

fn register_configured_shortcuts(app: &AppHandle) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let (enabled, mute_str, prof_str, prof_map) = {
        let s = app.state::<AppState>().settings.lock().clone();
        (s.hotkeys_enabled, s.hotkey_mute, s.hotkey_profile, s.profile_hotkeys)
    };
    if !enabled {
        return Ok(());
    }

    let mut errors = Vec::new();
    let mut used = BTreeSet::new();

    let mute_trim = mute_str.trim();
    if !mute_trim.is_empty() {
        match mute_trim.parse::<Shortcut>() {
            Ok(sc) => {
                used.insert(mute_trim.to_lowercase());
                if let Err(e) = gs.on_shortcut(sc, |app, _, ev| {
                    if ev.state() == ShortcutState::Pressed {
                        toggle_mute_shared(app);
                    }
                }) {
                    errors.push(format!("Mute ({mute_trim}): {e}"));
                }
            }
            Err(e) => errors.push(format!("Formato inválido en Mute ({mute_trim}): {e}")),
        }
    }

    let prof_trim = prof_str.trim();
    if !prof_trim.is_empty() && used.contains(&prof_trim.to_lowercase()) {
        errors.push(format!("{prof_trim} ya está asignado a silenciar"));
    } else if !prof_trim.is_empty() {
        match prof_trim.parse::<Shortcut>() {
            Ok(sc) => {
                used.insert(prof_trim.to_lowercase());
                if let Err(e) = gs.on_shortcut(sc, |app, _, ev| {
                    if ev.state() == ShortcutState::Pressed {
                        cycle_profile_shared(app);
                    }
                }) {
                    errors.push(format!("Perfil ({prof_trim}): {e}"));
                }
            }
            Err(e) => errors.push(format!("Formato inválido en Perfil ({prof_trim}): {e}")),
        }
    }

    for (pid, combo_raw) in prof_map {
        let combo = combo_raw.trim();
        if combo.is_empty() {
            continue;
        }
        if used.contains(&combo.to_lowercase()) {
            errors.push(format!("{combo} está repetido en dos acciones"));
            continue;
        }
        match combo.parse::<Shortcut>() {
            Ok(sc) => {
                used.insert(combo.to_lowercase());
                let target_pid = pid.clone();
                if let Err(e) = gs.on_shortcut(sc, move |app, _, ev| {
                    if ev.state() == ShortcutState::Pressed {
                        apply_profile_shared(app, &target_pid, "Atajo directo de perfil");
                    }
                }) {
                    errors.push(format!("Perfil {pid} ({combo}): {e}"));
                }
            }
            Err(e) => errors.push(format!("Formato inválido en perfil {pid} ({combo}): {e}")),
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" · "))
    }
}

fn running_process_set() -> BTreeSet<String> {
    mixer::running_processes_map().into_values().collect()
}

#[tauri::command]
fn list_running_apps() -> Vec<String> {
    let mut seen = BTreeSet::new();
    let skip = [
        "system", "idle", "svchost.exe", "csrss.exe", "wininit.exe", "services.exe",
        "lsass.exe", "smss.exe", "winlogon.exe", "dwm.exe", "conhost.exe", "fontdrvhost.exe",
        "sihost.exe", "taskhostw.exe", "explorer.exe", "runtimebroker.exe", "ctfmon.exe",
        "searchhost.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe",
        "msedgewebview2.exe", "koramic.exe", "tasklist.exe", "registry", "memory compression",
        "audiodg.exe", "spoolsv.exe", "dllhost.exe", "wmiprvse.exe", "textinputhost.exe",
        "securityhealthservice.exe", "securityhealthsystray.exe", "smartscreen.exe",
        "systemsettings.exe", "applicationframehost.exe", "widgetservice.exe", "widgets.exe",
        "lockapp.exe", "searchindexer.exe", "powershell.exe", "cmd.exe", "pwsh.exe",
    ];
    for exe in running_process_set() {
        if exe.ends_with(".exe") && !skip.contains(&exe.as_str()) && exe.len() > 4 {
            seen.insert(exe);
        }
    }
    seen.into_iter().take(48).collect()
}

#[tauri::command]
fn set_hotkeys_active(app: AppHandle, active: bool) {
    if active {
        let _ = register_configured_shortcuts(&app);
    } else {
        let _ = app.global_shortcut().unregister_all();
    }
}

#[allow(clippy::too_many_arguments)] // one argument per IPC field
#[tauri::command]
fn update_automation_settings(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    hotkeys_enabled: bool,
    hotkey_mute: String,
    hotkey_profile: String,
    profile_hotkeys: BTreeMap<String, String>,
    auto_profile_enabled: bool,
    auto_profile_revert: bool,
    auto_profile_base_profile: Option<String>,
    auto_profile_rules: Vec<AutoProfileRule>,
) -> Result<(), String> {
    {
        let mut s = state.settings.lock();
        s.hotkeys_enabled = hotkeys_enabled;
        s.hotkey_mute = hotkey_mute.trim().to_string();
        s.hotkey_profile = hotkey_profile.trim().to_string();
        s.profile_hotkeys = profile_hotkeys
            .into_iter()
            .filter_map(|(k, v)| {
                let cv = v.trim().to_string();
                if cv.is_empty() { None } else { Some((k, cv)) }
            })
            .collect();
        s.auto_profile_enabled = auto_profile_enabled;
        s.auto_profile_revert = auto_profile_revert;
        s.auto_profile_base_profile = auto_profile_base_profile.filter(|v| !v.trim().is_empty());
        s.auto_profile_rules = auto_profile_rules;
        save_settings(&s)?;
    }
    register_configured_shortcuts(&app)
}

#[tauri::command]
fn get_start_with_windows() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let out = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "KoraMic",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        out.map(|o| o.status.success()).unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    false
}

#[tauri::command]
fn set_start_with_windows(enabled: bool) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("No se pudo obtener ruta del ejecutable: {e}"))?;
            let val = format!("\"{}\"", exe.display());
            let out = std::process::Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "KoraMic",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &val,
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("No se pudo registrar el inicio automático: {e}"))?;
            if !out.status.success() {
                return Err("Windows no permitió activar el inicio automático".to_string());
            }
            Ok(true)
        } else {
            let _ = std::process::Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "KoraMic",
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
            Ok(false)
        }
    }
    #[cfg(not(target_os = "windows"))]
    Ok(false)
}

#[tauri::command]
fn open_config_folder() -> Result<(), String> {
    let dir = config_dir().ok_or_else(|| "No se pudo resolver la carpeta de configuración".to_string())?;
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&dir)
            .spawn()
            .map_err(|e| format!("No se pudo abrir la carpeta: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn complete_onboarding(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut s = state.settings.lock();
    s.onboarding_completed = true;
    save_settings(&s)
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

#[tauri::command]
fn open_windows_app_routing() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", "ms-settings:apps-volume"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el ruteo de Windows: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn set_effects_bypass(state: tauri::State<'_, AppState>, bypass: bool) {
    state.engine.params.bypass_effects.store(bypass, Ordering::Relaxed);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CalibrateVoiceResponse {
    result: CalibrationResult,
    dsp: DspParams,
}

#[tauri::command]
async fn calibrate_voice(app: AppHandle) -> Result<CalibrateVoiceResponse, String> {
    app.state::<AppState>().engine.start_calibration();
    let app_clone = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(3800));
        let state = app_clone.state::<AppState>();
        state.engine.finish_calibration()
    })
    .await
    .map_err(|e| format!("Error interno al calibrar: {e}"))??;

    let state = app.state::<AppState>();
    let updated_dsp = {
        let mut s = state.settings.lock();
        s.dsp.gain_db = res.gain_db;
        s.dsp.gate_threshold_db = res.gate_threshold_db;
        s.dsp.gate_enabled = true;
        s.active_preset = "custom".to_string();
        state.engine.params.update(&s.dsp);
        let _ = save_settings(&s);
        s.dsp.clone()
    };
    rebuild_tray_menu(&app);
    Ok(CalibrateVoiceResponse {
        result: res,
        dsp: updated_dsp,
    })
}

#[tauri::command]
fn start_voice_test(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let (mon_dev, mon_on) = {
        let s = state.settings.lock();
        (s.monitor_output_device.clone(), s.monitor_enabled)
    };
    state.engine.start_voice_test(Some(&mon_dev), mon_on)
}

#[tauri::command]
fn stop_voice_test(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mon_dev = state.settings.lock().monitor_output_device.clone();
    state.engine.stop_voice_test(Some(&mon_dev))
}

// Polled ~9 times a second: runs off the UI thread. Setters stay sync to preserve their order.
#[tauri::command]
async fn get_system_mixer(device_name: Option<String>) -> Result<MixerSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        mixer::get_mixer_snapshot(device_name.as_deref())
    })
    .await
    .map_err(|e| format!("Error leyendo el mezclador: {e}"))?
}

#[tauri::command]
fn set_app_session_volume(
    device_name: Option<String>,
    session_id: String,
    volume: f32,
) -> Result<(), String> {
    mixer::set_session_volume(device_name.as_deref(), &session_id, volume)
}

#[tauri::command]
fn set_app_session_mute(
    device_name: Option<String>,
    session_id: String,
    muted: bool,
) -> Result<(), String> {
    mixer::set_session_mute(device_name.as_deref(), &session_id, muted)
}

#[tauri::command]
fn set_master_output_volume(
    device_name: Option<String>,
    volume: Option<f32>,
    muted: Option<bool>,
) -> Result<(), String> {
    mixer::set_master_volume(device_name.as_deref(), volume, muted)
}

#[tauri::command]
fn reset_mixer_volumes(device_name: Option<String>) -> Result<MixerSnapshot, String> {
    mixer::reset_all_sessions(device_name.as_deref())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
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
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            refresh_devices,
            set_devices,
            set_monitor_enabled,
            update_dsp_live,
            persist_settings,
            update_preferences,
            update_automation_settings,
            get_start_with_windows,
            set_start_with_windows,
            open_config_folder,
            set_hotkeys_active,
            list_running_apps,
            complete_onboarding,
            apply_preset,
            create_profile,
            delete_profile,
            reset_default_profiles,
            export_profile_json,
            import_profile_json,
            reset_clip,
            minimize_to_tray,
            reveal_main_window,
            set_window_size,
            handle_close_action,
            window_minimize,
            quit_app,
            open_windows_sound_panel,
            open_windows_app_routing,
            set_effects_bypass,
            calibrate_voice,
            start_voice_test,
            stop_voice_test,
            get_system_mixer,
            set_app_session_volume,
            set_app_session_mute,
            set_master_output_volume,
            reset_mixer_volumes,
            check_for_updates,
            install_update,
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
                            let (mon_dev, mon_on) = {
                                let mut s = state.settings.lock();
                                s.monitor_enabled = !s.monitor_enabled;
                                let _ = save_settings(&s);
                                (s.monitor_output_device.clone(), s.monitor_enabled)
                            };
                            state.engine.cancel_voice_test();
                            let _ = state.engine.set_monitor_enabled(Some(&mon_dev), mon_on);
                            sync_tray_checks(&state);
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.emit("settings-sync", state.settings.lock().clone());
                            }
                        }
                        "quit" => {
                            state.is_quitting.store(true, Ordering::SeqCst);
                            save_current_settings(&state);
                            state.engine.stop();
                            app.exit(0);
                        }
                        other if other.starts_with("profile:") => {
                            let pid = &other["profile:".len()..];
                            apply_profile_shared(app, pid, "Cambiado desde la bandeja");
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

            // Dedicated multi-size linocut tray icon picked at exact system tray size (SM_CXSMICON)
            if let Some(tray_img) = load_tray_icon() {
                tray_builder = tray_builder.icon(tray_img);
            } else if let Some(def_img) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(def_img);
            }

            let tray = tray_builder.build(&handle)?;
            {
                let state = app.state::<AppState>();
                *state.tray_icon.lock() = Some(tray);
                *state.tray_mute_item.lock() = Some(mute_item);
                *state.tray_mon_item.lock() = Some(mon_item);
            }
            rebuild_tray_menu(&handle);

            // Sync initial main window size & native background color to saved preferences
            if let Some(main_win) = handle.get_webview_window("main") {
                let (w, h) = window_size_dims(&initial_settings.window_size);
                let _ = main_win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(w, h)));
                let _ = main_win.set_background_color(Some(theme_bg_color(&initial_settings.theme)));
                let _ = main_win.center();
            }

            // Centered animated welcome splash on cold start (matches saved theme + version)
            let splash_url = format!(
                "splash.html?theme={}&v={}",
                initial_settings.theme,
                env!("CARGO_PKG_VERSION")
            );
            let splash_win = WebviewWindowBuilder::new(
                &handle,
                "splash",
                WebviewUrl::App(splash_url.into()),
            )
            .title("Kora Mic")
            .inner_size(340.0, 280.0)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .center()
            .build()
            .ok();

            let reveal_app = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1620));
                if let Some(sp) = splash_win {
                    let _ = sp.close();
                } else if let Some(sp) = reveal_app.get_webview_window("splash") {
                    let _ = sp.close();
                }
                if let Some(main_win) = reveal_app.get_webview_window("main") {
                    let _ = main_win.center();
                    let _ = main_win.show();
                    let _ = main_win.unminimize();
                    let _ = main_win.set_focus();
                    let _ = main_win.emit("main-revealed", ());
                }
            });

            // Async background audio startup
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

            // Register configured global hotkeys (safe Windows RegisterHotKey API)
            let _ = register_configured_shortcuts(&handle);

            // Optional background auto-profile watcher (disabled by default)
            let auto_app = handle.clone();
            std::thread::spawn(move || {
                let mut last_matched_id: Option<String> = None;
                let mut prev_profile_before_auto: Option<String> = None;
                loop {
                    std::thread::sleep(Duration::from_secs(4));
                    if auto_app.state::<AppState>().is_quitting.load(Ordering::SeqCst) {
                        break;
                    }
                    let (enabled, revert, base_profile, rules) = {
                        let st = auto_app.state::<AppState>();
                        let s = st.settings.lock();
                        (
                            s.auto_profile_enabled,
                            s.auto_profile_revert,
                            s.auto_profile_base_profile.clone(),
                            s.auto_profile_rules.clone(),
                        )
                    };
                    if !enabled || rules.is_empty() {
                        last_matched_id = None;
                        prev_profile_before_auto = None;
                        continue;
                    }
                    let procs = running_process_set();
                    let matched = rules.iter().find(|r| {
                        if !r.enabled {
                            return false;
                        }
                        let p = r.process_name.trim().to_lowercase();
                        !p.is_empty() && procs.contains(&p)
                    });
                    if let Some(rule) = matched {
                        if last_matched_id.is_none() {
                            let st = auto_app.state::<AppState>();
                            prev_profile_before_auto = Some(st.settings.lock().active_preset.clone());
                        }
                        if last_matched_id.as_deref() != Some(rule.profile_id.as_str()) {
                            last_matched_id = Some(rule.profile_id.clone());
                            apply_profile_shared(
                                &auto_app,
                                &rule.profile_id,
                                &format!("Detectado {}", rule.process_name),
                            );
                        }
                    } else if last_matched_id.is_some() {
                        last_matched_id = None;
                        let target_base = base_profile
                            .filter(|id| !id.trim().is_empty())
                            .or_else(|| prev_profile_before_auto.take());
                        prev_profile_before_auto = None;
                        if revert {
                            if let Some(base_id) = target_base {
                                if base_id != "custom" {
                                    apply_profile_shared(
                                        &auto_app,
                                        &base_id,
                                        "Retorno automático al perfil base",
                                    );
                                }
                            }
                        }
                    }
                }
            });

            // Lightweight USB reconnect & voice-test cleanup watchdog (1.5s interval)
            let wd_app = handle.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(1500));
                if wd_app.state::<AppState>().is_quitting.load(Ordering::SeqCst) {
                    break;
                }
                let state = wd_app.state::<AppState>();
                let (in_dev, main_dev, mon_dev, mon_on) = {
                    let s = state.settings.lock();
                    (
                        s.input_device.clone(),
                        s.main_output_device.clone(),
                        s.monitor_output_device.clone(),
                        s.monitor_enabled,
                    )
                };
                state.engine.poll_voice_test_cleanup(Some(&mon_dev));

                if state.engine.has_stream_error() || state.engine.missing_device_returned() {
                    let devs = list_devices();
                    *state.devices_cache.lock() = devs.clone();
                    if let Ok(status_message) = state.engine.start_routing(
                        Some(&in_dev),
                        Some(&main_dev),
                        Some(&mon_dev),
                        mon_on,
                    ) {
                        let cfg = state.settings.lock().clone();
                        if let Some(win) = wd_app.get_webview_window("main") {
                            let _ = win.emit(
                                "devices-ready",
                                DevicesReadyPayload {
                                    devices: devs,
                                    settings: cfg,
                                    status_message,
                                },
                            );
                            let _ = win.emit(
                                "hotkey-toast",
                                HotkeyToastPayload {
                                    title: "Dispositivo reconectado".to_string(),
                                    subtitle: "El motor de audio volvió a iniciarse".to_string(),
                                },
                            );
                        }
                    }
                }
            });

            // 30 FPS meter broadcaster ONLY while UI window exists and is not minimized
            let meter_app = handle.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(33));
                if meter_app.state::<AppState>().is_quitting.load(Ordering::SeqCst) {
                    break;
                }
                {
                    let state = meter_app.state::<AppState>();
                    if state.engine.meters.voice_test_mode.load(Ordering::Relaxed) == 3 {
                        let mon_dev = state.settings.lock().monitor_output_device.clone();
                        state.engine.poll_voice_test_cleanup(Some(&mon_dev));
                    }
                }
                if let Some(win) = meter_app.get_webview_window("main") {
                    if !win.is_minimized().unwrap_or(false) {
                        let meters: MeterSnapshot =
                            meter_app.state::<AppState>().engine.get_meters();
                        let _ = win.emit("meter-update", meters);
                    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoring_base_profiles_keeps_user_profiles() {
        let mut list = builtin_presets();
        list.remove(1);
        list[0].name = "Cambiado".to_string();
        let mut mine = list[0].clone();
        mine.id = "custom-1".to_string();
        list.push(mine);

        restore_builtin_profiles(&mut list);

        assert_eq!(list.len(), builtin_presets().len() + 1);
        assert_eq!(list[0].name, "Mi voz");
        assert_eq!(list.last().map(|p| p.id.as_str()), Some("custom-1"));
    }

    #[test]
    fn tray_ico_picker_selects_exact_and_nearest_sizes() {
        let f16 = pick_ico_frame(TRAY_ICON_ICO, 16).expect("16px frame");
        let img16 = Image::from_bytes(f16).expect("decode 16px");
        assert_eq!((img16.width(), img16.height()), (16, 16));

        let f18 = pick_ico_frame(TRAY_ICON_ICO, 18).expect("18px -> 20px frame");
        let img18 = Image::from_bytes(f18).expect("decode 20px");
        assert_eq!((img18.width(), img18.height()), (20, 20));

        let f24 = pick_ico_frame(TRAY_ICON_ICO, 24).expect("24px frame");
        let img24 = Image::from_bytes(f24).expect("decode 24px");
        assert_eq!((img24.width(), img24.height()), (24, 24));

        let f512 = pick_ico_frame(TRAY_ICON_ICO, 512).expect("fallback largest");
        let img512 = Image::from_bytes(f512).expect("decode 256px");
        assert_eq!((img512.width(), img512.height()), (256, 256));

        assert!(pick_ico_frame(&[], 16).is_none());
        assert!(pick_ico_frame(&[0, 0, 2, 0, 1, 0], 16).is_none());
    }
}
