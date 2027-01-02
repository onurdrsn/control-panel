/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/security.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows security snapshot: accounts, firewall profiles,         */
/*            Defender, BitLocker, UAC, services, tasks.                      */
/*                                                                            */
/* ************************************************************************** */

//! Windows security snapshot: accounts, firewall profiles, Defender, BitLocker, UAC, services, tasks.

use super::ps;
use crate::exec::{run, which};
use cp_core::model::{
    Account, CronEntry, Firewall, PasswordState, Security, Service, ServiceCategory as C, Setting, Status,
};
use cp_core::parse::{net::netstat_listen, netaccounts, sshd, winreg};

const CURATED: &[(&str, &str, C, &str)] = &[
    ("WinDefend", "Microsoft Defender", C::Protection, "Virüs ve kötü amaçlı yazılım koruması"),
    ("mpssvc", "Windows Güvenlik Duvarı", C::Protection, "Gelen/giden bağlantı süzgeci"),
    ("wuauserv", "Windows Update", C::System, "Güvenlik güncellemeleri"),
    ("EventLog", "Olay Günlüğü", C::System, "Sistem ve güvenlik kayıtları"),
    ("TermService", "Uzak Masaüstü (RDP)", C::Remote, "Ağdan uzaktan masaüstü erişimi"),
    ("sshd", "OpenSSH sunucusu", C::Remote, "Ağdan uzaktan giriş"),
    ("WinRM", "WinRM", C::Remote, "Uzaktan PowerShell yönetimi"),
    ("RemoteRegistry", "Uzak Kayıt Defteri", C::Remote, "Kayıt defterine ağdan erişim (tehlikeli)"),
    ("AnyDesk", "AnyDesk", C::Remote, "Uzaktan masaüstü erişimi"),
    ("TeamViewer", "TeamViewer", C::Remote, "Uzaktan masaüstü erişimi"),
    ("LanmanServer", "Dosya Paylaşımı (SMB)", C::Network, "Klasör ve yazıcı paylaşımı"),
    ("Spooler", "Yazdırma Biriktiricisi", C::Network, "Yazıcı servisi"),
    ("com.docker.service", "Docker Desktop", C::Network, "Konteynerler"),
];

pub fn collect() -> Security {
    let (accounts, admins) = accounts();
    let sshd_t = which("sshd").map(|b| run(&b, &["-T"])).unwrap_or_default();
    let services = services();
    let ssh_on = services.iter().any(|s| s.unit == "sshd" && s.active == "active");
    Security {
        accounts,
        admins,
        firewalls: firewalls(),
        ssh: sshd::evaluate(&sshd_t, if ssh_on { "active" } else { "inactive" }),
        services,
        ports: ports(),
        cron: tasks(),
        system: system(),
        lockout: netaccounts::lockout(&run("net", &["accounts"])),
        startup: super::startup::items(),
        ..Default::default()
    }
}

fn accounts() -> (Vec<Account>, Vec<String>) {
    let admins: Vec<String> = ps::json("Get-LocalGroupMember -SID S-1-5-32-544 | Select-Object Name")
        .iter()
        .map(|m| ps::s(m, "Name").rsplit('\\').next().unwrap_or("").to_string())
        .collect();
    let accounts = ps::json(
        "Get-LocalUser | Select-Object Name, Enabled, PasswordRequired, PasswordLastSet, \
         @{n='Sid';e={$_.SID.Value}}",
    )
    .iter()
    .map(|u| {
        let name = ps::s(u, "Name");
        Account {
            admin: admins.contains(&name),
            can_login: ps::s(u, "Enabled") == "true",
            password: if ps::s(u, "PasswordRequired") == "false" {
                PasswordState::Empty
            } else {
                PasswordState::Set
            },
            last_change: cp_core::text::fmt_epoch(ps::date(u, "PasswordLastSet")),
            sid: ps::s(u, "Sid"),
            name,
            ..Default::default()
        }
    })
    .collect();
    (accounts, admins)
}

fn firewalls() -> Vec<Firewall> {
    let profiles = ps::json("Get-NetFirewallProfile | Select-Object Name, Enabled, DefaultInboundAction");
    let on = profiles.iter().filter(|p| ps::s(p, "Enabled") == "true" || ps::s(p, "Enabled") == "1").count();
    let fields = profiles
        .iter()
        .map(|p| {
            (
                ps::s(p, "Name"),
                format!("açık: {} · gelen: {}", ps::s(p, "Enabled"), ps::s(p, "DefaultInboundAction")),
            )
        })
        .collect();
    let zone = cp_core::model::Zone { name: "profiller".into(), default: true, fields };
    vec![Firewall {
        name: "Windows Güvenlik Duvarı".into(),
        installed: !profiles.is_empty(),
        active: on > 0,
        summary: format!("{on}/{} profil açık", profiles.len()),
        zones: vec![zone],
        log_denied: String::new(),
    }]
}

