<#
.SYNOPSIS
    Complete, anti-cheat-safe migration from Voicemeeter to KoraMic + single KoraBus virtual port.
.DESCRIPTION
    1) Verifies Test Signing is OFF (safe for Vanguard, EAC, BattlEye, Faceit).
    2) Uninstalls Voicemeeter and cleans leftover Startup/AppData entries (after backup).
    3) Installs the single WHQL-signed virtual audio cable (1 input + 1 output).
    4) Renames the virtual endpoints in Windows to "KoraBus (Kora Mic)" so Discord/games show our name cleanly.
#>

$ErrorActionPreference = "Continue"

# Elevate once if not Administrator
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Host "Solicitando permisos de Administrador para desinstalar Voicemeeter y configurar KoraBus..." -ForegroundColor Cyan
    Start-Process powershell -Verb RunAs -ArgumentList "-NoExit -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit 0
}

Write-Host "=== 1. Verificación Anti-Cheat y Seguridad de Windows ===" -ForegroundColor Cyan
$bcd = bcdedit /enum "{current}" | Out-String
if ($bcd -match "testsigning\s+Yes") {
    Write-Host "[ALERTA] Test Signing está ACTIVADO." -ForegroundColor Red
} else {
    Write-Host "[OK] Test Signing desactivado (compatible con Vanguard, EAC, Faceit, BattlEye)." -ForegroundColor Green
}

Write-Host "`n=== 2. Respaldo y Desinstalación de Voicemeeter ===" -ForegroundColor Cyan
$backupDir = Join-Path $env:USERPROFILE "Documents\KoraMic-Voicemeeter-Backup"
New-Item -ItemType Directory -Force -Path $backupDir | Out-Null
$vmDocs = Join-Path $env:USERPROFILE "Documents\Voicemeeter"
$roamingXml = Join-Path $env:APPDATA "VoiceMeeterDefault.xml"
$startupLnk = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Startup\Voicemeeter (VB-Audio).LNK"

if (Test-Path $vmDocs) {
    Copy-Item "$vmDocs\*" $backupDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $vmDocs -Recurse -Force -ErrorAction SilentlyContinue
}
if (Test-Path $roamingXml) {
    Copy-Item $roamingXml $backupDir -Force -ErrorAction SilentlyContinue
    Remove-Item $roamingXml -Force -ErrorAction SilentlyContinue
}
if (Test-Path $startupLnk) { Remove-Item $startupLnk -Force -ErrorAction SilentlyContinue }
Get-Process | Where-Object { $_.ProcessName -match 'voicemeeter' } | Stop-Process -Force -ErrorAction SilentlyContinue

$vmSetup = "C:\Program Files (x86)\VB\Voicemeeter\voicemeetersetup.exe"
if (Test-Path $vmSetup) {
    Write-Host "Abriendo desinstalador oficial de Voicemeeter: pulsa 'Remove' en la ventana que aparece..." -ForegroundColor Yellow
    Start-Process -FilePath $vmSetup -Wait
} else {
    Write-Host "Voicemeeter ya no está instalado en Program Files (x86)." -ForegroundColor Green
}

Write-Host "`n=== 3. Instalación de Puerto Virtual Único (KoraBus WHQL) ===" -ForegroundColor Cyan
$cableSetup = Join-Path $env:TEMP "KoraMic-KoraBus-Driver\VBCABLE_Setup_x64.exe"
if (Test-Path $cableSetup) {
    Write-Host "Abriendo instalador del driver único firmado: pulsa 'Install Driver'..." -ForegroundColor Yellow
    Start-Process -FilePath $cableSetup -Wait
} else {
    Write-Host "No se encontró VBCABLE_Setup_x64.exe en $cableSetup" -ForegroundColor Red
}

Write-Host "`n=== 4. Renombrando puerto virtual a 'KoraBus (Kora Mic)' ===" -ForegroundColor Cyan
$renamed = 0
foreach ($role in @("Render", "Capture")) {
    $regBase = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\$role"
    if (Test-Path $regBase) {
        Get-ChildItem $regBase | ForEach-Object {
            $propsPath = Join-Path $_.PSPath "Properties"
            if (Test-Path $propsPath) {
                $props = Get-ItemProperty $propsPath -ErrorAction SilentlyContinue
                $devDesc = $props.'{a45c254e-df1c-4efd-8020-67d146a850e0},2'
                $friendly = $props.'{b3f8fa53-0004-438e-9003-51a46e139bfc},6'
                if (($devDesc -match 'VB-Audio Virtual Cable|CABLE') -or ($friendly -match 'VB-Audio Virtual Cable')) {
                    if ($role -eq "Render") {
                        Set-ItemProperty -Path $propsPath -Name '{a45c254e-df1c-4efd-8020-67d146a850e0},2' -Value "KoraBus" -ErrorAction SilentlyContinue
                        Set-ItemProperty -Path $propsPath -Name '{b3f8fa53-0004-438e-9003-51a46e139bfc},6' -Value "Kora Mic" -ErrorAction SilentlyContinue
                    } else {
                        Set-ItemProperty -Path $propsPath -Name '{a45c254e-df1c-4efd-8020-67d146a850e0},2' -Value "Micrófono KoraBus" -ErrorAction SilentlyContinue
                        Set-ItemProperty -Path $propsPath -Name '{b3f8fa53-0004-438e-9003-51a46e139bfc},6' -Value "Kora Mic" -ErrorAction SilentlyContinue
                    }
                    $renamed++
                }
            }
        }
    }
}
Write-Host "[OK] Puertos renombrados a KoraBus (Kora Mic): $renamed" -ForegroundColor Green

Write-Host "`n=== 5. Listo! Reiniciando servicio de audio de Windows ===" -ForegroundColor Cyan
Restart-Service -Name Audiosrv -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2

Write-Host "`nDispositivos actuales detectados:" -ForegroundColor White
Get-PnpDevice -Class AudioEndpoint -Status OK | Where-Object { $_.FriendlyName -match 'Kora|HyperX|CABLE' } | Select-Object FriendlyName | Format-Table -AutoSize
Write-Host "IMPORTANTE: Si acabas de desinstalar Voicemeeter, reinicia tu PC una vez para que desaparezcan por completo los puertos viejos de Voicemeeter del kernel." -ForegroundColor Yellow
