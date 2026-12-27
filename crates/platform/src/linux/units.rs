/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/units.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: systemd unit listing and control on Linux.                      */
/*                                                                            */
/* ************************************************************************** */

//! systemd unit listing and control on Linux.

use crate::exec::{TIMEOUT, command, output, run_user};
use cp_core::action::UnitOp;
use cp_core::model::{Scope, Unit, UnitDetail};
use cp_core::parse::{systemd, unit_detail};

const TYPES: &str = "--type=service,timer,socket";

pub fn list(scope: Scope) -> Result<Vec<Unit>, String> {
    let user: &[&str] = if scope == Scope::User { &["--user"] } else { &[] };
    let lu = [user, &["list-units", TYPES, "--all", "-o", "json", "--no-pager"]].concat();
    let uf = [user, &["list-unit-files", TYPES, "-o", "json", "--no-pager"]].concat();
    let a = run_user("systemctl", &lu);
    if !a.ok && a.stdout.is_empty() {
        return Err(format!("systemctl çalıştırılamadı: {}", a.stderr.trim()));
    }
    let mut v = systemd::units(&a.stdout, &run_user("systemctl", &uf).stdout, scope);
    let socks = run_user("systemctl", &[user, &["list-sockets", "-o", "json", "--no-pager"]].concat());
    let tims = run_user("systemctl", &[user, &["list-timers", "-o", "json", "--no-pager"]].concat());
    systemd::apply_triggers(&mut v, &systemd::triggers(&socks.stdout, &tims.stdout));
    Ok(v)
}

/// Properties, unit file and recent journal of one unit (read without privileges).
pub fn detail(scope: Scope, name: &str) -> Result<UnitDetail, String> {
    let user: &[&str] = if scope == Scope::User { &["--user"] } else { &[] };
    let show = run_user(
        "systemctl",
        &[user, &["show", "--no-pager", "-p", unit_detail::PROPS, "--", name]].concat(),
    );
    if !show.ok {
        return Err(format!("{name}: {}", show.stderr.trim()));
    }
    let props = unit_detail::props(&show.stdout);
    let file = run_user("systemctl", &[user, &["cat", "--no-pager", "--", name]].concat());
    let jflag = if scope == Scope::User { "--user-unit" } else { "--unit" };
    let logs = run_user("journalctl", &[jflag, name, "-n", "200", "--no-pager", "-o", "short-iso"]);
    let logs = match (logs.stdout.trim().is_empty(), logs.ok) {
        (false, _) => logs.stdout,
        (true, true) => "Bu birim için günlük kaydı yok.".into(),
        (true, false) => format!("Günlük okunamadı: {}", logs.stderr.trim()),
    };
    let dropin = format!("/etc/systemd/system/{name}.d/50-control-panel.conf");
    Ok(UnitDetail {
        name: name.to_string(),
        props: unit_detail::rows(&show.stdout),
        file: if file.ok { file.stdout } else { file.stderr },
        logs,
        path: props.get("FragmentPath").cloned().unwrap_or_default(),
        dropin: if std::path::Path::new(&dropin).is_file() { dropin } else { String::new() },
    })
}

fn args(op: UnitOp, name: &str) -> Vec<String> {
    let mut v: Vec<String> = op.systemctl_args().iter().map(|s| s.to_string()).collect();
    v.extend(["--no-ask-password".into(), "--".into(), name.into()]);
    v
}

fn finish(o: crate::exec::Output, op: UnitOp, name: &str) -> Result<String, String> {
    if o.ok {
        Ok(format!("{name}: {} tamamlandı", op.label()))
    } else {
        Err(format!("{name}: {}", o.stderr.trim()))
    }
}

pub fn user_action(op: UnitOp, name: &str) -> Result<String, String> {
    let mut a = vec!["--user".to_string()];
    a.extend(args(op, name));
    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
    finish(run_user("systemctl", &refs), op, name)
}

pub fn root_action(op: UnitOp, name: &str) -> Result<String, String> {
    let a = args(op, name);
    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
    finish(output(command("systemctl", &refs, true), TIMEOUT), op, name)
}
