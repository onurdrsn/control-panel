/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/programs.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Installed Windows programs from the `Uninstall` registry keys.  */
/*                                                                            */
/* ************************************************************************** */

//! Installed Windows programs from the `Uninstall` registry keys.

use crate::model::{Program, ProgramScope};

/// `20260115` → `2026-01-15`; anything else (installers write all kinds of text) is left empty.
pub fn install_date(s: &str) -> String {
    let s = s.trim();
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return String::new();
    }
    let date = chrono::NaiveDate::parse_from_str(s, "%Y%m%d");
    date.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// Registry view an entry was found in, from its full key path.
pub fn scope(key: &str) -> ProgramScope {
    let k = key.to_ascii_uppercase();
    if k.contains("HKEY_CURRENT_USER") {
        ProgramScope::User
    } else if k.contains("\\WOW6432NODE\\") {
        ProgramScope::Machine32
    } else {
        ProgramScope::Machine
    }
}

/// Sort by name; the same program registered twice in one view is listed once.
pub fn tidy(mut v: Vec<Program>) -> Vec<Program> {
    v.retain(|p| !p.name.trim().is_empty());
    v.sort_by_cached_key(|p| (p.name.to_lowercase(), p.version.clone(), p.scope));
    v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_never_invented() {
        assert_eq!(install_date("20260115"), "2026-01-15");
        for bad in ["", "20261341", "15.01.2026", "2026115", "1/5/2026", "२०२६"] {
            assert_eq!(install_date(bad), "", "{bad}");
        }
    }

    #[test]
    fn scopes_follow_the_key() {
        let u = "Microsoft.PowerShell.Core\\Registry::HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\x";
        assert_eq!(scope(u), ProgramScope::User);
        assert_eq!(scope("HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\Microsoft\\x"), ProgramScope::Machine32);
        assert_eq!(scope("HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\x"), ProgramScope::Machine);
    }

    #[test]
    fn list_is_sorted_without_duplicates() {
        let p = |n: &str| Program { name: n.into(), ..Default::default() };
        let names: Vec<String> =
            tidy(vec![p("zip"), p("App"), p(" "), p("zip")]).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["App", "zip"]);
    }
}
