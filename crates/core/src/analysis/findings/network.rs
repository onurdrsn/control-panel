/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/findings/network.rs                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Network rules: firewall presence and logging, exposed ports,    */
/*            remote-access services, SSH.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Network rules: firewall presence and logging, exposed ports, remote-access services, SSH.

use crate::analysis::{Ctx, Finding, SecTab, Sev, Target, finding};
use crate::model::{ServiceCategory, Status};

pub(super) fn rules(ctx: &Ctx, f: &mut Vec<Finding>) {
    firewall(ctx, f);
    for e in ctx.exposure.iter().filter(|e| e.allowed) {
        let sev = if e.port.process.starts_with("docker") { Sev::Warn } else { Sev::Info };
        let p = &e.port;
        let t = format!(
            "Dışarıya açık port {}/{} ({})",
            p.port,
            p.proto,
            if p.process.is_empty() { "?" } else { &p.process }
        );
        f.push(finding(sev, "Ağ", t, e.via.clone(), Target::Security(SecTab::Ports)));
    }
    let s = &ctx.r.security;
    for sv in s.services.iter().filter(|x| x.category == ServiceCategory::Remote && x.active == "active") {
        let t = format!("{} çalışıyor", sv.title);
        f.push(finding(
            Sev::Warn,
            "Uzaktan erişim",
            t,
            sv.description.clone(),
            Target::Security(SecTab::Services),
        ));
    }
    ssh(ctx, f);
}

fn firewall(ctx: &Ctx, f: &mut Vec<Finding>) {
    let s = &ctx.r.security;
    if s.firewalls.is_empty() {
        return;
    }
    let tab = Target::Security(SecTab::Firewall);
    if !s.firewalls.iter().any(|x| x.active && x.name != "nftables") {
        f.push(finding(
            Sev::Crit,
            "Güvenlik duvarı",
            "Etkin güvenlik duvarı yok".into(),
            "Hiçbir güvenlik duvarı çalışmıyor".into(),
            tab,
        ));
    }
    if s.firewalls.iter().any(|x| x.name == "firewalld" && x.active && x.log_denied == "off") {
        let d = "Port tarama/saldırı görmek için: firewall-cmd --set-log-denied=all";
        f.push(finding(
            Sev::Info,
            "Güvenlik duvarı",
            "Engellenen bağlantılar kaydedilmiyor".into(),
            d.into(),
            tab,
        ));
    }
}

fn ssh(ctx: &Ctx, f: &mut Vec<Finding>) {
    let s = &ctx.r.security;
    let tab = Target::Security(SecTab::Ssh);
    for st in s.ssh.iter().filter(|x| x.status == Status::Bad) {
        f.push(finding(Sev::Crit, "SSH", format!("SSH: {} = {}", st.title, st.value), String::new(), tab));
    }
    let on = s.ssh.first().map(|x| x.value == "active").unwrap_or(false);
    if on && s.ssh.iter().any(|x| x.key == "passwordauthentication" && x.value == "yes") {
        let d = "Kaba kuvvet saldırılarına açık; anahtar kullanın";
        f.push(finding(Sev::Warn, "SSH", "SSH şifreyle girişe izin veriyor".into(), d.into(), tab));
    }
}
