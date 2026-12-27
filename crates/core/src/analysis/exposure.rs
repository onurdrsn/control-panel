/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/exposure.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Decides, per listening port, whether the active firewall lets   */
/*            the outside world in.                                           */
/*                                                                            */
/* ************************************************************************** */

//! Decides, per listening port, whether the active firewall lets the outside world in.

use super::Exposure;
use crate::model::{Firewall, Port, Security, Zone};

fn service_ports(s: &str) -> &'static [u16] {
    match s {
        "ssh" => &[22],
        "http" => &[80],
        "https" => &[443],
        "mdns" => &[5353],
        "dhcpv6-client" => &[546],
        "rdp" => &[3389],
        "vnc-server" => &[5900, 5901],
        "samba" => &[139, 445],
        "ipp" => &[631],
        "dns" => &[53],
        "ftp" => &[21],
        "cockpit" => &[9090],
        _ => &[],
    }
}

fn zone_applies(z: &Zone) -> bool {
    let iface = z.get("interfaces");
    let real_iface = !iface.is_empty() && !iface.starts_with("br-") && !iface.starts_with("docker");
    (z.default || real_iface) && z.name != "docker" && !(z.name == "trusted" && !z.default)
}

fn port_spec_matches(spec: &str, p: &Port) -> bool {
    let (range, proto) = spec.split_once('/').unwrap_or((spec, ""));
    if !proto.is_empty() && !p.proto.starts_with(proto) {
        return false;
    }
    let (a, b) = range.split_once('-').unwrap_or((range, range));
    (a.parse().unwrap_or(1)..=b.parse().unwrap_or(0)).contains(&p.port)
}

/// Reason the firewalld configuration admits `p`, or None if it is blocked.
pub fn port_allowed(fw: &Firewall, p: &Port) -> Option<String> {
    for z in fw.zones.iter().filter(|z| zone_applies(z)) {
        if z.get("target") == "ACCEPT" {
            return Some(format!("{} bölgesi her şeyi kabul ediyor", z.name));
        }
        for s in z.get("services").split_whitespace() {
            let kde = s == "kdeconnect" && (1714..=1764).contains(&p.port);
            if kde || service_ports(s).contains(&p.port) {
                return Some(format!("{s} servisi ({} bölgesi)", z.name));
            }
        }
        if let Some(spec) = z.get("ports").split_whitespace().find(|s| port_spec_matches(s, p)) {
            return Some(format!("{spec} portu ({} bölgesi)", z.name));
        }
    }
    None
}

/// One firewalld change needed to close a port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FwChange {
    RemoveService {
        zone: String,
        service: String,
    },
    RemovePort {
        zone: String,
        spec: String,
    },
    /// The zone accepts everything (or the rule is a range): add a reject rich rule instead.
    Reject {
        zone: String,
    },
}

/// Changes that make firewalld stop admitting `p` (empty when it is already blocked).
pub fn close_plan(fw: &Firewall, p: &Port) -> Vec<FwChange> {
    let mut plan = Vec::new();
    for z in fw.zones.iter().filter(|z| zone_applies(z)) {
        let zone = z.name.clone();
        if z.get("target") == "ACCEPT" {
            plan.push(FwChange::Reject { zone });
            continue;
        }
        for s in z.get("services").split_whitespace().filter(|s| service_ports(s).contains(&p.port)) {
            plan.push(FwChange::RemoveService { zone: zone.clone(), service: s.to_string() });
        }
        for spec in z.get("ports").split_whitespace().filter(|s| port_spec_matches(s, p)) {
            plan.push(if spec.contains('-') {
                FwChange::Reject { zone: zone.clone() }
            } else {
                FwChange::RemovePort { zone: zone.clone(), spec: spec.to_string() }
            });
        }
        if z.get("services").split_whitespace().any(|s| s == "kdeconnect") && (1714..=1764).contains(&p.port)
        {
            plan.push(FwChange::Reject { zone });
        }
    }
    plan.dedup();
    plan
}

/// Exposure of every externally listening port.
pub fn exposure(s: &Security) -> Vec<Exposure> {
    let firewalld = s.firewalls.iter().find(|f| f.name == "firewalld" && f.active);
    let other_active = s.firewalls.iter().find(|f| f.active && f.name != "firewalld" && f.name != "nftables");
    s.ports
        .iter()
        .filter(|p| p.public)
        .map(|p| {
            let (allowed, via) = if p.process.starts_with("docker-proxy") {
                (true, "Docker kendi kurallarıyla açar (firewalld'yi atlar)".to_string())
            } else if let Some(fw) = firewalld {
                port_allowed(fw, p).map(|v| (true, v)).unwrap_or((false, "güvenlik duvarı engelliyor".into()))
            } else if let Some(fw) = other_active {
                (true, format!("{} etkin — kurallarını kontrol edin", fw.name))
            } else {
                (true, "etkin güvenlik duvarı yok".into())
            };
            Exposure { port: p.clone(), allowed, via }
        })
        .collect()
}
