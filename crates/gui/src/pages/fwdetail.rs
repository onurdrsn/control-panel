/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/fwdetail.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Firewall-blocked packets explained: where it came from, what it */
/*            tried, why it was stopped.                                      */
/*                                                                            */
/* ************************************************************************** */

//! Firewall-blocked packets explained: where it came from, what it tried, why it was stopped.

use crate::app::Detail;
use crate::theme::*;
use cp_core::model::{Geo, KernelEvent};
use cp_core::parse::fwlog::{self, Packet, Target};
use cp_core::parse::net::is_public;
use egui_phosphor::regular as ic;
use std::collections::HashMap;

/// One-line meaning for the table, when the event is a firewall log.
pub fn summary(e: &KernelEvent) -> Option<String> {
    fwlog::parse(&e.message).map(|p| fwlog::summary(&p))
}

/// Public source addresses to geolocate.
pub fn sources(events: &[KernelEvent]) -> Vec<String> {
    let mut v: Vec<String> = events
        .iter()
        .filter_map(|e| fwlog::parse(&e.message))
        .map(|p| p.src)
        .filter(|s| is_public(s))
        .collect();
    v.sort();
    v.dedup();
    v
}

fn direction(p: &Packet) -> String {
    match (p.iface_in.is_empty(), p.iface_out.is_empty()) {
        (false, true) => format!("Gelen: dışarıdan bu bilgisayara ({} arayüzü)", p.iface_in),
        (true, false) => format!("Giden: bu bilgisayardan dışarıya ({} arayüzü)", p.iface_out),
        _ => format!("Yönlendirilen: {} → {}", p.iface_in, p.iface_out),
    }
}

fn source(p: &Packet, geo: Option<&Geo>) -> String {
    match (is_public(&p.src), geo) {
        (true, Some(g)) => format!("{} · İnternet · {} · {}", p.src, g.place(), g.org),
        (true, None) => format!("{} · İnternet", p.src),
        (false, _) => format!("{} · aynı yerel ağdaki bir cihaz", p.src),
    }
}

fn mac(p: &Packet) -> String {
    if p.src_mac.is_empty() {
        return String::new();
    }
    let kind = if fwlog::random_mac(&p.src_mac) {
        "rastgele/özel adres (telefon ve tabletlerin gizlilik özelliği)"
    } else {
        "cihazın kalıcı donanım adresi; modem arayüzündeki cihaz listesinden kim olduğu bulunabilir"
    };
    format!("{} · {kind}", p.src_mac)
}

fn destination(p: &Packet) -> String {
    match fwlog::target(p) {
        Target::Broadcast => format!("{} · yayın: ağdaki tüm cihazlara gönderilmiş", p.dst),
        Target::Multicast => format!("{} · çok noktaya yayın (keşif grubu)", p.dst),
        Target::Host => format!("{} · doğrudan bu bilgisayar", p.dst),
    }
}

fn port(p: &Packet) -> String {
    let Some(d) = p.dpt else { return String::new() };
    let svc = fwlog::service(&p.proto, d).unwrap_or(
        "bilinen bir servise ait değil; genellikle bir uygulamanın yerel ağdaki kendi keşif/eşleme portu",
    );
    format!("{}/{d} · {svc}", p.proto.to_lowercase())
}

/// Detail panel for a kernel event: firewall packets get the full explanation.
pub fn detail(e: &KernelEvent, all: &[KernelEvent], geos: &HashMap<String, Geo>) -> Detail {
    let Some(p) = fwlog::parse(&e.message) else {
        return Detail::new(&e.kind, ic::CPU, AMBER()).field("Zaman", &e.time).body(&e.message);
    };
    let same = all
        .iter()
        .filter_map(|x| fwlog::parse(&x.message))
        .filter(|x| x.src == p.src && x.dpt == p.dpt && x.proto == p.proto)
        .count();
    let body = format!(
        "{}\n\nNeden engellendi: {}\n\nHam kayıt:\n{}",
        fwlog::assessment(&p),
        fwlog::reason(&p.rule),
        e.message
    );
    Detail::new(fwlog::summary(&p), ic::SHIELD_WARNING, AMBER())
        .field("Zaman", &e.time)
        .field("Yön", direction(&p))
        .field("Kaynak", source(&p, geos.get(&p.src)))
        .field("Kaynak MAC", mac(&p))
        .field("Hedef", destination(&p))
        .field("Hedef port", port(&p))
        .field("Kaynak port", p.spt.map(|s| s.to_string()).unwrap_or_default())
        .field("Boyut", p.len.map(|l| format!("{l} bayt")).unwrap_or_default())
        .field("Gönderen sistem (tahmin)", p.ttl.and_then(fwlog::os_hint).unwrap_or_default())
        .field("Tekrar", format!("bu kaynaktan bu porta {same} kayıt"))
        .field("Kural", &p.rule)
        .body(body)
}
