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
    pub sha256: Option<String>,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
struct PsReleasePayload {
    tag: String,
    html_url: String,
    download_url: Option<String>,
    digest: Option<String>,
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
           digest = if ($zipAsset) {{ [string]$zipAsset.digest }} else {{ $null }}; \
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
        sha256: parsed.digest.as_deref().and_then(parse_sha256),
        notes: parsed.body.unwrap_or_default(),
    })
}

const DOWNLOAD_PREFIX: &str = "https://github.com/Alesimm/KoraMic/releases/download/";
const RELEASE_PREFIX: &str = "https://github.com/Alesimm/KoraMic/";

/// Only this project's GitHub URLs, without characters that PowerShell or cmd would interpret.
fn is_trusted_url(url: &str, prefix: &str) -> bool {
    url.starts_with(prefix)
        && url
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._~:/+%".contains(c))
}

/// Accepts GitHub's `sha256:<hex>` digest (or bare hex) and returns the hex part.
fn parse_sha256(raw: &str) -> Option<String> {
    let hex = raw.trim().trim_start_matches("sha256:");
    (hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_uppercase())
}

/// Download, then delete the file and fail when its SHA-256 is not the published one.
fn download_script(url: &str, zip: &str, sha256: &str) -> String {
    let (url, zip) = (url.replace('\'', "''"), zip.replace('\'', "''"));
    format!(
        "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         Invoke-WebRequest -Uri '{url}' -OutFile '{zip}' -UseBasicParsing -TimeoutSec 60; \
         if ((Get-FileHash -LiteralPath '{zip}' -Algorithm SHA256).Hash -ne '{sha256}') {{ \
           Remove-Item -LiteralPath '{zip}' -Force; exit 3 }}"
    )
}

/// Swap-and-relaunch script. `-LiteralPath` keeps folders with `[ ]` working.
fn apply_script(zip: &str, extracted: &str, target: &str, exe: &str, temp: &str) -> String {
    let q = |v: &str| v.replace('\'', "''");
    let (zip, extracted, target, exe, temp) = (q(zip), q(extracted), q(target), q(exe), q(temp));
    // The BOM makes Windows PowerShell 5.1 read accented user names correctly
    format!(
        "\u{feff}Start-Sleep -Milliseconds 1200\n\
         Stop-Process -Name KoraMic -Force -ErrorAction SilentlyContinue\n\
         Start-Sleep -Milliseconds 600\n\
         Expand-Archive -LiteralPath '{zip}' -DestinationPath '{extracted}' -Force\n\
         Get-ChildItem -LiteralPath '{extracted}' -Force | Copy-Item -Destination '{target}' -Recurse -Force\n\
         Start-Process -FilePath '{target}\\{exe}' -WorkingDirectory '{target}'\n\
         Remove-Item -LiteralPath '{temp}' -Recurse -Force -ErrorAction SilentlyContinue\n"
    )
}

/// Downloads the portable ZIP release, spawns a detached updater that replaces the current
/// executable after exit, and relaunches the updated KoraMic.exe automatically.
pub fn spawn_self_update(download_url: &str, sha256: &str) -> Result<(), String> {
    if !is_trusted_url(download_url, DOWNLOAD_PREFIX) {
        return Err("La dirección de descarga no es la oficial de Kora Mic".to_string());
    }
    let sha256 = parse_sha256(sha256)
        .ok_or_else(|| "La actualización no incluye una huella de verificación válida".to_string())?;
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
    let dl_script = download_script(download_url, &zip_path.display().to_string(), &sha256);
    let mut dl_cmd = Command::new("powershell");
    dl_cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &dl_script]);
    #[cfg(target_os = "windows")]
    dl_cmd.creation_flags(CREATE_NO_WINDOW);

    let dl_out = dl_cmd
        .output()
        .map_err(|e| format!("Error descargando actualización: {e}"))?;
    if dl_out.status.code() == Some(3) {
        return Err("La descarga no coincide con la publicada y se ha descartado".to_string());
    }
    if !dl_out.status.success() || !zip_path.exists() {
        return Err("No se pudo descargar el paquete de actualización".to_string());
    }

    // Step 2: Write detached swap-and-relaunch script
    let apply_ps = apply_script(
        &zip_path.display().to_string(),
        &extract_dir.display().to_string(),
        &target_dir.display().to_string(),
        exe_name,
        &temp_dir.display().to_string(),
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
    if !is_trusted_url(url, RELEASE_PREFIX) {
        return Err("La dirección no es la oficial de Kora Mic".to_string());
    }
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

    #[test]
    fn only_official_urls_are_trusted() {
        let ok = "https://github.com/Alesimm/KoraMic/releases/download/v1.1.0/KoraMic-v1.1.0.zip";
        assert!(is_trusted_url(ok, DOWNLOAD_PREFIX));
        assert!(!is_trusted_url("https://example.com/KoraMic.zip", DOWNLOAD_PREFIX));
        assert!(!is_trusted_url(&format!("{ok}&calc"), DOWNLOAD_PREFIX));
        assert!(!is_trusted_url(&format!("{ok}';calc"), DOWNLOAD_PREFIX));
    }

    #[test]
    fn digest_is_validated() {
        let hex = "a".repeat(64);
        assert_eq!(parse_sha256(&format!("sha256:{hex}")), Some("A".repeat(64)));
        assert_eq!(parse_sha256("sha256:abc"), None);
        assert_eq!(parse_sha256(&format!("{}'", "a".repeat(63))), None);
        assert_eq!(parse_sha256(""), None);
    }

    /// Runs the real script against a local file: right hash passes, wrong hash is discarded.
    #[cfg(target_os = "windows")]
    #[test]
    fn tampered_download_is_rejected() {
        let dir = std::env::temp_dir().join(format!("koramic-hash-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (src, dst) = (dir.join("src.zip"), dir.join("dst.zip"));
        std::fs::write(&src, "abc").unwrap();
        let url = format!("file:///{}", src.display().to_string().replace('\\', "/"));
        let run = |hash: &str| {
            let script = download_script(&url, &dst.display().to_string(), hash);
            let out = Command::new("powershell").args(["-NoProfile", "-Command", &script]).output();
            out.unwrap().status.code()
        };
        let good = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";
        assert_eq!(run(good), Some(0));
        assert!(dst.exists());
        assert_eq!(run(&"0".repeat(64)), Some(3));
        assert!(!dst.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn apply_script_escapes_paths() {
        let script = apply_script("z", "e", r"C:\O'Brien [x]", "KoraMic.exe", "t");
        assert!(script.starts_with('\u{feff}'));
        assert!(script.contains(r"'C:\O''Brien [x]\KoraMic.exe'"));
    }
}
