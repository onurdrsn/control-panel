/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/i18n/missing.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: `CP_I18N_MISSING=<file>`: every text that had no translation is */
/*            appended to the file once.                                      */
/*                                                                            */
/* ************************************************************************** */

//! `CP_I18N_MISSING=<file>`: every text that had no translation is appended to the file once.
//! Used with the screenshot tour to find interface text the source scan did not catch.

use std::collections::HashSet;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

static SEEN: OnceLock<Option<Mutex<HashSet<String>>>> = OnceLock::new();

pub fn note(src: &str, out: &str) {
    if out != src || !src.chars().any(char::is_alphabetic) {
        return;
    }
    let Some(seen) = SEEN.get_or_init(|| std::env::var_os("CP_I18N_MISSING").map(|_| Mutex::default()))
    else {
        return;
    };
    let Ok(mut seen) = seen.lock() else { return };
    if seen.insert(src.to_string())
        && let Some(path) = std::env::var_os("CP_I18N_MISSING")
        && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path)
    {
        let _ = writeln!(f, "{}", src.escape_debug());
    }
}
