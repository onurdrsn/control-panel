/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/macos/startup.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Login-time LaunchAgents of the current user: listing and        */
/*            `launchctl enable/disable`.                                     */
/*                                                                            */
/* ************************************************************************** */

//! Login-time LaunchAgents of the current user: listing and `launchctl enable/disable`.

use crate::exec::run_user;
use crate::fsx;
use cp_core::action::valid_unit_name;
use cp_core::model::{Account, Scope, StartupItem};
use cp_core::parse::launchd;
use std::path::PathBuf;

fn gui_domain() -> String {
    format!("gui/{}", run_user("id", &["-u"]).stdout.trim())
}

fn agents(dir: PathBuf, scope: Scope, disabled: &[String]) -> Vec<StartupItem> {
    fsx::entries(&dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "plist"))
        .map(|p| {
            let xml = fsx::read(&p);
            let label = launchd::plist_string(&xml, "Label");
            let run_at_load = xml.contains("<key>RunAtLoad</key>")
                && xml
                    .split("<key>RunAtLoad</key>")
                    .nth(1)
                    .is_some_and(|r| r.trim_start().starts_with("<true/>"));
            StartupItem {
                id: label.clone(),
                name: label.clone(),
                command: launchd::plist_program(&xml),
                comment: if run_at_load {
                    "oturum açılınca başlar".into()
                } else {
                    "isteğe bağlı başlar".into()
                },
                scope,
                source: "LaunchAgent".into(),
                file: p.to_string_lossy().into_owned(),
                enabled: !disabled.contains(&label),
            }
        })
        .collect()
}

pub fn items() -> Vec<StartupItem> {
    let disabled = launchd::disabled(&run_user("launchctl", &["print-disabled", &gui_domain()]).stdout);
    let mut v = agents(crate::paths::home().join("Library/LaunchAgents"), Scope::User, &disabled);
    v.extend(agents(PathBuf::from("/Library/LaunchAgents"), Scope::System, &disabled));
    v
}

pub fn system_items(_: &[Account]) -> Vec<StartupItem> {
    items()
}

pub fn toggle(id: &str, enable: bool) -> Result<(), String> {
    if !valid_unit_name(id) {
        return Err(format!("geçersiz kayıt: {id}"));
    }
    let target = format!("{}/{id}", gui_domain());
    let o = run_user("launchctl", &[if enable { "enable" } else { "disable" }, &target]);
    if o.ok { Ok(()) } else { Err(o.stderr.trim().to_string()) }
}
