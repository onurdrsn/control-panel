/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/macos/units.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: launchd job listing and control (`system` and `gui/<uid>`       */
/*            domains).                                                       */
/*                                                                            */
/* ************************************************************************** */

//! launchd job listing and control (`system` and `gui/<uid>` domains).

use crate::exec::{TIMEOUT, command, output, run_user};
use crate::fsx;
use cp_core::action::UnitOp;
use cp_core::model::{Scope, Unit};
use cp_core::parse::launchd;

const SYSTEM_DIRS: &[&str] = &["/Library/LaunchDaemons", "/System/Library/LaunchDaemons"];
const USER_DIRS: &[&str] = &["Library/LaunchAgents", "/Library/LaunchAgents"];

fn uid() -> String {
    run_user("id", &["-u"]).stdout.trim().to_string()
}

fn domain(scope: Scope) -> String {
    if scope == Scope::System { "system".into() } else { format!("gui/{}", uid()) }
}

pub fn list(scope: Scope) -> Result<Vec<Unit>, String> {
    let running = launchd::list(&run_user("launchctl", &["list"]).stdout);
    let disabled = launchd::disabled(&run_user("launchctl", &["print-disabled", &domain(scope)]).stdout);
    let dirs: Vec<std::path::PathBuf> = match scope {
        Scope::System => SYSTEM_DIRS.iter().map(Into::into).collect(),
        Scope::User => USER_DIRS
            .iter()
            .map(|d| if d.starts_with('/') { d.into() } else { crate::paths::home().join(d) })
            .collect(),
    };
    let mut res = Vec::new();
    for f in dirs.iter().flat_map(fsx::entries).filter(|p| p.extension().is_some_and(|e| e == "plist")) {
        let xml = fsx::read(&f);
        let label = launchd::plist_string(&xml, "Label");
        let label =
            if label.is_empty() { fsx::name(&f).trim_end_matches(".plist").to_string() } else { label };
        let run_state = running.iter().find(|r| r.0 == label);
        res.push(Unit {
            description: launchd::plist_program(&xml),
            kind: "service".into(),
            load: if run_state.is_some() { "loaded".into() } else { "not-loaded".into() },
            active: if run_state.is_some_and(|r| r.1 != "-") { "active".into() } else { "inactive".into() },
            sub: run_state.map(|r| format!("çıkış {}", r.2)).unwrap_or_default(),
            file_state: if disabled.contains(&label) { "disabled".into() } else { "enabled".into() },
            name: label,
            scope,
        });
    }
    Ok(res)
}

fn launchctl_args(op: UnitOp, target: &str) -> Vec<String> {
    let v: &[&str] = match op {
        UnitOp::Start => &["kickstart", target],
        UnitOp::Restart => &["kickstart", "-k", target],
        UnitOp::Stop => &["kill", "SIGTERM", target],
        UnitOp::Enable => &["enable", target],
        UnitOp::Disable => &["disable", target],
    };
    v.iter().map(|s| s.to_string()).collect()
}

fn finish(o: crate::exec::Output, op: UnitOp, name: &str) -> Result<String, String> {
    if o.ok {
        Ok(format!("{name}: {} tamamlandı", op.label()))
    } else {
        Err(format!("{name}: {}", o.stderr.trim()))
    }
}

pub fn user_action(op: UnitOp, name: &str) -> Result<String, String> {
    let a = launchctl_args(op, &format!("{}/{name}", domain(Scope::User)));
    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
    finish(run_user("launchctl", &refs), op, name)
}

pub fn root_action(op: UnitOp, name: &str) -> Result<String, String> {
    let a = launchctl_args(op, &format!("system/{name}"));
    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
    finish(output(command("launchctl", &refs, true), TIMEOUT), op, name)
}
