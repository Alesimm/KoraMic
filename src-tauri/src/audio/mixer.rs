//! User-mode Windows WASAPI per-application audio mixer & native process enumerator.
//!
//! Uses only documented Windows COM / ToolHelp APIs — zero kernel drivers, zero hooks.

#[cfg(not(target_os = "windows"))]
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAudioSession {
    pub id: String,
    pub process_name: String,
    pub display_name: String,
    pub category: String,
    pub volume: f32,
    pub muted: bool,
    pub peak: f32,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MixerSnapshot {
    pub device_name: String,
    pub master_volume: f32,
    pub master_muted: bool,
    pub master_peak: f32,
    pub sessions: Vec<AppAudioSession>,
}

fn friendly_name_and_category(exe_lower: &str, session_display: &str) -> (String, &'static str) {
    let known: Option<(&str, &str)> = match exe_lower {
        "discord.exe" => Some(("Discord", "Llamadas")),
        "zoom.exe" => Some(("Zoom", "Llamadas")),
        "ms-teams.exe" | "teams.exe" => Some(("Microsoft Teams", "Llamadas")),
        "telegram.exe" => Some(("Telegram", "Llamadas")),
        "slack.exe" => Some(("Slack", "Llamadas")),
        "spotify.exe" => Some(("Spotify", "Música")),
        "music.ui.exe" | "itunes.exe" | "vlc.exe" | "foobar2000.exe" | "aimp.exe" => {
            Some((
                match exe_lower {
                    "vlc.exe" => "VLC",
                    "itunes.exe" => "iTunes",
                    "foobar2000.exe" => "foobar2000",
                    "aimp.exe" => "AIMP",
                    _ => "Música",
                },
                "Música",
            ))
        }
        "chrome.exe" => Some(("Google Chrome", "Navegador")),
        "msedge.exe" => Some(("Microsoft Edge", "Navegador")),
        "firefox.exe" => Some(("Firefox", "Navegador")),
        "brave.exe" => Some(("Brave", "Navegador")),
        "opera.exe" => Some(("Opera", "Navegador")),
        "vivaldi.exe" => Some(("Vivaldi", "Navegador")),
        "obs64.exe" | "obs32.exe" => Some(("OBS Studio", "App")),
        "steam.exe" | "steamwebhelper.exe" => Some(("Steam", "Juego")),
        "valorant-win64-shipping.exe" => Some(("VALORANT", "Juego")),
        "cs2.exe" => Some(("Counter-Strike 2", "Juego")),
        "league of legends.exe" | "leagueclientux.exe" => Some(("League of Legends", "Juego")),
        "fortniteclient-win64-shipping.exe" => Some(("Fortnite", "Juego")),
        "overwatch.exe" => Some(("Overwatch", "Juego")),
        "r5apex.exe" => Some(("Apex Legends", "Juego")),
        "javaw.exe" | "minecraft.windows.exe" => Some(("Minecraft", "Juego")),
        _ => None,
    };

    if let Some((label, cat)) = known {
        return (label.to_string(), cat);
    }

    let trimmed = session_display.trim();
    if !trimmed.is_empty() && !trimmed.starts_with('@') {
        let cat = if exe_lower.contains("game") || exe_lower.contains("shipping") {
            "Juego"
        } else {
            "App"
        };
        return (trimmed.to_string(), cat);
    }

    let base = exe_lower
        .strip_suffix(".exe")
        .unwrap_or(exe_lower)
        .replace(['-', '_'], " ");
    let mut chars = base.chars();
    let pretty = match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => exe_lower.to_string(),
    };
    let cat = if exe_lower.contains("game") || exe_lower.contains("shipping") {
        "Juego"
    } else {
        "App"
    };
    (pretty, cat)
}

#[cfg(target_os = "windows")]
mod win_impl {
    use super::{friendly_name_and_category, AppAudioSession, MixerSnapshot};
    use std::collections::{BTreeMap, HashMap};
    use std::mem::size_of;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use windows::core::{Interface, PWSTR};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, AudioSessionStateActive, AudioSessionStateExpired,
        IAudioSessionControl2, IAudioSessionEnumerator, IAudioSessionManager2, IMMDevice,
        IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED, STGM_READ,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    /// Balances `CoInitializeEx` per call. Declare it before any COM object so it drops last.
    struct ComGuard(bool);

