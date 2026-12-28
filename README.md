# Security Manager

*(repository / binary name: `control-panel`)*

A fast, native **security monitoring and system management** desktop application written in Rust.
It answers *"who did what on this machine?"*, detects attacks, and lets you **manage** the system —
services, startup applications, scheduled jobs and Docker — from one window.

> Türkçe belge: [docs/README.tr.md](docs/README.tr.md)

## Features

| Area | What you get |
| --- | --- |
| **Overview** | Security score, protection layers (firewall, MAC, audit, integrity, sudo, Secure Boot, disk encryption, SYN cookies, fail2ban), ranked findings, activity timeline |
| **Threat analysis** | Brute-force sources, SYN flood / DDoS indicators, port-scan and RST counters, suspicious processes (deleted binaries, temp dirs), kernel events, AppArmor/SELinux denials, promiscuous interfaces |
| **Live network** | 2-second sampler: TCP states, traffic, CPU/RAM, busiest remote peers, per-interface throughput — no privileges needed |
| **Who did what** | `sudo` commands **kept separate** from ordinary terminal commands, sessions & logins, failed authentication, watched-file changes, `/etc` history (etckeeper), AIDE integrity, package history |
| **Services** | Every systemd unit (system and user): start, stop, restart, enable/disable (also "now and at boot"); socket-activated units shown as *ready on socket*; a detail window per service (properties, unit file, journal); create a new service, edit an override drop-in, delete custom units |
| **Startup apps** | XDG autostart / Windows Run keys & Startup folder / macOS LaunchAgents — add, edit, remove, switch on/off |
| **Scheduled jobs** | System and user crontabs, cron.d and periodic directories, at jobs, systemd timers — add / edit / delete jobs in your crontab and in `/etc/cron.d` with presets and a human-readable schedule |
| **Docker** | Containers (start, stop, restart, pause, resume, remove, **run new** with ports/env/volumes), live CPU/memory, logs, images (**pull**, run, remove) |
| **Security settings** | sudoers rules (**add / edit / delete** with live preview, raw editor, `visudo` validation and automatic rollback), accounts (create, lock, unlock, grant/revoke admin, password, delete), AppArmor profiles (enforce ↔ complain), firewall on/off and denied-packet logging, **close / open a listening port** or stop the service behind it, SSH server options and authorized keys (add / remove), kernel sysctl values, kernel lockdown — every setting has the control its type needs (switch, segmented choice) |
| **One-click install** | Missing tools (fail2ban, auditd, firewalld/ufw, AppArmor, AIDE, ClamAV, USBGuard, rkhunter, Docker…) install with the system's own package manager — apt, dnf, yum, zypper, pacman, apk, Homebrew, winget, Chocolatey — non-interactive (`-y` / `--noconfirm` / `--non-interactive`…) and without keeping a package cache |
| **Location** | Remote addresses (live peers, brute-force sources, logins, failed logins) show country / city / network from free services (ipwho.is → ipinfo.io → geojs.io, cached on disk); click for a map (CARTO dark / OpenStreetMap tiles) with a pin |

Disruptive actions (stop, disable, close, delete, kill) always ask for confirmation first. Every privileged change
goes through a small root helper that accepts only a fixed, re-validated vocabulary; file contents and passwords
travel in a private temporary file, never on a command line, and edited system files are backed up to
`/var/lib/control-panel/backup`.

## Download

Every `v*` tag builds and publishes a GitHub Release (`.github/workflows/release.yml`):

| System | Package |
|---|---|
| Windows 10/11 | `SecurityManager-<v>-windows-x64-setup.exe` (installer) or `-portable.zip` |
| Debian, Ubuntu, Mint | `security-manager_<v>_amd64.deb` |
| Fedora, openSUSE, RHEL | `security-manager-<v>-1.x86_64.rpm` |
| Arch and any other distribution | `SecurityManager-<v>-x86_64.AppImage` or `security-manager-<v>-linux-x86_64.tar.gz` |
| macOS 11+ (Apple Silicon + Intel) | `SecurityManager-<v>-macos-universal.dmg` |
| Source | `control-panel-<v>-source.zip` / `.tar.gz` |