fn services() -> Vec<Service> {
    let names: Vec<String> = CURATED.iter().map(|c| format!("'{}'", c.0)).collect();
    let code = format!(
        "Get-Service -Name {} -ErrorAction SilentlyContinue | Select-Object Name, Status, StartType",
        names.join(",")
    );
    let found = ps::json(&code);
    CURATED
        .iter()
        .map(|(name, title, category, description)| {
            let f = found.iter().find(|s| ps::s(s, "Name").eq_ignore_ascii_case(name));
            let status = f.map(|s| ps::s(s, "Status")).unwrap_or_default();
            Service {
                unit: name.to_string(),
                title: title.to_string(),
                category: *category,
                description: description.to_string(),
                installed: f.is_some(),
                trigger: String::new(),
                active: if status == "4" || status == "Running" {
                    "active".into()
                } else {
                    "inactive".into()
                },
                enabled: match f.map(|s| ps::s(s, "StartType")).as_deref() {
                    Some("2") | Some("Automatic") => "enabled".into(),
                    Some("4") | Some("Disabled") => "disabled".into(),
                    Some(_) => "manual".into(),
                    None => String::new(),
                },
            }
        })
        .collect()
}

fn ports() -> Vec<cp_core::model::Port> {
    let mut v = netstat_listen(&run("netstat", &["-ano"]), false);
    let table = winreg::csv_table(&run("tasklist", &["/fo", "csv"]));
    for p in v.iter_mut() {
        if let Some(row) = table.iter().find(|r| r.get(1).is_some_and(|c| c.1 == p.pid)) {
            p.process = row[0].1.clone();
        }
    }
    v
}

/// Non-Microsoft scheduled tasks (the Windows counterpart of cron).
fn tasks() -> Vec<CronEntry> {
    winreg::csv_table(&run("schtasks", &["/query", "/fo", "csv", "/v"]))
        .into_iter()
        .filter_map(|row| {
            let g = |k: &str| row.iter().find(|(h, _)| h == k).map(|(_, v)| v.clone()).unwrap_or_default();
            let name = g("TaskName");
            (!name.starts_with("\\Microsoft\\") && !name.is_empty()).then(|| CronEntry {
                source: format!("Görev Zamanlayıcı {name}"),
                user: g("Run As User"),
                schedule: format!("{} · sonraki: {}", g("Schedule Type"), g("Next Run Time")),
                command: g("Task To Run"),
            })
        })
        .collect()
}

fn system() -> Vec<Setting> {
    let st = |good: bool| if good { Status::Good } else { Status::Warning };
    let sb = ps::script("Confirm-SecureBootUEFI").stdout.trim().to_string();
    let bl = run("manage-bde", &["-status", "C:"]);
    let bl_on = bl.contains("Protection On") || bl.contains("Koruma Açık");
    let mp = ps::json("Get-MpComputerStatus | Select-Object AntivirusEnabled, RealTimeProtectionEnabled");
    let rt = mp.first().is_some_and(|m| ps::s(m, "RealTimeProtectionEnabled") == "true");
    let uac = winreg::reg_values(&run(
        "reg",
        &["query", "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System", "/v", "EnableLUA"],
    ));
    let uac_on = uac.first().is_some_and(|v| v.2 == "0x1");
    let mk = |key: &str, title: &str, value: String, good: bool, note: &str| Setting {
        key: key.into(),
        title: title.into(),
        value,
        recommended: "açık".into(),
        status: st(good),
        note: note.into(),
    };
    vec![
        mk(
            "secureboot",
            "Güvenli Önyükleme (Secure Boot)",
            if sb.is_empty() { "bilinmiyor".into() } else { sb.clone() },
            sb == "True",
            "İmzasız önyükleyici çalışmasını engeller",
        ),
        mk(
            "disk_encryption",
            "Disk şifreleme (BitLocker)",
            if bl_on { "açık".into() } else { "kapalı".into() },
            bl_on,
            "Bilgisayar çalınırsa verilerin okunmasını engeller",
        ),
        mk(
            "defender",
            "Defender gerçek zamanlı koruma",
            if rt { "açık".into() } else { "kapalı".into() },
            rt,
            "",
        ),
        mk(
            "uac",
            "Kullanıcı Hesabı Denetimi (UAC)",
            if uac_on { "açık".into() } else { "kapalı".into() },
            uac_on,
            "Yönetici işlemleri için onay ister",
        ),
    ]
}
