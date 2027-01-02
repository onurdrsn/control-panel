/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/history.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: PowerShell commands of the current user: the PSReadLine history */
/*            and, where the administrator                                    */
/*                                                                            */
/* ************************************************************************** */

//! PowerShell commands of the current user: the PSReadLine history and, where the administrator
//! turned it on, script-block events. Nothing read here is written to disk or sent anywhere.

use super::ps;
use crate::{exec::run, fsx, paths};
use cp_core::model::TermCmd;
use cp_core::parse::psreadline::{Block, events, history};
use cp_core::parse::winreg::reg_values;
use std::path::PathBuf;

const POLICY: &str = "Software\\Policies\\Microsoft\\Windows\\PowerShell\\ScriptBlockLogging";

pub fn collect(since: &str) -> Vec<TermCmd> {
    let me = paths::user_name();
    let dir = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    let dir = dir.join("Microsoft\\Windows\\PowerShell\\PSReadLine");
    let files = fsx::entries(&dir).into_iter().filter(|f| fsx::name(f).ends_with("_history.txt"));
    let mut v: Vec<TermCmd> = files.flat_map(|f| history(&fsx::read_lossy(f), &me)).collect();
    if logging_on() {
        v.extend(events(blocks(since), &me, |t| t.trim_start().starts_with(ps::PRELUDE)));
    }
    v
}

fn logging_on() -> bool {
    ["HKLM", "HKCU"].iter().any(|hive| {
        let key = format!("{hive}\\{POLICY}");
        let v = reg_values(&run("reg", &["query", &key, "/v", "EnableScriptBlockLogging"]));
        v.first().is_some_and(|v| v.2 == "0x1")
    })
}

/// Script blocks of this user only (`UserID` filter).
fn blocks(since: &str) -> Vec<Block> {
    let code = format!(
        "Get-WinEvent -FilterHashtable @{{LogName='Microsoft-Windows-PowerShell/Operational';Id=4104;\
         UserID=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value;StartTime={}}} \
         -MaxEvents 2000 -ErrorAction SilentlyContinue | Select-Object TimeCreated, \
         @{{n='part';e={{$_.Properties[0].Value}}}}, @{{n='text';e={{[string]$_.Properties[2].Value}}}}, \
         @{{n='id';e={{[string]$_.Properties[3].Value}}}}, @{{n='path';e={{[string]$_.Properties[4].Value}}}}",
        ps::since_literal(since)
    );
    ps::json(&code)
        .iter()
        .map(|e| Block {
            epoch: ps::date(e, "TimeCreated"),
            id: ps::s(e, "id"),
            part: ps::s(e, "part").parse().unwrap_or(0),
            text: ps::s(e, "text"),
            path: ps::s(e, "path"),
        })
        .collect()
}
