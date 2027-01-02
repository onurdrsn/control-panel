# **************************************************************************** #
#                                                                              #
#   File:    packaging/windows/msix.ps1                                        #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/27                                                        #
#   Project: control-panel                                                     #
#   Purpose: builds the unsigned .msix uploaded to the Microsoft Store (the    #
#            Store signs it)                                                   #
#                                                                              #
# **************************************************************************** #

# packaging\windows\msix.ps1 -Version 1.0.0 -Bin target\store\release -Out store
# Identity values come from Partner Center > Product identity, through MSIX_* environment variables.
param(
    [Parameter(Mandatory)][string]$Version,
    [string]$Bin = 'target\store\release',
    [string]$Out = 'store'
)
$ErrorActionPreference = 'Stop'

function Value($v, $default) { if ($v) { $v } else { $default } }

if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)') { throw "Sürüm X.Y.Z biçiminde olmalı: $Version" }
if ([int]$Matches[1] -eq 0) { throw 'Store sürüm numarası 0 ile başlayamaz' }
$values = @{
    VERSION        = "$($Matches[1]).$($Matches[2]).$($Matches[3]).0" # the Store reserves the 4th part
    NAME           = Value $env:MSIX_NAME 'onurdrsn.SecurityManager'
    PUBLISHER      = Value $env:MSIX_PUBLISHER 'CN=onurdrsn'
    PUBLISHER_NAME = Value $env:MSIX_PUBLISHER_NAME 'onurdrsn'
    DISPLAY_NAME   = Value $env:MSIX_DISPLAY_NAME 'Security Manager'
}
if (-not ($env:MSIX_NAME -and $env:MSIX_PUBLISHER -and $env:MSIX_PUBLISHER_NAME)) {
    Write-Warning 'MSIX_* değerleri eksik: paket yalnızca deneme içindir, Partner Center kabul etmez.'
}

$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $makeappx) { throw 'makeappx.exe bulunamadı: Windows SDK kurun' }

$stage = Join-Path ([IO.Path]::GetTempPath()) "security-manager-msix-$PID"
New-Item -ItemType Directory -Force $stage, $Out | Out-Null
try {
    Copy-Item (Join-Path $Bin 'control-panel.exe'), (Join-Path $Bin 'control-panel-helper.exe') $stage
    Copy-Item -Recurse (Join-Path $PSScriptRoot 'msix\Assets') $stage
    $xml = Get-Content -Raw -Encoding utf8 (Join-Path $PSScriptRoot 'msix\AppxManifest.xml')
    foreach ($k in $values.Keys) {
        $xml = $xml.Replace("@$k@", [Security.SecurityElement]::Escape($values[$k]))
    }
    [IO.File]::WriteAllText((Join-Path $stage 'AppxManifest.xml'), $xml)
    $msix = Join-Path $Out "SecurityManager-$Version-windows-x64-store.msix"
    & $makeappx.FullName pack /o /d $stage /p $msix
    if ($LASTEXITCODE -ne 0) { throw "makeappx hata verdi: $LASTEXITCODE" }
    Get-Item $msix
}
finally { Remove-Item -Recurse -Force $stage }
