/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/programs.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Installed programs. `Win32_Product` is not used: querying it    */
/*            makes Windows verify, and sometimes                             */
/*                                                                            */
/* ************************************************************************** */

//! Installed programs. `Win32_Product` is not used: querying it makes Windows verify, and sometimes
//! repair, every MSI package.

use super::ps;
use cp_core::model::Program;
use cp_core::parse::programs::{install_date, scope, tidy};

/// The same entries as "Installed apps": no system components and no updates of other programs.
const QUERY: &str = "Get-ItemProperty -ErrorAction SilentlyContinue -Path \
    'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*',\
    'HKLM:\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*',\
    'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*' \
    | Where-Object { $_.DisplayName -and $_.SystemComponent -ne 1 -and -not $_.ParentKeyName } \
    | Select-Object DisplayName, DisplayVersion, Publisher, InstallDate, PSPath";

pub fn collect() -> Vec<Program> {
    let rows = ps::json(QUERY);
    let program = |r| Program {
        name: ps::s(r, "DisplayName"),
        version: ps::s(r, "DisplayVersion"),
        publisher: ps::s(r, "Publisher"),
        installed: install_date(&ps::s(r, "InstallDate")),
        scope: scope(&ps::s(r, "PSPath")),
    };
    tidy(rows.iter().map(program).collect())
}
