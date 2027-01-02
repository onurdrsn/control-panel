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

# packaging\windows\msix.ps1 -Version 1.0.0 -Bin target\store\release -Out dist
# Identity values come from Partner Center > Product identity, through MSIX_* environment variables.
param(
    [Parameter(Mandatory)][string]$Version,
    [string]$Bin = 'target\store\release',
    [string]$Out = 'dist'
)
$ErrorActionPreference = 'Stop'

if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)') { throw "Sürüm X.Y.Z biçiminde olmalı: $Version" }
if ([int]$Matches[1] -eq 0) { throw 'Store sürüm numarası 0 ile başlayamaz' }
$values = @{
    VERSION        = "$($Matches[1]).$($Matches[2]).$($Matches[3]).0" # the Store reserves the 4th part
    NAME           = $env:MSIX_NAME
    PUBLISHER      = $env:MSIX_PUBLISHER
    PUBLISHER_NAME = $env:MSIX_PUBLISHER_NAME
    DISPLAY_NAME   = 'Security Manager'
}
foreach ($k in @($values.Keys)) { if (-not $values[$k]) { throw "MSIX_$k ortam değişkeni eksik" } }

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
    $msix = Join-Path $Out "SecurityManager-$Version-windows-x64.msix"
    & $makeappx.FullName pack /o /d $stage /p $msix
    if ($LASTEXITCODE -ne 0) { throw "makeappx hata verdi: $LASTEXITCODE" }
    Get-Item $msix
}
finally { Remove-Item -Recurse -Force $stage }
