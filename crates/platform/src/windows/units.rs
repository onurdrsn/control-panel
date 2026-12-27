/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/units.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows service listing (CIM) and control (`sc.exe`, run        */
/*            elevated by the helper).                                        */
/*                                                                            */
/* ************************************************************************** */

//! Windows service listing (CIM) and control (`sc.exe`, run elevated by the helper).

use super::ps;
use crate::exec::{TIMEOUT, command, output};
use cp_core::action::UnitOp;
use cp_core::model::{Scope, Unit};

pub fn list(scope: Scope) -> Result<Vec<Unit>, String> {
    if scope == Scope::User {
        return Ok(Vec::new());
    }
    let rows =
        ps::json("Get-CimInstance Win32_Service | Select-Object Name, DisplayName, State, StartMode, Status");
    if rows.is_empty() {
        return Err("Servis listesi alınamadı (PowerShell)".into());
    }
    Ok(rows
        .iter()
        .map(|r| Unit {
            name: ps::s(r, "Name"),
            description: ps::s(r, "DisplayName"),
            kind: "service".into(),
            load: "loaded".into(),
            active: if ps::s(r, "State") == "Running" { "active".into() } else { "inactive".into() },
            sub: ps::s(r, "State").to_lowercase(),
            file_state: match ps::s(r, "StartMode").as_str() {
                "Auto" => "enabled".into(),
                "Disabled" => "disabled".into(),
                m => m.to_lowercase(),
            },
            scope: Scope::System,
        })
        .collect())
}

pub fn user_action(_: UnitOp, _: &str) -> Result<String, String> {
    Err("Windows'ta kullanıcı servisleri yoktur".into())
}

fn sc(args: &[&str]) -> crate::exec::Output {
    output(command("sc.exe", args, false), TIMEOUT)
}

pub fn root_action(op: UnitOp, name: &str) -> Result<String, String> {
    let o = match op {
        UnitOp::Start => sc(&["start", name]),
        UnitOp::Stop => sc(&["stop", name]),
        UnitOp::Restart => {
            sc(&["stop", name]);
            std::thread::sleep(std::time::Duration::from_secs(2));
            sc(&["start", name])
        }
        UnitOp::Enable => sc(&["config", name, "start=", "auto"]),
        UnitOp::Disable => sc(&["config", name, "start=", "disabled"]),
    };
    if o.ok {
        Ok(format!("{name}: {} tamamlandı", op.label()))
    } else {
        Err(format!("{name}: {}{}", o.stdout.trim(), o.stderr.trim()))
    }
}
