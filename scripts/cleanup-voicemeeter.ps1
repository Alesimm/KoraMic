<#
.SYNOPSIS
    Safe audit and migration helper to clean up Voicemeeter after testing KoraMic.
.DESCRIPTION
    Runs in -DryRun mode by default (read-only). Only performs changes when -Execute is explicitly passed.
#>
param(
    [switch]$Execute,
    [switch]$BackupOnly
)

$isDryRun = -not $Execute
Write-Host "=== KoraMic -> Asistente de Limpieza de Voicemeeter ===" -ForegroundColor Cyan
if ($isDryRun) {
    Write-Host "[MODO DRY-RUN] Solo lectura. No se modificará ni borrará nada." -ForegroundColor Yellow
}

$backupDir = Join-Path $env:USERPROFILE "Documents\KoraMic-Voicemeeter-Backup"
$vmDocs = Join-Path $env:USERPROFILE "Documents\Voicemeeter"
$startupLnk = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Startup\Voicemeeter (VB-Audio).LNK"
$roamingXml = Join-Path $env:APPDATA "VoiceMeeterDefault.xml"
$vmSetup = "C:\Program Files (x86)\VB\Voicemeeter\voicemeetersetup.exe"

Write-Host "`n1. Procesos activos:" -ForegroundColor White
$procs = Get-Process | Where-Object { $_.ProcessName -match 'voicemeeter|vbaudio' }
if ($procs) {
    $procs | Select-Object ProcessName, Id, @{N='RAM_MB';E={[math]::Round($_.WorkingSet64/1MB,1)}} | Format-Table -AutoSize
} else {
    Write-Host "   No hay procesos de Voicemeeter corriendo."
}

Write-Host "2. Arranque automático con Windows:" -ForegroundColor White
if (Test-Path $startupLnk) {
    Write-Host "   Encontrado: $startupLnk"
} else {
    Write-Host "   Sin acceso directo en Startup."
}

Write-Host "3. Configuraciones XML respaldables:" -ForegroundColor White
if (Test-Path $vmDocs) { Write-Host "   Carpeta: $vmDocs" }
if (Test-Path $roamingXml) { Write-Host "   Archivo: $roamingXml" }

Write-Host "4. Desinstalador oficial detectado:" -ForegroundColor White
if (Test-Path $vmSetup) {
    Write-Host "   $vmSetup"
} else {
    Write-Host "   No se encontró voicemeetersetup.exe en Program Files (x86)."
}

if ($isDryRun) {
    Write-Host "`nPara respaldar tus XML y ejecutar la desinstalación oficial:" -ForegroundColor Green
    Write-Host "   powershell -ExecutionPolicy Bypass -File scripts/cleanup-voicemeeter.ps1 -Execute" -ForegroundColor Gray
    Write-Host "Nota: Tras desinstalar el driver virtual VAIO de Voicemeeter, Windows pedirá reiniciar." -ForegroundColor Gray
    exit 0
}

# Backup settings first
New-Item -ItemType Directory -Force -Path $backupDir | Out-Null
if (Test-Path $vmDocs) {
    Copy-Item -Path "$vmDocs\*" -Destination $backupDir -Recurse -Force -ErrorAction SilentlyContinue
}
if (Test-Path $roamingXml) {
    Copy-Item -Path $roamingXml -Destination $backupDir -Force -ErrorAction SilentlyContinue
}
Write-Host "Respaldo guardado en: $backupDir" -ForegroundColor Green

if ($BackupOnly) {
    exit 0
}

# Stop Voicemeeter processes & remove startup shortcut
Get-Process | Where-Object { $_.ProcessName -match 'voicemeeter' } | Stop-Process -Force -ErrorAction SilentlyContinue
if (Test-Path $startupLnk) {
    Remove-Item $startupLnk -Force -ErrorAction SilentlyContinue
    Write-Host "Eliminado del arranque automático de Windows." -ForegroundColor Green
}

if (Test-Path $vmSetup) {
    Write-Host "Lanzando el desinstalador oficial de Voicemeeter (sigue las instrucciones en pantalla y reinicia al finalizar)..." -ForegroundColor Cyan
    Start-Process -FilePath $vmSetup -Verb RunAs
} else {
    Write-Host "Abre 'Configuración -> Aplicaciones instaladas' en Windows para desinstalar Voicemeeter." -ForegroundColor Yellow
}
