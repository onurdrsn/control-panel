# Architecture

```
            ┌──────────────────────── crates/gui (control-panel) ────────────────────────┐
            │  app/      state, navigation, background jobs, dialogs, screenshot tour   │
            │  pages/    one module per page (overview, threats, services, docker …)   │
            │  widgets/  cards, tables, charts, chips, switches, toasts, confirm dialog │
            │  theme/    palette, embedded fonts, egui style                            │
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
| `cp-helper` | binary | cp-core, cp-platform | The **only** code that runs with administrator rights. It accepts two verbs, validates every argument with `cp-core::action`, and prints JSON. |
| `cp-gui` | binary | everything above, eframe/egui | The desktop application. Never runs as root. |
| `cp-norm` | binary | — | The norm checker used by `make norm` and CI. |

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

## Adding a page

1. Add a variant to `app::nav::Page` (icon, label, whether it needs the report).
2. Create `pages/<name>.rs` with `pub fn page(app, view, ui)`, using `widgets::*` only.
3. Route it in `pages::route` and list it in `app::sidebar`.
4. Keep functions under 50 lines: extract `key_*` (sort key) and `draw_*` (cell) functions for tables.
