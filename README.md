<div align="center">

<img src="assets/icons/png/128.png" width="96" alt="Security Manager icon">

# Security Manager

**Who did what on this computer? Is anyone attacking it? Fix it from one window.**

A fast, native desktop app written in Rust that monitors the security of your machine and lets you manage it:
services, firewall, sudo rules, accounts, startup apps, scheduled jobs and Docker.

[![ci](https://github.com/onurdrsn/control-panel/actions/workflows/ci.yml/badge.svg)](https://github.com/onurdrsn/control-panel/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/onurdrsn/control-panel?label=download)](https://github.com/onurdrsn/control-panel/releases/latest)
![platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-blue)
![rust](https://img.shields.io/badge/rust-1.95%2B-orange)

**English** · [Türkçe](README.tr.md)

<img src="docs/screenshots/overview.png" width="900" alt="Overview: security score, urgent findings and protection layers">

</div>

> The interface is in **Turkish**. The screenshots below were taken with sample data.

---

## Contents

* [Why](#why)
* [Screenshots](#screenshots)
* [Download](#download)
* [Features](#features)
* [How it stays safe](#how-it-stays-safe)
* [Platform support](#platform-support)
* [Install from source](#install-from-source)
* [Usage](#usage)
* [Development](#development)
* [Project layout](#project-layout)

## Why

Linux already records almost everything: `journald`, `auditd`, `sudo` logs, `last`, firewalld, AIDE, etckeeper…
but the answers are spread across a dozen tools and log formats. Security Manager collects them in one place,
**explains them in plain language**, ranks what needs attention, and gives every finding a button that fixes it.

* **One score, ranked findings.** Critical items come first; anything you have checked can be marked
  *seen* and stops lowering the score.
* **Explained, not dumped.** A blocked packet is shown as *"a device on your LAN broadcast to UDP 15600;
  harmless discovery, rejected by the `public` zone"*, not as a raw kernel line.
* **Manage, not just watch.** Start/stop services, close a port, add a sudo rule, lock an account,
  install fail2ban: each with confirmation, validation and automatic rollback.
* **Fast and light.** Native Rust + egui. The window opens instantly; data is collected in the background.

## Screenshots

<table>
<tr>
<td width="50%"><img src="docs/screenshots/threats.png" alt="Threat analysis with a blocked packet explained"><br>
<b>Threat analysis</b>: brute force, SSH, SYN flood, port scans, suspicious processes. Each kernel event is
explained: where it came from, what it tried, why it was blocked.</td>
<td width="50%"><img src="docs/screenshots/map.png" alt="Map of a remote address"><br>
<b>Location</b>: every remote address shows country, city and network; click it for a map.</td>
</tr>
<tr>
<td><img src="docs/screenshots/services.png" alt="Service list"><br>
<b>Services</b>: every systemd unit (system and user) with start / stop / restart and on-boot switches.</td>
<td><img src="docs/screenshots/service-detail.png" alt="Service detail window"><br>
<b>Service detail</b>: properties, unit file, journal, and a plain explanation when a unit has failed.</td>
</tr>
<tr>
<td><img src="docs/screenshots/startup.png" alt="Startup apps"><br>
<b>Startup apps</b>: XDG autostart, Windows Run keys, macOS LaunchAgents: add, edit, remove, toggle.</td>
<td><img src="docs/screenshots/schedule.png" alt="New scheduled job"><br>
<b>Scheduled jobs</b>: cron, at and systemd timers, with presets and a human-readable schedule.</td>
</tr>
</table>

## Download

Pre-built packages are attached to every [release](https://github.com/onurdrsn/control-panel/releases/latest):

| System | File | Install |
| --- | --- | --- |
| **Windows 10 / 11** | `SecurityManager-<v>-windows-x64-setup.exe` | run the installer (or use `-portable.zip`) |
| **Debian, Ubuntu, Mint, Pop!_OS** | `security-manager_<v>_amd64.deb` | `sudo apt install ./security-manager_<v>_amd64.deb` |
| **Fedora, RHEL, Alma, Rocky** | `security-manager-<v>-1.x86_64.rpm` | `sudo dnf install ./security-manager-<v>-1.x86_64.rpm` |
| **openSUSE** | `security-manager-<v>-1.x86_64.rpm` | `sudo zypper install ./security-manager-<v>-1.x86_64.rpm` |
| **Arch, Manjaro, any other distro** | `SecurityManager-<v>-x86_64.AppImage` | `chmod +x` and run (or use `linux-x86_64.tar.gz`) |
| **macOS 11+** (Apple Silicon + Intel) | `SecurityManager-<v>-macos-universal.dmg` | drag to *Applications*; first start: right-click → *Open* |
| Source code | `control-panel-<v>-source.zip` / `.tar.gz` | see [Install from source](#install-from-source) |

`SHA256SUMS.txt` lists the checksum of every file. The AppImage carries the privileged helper inside and offers to
install it on first start (one password prompt). The macOS build is not notarised, hence the right-click → *Open*.

## Features

### Monitor: *who did what*

| Page | What it shows |
| --- | --- |
| **Overview** | Security score, urgent findings (acknowledge with one click), protection layers (firewall, AppArmor/SELinux, audit, AIDE, sudo, Secure Boot, disk encryption, SYN cookies, fail2ban), activity chart |
| **Threat analysis** | Brute-force sources, SSH attacks, SYN flood / DDoS indicators, port scans (a source hitting many ports) vs. harmless LAN broadcasts, suspicious processes (deleted binaries, temp dirs), kernel events, AppArmor/SELinux denials, promiscuous interfaces |
| **Live network** | 2-second sampler without privileges: TCP states, traffic, CPU/RAM, remote peers with **the program behind each connection** (PID, user, path, open folder), per-interface throughput |
| **sudo commands** | Every privileged command, **separate** from ordinary terminal commands; refused attempts highlighted |
| **Terminal commands** | Commands typed in terminals (auditd), filterable by user, folder, root only, failures |
| **Sessions & logins** | Open sessions, login history, failed authentication with source location |
| **File changes** | Watched files (sudoers, SSH, PAM, cron, systemd…), changes made by the app itself marked as *yours*, `/etc` history (etckeeper), **AIDE integrity** with details, *ignore this path* and *accept as new baseline* |
| **Packages** | Installed / removed / upgraded packages and the package-manager commands that did it |

### Manage

| Page | What you can do |
| --- | --- |
| **Services** | Start, stop, restart, enable/disable (also *now and at boot*), reset a failed unit, create a service, edit an override drop-in, delete custom units; socket-activated units shown as *ready on socket* |
| **Startup apps** | Add, edit, remove, switch on/off |
| **Scheduled jobs** | Add / edit / delete jobs in your crontab and `/etc/cron.d`; view at jobs and systemd timers |
| **Docker** | Containers: start, stop, restart, pause, resume, remove, **run new** (ports, env, volumes, restart policy); live CPU/memory; logs; images: **pull**, run, remove |
| **Security settings** | sudoers rules (**add / edit / delete** with live preview, `visudo` validation and automatic rollback); accounts (create, lock, unlock, grant/revoke admin, password, delete); AppArmor profiles (enforce ↔ complain); firewall on/off and denied-packet logging; **close / open a listening port**; SSH server options and authorized keys; kernel sysctl values; kernel lockdown |
| **One-click install** | Missing tools (fail2ban, auditd, firewalld/ufw, AppArmor, AIDE, ClamAV, USBGuard, rkhunter, Docker…) are installed with the distribution's own package manager (apt, dnf, yum, **zypper**, pacman, apk, Homebrew, winget, Chocolatey), non-interactive and without keeping a package cache. The command shown is exactly the command that runs. |

## How it stays safe

A tool that changes system settings must not become a hole itself:

* **Two processes.** The window runs as you. Anything that needs root goes through a small helper
  (`control-panel-helper`) started by polkit / UAC / macOS authorisation, which asks for your password.
* **Fixed vocabulary.** The helper accepts only a short list of requests (`unit restart sshd.service`,
  `port close 8080/tcp`, `install fail2ban zypper`, …). Every argument is validated again inside the helper,
  so a compromised window cannot ask it for anything else.
* **No secrets on the command line.** File contents and passwords travel in a private temporary file (mode 0600).
* **Validate, then apply, else roll back.** sudoers changes are checked with `visudo`, SSH changes with
  `sshd -t`, AIDE changes with `aide --config-check`. If the check fails, the previous file is restored.
  Edited system files are backed up to `/var/lib/control-panel/backup`.
* **Confirmation first.** Stop, disable, close, delete and kill always ask.
* **Version check.** The window detects an outdated or missing helper and offers to update it.
* **Privacy.** Location lookups send only the remote IP address to free services
  (ipwho.is → ipinfo.io → geojs.io) with a generic User-Agent; results are cached on disk. Nothing else leaves the computer.

## Platform support

| Capability | Linux | macOS | Windows |
| --- | :---: | :---: | :---: |
| Live network, CPU, RAM | ✓ | ✓ | ✓ |
| Program behind each connection | ✓ | — | ✓ |
| Services | systemd | launchd | Service Control Manager |
| Startup apps | XDG autostart | LaunchAgents | Run keys, Startup folder |
| Scheduled jobs | cron, at, systemd timers | cron, periodic | Task Scheduler |
| Docker | ✓ | ✓ (Docker Desktop) | ✓ (Docker Desktop) |
| Logins & failed logins | `last`, journald | `last`, unified log | Security event log |
| sudo history & sudoers | ✓ | ✓ | — |
| Terminal commands, file changes | auditd | — | — |
| File integrity | AIDE, etckeeper | — | — |
| Mandatory access control | AppArmor / SELinux | SIP, Gatekeeper | Defender, UAC |
| Firewall | firewalld, ufw, nftables | Application Firewall, pf | Windows Firewall |
| Disk encryption | LUKS | FileVault | BitLocker |

Sections that an operating system cannot provide are shown as *not supported* instead of failing.

## Install from source

Requirements: Rust ≥ 1.95 (`rustup`). On Linux also `polkit` (`pkexec`).

```sh
git clone https://github.com/onurdrsn/control-panel.git
cd control-panel
make install        # build (release) → install → clean
```

`make install`:

* copies the app to **`~/.local/bin/control-panel`**,
* adds **Security Manager** to the app menu and dock (desktop entry `io.github.onurdrsn.SecurityManager` and icons in every size),
* installs the fonts,
* installs the helper root-owned in `/usr/local/libexec/control-panel/` with its polkit policy
  (asks for `sudo` once; if that is not possible, the app shows an **install / update helper** button instead),
* runs `cargo clean`.

macOS: the same command creates `~/Applications/Security Manager.app`.
Windows (PowerShell): `powershell -ExecutionPolicy Bypass -File scripts\install.ps1`.
Uninstall with `make uninstall`.

## Usage

```sh
control-panel                                   # report since midnight
control-panel --since "2026-12-27 08:00:00"     # report since a given time
```

The window opens immediately. The full report needs administrator rights, so the system's consent dialog appears once.
*Live network*, *Services*, *Startup apps*, *Scheduled jobs* and *Docker* work without it. **F5** refreshes.
Acknowledged findings are kept in `~/.config/control-panel/review.json`.

## Development

```sh
make            # debug build
make run        # start the app
make test       # unit tests of every crate
make lint       # clippy, warnings are errors
make norm       # project norm (NORM.md)
make check      # everything CI runs
make shots      # screenshot every page (REPORT=sample.json)
make help       # all targets
```

CMake works too: `cmake -S . -B build && cmake --build build && ctest --test-dir build`.

CI runs format, clippy, tests and the norm on Linux, macOS and Windows for every push.
A new version on `main` is built, tagged and published automatically; see [docs/RELEASING.md](docs/RELEASING.md).

## Project layout

```
crates/core       model, parsers, analysis, request validation: no I/O, fully unit-tested
crates/platform   OS layer: collectors, management, elevation, live sampler
crates/helper     the privileged helper: collect + a fixed vocabulary of validated actions
crates/gui        egui / eframe desktop app
tools/norm        norm checker (headers, ≤ 50-line functions, ≤ 300-line files, ≤ 120 columns)
packaging         desktop entry, polkit policy, macOS bundle, .deb/.rpm/AppImage/.dmg/installer scripts
scripts           install / uninstall / fonts
```

More in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [NORM.md](NORM.md).

## Fonts

The UI embeds [Inter](https://rsms.me/inter/) and [JetBrains Mono](https://www.jetbrains.com/lp/mono/)
(SIL Open Font License, licences in `assets/fonts/`) and Phosphor icons.

## Author

**onurdrsn**: <https://github.com/onurdrsn>
