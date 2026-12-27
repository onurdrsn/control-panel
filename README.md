# Control Panel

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
| **Services** | Every systemd unit (system and user): start, stop, restart, enable/disable at boot — Windows services and macOS launchd jobs on those platforms |
| **Startup apps** | XDG autostart / Windows Run keys & Startup folder / macOS LaunchAgents — switch each entry on or off, reversibly |
| **Scheduled jobs** | System and user crontabs, cron.d and periodic directories, at jobs, systemd timers, Windows Task Scheduler |
| **Docker** | Containers (start, stop, restart, pause, resume, remove), live CPU/memory, logs, `inspect`, images (remove) |
| **Security settings** | sudoers rules with **NOPASSWD** detection, admins, AppArmor/SELinux profiles, firewalld/ufw/nftables zones, exposed ports, accounts, SSH server settings and authorized keys, kernel sysctl hardening, platform security |

Disruptive actions (stop, disable, restart, remove) always ask for confirmation first.

## Install

Requirements: a Rust toolchain (`rustup`, Rust ≥ 1.95). On Linux also `polkit` (`pkexec`).

```sh
make install        # build (release) → install → clean
```

`make install` builds the optimised binaries, then:

* copies the GUI to **`~/.local/bin/control-panel`**,
* adds **Control Panel** to *Show Apps* / the application menu (desktop entry + icons),
* installs the bundled fonts to the user font directory,
* installs the privileged helper root-owned to `/usr/local/libexec/control-panel/` with a polkit policy (asks for `sudo` once),
* runs `cargo clean`.

macOS: the same command creates `~/Applications/Control Panel.app` (Launchpad/Spotlight).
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
crates/helper     minimal privileged helper (collect, validated unit actions)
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
