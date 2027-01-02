# Project norm

A small, 42-inspired coding norm. It is **enforced by a tool**, not by review: `make norm` runs
`cp-norm` (`tools/norm`) on every source file, and CI fails when any rule is broken.

## Rules

| Rule | Limit | Why |
| --- | --- | --- |
| `header` | every source, build and packaging file starts with the project header | anyone opening a file knows what it is for and who wrote it |
| `fn-length` | a function body is at most **50 lines** | a function does one thing and fits on a screen |
| `file-length` | a file is at most **300 lines** | modules stay focused; split by responsibility |
| `line-width` | a line is at most **120 columns** | readable side by side; `rustfmt` wraps at 110 |

Tests live in their own `*_tests.rs` file (or `tests.rs` in a module directory), so production modules
stay short and tests stay next to the code they cover.

## Header

Rust files:

```rust
/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/cron.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: crontab parsing for system tables (with a user column) and      */
/*            per-user tables.                                                */
/*                                                                            */
/* ************************************************************************** */
```

TOML, shell, PowerShell, YAML, Makefile, CMake and desktop files use the same box drawn with `#`;
XML, SVG and polkit files use `<!-- … -->`.

`make norm-fix` inserts missing headers. The *Purpose* is taken from the file's first `//!` doc line
(or a leading `# Purpose:` / `<!-- Purpose: -->` comment), so the module documentation and the header never disagree.

## What is checked

* Function length counts every line strictly between the opening and closing brace of each `fn`
  (closures inside count toward their enclosing function). Braces inside comments, strings and
  char literals are masked first, so they never confuse the count.
* Directories `target/`, `build/`, `.git/` and `assets/fonts/` are skipped; files without a known
  comment style (images, fonts, lock files) are not checked.

* Translations (`[i18n]`): every interface string found in the sources must exist, with a
  non-empty value and the same number of `{}` placeholders, in each `crates/gui/i18n/*.json`.
  Strings that are not shown to people (paths, commands, ids) go in `crates/gui/i18n/ignore.txt`.

## Running

```sh
make norm        # check, exit 1 on violations
make norm-fix    # add missing headers
make i18n-sync   # add new interface strings to every language file
cargo run -p cp-norm -- --quiet path/   # check a sub-tree
```

Output is `path:line: [rule] message`, which editors and CI turn into clickable annotations.
