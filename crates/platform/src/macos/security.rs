/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/macos/security.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: macOS security snapshot: sudoers, Directory Service accounts,   */
/*            firewall, SIP/Gatekeeper/FileVault.                             */
/*                                                                            */
/* ************************************************************************** */

//! macOS security snapshot: sudoers, Directory Service accounts, firewall, SIP/Gatekeeper/FileVault.

use crate::exec::{run, which};
use cp_core::model::{
    Account, Firewall, PasswordState, Security, Service, ServiceCategory as C, Setting, Status,
};
use cp_core::parse::{launchd, sshd};

const CURATED: &[(&str, &str, C, &str)] = &[
    ("com.openssh.sshd", "SSH (Uzak Giriş)", C::Remote, "Ağdan uzaktan giriş"),
    ("com.apple.screensharing", "Ekran Paylaşımı", C::Remote, "VNC ile uzaktan masaüstü"),
    ("com.apple.smbd", "Dosya Paylaşımı (SMB)", C::Network, "Windows dosya paylaşımı"),
    ("com.apple.ftp-proxy", "FTP vekili", C::Network, "FTP"),
    ("org.cups.cupsd", "CUPS", C::Network, "Yazıcı servisi"),
    ("com.apple.mDNSResponder", "Bonjour", C::Network, "Yerel ağda cihaz keşfi"),
    ("com.apple.alf", "Uygulama Güvenlik Duvarı", C::Protection, "Gelen bağlantıları uygulama bazında süzer"),
];

pub fn collect() -> Security {
    let (sudoers, sudoers_files) = crate::unix::sudoers::collect();
    let (accounts, admins) = accounts();
    let sshd_t = which("sshd").map(|b| run(&b, &["-T"])).unwrap_or_default();
    let ssh_on = run("launchctl", &["print", "system/com.openssh.sshd"]).contains("state = running");
    Security {
        sudoers,
        sudoers_files,
        admins,
        accounts,
        firewalls: firewalls(),
        services: services(),
        ports: launchd::lsof_listen(&run("lsof", &["-nP", "-iTCP", "-sTCP:LISTEN"])),
        cron: crate::unix::cron::collect(),
        ssh: sshd::evaluate(&sshd_t, if ssh_on { "active" } else { "inactive" }),
        system: system(),
        startup: super::startup::items(),
        ..Default::default()
    }
}

fn accounts() -> (Vec<Account>, Vec<String>) {
    let admins: Vec<String> = run("dscl", &[".", "-read", "/Groups/admin", "GroupMembership"])
        .split_whitespace()
        .skip(1)
        .map(String::from)
        .collect();
    let accounts = run("dscl", &[".", "-list", "/Users", "UniqueID"])
        .lines()
        .filter_map(|l| {
            let (name, uid) = l.split_once(char::is_whitespace)?;
            let uid: u32 = uid.trim().parse().ok()?;
            (!name.starts_with('_')).then(|| Account {
                name: name.into(),
                uid,
                admin: admins.iter().any(|a| a == name),
                uid0: uid == 0,
                can_login: uid >= 500,
                home: format!("/Users/{name}"),
                password: PasswordState::Unknown,
                ..Default::default()
            })
        })
        .collect();
    (accounts, admins)
}

fn firewalls() -> Vec<Firewall> {
    let alf = run("/usr/libexec/ApplicationFirewall/socketfilterfw", &["--getglobalstate"]);
    let pf = run("pfctl", &["-s", "info"]);
    vec![
        Firewall {
            name: "Uygulama Güvenlik Duvarı".into(),
            installed: !alf.is_empty(),
            active: alf.contains("enabled"),
            summary: alf.trim().into(),
            ..Default::default()
        },
        Firewall {
            name: "pf".into(),
            installed: which("pfctl").is_some(),
            active: pf.contains("Status: Enabled"),
            summary: pf.lines().next().unwrap_or("").into(),
            ..Default::default()
        },
    ]
}

fn services() -> Vec<Service> {
    let disabled = launchd::disabled(&run("launchctl", &["print-disabled", "system"]));
    CURATED
        .iter()
        .map(|(label, title, category, description)| {
            let p = run("launchctl", &["print", &format!("system/{label}")]);
            Service {
                unit: label.to_string(),
                title: title.to_string(),
                category: *category,
                description: description.to_string(),
                installed: !p.is_empty(),
                trigger: String::new(),
                active: if p.contains("state = running") { "active".into() } else { "inactive".into() },
                enabled: if disabled.iter().any(|d| d == label) {
                    "disabled".into()
                } else {
                    "enabled".into()
                },
            }
        })
        .collect()
}

fn setting(key: &str, title: &str, value: &str, good: bool, note: &str) -> Setting {
    let status = if good { Status::Good } else { Status::Warning };
    Setting {
        key: key.into(),
        title: title.into(),
        value: value.trim().into(),
        recommended: "açık".into(),
        status,
        note: note.into(),
    }
}

fn system() -> Vec<Setting> {
    let sip = run("csrutil", &["status"]);
    let gk = run("spctl", &["--status"]);
    let fv = run("fdesetup", &["status"]);
    vec![
        setting(
            "secureboot",
            "Sistem Bütünlüğü Koruması (SIP)",
            &sip,
            sip.contains("enabled"),
            "Sistem dosyalarını root'a karşı bile korur",
        ),
        setting(
            "disk_encryption",
            "Disk şifreleme (FileVault)",
            &fv,
            fv.contains("On"),
            "Bilgisayar çalınırsa verilerin okunmasını engeller",
        ),
        setting(
            "gatekeeper",
            "Gatekeeper",
            &gk,
            gk.contains("enabled"),
            "İmzasız uygulamaların açılmasını engeller",
        ),
    ]
}
