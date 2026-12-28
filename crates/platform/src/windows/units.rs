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
use cp_core::model::{Scope, Unit, UnitDetail};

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
            trigger: String::new(),
        })
        .collect())
}

/// Service configuration and state as reported by `sc.exe`.
pub fn detail(_: Scope, name: &str) -> Result<UnitDetail, String> {
    let rows = ps::json(&format!(
        "Get-CimInstance Win32_Service -Filter \"Name='{}'\" | Select-Object DisplayName, Description, State, \
         StartMode, ProcessId, PathName, StartName",
        name.replace('\'', "")
    ));
    let r = rows.first().ok_or_else(|| format!("{name} bulunamadı"))?;
    let labels = [
        ("DisplayName", "Görünen ad"),
        ("Description", "Açıklama"),
        ("State", "Durum"),
        ("StartMode", "Başlangıç türü"),
        ("ProcessId", "Süreç (PID)"),
        ("StartName", "Çalıştığı hesap"),
        ("PathName", "Komut"),
    ];
    let props =
        labels.iter().map(|(k, l)| (l.to_string(), ps::s(r, k))).filter(|(_, v)| !v.is_empty()).collect();
    let qc = output(command("sc.exe", &["qc", name], false), TIMEOUT);
    Ok(UnitDetail {
        name: name.to_string(),
        props,
        file: qc.stdout,
        logs: "Windows servis günlükleri Olay Görüntüleyici > Windows Günlükleri > Sistem altındadır.".into(),
        path: ps::s(r, "PathName"),
        dropin: String::new(),
    })
}

pub fn user_action(_: UnitOp, _: &str) -> Result<String, String> {
    Err("Windows'ta kullanıcı servisleri yoktur".into())
}

fn sc(args: &[&str]) -> crate::exec::Output {
    output(command("sc.exe", args, false), TIMEOUT)
}

pub fn root_action(op: UnitOp, name: &str) -> Result<String, String> {
    let o = match op {
        // Windows services keep no "failed" latch to clear.
        UnitOp::ResetFailed => return Ok(format!("{name}: temizlenecek hata durumu yok")),
        UnitOp::Start => sc(&["start", name]),
        UnitOp::Stop => sc(&["stop", name]),
        UnitOp::Restart => {
            sc(&["stop", name]);
            std::thread::sleep(std::time::Duration::from_secs(2));
            sc(&["start", name])
        }
        UnitOp::Enable => sc(&["config", name, "start=", "auto"]),
        UnitOp::Disable => sc(&["config", name, "start=", "disabled"]),
        UnitOp::EnableNow => {
            sc(&["config", name, "start=", "auto"]);
            sc(&["start", name])
        }
        UnitOp::DisableNow => {
            sc(&["stop", name]);
            sc(&["config", name, "start=", "disabled"])
        }
    };
    if o.ok {
        Ok(format!("{name}: {} tamamlandı", op.label()))
    } else {
        Err(format!("{name}: {}{}", o.stdout.trim(), o.stderr.trim()))
    }
}
