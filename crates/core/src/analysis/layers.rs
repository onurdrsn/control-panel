/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/layers.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Protection-layer tiles shown on the overview (firewall, MAC,    */
/*            audit, integrity …).                                            */
/*                                                                            */
/* ************************************************************************** */

//! Protection-layer tiles shown on the overview (firewall, MAC, audit, integrity …).

use super::{Ctx, Layer, SecTab, Sev, Target, Topic};
use crate::model::{IntegrityState, Risk, Status};

fn layer(name: &'static str, topic: Topic, sev: Sev, value: String, tab: SecTab) -> Layer {
    Layer { name, topic, sev, value, target: Target::Security(tab) }
}

fn ok_if(cond: bool, bad: Sev) -> Sev {
    if cond { Sev::Ok } else { bad }
}

pub(super) fn layers(ctx: &Ctx) -> Vec<Layer> {
    let mut v = defenses(ctx);
    v.extend(platform(ctx));
    v
}

/// Firewall, mandatory access control, audit, integrity and sudo.
fn defenses(ctx: &Ctx) -> Vec<Layer> {
    let s = &ctx.r.security;
    let audit_on = s.services.iter().any(|x| x.unit == "auditd.service" && x.active == "active");
    let any_fw = s.firewalls.iter().any(|x| x.active && x.name != "nftables");
    let fw_text = s.firewalls.iter().find(|x| x.active).map(|x| x.summary.clone()).unwrap_or("kapalı".into());
    let sudo_ok = !s.sudoers.iter().any(|x| x.risk == Risk::Critical);
    let sudo_text = if sudo_ok { "şifre istiyor" } else { "ŞİFRESİZ kural var" };
    let enforce = s.access.profiles.iter().filter(|p| p.mode == "enforce").count();
    let mac_on = s.access.apparmor_enabled || s.access.selinux == "enforcing";
    let rules = format!("{} kural", s.audit_rules.len());
    vec![
        layer("Güvenlik duvarı", Topic::Firewall, ok_if(any_fw, Sev::Crit), fw_text, SecTab::Firewall),
        layer(
            "Erişim denetimi",
            Topic::AccessControl,
            ok_if(mac_on, Sev::Warn),
            format!("{enforce} profil zorunlu"),
            SecTab::Access,
        ),
        layer("Denetim (audit)", Topic::Audit, ok_if(audit_on, Sev::Warn), rules, SecTab::Services),
        integrity(ctx),
        layer("sudo", Topic::Sudo, ok_if(sudo_ok, Sev::Crit), sudo_text.into(), SecTab::Privileges),
    ]
}

/// Secure Boot, disk encryption, SYN cookies and fail2ban.
fn platform(ctx: &Ctx) -> Vec<Layer> {
    let s = &ctx.r.security;
    let sys = |k: &str| s.system.iter().find(|x| x.key == k).cloned().unwrap_or_default();
    let (sb, disk) = (sys("secureboot"), sys("disk_encryption"));
    let syn = s.kernel.iter().any(|k| k.key.ends_with("tcp_syncookies") && k.value == "1");
    let syn_text = if syn { "açık" } else { "kapalı" };
    vec![
        layer(
            "Secure Boot",
            Topic::SecureBoot,
            ok_if(sb.status == Status::Good, Sev::Warn),
            sb.value,
            SecTab::System,
        ),
        layer(
            "Disk şifreleme",
            Topic::Disk,
            ok_if(disk.status == Status::Good, Sev::Warn),
            disk.value,
            SecTab::System,
        ),
        layer("SYN koruması", Topic::Syn, ok_if(syn, Sev::Warn), syn_text.into(), SecTab::Kernel),
        fail2ban(ctx),
        lockout(ctx),
    ]
}

/// Windows counterpart of fail2ban.
fn lockout(ctx: &Ctx) -> Layer {
    let p = ctx.r.security.lockout.clone().unwrap_or_default();
    let text = match p.threshold {
        0 => "kapalı".into(),
        n => format!("{n} yanlış şifreden sonra"),
    };
    layer("Hesap kilitleme", Topic::Lockout, ok_if(p.threshold > 0, Sev::Warn), text, SecTab::Accounts)
}

fn integrity(ctx: &Ctx) -> Layer {
    let (sev, v) = match ctx.r.activity.integrity.state {
        IntegrityState::Clean => (Sev::Ok, "temiz"),
        IntegrityState::Differences => (Sev::Crit, "fark var"),
        IntegrityState::Interrupted => (Sev::Warn, "yarım kaldı"),
        IntegrityState::Missing => (Sev::Info, "kurulu değil"),
        IntegrityState::Unknown => (Sev::Warn, "bilinmiyor"),
    };
    layer("Bütünlük (AIDE)", Topic::Integrity, sev, v.into(), SecTab::Services)
}

fn fail2ban(ctx: &Ctx) -> Layer {
    let s = &ctx.r.security;
    let on = s.services.iter().any(|x| x.unit == "fail2ban.service" && x.active == "active");
    let ssh = s.services.iter().any(|x| x.unit == "sshd.service" && x.active == "active");
    let sev = if on {
        Sev::Ok
    } else if ssh {
        Sev::Warn
    } else {
        Sev::Info
    };
    layer(
        "fail2ban",
        Topic::Fail2ban,
        sev,
        if on { "çalışıyor" } else { "kurulu değil" }.into(),
        SecTab::Services,
    )
}
