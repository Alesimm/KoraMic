<#
.SYNOPSIS
    Installs the single WHQL-signed KoraBus virtual port and renames it to KoraBus (Kora Mic).
#>
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell -Verb RunAs -ArgumentList "-NoExit -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit 0
}

$cableSetup = Join-Path $env:TEMP "KoraMic-KoraBus-Driver\VBCABLE_Setup_x64.exe"
if (-not (Test-Path $cableSetup)) {
    Write-Host "No se encontró el instalador en $cableSetup" -ForegroundColor Red
    exit 1
}

Write-Host "1. Abriendo instalador del puerto único: pulsa 'Install Driver' y cierra al terminar..." -ForegroundColor Cyan
Start-Process -FilePath $cableSetup -Wait

Write-Host "2. Renombrando puerto a 'KoraBus (Kora Mic)'..." -ForegroundColor Cyan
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
                }
            }
        }
    }
}

Restart-Service -Name Audiosrv -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
Write-Host "`n[LISTO] Puertos disponibles ahora:" -ForegroundColor Green
Get-PnpDevice -Class AudioEndpoint -Status OK | Where-Object { $_.FriendlyName -match 'Kora|HyperX|CABLE' } | Select-Object FriendlyName | Format-Table -AutoSize
