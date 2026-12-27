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
use cp_core::model::{Scope, Unit};
use cp_core::parse::systemd;

const TYPES: &str = "--type=service,timer,socket";

pub fn list(scope: Scope) -> Result<Vec<Unit>, String> {
    let user: &[&str] = if scope == Scope::User { &["--user"] } else { &[] };
    let lu = [user, &["list-units", TYPES, "--all", "-o", "json", "--no-pager"]].concat();
    let uf = [user, &["list-unit-files", TYPES, "-o", "json", "--no-pager"]].concat();
    let a = run_user("systemctl", &lu);
    if !a.ok && a.stdout.is_empty() {
        return Err(format!("systemctl çalıştırılamadı: {}", a.stderr.trim()));
    }
    Ok(systemd::units(&a.stdout, &run_user("systemctl", &uf).stdout, scope))
}

fn args(op: UnitOp, name: &str) -> Vec<String> {
    vec![op.keyword().into(), "--no-ask-password".into(), "--".into(), name.into()]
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
