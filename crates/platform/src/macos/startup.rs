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

fn plist(label: &str, command: &str, enabled: bool) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n\
         <key>Label</key><string>{}</string>\n<key>ProgramArguments</key><array><string>/bin/sh</string>\
         <string>-c</string><string>{}</string></array>\n<key>RunAtLoad</key><{enabled}/>\n</dict></plist>\n",
        esc(label),
        esc(command.trim())
    )
}

/// Write `~/Library/LaunchAgents/<label>.plist` (loaded at the next login).
pub fn save(it: &StartupItem, original: &str) -> Result<String, String> {
    let label = if original.is_empty() {
        format!("local.securitymanager.{}", cp_core::edit::files::slug(&it.name))
    } else {
        original.to_string()
    };
    if !valid_unit_name(&label) {
        return Err(format!("geçersiz kayıt: {label}"));
    }
    let path = crate::paths::home().join("Library/LaunchAgents").join(format!("{label}.plist"));
    fsx::write_atomic(&path, &plist(&label, &it.command, it.enabled)).map_err(|e| e.to_string())?;
    Ok(format!("{} kaydedildi ({label})", it.name.trim()))
}

pub fn delete(id: &str) -> Result<String, String> {
    let path = crate::paths::home().join("Library/LaunchAgents").join(format!("{id}.plist"));
    if !valid_unit_name(id) || !path.is_file() {
        toggle(id, false)?;
        return Ok(format!("{id}: sistem kaydı sizin için kapatıldı"));
    }
    let _ = run_user("launchctl", &["bootout", &format!("{}/{id}", gui_domain())]);
    std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    Ok(format!("{id} silindi"))
}

pub fn toggle(id: &str, enable: bool) -> Result<(), String> {
    if !valid_unit_name(id) {
        return Err(format!("geçersiz kayıt: {id}"));
    }
    let target = format!("{}/{id}", gui_domain());
    let o = run_user("launchctl", &[if enable { "enable" } else { "disable" }, &target]);
    if o.ok { Ok(()) } else { Err(o.stderr.trim().to_string()) }
}