    impl ComGuard {
        fn new() -> Self {
            // RPC_E_CHANGED_MODE (thread already STA) is usable but must not be uninitialised
            Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() }
            }
        }
    }

    /// S_OK means system sounds; S_FALSE (also a "success" code) means a normal app.
    unsafe fn is_system_session(ctrl: &IAudioSessionControl2) -> bool {
        ctrl.IsSystemSoundsSession().0 == 0
    }

    /// Process names for the mixer, reused for a few seconds: the UI polls ~9 times a second.
    fn cached_processes(pids: &[u32]) -> HashMap<u32, String> {
        static CACHE: Mutex<Option<(Instant, HashMap<u32, String>)>> = Mutex::new(None);
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, map)) = cache.as_ref() {
            if at.elapsed() < Duration::from_secs(3) && pids.iter().all(|p| map.contains_key(p)) {
                return map.clone();
            }
        }
        let map = running_processes_map();
        *cache = Some((Instant::now(), map.clone()));
        map
    }

    unsafe fn session_pids(enumerator: &IAudioSessionEnumerator) -> Vec<u32> {
        (0..enumerator.GetCount().unwrap_or(0))
            .filter_map(|i| enumerator.GetSession(i).ok())
            .filter_map(|c| c.cast::<IAudioSessionControl2>().ok())
            .filter_map(|c| c.GetProcessId().ok())
            .filter(|&pid| pid != 0)
            .collect()
    }

    unsafe fn pwstr_to_string_and_free(pwstr: PWSTR) -> String {
        if pwstr.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while *pwstr.0.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(pwstr.0, len);
        let s = String::from_utf16_lossy(slice);
        CoTaskMemFree(Some(pwstr.0 as *const _));
        s
    }

    pub fn running_processes_map() -> HashMap<u32, String> {
        let mut map = HashMap::new();
        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return map;
            };
            let mut entry = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let end = entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let exe = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                    if !exe.is_empty() {
                        map.insert(entry.th32ProcessID, exe);
                    }
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
        map
    }

    unsafe fn device_friendly_name(dev: &IMMDevice) -> String {
        if let Ok(store) = dev.OpenPropertyStore(STGM_READ) {
            if let Ok(val) = store.GetValue(&PKEY_Device_FriendlyName) {
                let s = val.to_string();
                if !s.trim().is_empty() {
                    return s;
                }
            }
        }
        "Salida principal".to_string()
    }

    unsafe fn resolve_render_device(target_name: Option<&str>) -> Result<(IMMDevice, String), String> {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("Error iniciando audio de Windows: {e}"))?;

        if let Some(raw) = target_name {
            let clean = raw.trim();
            if !clean.is_empty() && clean != "default" && clean != "none" {
                let needle = clean.to_lowercase();
                if let Ok(collection) =
                    enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
                {
                    let count = collection.GetCount().unwrap_or(0);
                    let mut partial_match: Option<(IMMDevice, String)> = None;
                    for i in 0..count {
                        if let Ok(dev) = collection.Item(i) {
                            let fname = device_friendly_name(&dev);
                            let fl = fname.to_lowercase();
                            if fl == needle {
                                return Ok((dev, fname));
                            }
                            if partial_match.is_none()
                                && (fl.contains(&needle) || needle.contains(&fl))
                            {
                                partial_match = Some((dev, fname));
                            }
                        }
                    }
                    if let Some(found) = partial_match {
                        return Ok(found);
                    }
                }
            }
        }

        let dev = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|e| format!("No se encontró dispositivo de salida activo: {e}"))?;
        let fname = device_friendly_name(&dev);
        Ok((dev, fname))
    }

    unsafe fn get_session_enumerator(dev: &IMMDevice) -> Result<IAudioSessionEnumerator, String> {
        let mgr: IAudioSessionManager2 = dev
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| format!("No se pudo abrir el mezclador del dispositivo: {e}"))?;
        mgr.GetSessionEnumerator()
            .map_err(|e| format!("No se pudieron listar las sesiones de audio: {e}"))
    }

    pub fn get_mixer_snapshot(device_name: Option<&str>) -> Result<MixerSnapshot, String> {
        unsafe {
            let _com = ComGuard::new();
            let (dev, resolved_name) = resolve_render_device(device_name)?;

            let (master_volume, master_muted) = match dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                Ok(ep) => (
                    ep.GetMasterVolumeLevelScalar().unwrap_or(1.0).clamp(0.0, 1.0),
                    ep.GetMute().map(|b| b.as_bool()).unwrap_or(false),
                ),
                Err(_) => (1.0, false),
            };

            let master_peak = dev
                .Activate::<IAudioMeterInformation>(CLSCTX_ALL, None)
                .and_then(|m| m.GetPeakValue())
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);

            let enumerator = get_session_enumerator(&dev)?;
            let procs = cached_processes(&session_pids(&enumerator));
            let count = enumerator.GetCount().unwrap_or(0);

            let mut grouped: BTreeMap<String, AppAudioSession> = BTreeMap::new();

            for i in 0..count {
                let Ok(ctrl) = enumerator.GetSession(i) else {
                    continue;
                };
                let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                let Ok(state) = ctrl2.GetState() else {
                    continue;
                };
                if state == AudioSessionStateExpired {
                    continue;
                }

                let is_system = is_system_session(&ctrl2);
                let pid = ctrl2.GetProcessId().unwrap_or(0);
                let exe_lower = if is_system || pid == 0 {
                    "system".to_string()
                } else {
                    procs
                        .get(&pid)
                        .cloned()
                        .unwrap_or_else(|| format!("pid-{pid}"))
                };

                // Skip KoraMic itself so user cannot accidentally mute own Bus A / Korabus monitor
                if exe_lower == "koramic.exe" {
                    continue;
                }

                let raw_display = ctrl2
                    .GetDisplayName()
                    .map(|p| pwstr_to_string_and_free(p))
                    .unwrap_or_default();

                let (display_name, category) = if is_system {
                    ("Sonidos del sistema".to_string(), "Sistema")
                } else {
                    friendly_name_and_category(&exe_lower, &raw_display)
                };

                let (vol, muted) = match ctrl.cast::<ISimpleAudioVolume>() {
                    Ok(sv) => (
                        sv.GetMasterVolume().unwrap_or(1.0).clamp(0.0, 1.0),
                        sv.GetMute().map(|b| b.as_bool()).unwrap_or(false),
                    ),
                    Err(_) => (1.0, false),
                };

                let peak = ctrl
                    .cast::<IAudioMeterInformation>()
                    .and_then(|m| m.GetPeakValue())
                    .unwrap_or(0.0)
                    .clamp(0.0, 1.0);

                let active = state == AudioSessionStateActive;
                let id = exe_lower.clone();

                grouped
                    .entry(id.clone())
                    .and_modify(|existing| {
                        existing.volume = existing.volume.max(vol);
                        existing.muted = existing.muted && muted;
                        existing.peak = existing.peak.max(peak);
                        existing.active = existing.active || active;
                    })
                    .or_insert(AppAudioSession {
                        id,
                        process_name: if is_system {
                            "Windows".to_string()
                        } else {
                            exe_lower
                        },
                        display_name,
                        category: category.to_string(),
                        volume: vol,
                        muted,
                        peak,
                        active,
                    });
            }

            let mut sessions: Vec<AppAudioSession> = grouped.into_values().collect();
            sessions.sort_by(|a, b| {
                let a_sys = a.id == "system";
                let b_sys = b.id == "system";
                a_sys
                    .cmp(&b_sys)
                    .then_with(|| b.active.cmp(&a.active))
                    .then_with(|| {
                        a.display_name
                            .to_lowercase()
                            .cmp(&b.display_name.to_lowercase())
                    })
            });

            Ok(MixerSnapshot {
                device_name: resolved_name,
                master_volume,
                master_muted,
                master_peak,
                sessions,
            })
        }
    }

    pub fn set_session_volume(
        device_name: Option<&str>,
        target_id: &str,
        volume: f32,
    ) -> Result<(), String> {
        let vol = volume.clamp(0.0, 1.0);
        let needle = target_id.trim().to_lowercase();
        unsafe {
            let _com = ComGuard::new();
            let (dev, _) = resolve_render_device(device_name)?;
            let enumerator = get_session_enumerator(&dev)?;
            let procs = cached_processes(&session_pids(&enumerator));
            let count = enumerator.GetCount().unwrap_or(0);
            for i in 0..count {
                let Ok(ctrl) = enumerator.GetSession(i) else { continue };
                let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
                let is_system = is_system_session(&ctrl2);
                let pid = ctrl2.GetProcessId().unwrap_or(0);
                let id = if is_system || pid == 0 {
                    "system".to_string()
                } else {
                    procs
                        .get(&pid)
                        .cloned()
                        .unwrap_or_else(|| format!("pid-{pid}"))
                };
                if id == needle {
                    if let Ok(sv) = ctrl.cast::<ISimpleAudioVolume>() {
                        let _ = sv.SetMasterVolume(vol, std::ptr::null());
                    }
                }
            }
        }
        Ok(())
    }

    pub fn set_session_mute(
        device_name: Option<&str>,
        target_id: &str,
        muted: bool,
    ) -> Result<(), String> {
        let needle = target_id.trim().to_lowercase();
        unsafe {
            let _com = ComGuard::new();
            let (dev, _) = resolve_render_device(device_name)?;
            let enumerator = get_session_enumerator(&dev)?;
            let procs = cached_processes(&session_pids(&enumerator));
            let count = enumerator.GetCount().unwrap_or(0);
            for i in 0..count {
                let Ok(ctrl) = enumerator.GetSession(i) else { continue };
                let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
                let is_system = is_system_session(&ctrl2);
                let pid = ctrl2.GetProcessId().unwrap_or(0);
                let id = if is_system || pid == 0 {
                    "system".to_string()
                } else {
                    procs
                        .get(&pid)
                        .cloned()
                        .unwrap_or_else(|| format!("pid-{pid}"))
                };
                if id == needle {
                    if let Ok(sv) = ctrl.cast::<ISimpleAudioVolume>() {
                        let _ = sv.SetMute(muted, std::ptr::null());
                    }
                }
            }
        }
        Ok(())
    }

    pub fn set_master_volume(
        device_name: Option<&str>,
        volume: Option<f32>,
        muted: Option<bool>,
    ) -> Result<(), String> {
        unsafe {
            let _com = ComGuard::new();
            let (dev, _) = resolve_render_device(device_name)?;
            let ep: IAudioEndpointVolume = dev
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("No se pudo controlar el volumen maestro: {e}"))?;
            if let Some(v) = volume {
                ep.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null())
                    .map_err(|e| format!("Error ajustando volumen maestro: {e}"))?;
            }
            if let Some(m) = muted {
                ep.SetMute(m, std::ptr::null())
                    .map_err(|e| format!("Error ajustando silencio maestro: {e}"))?;
            }
        }
        Ok(())
    }

    pub fn reset_all_sessions(device_name: Option<&str>) -> Result<MixerSnapshot, String> {
        unsafe {
            let _com = ComGuard::new();
            let (dev, _) = resolve_render_device(device_name)?;
            let enumerator = get_session_enumerator(&dev)?;
            let count = enumerator.GetCount().unwrap_or(0);
            for i in 0..count {
                let Ok(ctrl) = enumerator.GetSession(i) else { continue };
                if let Ok(sv) = ctrl.cast::<ISimpleAudioVolume>() {
                    let _ = sv.SetMasterVolume(1.0, std::ptr::null());
                    let _ = sv.SetMute(false, std::ptr::null());
                }
            }
        }
        get_mixer_snapshot(device_name)
    }
}

#[cfg(target_os = "windows")]
pub use win_impl::{
    get_mixer_snapshot, reset_all_sessions, running_processes_map, set_master_volume,
    set_session_mute, set_session_volume,
};

#[cfg(not(target_os = "windows"))]
pub fn running_processes_map() -> HashMap<u32, String> {
    HashMap::new()
}

#[cfg(not(target_os = "windows"))]
pub fn get_mixer_snapshot(_device_name: Option<&str>) -> Result<MixerSnapshot, String> {
    Err("El mezclador del sistema solo está disponible en Windows.".to_string())
}

#[cfg(not(target_os = "windows"))]
pub fn set_session_volume(
    _device_name: Option<&str>,
    _target_id: &str,
    _volume: f32,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn set_session_mute(
    _device_name: Option<&str>,
    _target_id: &str,
    _muted: bool,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn set_master_volume(
    _device_name: Option<&str>,
    _volume: Option<f32>,
    _muted: Option<bool>,
) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn reset_all_sessions(_device_name: Option<&str>) -> Result<MixerSnapshot, String> {
    get_mixer_snapshot(None)
}
