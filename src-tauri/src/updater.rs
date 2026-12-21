//! Lightweight GitHub Releases update checker and self-updater for Windows.

use serde::{Deserialize, Serialize};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const REPO_RELEASES_API: &str = "https://api.github.com/repos/Alesimm/KoraMic/releases?per_page=10";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub download_url: Option<String>,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
struct PsReleasePayload {
    tag: String,
    html_url: String,
    download_url: Option<String>,
    body: Option<String>,
}

fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let core = trimmed.split('-').next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

pub fn check_github_release(current_version: &str) -> Result<UpdateCheckResult, String> {
    let ps_script = format!(
        "$ProgressPreference = 'SilentlyContinue'; \
         [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         $OutputEncoding = [System.Text.Encoding]::UTF8; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         $headers = @{{ 'User-Agent' = 'KoraMic-Updater/{current_version}'; 'Accept' = 'application/vnd.github+json' }}; \
         $rels = Invoke-RestMethod -Uri '{REPO_RELEASES_API}' -Headers $headers -TimeoutSec 12; \
         $list = if ($rels -is [array]) {{ $rels }} else {{ @($rels) }}; \
         $rel = $list | Where-Object {{ -not $_.draft -and -not $_.prerelease }} | Select-Object -First 1; \
         if (-not $rel) {{ $rel = $list | Where-Object {{ -not $_.draft }} | Select-Object -First 1 }}; \
         if (-not $rel) {{ throw 'No hay versiones publicadas' }}; \
         $zipAsset = $rel.assets | Where-Object {{ $_.name -like '*.zip' }} | Select-Object -First 1; \
         $obj = [PSCustomObject]@{{ \
           tag = [string]$rel.tag_name; \
           html_url = [string]$rel.html_url; \
           download_url = if ($zipAsset) {{ [string]$zipAsset.browser_download_url }} else {{ $null }}; \
           body = [string]$rel.body \
         }}; \
         $obj | ConvertTo-Json -Compress"
    );

    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("No se pudo consultar actualizaciones: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Sin conexión con GitHub".to_string()
        } else {
            format!("Error consultando GitHub: {err}")
        });
    }

    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let parsed: PsReleasePayload = serde_json::from_str(&stdout)
        .map_err(|e| format!("Respuesta inválida del servidor: {e}"))?;

    let latest_clean = parsed.tag.trim().trim_start_matches('v').to_string();
    let update_available = is_newer_version(&latest_clean, current_version);

    Ok(UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: latest_clean,
        update_available,
        release_url: parsed.html_url,
        download_url: parsed.download_url,
        notes: parsed.body.unwrap_or_default(),
    })
}

/// Downloads the portable ZIP release, spawns a detached updater that replaces the current
/// executable after exit, and relaunches the updated KoraMic.exe automatically.
pub fn spawn_self_update(download_url: &str) -> Result<(), String> {
    let exe_path = std::env::current_exe()
        .map_err(|e| format!("No se pudo ubicar el ejecutable actual: {e}"))?;
    let target_dir = exe_path
        .parent()
        .ok_or_else(|| "No se pudo resolver la carpeta de instalación".to_string())?;
    let exe_name = exe_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("KoraMic.exe");

    let temp_dir = std::env::temp_dir().join("KoraMic-Update");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("No se pudo crear carpeta temporal: {e}"))?;

    let zip_path = temp_dir.join("update.zip");
    let extract_dir = temp_dir.join("extracted");
    let script_path = temp_dir.join("apply-update.ps1");

    // Step 1: Download ZIP synchronously while UI shows progress
    let dl_script = format!(
        "$ProgressPreference = 'SilentlyContinue'; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing -TimeoutSec 60",
        download_url.replace('\'', "''"),
        zip_path.display().to_string().replace('\'', "''")
    );
    let mut dl_cmd = Command::new("powershell");
    dl_cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &dl_script]);
    #[cfg(target_os = "windows")]
    dl_cmd.creation_flags(CREATE_NO_WINDOW);

    let dl_out = dl_cmd
        .output()
        .map_err(|e| format!("Error descargando actualización: {e}"))?;
    if !dl_out.status.success() || !zip_path.exists() {
        return Err("No se pudo descargar el paquete de actualización".to_string());
    }

    // Step 2: Write detached swap-and-relaunch script
    let apply_ps = format!(
        "Start-Sleep -Milliseconds 1200\n\
         Stop-Process -Name KoraMic -Force -ErrorAction SilentlyContinue\n\
         Start-Sleep -Milliseconds 600\n\
         Expand-Archive -Path '{}' -DestinationPath '{}' -Force\n\
         Copy-Item -Path '{}\\*' -Destination '{}' -Recurse -Force\n\
         Start-Process -FilePath '{}\\{}' -WorkingDirectory '{}'\n\
         Remove-Item -Path '{}' -Recurse -Force -ErrorAction SilentlyContinue\n",
        zip_path.display().to_string().replace('\'', "''"),
        extract_dir.display().to_string().replace('\'', "''"),
        extract_dir.display().to_string().replace('\'', "''"),
        target_dir.display().to_string().replace('\'', "''"),
        target_dir.display().to_string().replace('\'', "''"),
        exe_name.replace('\'', "''"),
        target_dir.display().to_string().replace('\'', "''"),
        temp_dir.display().to_string().replace('\'', "''"),
    );

    std::fs::write(&script_path, apply_ps)
        .map_err(|e| format!("No se pudo preparar el actualizador: {e}"))?;

    let mut runner = Command::new("powershell");
    runner.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-File",
        &script_path.display().to_string(),
    ]);
    #[cfg(target_os = "windows")]
    runner.creation_flags(CREATE_NO_WINDOW);

    runner
        .spawn()
        .map_err(|e| format!("No se pudo iniciar el actualizador: {e}"))?;

    Ok(())
}

pub fn open_url(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("v0.5.1", "0.5.0"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(is_newer_version("v0.6.0-beta", "0.5.0"));
        assert!(!is_newer_version("v0.5.0", "0.5.0"));
        assert!(!is_newer_version("v0.4.9", "0.5.0"));
    }
}
