/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/main.rs                                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: cp-norm: enforces the Control Panel coding norm (see NORM.md)   */
/*            and fixes missing headers.                                      */
/*                                                                            */
/* ************************************************************************** */

//! cp-norm: enforces the Control Panel coding norm (see NORM.md) and fixes missing headers.

mod check;
mod header;
mod i18n;
mod lexer;
mod walk;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: cp-norm [--fix] [--quiet] [--i18n-sync] [ROOT]\n  checks headers, function length \
    (<= 50), file length (<= 300), line width (<= 120) and that every interface string is translated";

struct Opts {
    fix: bool,
    sync: bool,
    quiet: bool,
    root: PathBuf,
}

fn parse() -> Result<Opts, String> {
    let mut o = Opts { fix: false, sync: false, quiet: false, root: PathBuf::from(".") };
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--fix" => o.fix = true,
            "--i18n-sync" => o.sync = true,
            "--quiet" | "-q" => o.quiet = true,
            "--help" | "-h" => return Err(USAGE.into()),
            s if s.starts_with('-') => return Err(format!("unknown option {s}\n{USAGE}")),
            s => o.root = PathBuf::from(s),
        }
    }
    Ok(o)
}

fn main() -> ExitCode {
    let o = match parse() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if o.sync {
        return sync(&o.root);
    }
    let files = walk::files(&o.root);
    let (mut bad, mut fixed) = (0usize, 0usize);
    for f in &files {
        let (v, did_fix) = process(&o, f);
        fixed += usize::from(did_fix);
        bad += v;
    }
    let missing = i18n::check(&o.root);
    for m in &missing {
        println!("{m}");
    }
    bad += missing.len();
    if !o.quiet || bad > 0 {
        println!("cp-norm: {} files checked, {fixed} headers added, {bad} violations", files.len());
    }
    if bad == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Rebuild the translation keys from the code (`--i18n-sync`).
fn sync(root: &Path) -> ExitCode {
    match i18n::sync(root) {
        Ok(n) => {
            println!("cp-norm: {n} interface strings synced to crates/gui/i18n/*.json");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("cp-norm: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Check (and optionally fix) one file; returns (violation count, header added).
fn process(o: &Opts, f: &Path) -> (usize, bool) {
    let Some(style) = walk::style_of(f) else { return (0, false) };
    let Ok(mut text) = std::fs::read_to_string(f) else { return (0, false) };
    let shown = walk::display(&o.root, f);
    let mut did_fix = false;
    if o.fix && !header::has_header(&text) {
        let purpose =
            header::purpose_of(&text).unwrap_or_else(|| format!("{shown} for the Control Panel project"));
        text = header::fix(style, &shown, &text, &purpose);
        did_fix = std::fs::write(f, &text).is_ok();
    }
    let v = check::check(style, &text);
    for x in &v {
        println!("{shown}:{}: [{}] {}", x.line, x.rule, x.message);
    }
    (v.len(), did_fix)
}
