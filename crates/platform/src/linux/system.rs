/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/system.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Platform security settings on Linux: Secure Boot, disk          */
/*            encryption, lockdown, LSM, updates.                             */
/*                                                                            */
/* ************************************************************************** */

//! Platform security settings on Linux: Secure Boot, disk encryption, lockdown, LSM, updates.

use crate::exec::{run, which};
use crate::fsx::read_lossy;
use cp_core::model::{AccessControl, Setting, Status};
use cp_core::parse::packages::zypper_last_update;
use serde_json::Value;

fn setting(key: &str, title: &str, value: String, rec: &str, status: Status, note: &str) -> Setting {
    Setting {
        key: key.into(),
        title: title.into(),
        value,
        recommended: rec.into(),
        status,
        note: note.into(),
    }
}

fn good(ok: bool) -> Status {
    if ok { Status::Good } else { Status::Warning }
}

pub fn collect(m: &AccessControl) -> Vec<Setting> {
    let mut v = boot_and_disk();
    v.extend(access(m));
    v.push(setting(
        "update",
        "Son sistem güncellemesi",
        last_update(),
        "haftada bir",
        Status::Info,
        UPDATE_NOTE,
    ));
    v
}

fn boot_and_disk() -> Vec<Setting> {
    let sb = which("mokutil").map(|b| run(&b, &["--sb-state"])).unwrap_or_default();
    let sb_value = sb.lines().next().unwrap_or("bilinmiyor").to_string();
    let crypt = encrypted_devices();
    let disk = if crypt.is_empty() { "yok".to_string() } else { crypt.join(", ") };
    vec![
        setting(
            "secureboot",
            "Güvenli Önyükleme (Secure Boot)",
            sb_value,
            "enabled",
            good(sb.contains("enabled")),
            SB_NOTE,
        ),
        setting(
            "disk_encryption",
            "Disk şifreleme (LUKS)",
            disk,
            "açık (dizüstü)",
            good(!crypt.is_empty()),
            DISK_NOTE,
        ),
    ]
}

fn access(m: &AccessControl) -> Vec<Setting> {
    let aa = if m.apparmor_enabled { "etkin" } else { "kapalı" };
    let mac = format!("SELinux: {} · AppArmor: {aa}", m.selinux);
    let mac_status = if m.apparmor_enabled || m.selinux == "enforcing" { Status::Good } else { Status::Bad };
    let lock_ok = good(!m.lockdown.contains("[none]"));
    vec![
        setting(
            "lockdown",
            "Çekirdek kilidi (lockdown)",
            m.lockdown.clone(),
            "[integrity]",
            lock_ok,
            LOCK_NOTE,
        ),
        setting("lsm", "Güvenlik modülleri (LSM)", m.lsm.clone(), "", Status::Info, ""),
        setting("mac", "Zorunlu erişim denetimi", mac, "biri etkin", mac_status, ""),
    ]
}

const UPDATE_NOTE: &str = "paket yöneticisi geçmişi";
const SB_NOTE: &str = "İmzasız önyükleyici/çekirdek çalışmasını engeller";
const DISK_NOTE: &str = "Bilgisayar çalınırsa verilerin okunmasını engeller";
const LOCK_NOTE: &str = "Root'un bile çalışan çekirdeği değiştirmesini kısıtlar";

fn encrypted_devices() -> Vec<String> {
    let v: Value =
        serde_json::from_str(&run("lsblk", &["-J", "-o", "NAME,TYPE,FSTYPE"])).unwrap_or(Value::Null);
    let mut out = Vec::new();
    walk(&v["blockdevices"], &mut out);
    out
}

fn walk(v: &Value, out: &mut Vec<String>) {
    for d in v.as_array().into_iter().flatten() {
        if d["type"] == "crypt" || d["fstype"] == "crypto_LUKS" {
            out.push(d["name"].as_str().unwrap_or("").to_string());
        }
        walk(&d["children"], out);
    }
}

fn last_update() -> String {
    if let Some(t) = zypper_last_update(&read_lossy("/var/log/zypp/history")) {
        return t;
    }
    let apt = read_lossy("/var/log/apt/history.log");
    let apt_last =
        apt.lines().rev().find_map(|l| l.strip_prefix("Start-Date: ")).map(|s| s.replace("  ", " "));
    let pac = read_lossy("/var/log/pacman.log");
    let pac_last = pac
        .lines()
        .rev()
        .find(|l| l.contains("starting full system upgrade"))
        .and_then(|l| l.get(1..20))
        .map(|s| s.replace('T', " "));
    apt_last.or(pac_last).unwrap_or_else(|| "bilinmiyor".into())
}
