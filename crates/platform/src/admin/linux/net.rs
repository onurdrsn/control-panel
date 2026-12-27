/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/linux/net.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Network-side actions: closing/opening ports in the firewall,    */
/*            firewall power, logging, promiscuous mode.                      */
/*                                                                            */
/* ************************************************************************** */

//! Network-side actions: closing/opening ports in the firewall, firewall power, logging, promiscuous mode.

use super::super::sh;
use crate::exec::which;
use crate::linux::firewall;
use cp_core::action::Proto;
use cp_core::analysis::{FwChange, close_plan};
use cp_core::model::Port;

fn fwcmd() -> Result<String, String> {
    which("firewall-cmd").ok_or_else(|| "firewall-cmd bulunamadı".into())
}

/// Run a firewall-cmd change both now and permanently.
fn both(fc: &str, args: &[&str]) -> Result<(), String> {
    sh(fc, args)?;
    let perm: Vec<&str> = std::iter::once("--permanent").chain(args.iter().copied()).collect();
    sh(fc, &perm).map(|_| ())
}

fn rich(port: u16, proto: Proto, family: &str) -> String {
    format!("rule family=\"{family}\" port port=\"{port}\" protocol=\"{}\" reject", proto.keyword())
}

fn apply(fc: &str, change: &FwChange, port: u16, proto: Proto) -> Result<String, String> {
    match change {
        FwChange::RemoveService { zone, service } => {
            both(fc, &[&format!("--zone={zone}"), &format!("--remove-service={service}")])?;
            Ok(format!("{zone}: {service} servisi kaldırıldı"))
        }
        FwChange::RemovePort { zone, spec } => {
            both(fc, &[&format!("--zone={zone}"), &format!("--remove-port={spec}")])?;
            Ok(format!("{zone}: {spec} kaldırıldı"))
        }
        FwChange::Reject { zone } => {
            for fam in ["ipv4", "ipv6"] {
                both(
                    fc,
                    &[&format!("--zone={zone}"), &format!("--add-rich-rule={}", rich(port, proto, fam))],
                )?;
            }
            Ok(format!("{zone}: {port}/{} reddetme kuralı eklendi", proto.keyword()))
        }
    }
}

fn firewalld_port(close: bool, port: u16, proto: Proto) -> Result<String, String> {
    let fc = fwcmd()?;
    let fw = firewall::collect().into_iter().find(|f| f.name == "firewalld").unwrap_or_default();
    let spec = format!("{port}/{}", proto.keyword());
    if close {
        let p = Port { proto: proto.keyword().into(), port, public: true, ..Default::default() };
        let plan = close_plan(&fw, &p);
        if plan.is_empty() {
            return Ok(format!("{spec} zaten engelli"));
        }
        let done: Result<Vec<String>, String> = plan.iter().map(|c| apply(&fc, c, port, proto)).collect();
        return done.map(|v| format!("{spec} kapatıldı: {}", v.join(" · ")));
    }
    for z in fw.zones.iter().filter(|z| z.default) {
        for fam in ["ipv4", "ipv6"] {
            let _ = both(
                &fc,
                &[&format!("--zone={}", z.name), &format!("--remove-rich-rule={}", rich(port, proto, fam))],
            );
        }
        both(&fc, &[&format!("--zone={}", z.name), &format!("--add-port={spec}")])?;
    }
    Ok(format!("{spec} varsayılan bölgede açıldı"))
}

/// Close (or open) a port in whichever firewall is running.
pub fn port(close: bool, port: u16, proto: Proto) -> Result<String, String> {
    if sh("systemctl", &["is-active", "--quiet", "firewalld.service"]).is_ok() {
        return firewalld_port(close, port, proto);
    }
    if let Some(ufw) = which("ufw").filter(|u| sh(u, &["status"]).is_ok_and(|s| s.contains("Status: active")))
    {
        let spec = format!("{port}/{}", proto.keyword());
        sh(&ufw, &[if close { "deny" } else { "allow" }, &spec])?;
        return Ok(format!("UFW: {spec} {}", if close { "engellendi" } else { "açıldı" }));
    }
    Err("Çalışan bir güvenlik duvarı yok. Portu kapatmak için ya güvenlik duvarını açın ya da portu \
         dinleyen programı/servisi durdurun."
        .into())
}

/// Turn the firewall on or off (firewalld preferred, ufw otherwise).
pub fn power(on: bool) -> Result<String, String> {
    if which("firewall-cmd").is_some() {
        let op = if on { "enable" } else { "disable" };
        sh("systemctl", &[op, "--now", "firewalld.service"])?;
        return Ok(format!("firewalld {}", if on { "açıldı" } else { "kapatıldı" }));
    }
    if let Some(ufw) = which("ufw") {
        let args: &[&str] = if on { &["--force", "enable"] } else { &["disable"] };
        sh(&ufw, args)?;
        return Ok(format!("UFW {}", if on { "açıldı" } else { "kapatıldı" }));
    }
    Err("Kurulu güvenlik duvarı yok (firewalld veya ufw kurun)".into())
}

/// Log (or stop logging) rejected packets so port scans become visible.
pub fn log_denied(value: &str) -> Result<String, String> {
    sh(&fwcmd()?, &[&format!("--set-log-denied={value}")])?;
    Ok(format!("Engellenen bağlantı kaydı: {value}"))
}

pub fn promisc_off(iface: &str) -> Result<String, String> {
    sh("ip", &["link", "set", "dev", iface, "promisc", "off"])?;
    Ok(format!("{iface}: dinleme (promiscuous) modu kapatıldı"))
}
