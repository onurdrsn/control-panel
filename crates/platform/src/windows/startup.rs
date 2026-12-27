/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/startup.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows startup entries (Run keys, Startup folders) toggled via */
/*            `StartupApproved`, like Task Manager.                           */
/*                                                                            */
/* ************************************************************************** */

//! Windows startup entries (Run keys, Startup folders) toggled via `StartupApproved`, like Task Manager.

use crate::elevate::ps_quote;
use crate::exec::{TIMEOUT, command, output, run};
use crate::fsx;
use cp_core::model::{Account, Scope, StartupItem};
use cp_core::parse::winreg::{approved_enabled, reg_values};
use std::path::PathBuf;

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN32: &str = "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved";

/// (hive, run key, approved sub-key)
const SOURCES: &[(&str, &str, &str)] =
    &[("HKCU", RUN, "Run"), ("HKLM", RUN, "Run"), ("HKLM", RUN32, "Run32")];

fn approved(hive: &str, sub: &str) -> Vec<(String, String, String)> {
    reg_values(&run("reg", &["query", &format!("{hive}\\{APPROVED}\\{sub}")]))
}

fn is_enabled(list: &[(String, String, String)], name: &str) -> bool {
    list.iter().find(|v| v.0 == name).map(|v| approved_enabled(&v.2)).unwrap_or(true)
}

fn scope(hive: &str) -> Scope {
    if hive == "HKCU" { Scope::User } else { Scope::System }
}

fn folders() -> Vec<(&'static str, PathBuf)> {
    let env = |k: &str| std::env::var(k).map(PathBuf::from).unwrap_or_default();
    let tail = "Microsoft\\Windows\\Start Menu\\Programs\\Startup";
    vec![("HKCU", env("APPDATA").join(tail)), ("HKLM", env("ProgramData").join(tail))]
}

pub fn items() -> Vec<StartupItem> {
    let mut res = Vec::new();
    for (hive, key, sub) in SOURCES {
        let ok = approved(hive, sub);
        for (name, _, data) in reg_values(&run("reg", &["query", &format!("{hive}\\{key}")])) {
            res.push(StartupItem {
                id: format!("{hive}|{sub}|{name}"),
                enabled: is_enabled(&ok, &name),
                name,
                command: data,
                comment: String::new(),
                scope: scope(hive),
                source: format!("Kayıt defteri {hive}\\…\\{sub}"),
                file: format!("{hive}\\{key}"),
            });
        }
    }
    for (hive, dir) in folders() {
        let ok = approved(hive, "StartupFolder");
        for f in fsx::entries(&dir).into_iter().filter(|f| fsx::name(f) != "desktop.ini") {
            let name = fsx::name(&f);
            res.push(StartupItem {
                id: format!("{hive}|StartupFolder|{name}"),
                enabled: is_enabled(&ok, &name),
                command: f.to_string_lossy().into_owned(),
                name,
                comment: String::new(),
                scope: scope(hive),
                source: "Başlangıç klasörü".into(),
                file: dir.to_string_lossy().into_owned(),
            });
        }
    }
    res
}

pub fn system_items(_: &[Account]) -> Vec<StartupItem> {
    items()
}

fn reg(args: &[&str]) -> Result<(), String> {
    let o = output(command("reg", args, false), TIMEOUT);
    if o.ok { Ok(()) } else { Err(o.stderr.trim().to_string()) }
}

/// Add or update a value under the current user's Run key.
pub fn save(it: &StartupItem, original: &str) -> Result<String, String> {
    let name = it.name.trim();
    if name.contains(['"', '|', '\\']) {
        return Err("Ad tırnak, | veya \\ içeremez".into());
    }
    let key = format!("HKCU\\{RUN}");
    if !original.is_empty() {
        let (hive, sub, old) = parse_id(original)?;
        if hive != "HKCU" || sub != "Run" {
            return Err("Yalnızca kendi Run kayıtlarınız düzenlenebilir".into());
        }
        if old != name {
            reg(&["delete", &key, "/v", old, "/f"])?;
        }
    }
    reg(&["add", &key, "/v", name, "/t", "REG_SZ", "/d", it.command.trim(), "/f"])?;
    Ok(format!("{name} kaydedildi"))
}

pub fn delete(id: &str) -> Result<String, String> {
    let (hive, sub, name) = parse_id(id)?;
    match (hive, sub) {
        ("HKCU", "Run") => {
            reg(&["delete", &format!("HKCU\\{RUN}"), "/v", name, "/f"]).map(|_| format!("{name} silindi"))
        }
        ("HKCU", "StartupFolder") => {
            let dir =
                folders().into_iter().find(|(h, _)| *h == "HKCU").map(|(_, d)| d).ok_or("klasör yok")?;
            std::fs::remove_file(dir.join(name)).map_err(|e| e.to_string())?;
            Ok(format!("{name} silindi"))
        }
        _ => {
            toggle(id, false)?;
            Ok(format!("{name}: sistem kaydı kapatıldı (silmek yönetici yetkisi ister)"))
        }
    }
}

/// Parse and validate an item id: `HIVE|Run|Run32|StartupFolder|value name`.
fn parse_id(id: &str) -> Result<(&str, &str, &str), String> {
    let mut p = id.splitn(3, '|');
    let (hive, sub, name) = (p.next().unwrap_or(""), p.next().unwrap_or(""), p.next().unwrap_or(""));
    let bad = name.is_empty() || name.contains(['"', '\'', '\n', '\r', '|']);
    if !["HKCU", "HKLM"].contains(&hive) || !["Run", "Run32", "StartupFolder"].contains(&sub) || bad {
        return Err(format!("geçersiz kayıt: {id}"));
    }
    Ok((hive, sub, name))
}

pub fn toggle(id: &str, enable: bool) -> Result<(), String> {
    let (hive, sub, name) = parse_id(id)?;
    let data = if enable { "020000000000000000000000" } else { "030000000000000000000000" };
    let key = format!("{hive}\\{APPROVED}\\{sub}");
    let args = ["add", key.as_str(), "/v", name, "/t", "REG_BINARY", "/d", data, "/f"];
    let o = if hive == "HKCU" {
        output(command("reg", &args, false), TIMEOUT)
    } else {
        let list: Vec<String> = args.iter().map(|a| ps_quote(&format!("\"{a}\""))).collect();
        let ps = format!(
            "$p = Start-Process reg.exe -ArgumentList @({}) -Verb RunAs -WindowStyle Hidden -Wait -PassThru; \
                exit $p.ExitCode",
            list.join(",")
        );
        output(
            command("powershell", &["-NoProfile", "-NonInteractive", "-Command", &ps], false),
            std::time::Duration::from_secs(600),
        )
    };
    if o.ok { Ok(()) } else { Err(format!("{name}: {}", o.stderr.trim())) }
}
