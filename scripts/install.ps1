# **************************************************************************** #
#                                                                              #
#   File:    scripts/install.ps1                                               #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/27                                                        #
#   Project: control-panel                                                     #
#   Purpose: Windows installer — build, copy to ~/.local/bin, Start Menu       #
#            shortcut, fonts, then clean                                       #
#                                                                              #
# **************************************************************************** #

#Requires -Version 5.1
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
$BinDir = Join-Path $HOME '.local\bin'
$Programs = [Environment]::GetFolderPath('Programs')
$FontDir = Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\Fonts'

function Say($m) { Write-Host "» $m" -ForegroundColor Cyan }
function Ok($m) { Write-Host "✓ $m" -ForegroundColor Green }

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'cargo bulunamadı — https://rustup.rs' }

Say 'Derleniyor (release)…'
Push-Location $Root
try { cargo build --release --locked -p cp-gui -p cp-helper; if ($LASTEXITCODE) { throw 'derleme başarısız' } }
finally { Pop-Location }

New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
foreach ($exe in 'control-panel.exe', 'control-panel-helper.exe') {
    Copy-Item -Force (Join-Path $Root "target\release\$exe") (Join-Path $BinDir $exe)
}
Ok "uygulama: $BinDir\control-panel.exe"

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($userPath -split ';') -notcontains $BinDir) {
    [Environment]::SetEnvironmentVariable('Path', "$userPath;$BinDir", 'User')
    Ok "$BinDir kullanıcı PATH'ine eklendi"
}

$shell = New-Object -ComObject WScript.Shell
Remove-Item -ErrorAction SilentlyContinue (Join-Path $Programs 'Control Panel (Security).lnk')
$lnk = $shell.CreateShortcut((Join-Path $Programs 'Security Manager.lnk'))
$lnk.TargetPath = Join-Path $BinDir 'control-panel.exe'
$lnk.WorkingDirectory = $BinDir
$lnk.Description = 'System security monitoring and management'
$lnk.Save()
Ok 'Başlat menüsü kısayolu oluşturuldu'

New-Item -ItemType Directory -Force -Path $FontDir | Out-Null
$reg = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts'
Get-ChildItem (Join-Path $Root 'assets\fonts\*.ttf') | ForEach-Object {
    $dest = Join-Path $FontDir $_.Name
    Copy-Item -Force $_.FullName $dest
    New-ItemProperty -Path $reg -Name "$($_.BaseName) (TrueType)" -Value $dest -PropertyType String -Force | Out-Null
}
Ok 'yazı tipleri kullanıcı için kuruldu'

if ($env:KEEP_BUILD -ne '1') {
    Say 'Derleme çıktıları temizleniyor…'
    Push-Location $Root; try { cargo clean } finally { Pop-Location }
}
Ok 'Kurulum bitti — Başlat menüsünden "Security Manager"'
