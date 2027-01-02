# Architecture

```
            ┌──────────────────────── crates/gui (control-panel) ────────────────────────┐
            │  app/      state, navigation, background jobs, dialogs, screenshot tour   │
            │  pages/    one module per page (overview, threats, services, docker …)   │
            │  widgets/  cards, tables, charts, chips, switches, toasts, confirm dialog │
            │  theme/    8 palettes, embedded fonts, CJK fallback, egui style           │
            │  i18n/     display-time translation, 18 languages (crates/gui/i18n/*.json)│
            └──────────────┬──────────────────────────────────────┬─────────────────────┘
                           │ user-level calls                     │ elevated calls
                           ▼                                      ▼
            ┌──────── crates/platform ────────┐     ┌──── crates/helper ──────────────┐
            │ live/    2 s network sampler    │     │ control-panel-helper            │
            │ manage/  units, startup, cron   │◄────│  collect --since …              │
            │ docker   containers, images     │     │  unit <op> <name>               │
            │ elevate  pkexec·UAC·osascript   │     │ (root-owned, argument-validated)│
            │ linux/ macos/ windows/ unix/    │     └─────────────────────────────────┘
            └──────────────┬──────────────────┘
                           ▼
            ┌──────────────── crates/core ───────────────────────────────────────────────┐
            │ model/    serde types shared by every crate (Report, Unit, Container …)   │
            │ parse/    pure parsers: audit, journal, sudoers, cron, systemd, docker,   │
            │           launchd plist, Windows registry/CSV, ss/netstat, desktop files  │
            │ analysis/ score, protection layers, findings, brute-force grouping        │
            │ action/   validated management actions (unit names, ops, scopes)          │
            │ text/     time parsing, relative time, Turkish-aware search folding       │
            └────────────────────────────────────────────────────────────────────────────┘
```

## Crates

| Crate | Kind | Depends on | Responsibility |
| --- | --- | --- | --- |
| `cp-core` | library | serde, chrono, regex | Everything that can be computed without touching the OS. No I/O, so it is fully unit-tested with fixtures. |
| `cp-platform` | library | cp-core, sysinfo | Runs OS commands with a clean environment and timeouts, reads files, and turns their output into `cp-core` models through the pure parsers. One sub-module per OS family; `#[cfg]` selects it at compile time. |
| `cp-helper` | binary | cp-core, cp-platform | The **only** code that runs with administrator rights. It collects the report, runs typed actions validated with `cp-core::action`, and installs verified updates. |
| `cp-gui` | binary | everything above, eframe/egui | The desktop application. Never runs as root. |
| `cp-norm` | binary | serde_json | The norm checker used by `make norm` and CI; also checks and syncs the translation catalogs. |

## Privilege model

The GUI starts as the user and opens instantly. Anything that needs root goes through the helper:

| OS | Launcher | Consent |
| --- | --- | --- |
| Linux | `pkexec /usr/local/libexec/control-panel/control-panel-helper` | polkit, `auth_admin_keep` (asked once per session) |
| macOS | `osascript … with administrator privileges` | system authorization dialog |
| Windows | `Start-Process -Verb RunAs` with `--out <temp file>` | UAC |

The helper is installed root-owned outside the user's home, so a user-writable binary can never be
executed as root. Unit names are checked against a strict character set and the operation is an
enum, so the helper cannot be turned into a general command runner. On Windows the output file must
live in the temp directory, carry the `control-panel-` prefix and must not exist yet (created with
`create_new`), which blocks symlink and overwrite tricks.

### Changes (add / edit / delete)

Every write is a typed request, `cp_core::action::Priv` (sudoers file, cron.d file, unit or drop-in,
sysctl, sshd option, firewall port, account, AppArmor mode, package install, …). The GUI validates it
with the same functions the helper uses (`cp_core::action::validate`, `cp_core::edit`) and shows the
problems in the form before anything runs; the helper parses and validates it again.

* Arguments travel as `admin <op> <args…>`; free text (file contents, passwords) travels in a
  `control-panel-in-*` file created `0600` with `create_new`. The helper accepts it only if it is a
  regular file in the temp directory, at most 512 KB and owned by the polkit caller (`PKEXEC_UID`).
* sudoers files are checked with `visudo -cf` before they replace the old file; sshd changes with
  `sshd -t`; sysctl changes roll back when `sysctl -w` fails. The old file is restored on any error.
* The caller's own account cannot be deleted, locked or demoted, and system accounts (uid < 1000) are
  never touched.
