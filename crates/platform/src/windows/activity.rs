/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/activity.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows activity from the event logs: logons (4624), failures   */
/*            (4625), MSI installs.                                           */
/*                                                                            */
/* ************************************************************************** */

//! Windows activity from the event logs: logons (4624), failures (4625), MSI installs.

use super::ps;
use cp_core::model::{AuthFail, Login, Pkg};
use cp_core::text::fmt_epoch;

/// `Get-WinEvent` over a filter hashtable since `since`, piped into `tail`.
fn query(filter: &str, since: &str, max: usize, tail: &str) -> String {
    let start = ps::since_literal(since);
    format!(
        "Get-WinEvent -FilterHashtable @{{{filter};StartTime={start}}} -MaxEvents {max} \
         -ErrorAction SilentlyContinue | {tail}"
    )
}

/// Calculated property exposing event property `idx` as `name`.
fn prop(name: &str, idx: usize) -> String {
    format!("@{{n='{name}';e={{$_.Properties[{idx}].Value}}}}")
}

/// Interactive (2), unlock (7), remote desktop (10) and cached (11) logons.
pub fn logins(since: &str) -> Vec<Login> {
    let pick = format!(
        "Where-Object {{ @(2,7,10,11) -contains $_.Properties[8].Value }} | Select-Object TimeCreated, {}, {}, {}, {}",
        prop("user", 5),
        "@{n='sid';e={[string]$_.Properties[4].Value}}",
        prop("type", 8),
        prop("ip", 18)
    );
    let code = query("LogName='Security';Id=4624", since, 3000, &pick);
    let mut v: Vec<Login> = ps::json(&code)
        .iter()
        .map(|e| Login {
            user: ps::s(e, "user"),
            tty: match ps::s(e, "type").as_str() {
                "10" => "RDP".into(),
                "7" => "kilit açma".into(),
                _ => "konsol".into(),
            },
            host: ps::s(e, "ip").trim_matches('-').to_string(),
            start: fmt_epoch(ps::date(e, "TimeCreated")),
            end: String::new(),
            reboot: false,
            sid: ps::s(e, "sid"),
        })
        .collect();
    v.reverse();
    v
}

pub fn auth_failures(since: &str) -> Vec<AuthFail> {
    let pick =
        format!("Select-Object TimeCreated, {}, {}, {}", prop("user", 5), prop("ip", 19), prop("type", 10));
    let code = query("LogName='Security';Id=4625", since, 5000, &pick);
    let mut v: Vec<AuthFail> = ps::json(&code)
        .iter()
        .map(|e| {
            let epoch = ps::date(e, "TimeCreated");
            let user = ps::s(e, "user");
            let rhost = ps::s(e, "ip").trim_matches('-').to_string();
            let service = if ps::s(e, "type") == "10" { "RDP".into() } else { "Windows oturumu".into() };
            AuthFail {
                time: fmt_epoch(epoch),
                epoch,
                message: format!("Başarısız oturum açma: {user} {rhost}"),
                service,
                user,
                rhost,
                tty: String::new(),
            }
        })
        .collect();
    v.sort_by_key(|f| f.epoch);
    v
}

/// MsiInstaller 11707 (installed) and 11724 (removed) events.
pub fn packages(since: &str) -> Vec<Pkg> {
    let filter = "LogName='Application';ProviderName='MsiInstaller';Id=11707,11724";
    let code = query(filter, since, 5000, "Select-Object TimeCreated, Id, Message");
    let mut v: Vec<Pkg> = ps::json(&code)
        .iter()
        .map(|e| {
            let msg = ps::s(e, "Message");
            let name = msg
                .split_once("Product: ")
                .map(|(_, r)| r.split(" -- ").next().unwrap_or(r))
                .unwrap_or(&msg)
                .trim()
                .to_string();
            let action = if ps::s(e, "Id") == "11724" { "remove" } else { "install" };
            Pkg {
                time: fmt_epoch(ps::date(e, "TimeCreated")),
                action: action.into(),
                name,
                version: String::new(),
                user: String::new(),
            }
        })
        .collect();
    v.sort_by(|a, b| a.time.cmp(&b.time));
    v
}