Packages put the helper in `/usr/libexec/control-panel/`. The AppImage carries it inside and offers to install
it on first start (one password prompt). To publish a release: `git tag v1.0.0 && git push origin v1.0.0`.

## Install from source

Requirements: a Rust toolchain (`rustup`, Rust ≥ 1.95). On Linux also `polkit` (`pkexec`).

```sh
make install        # build (release) → install → clean
```

`make install` builds the optimised binaries, then:

* copies the GUI to **`~/.local/bin/control-panel`**,
* adds **Security Manager** to *Show Apps* / the dock (desktop entry `io.github.onurdrsn.SecurityManager` + icons in every size),
* installs the bundled fonts to the user font directory,
* installs the privileged helper root-owned to `/usr/local/libexec/control-panel/` with a polkit policy (asks for `sudo` once;
  if `sudo` is not possible, the app shows an "install / update helper" button that asks through polkit instead),
* runs `cargo clean`.

macOS: the same command creates `~/Applications/Security Manager.app` (Launchpad/Spotlight).
Windows (PowerShell): `powershell -ExecutionPolicy Bypass -File scripts\install.ps1` — installs to `~\.local\bin`,
adds a Start Menu shortcut and the fonts.

Uninstall with `make uninstall`.

## Usage

```sh
control-panel                                   # report since midnight
control-panel --since "2026-12-27 08:00:00"     # report since a given time
```

The window opens immediately. The full report needs administrator rights, so the platform's own
consent dialog (polkit / UAC / macOS authorization) appears once; *Live network*, *Services*,
*Startup apps*, *Scheduled jobs* and *Docker* work without it. Press **F5** to refresh.

## Platform support

| Capability | Linux | macOS | Windows |
| --- | :---: | :---: | :---: |
| Live network, CPU, RAM | ✓ | ✓ | ✓ |
| Services (list / start / stop / enable) | systemd | launchd | Service Control Manager |
| Startup apps (toggle) | XDG autostart | LaunchAgents | Run keys, Startup folder |
| Scheduled jobs | cron, at, systemd timers | cron, periodic | Task Scheduler |
| Docker | ✓ | ✓ (Docker Desktop) | ✓ (Docker Desktop) |
| Logins & failed logins | `last`, journald | `last`, unified log | Security event log |
| sudo history & sudoers | ✓ | ✓ | — |
| Terminal commands, file changes | auditd | — | — |
| MAC (AppArmor / SELinux) | ✓ | SIP, Gatekeeper | Defender, UAC |
| Firewall | firewalld, ufw, nftables | Application Firewall, pf | Windows Firewall |
| Disk encryption | LUKS | FileVault | BitLocker |

Sections that an operating system cannot provide are shown as *not available* instead of failing.

## Development

```sh
make            # debug build
make run        # start the GUI
make test       # unit tests (every crate)
make lint       # clippy -D warnings
make norm       # project norm (see NORM.md)
make check      # everything CI runs
make help       # all targets
```

CMake works too: `cmake -S . -B build && cmake --build build && ctest --test-dir build`.

Project layout — details in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md):

```
crates/core       pure model, parsers, analysis, action validation (no I/O, fully unit-tested)
crates/platform   OS layer: collectors, service/startup/docker management, elevation, live sampler
crates/helper     minimal privileged helper (collect + a fixed vocabulary of validated admin actions)
crates/gui        egui/eframe desktop application
tools/norm        42-style norm checker (cp-norm)
packaging         desktop entry, polkit policy, macOS bundle metadata
scripts           install / uninstall / font preparation
```

## Fonts

The UI embeds [Inter](https://rsms.me/inter/) and [JetBrains Mono](https://www.jetbrains.com/lp/mono/)
(SIL Open Font License, licenses in `assets/fonts/`), plus Phosphor icons. `make fonts` re-downloads them,
verifies SHA-256 and strips the private-use area so they never clash with the icon font.

## Author

onurdrsn — <https://github.com/onurdrsn>