* Package installs use the detected manager with its non-interactive and no-cache flags
  (`cp_core::action::install`).

The forms live in `crates/gui/src/forms` (one `Modal` at a time); `app/exec.rs` turns an `Action`
into a background job and decides which actions ask for confirmation first.

### Geolocation

Remote addresses (public ones only; private, loopback and CGNAT ranges are never sent) are looked up
with free, keyless services in order: ipwho.is, ipinfo.io, get.geojs.io. Results and OpenStreetMap
tiles are cached under `~/.cache/control-panel`. Requests carry a generic User-Agent.

### The user's own data on Windows

After the UAC prompt the helper may run as a different administrator. `cp_platform::own` therefore reads
what belongs to the signed-in user in the GUI process and adds it to the helper's report: PowerShell
history (`parse::mask` hides secrets before the text enters the model), the `HKCU` registry and the
system snapshot (`model::system`, kept in `%LOCALAPPDATA%\control-panel\system-snapshot.json`).

### Updates

`cp_platform::update` is compiled only without the `store` feature. `check` asks the GitHub API at most once
a day and reads nothing but the tag; `manifest` verifies the minisign signature of `update.json` before
parsing it; `download` fetches the package and checks size and SHA-256; `install` runs after the user
agreed. For .deb/.rpm the helper (`control-panel-helper update`) copies the package to a root-only folder
and repeats every check on that copy. Key handling is described in [RELEASING.md](RELEASING.md).

### Microsoft Store edition

Built with `--features cp-gui/store,cp-helper/store`. It never elevates, has no update code, and
`app::exec::ADMIN` is false, which hides every control that would need administrator rights or install
software. What the user may do alone (Docker, own SSH keys) stays.

## Threads

* **Report job** – collects the full report through the helper (Linux collects sources in parallel
  threads and merges them).
* **Live sampler** – a background thread samples TCP states, traffic, CPU and memory every 2 s into a
  ring buffer of 180 samples (6 minutes) behind a mutex; it calls `request_repaint` after each sample.
* **Management jobs** – each list/action runs on its own thread and reports back through a channel as
  a `Msg`; the UI shows a toast and refreshes the affected list. Only one job of a kind runs at once.

The UI thread never blocks on I/O.

## Testing

* `cp-core`: parser and analysis tests from real command output fixtures.
* `cp-platform`: command execution, timeouts, quoting for shells/PowerShell, atomic writes, Docker parsing.
* `cp-helper`: argument parsing and output-file validation.
* `cp-gui`: navigation, table sorting/searching, job classification, font loading, icon decoding.
* `cp-norm`: lexer, header rendering and the rules themselves.

`CP_TEST_REPORT=report.json CP_SHOT=dir control-panel` renders every page from a saved report and
writes screenshots: used to check layouts without root rights.

## Languages and themes

Turkish is the source language: interface strings are written in Turkish in the code and translated
when they are drawn (`crate::i18n::t` / `tr`, called inside the widgets). The catalogs live in
`crates/gui/i18n/<code>.json`, one file per language, grouped by section (`{"section": {"Turkish
key": "translation"}}`). Lookup order: exact key → date with month names → `{}` template (captured
parts translated recursively, `{0}`/`{1}` reorder them) → the original text.

* `make i18n-sync` extracts every interface string from the sources and adds missing keys to all
  catalogs (existing translations are kept, removed strings are dropped).
* `make norm` fails when any language has an empty value or a placeholder count that does not match,
  so a new string cannot be merged untranslated.
* The first start uses the system language (`sys-locale`); the choice in **Settings** wins after that.
  Chinese, Japanese and Korean load a system CJK font (Noto Sans CJK, PingFang/Hiragino/Apple SD
  Gothic, Microsoft YaHei/Yu Gothic/Malgun) as a fallback. Right-to-left scripts are not supported by
  egui yet, so Arabic and Hebrew are not offered.
* Themes are palettes (`theme::palette`); every colour function reads the active palette, so a theme
  switch repaints at once. Settings are stored in `<config dir>/control-panel/settings.json`.

## Adding a page

1. Add a variant to `app::nav::Page` (icon, label, whether it needs the report).
2. Create `pages/<name>.rs` with `pub fn page(app, view, ui)`, using `widgets::*` only.
3. Route it in `pages::route` and list it in `app::sidebar`.
4. Keep functions under 50 lines: extract `key_*` (sort key) and `draw_*` (cell) functions for tables.
