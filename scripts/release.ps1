# **************************************************************************** #
#                                                                              #
#   File:    scripts/release.ps1                                               #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2027/01/01                                                        #
#   Project: control-panel                                                     #
#   Purpose: raises the version, commits, tags and pushes; the tag starts the  #
#            release workflow                                                  #
#                                                                              #
# **************************************************************************** #

# scripts\release.ps1            1.0.1 -> 1.0.2
# scripts\release.ps1 minor      1.0.1 -> 1.1.0
# scripts\release.ps1 major      1.0.1 -> 2.0.0
# scripts\release.ps1 1.0.1      exactly this version
param([string]$Bump = 'patch')
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

function Run($exe, [string[]]$rest) {
    & $exe $rest
    if ($LASTEXITCODE -ne 0) { throw "$exe $($rest -join ' ') failed" }
}

if (git status --porcelain --untracked-files=no) { throw 'Commit or discard your changes first.' }
if ((git branch --show-current) -ne 'main') { throw 'Switch to the main branch first.' }
Run git @('pull', '--ff-only')

$file = Join-Path (Get-Location).Path 'Cargo.toml'
$text = [IO.File]::ReadAllText($file)
$rx = [regex]'(?m)^version = "(\d+)\.(\d+)\.(\d+)"'
$m = $rx.Match($text)
if (-not $m.Success) { throw 'No version found in Cargo.toml' }
$a, $b, $c = 1..3 | ForEach-Object { [int]$m.Groups[$_].Value }
$new = switch -Regex ($Bump) {
    '^patch$' { "$a.$b.$($c + 1)"; break }
    '^minor$' { "$a.$($b + 1).0"; break }
    '^major$' { "$($a + 1).0.0"; break }
    '^\d+\.\d+\.\d+$' { $Bump; break }
    default { throw 'Use patch, minor, major or a version such as 1.0.1' }
}
if (git tag --list "v$new") { throw "Tag v$new already exists." }
if (git ls-remote --tags origin "refs/tags/v$new") { throw "Tag v$new already exists on GitHub." }

if ($new -ne "$a.$b.$c") {
    [IO.File]::WriteAllText($file, $rx.Replace($text, "version = `"$new`"", 1))
    Run cargo @('update', '--workspace')
    Run git @('add', 'Cargo.toml', 'Cargo.lock')
    Run git @('commit', '-m', "Release v$new")
}
Run git @('tag', "v$new")
Run git @('push', 'origin', 'main', "v$new")
Write-Host "v$new pushed: https://github.com/onurdrsn/control-panel/actions" -ForegroundColor Green