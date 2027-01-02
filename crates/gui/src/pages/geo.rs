/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/geo.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Location cell next to remote addresses: "TR · İstanbul · Türk   */
/*            Telekom", click opens the map.                                  */
/*                                                                            */
/* ************************************************************************** */

//! Location cell next to remote addresses: "TR · İstanbul · Türk Telekom", click opens the map.

use crate::app::App;
use crate::forms::{Modal, map::MapView};
use crate::i18n::tr;
use crate::theme::*;
use cp_core::model::Geo;
use eframe::egui::{self, RichText, Sense, Ui};
use egui_phosphor::regular as ic;
use std::net::IpAddr;

/// Address part of "1.2.3.4", "1.2.3.4:22", "[::1]:22" or "::ffff:1.2.3.4".
pub fn host(addr: &str) -> String {
    let a = addr.trim();
    if let Some(r) = a.strip_prefix('[') {
        return r.split(']').next().unwrap_or("").to_string();
    }
    let h = if a.matches(':').count() == 1 { a.split(':').next().unwrap_or(a) } else { a };
    h.strip_prefix("::ffff:").unwrap_or(h).to_string()
}

fn private(ip: &str) -> bool {
    ip.parse::<IpAddr>().is_ok_and(|a| !cp_platform::geo::is_public(&a))
}

/// Draw the location of `ip`; returns the location when the user clicked it.
pub fn cell(ui: &mut Ui, geos: &std::collections::HashMap<String, Geo>, ip: &str) -> Option<Geo> {
    let ip = host(ip);
    if private(&ip) {
        ui.label(RichText::new(tr(format!("{} yerel ağ", ic::HOUSE))).size(11.5).color(FAINT()));
        return None;
    }
    let Some(g) = geos.get(&ip) else {
        if ip.parse::<IpAddr>().is_ok() {
            ui.label(RichText::new(tr(format!("{} konum aranıyor…", ic::GLOBE))).size(11.5).color(FAINT()));
        }
        return None;
    };
    if g.source.is_empty() {
        ui.label(RichText::new(tr(format!("{} konum bilinmiyor", ic::GLOBE))).size(11.5).color(FAINT()));
        return None;
    }
    let mut text = String::new();
    if !g.country_code.is_empty() {
        text += &format!("{} · ", g.country_code);
    }
    text += &g.place();
    if !g.org.is_empty() {
        text += &format!(" · {}", cp_core::text::short(&g.org, 28));
    }
    let r = ui.add(
        egui::Label::new(RichText::new(tr(format!("{} {text}", ic::MAP_PIN))).size(12.0).color(PINK()))
            .sense(Sense::click()),
    );
    let r = r.on_hover_text(tr(format!("{}\n{}\nHaritada göstermek için tıklayın", g.place(), g.org)));
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r.clicked().then(|| g.clone())
}

/// Open the map window for a location.
pub fn show_map(app: &mut App, g: Geo) {
    app.dialog(Modal::Map(MapView::new(g)));
}

#[cfg(test)]
mod tests {
    #[test]
    fn host_is_extracted() {
        assert_eq!(super::host("1.2.3.4:22"), "1.2.3.4");
        assert_eq!(super::host("[2a00::1]:443"), "2a00::1");
        assert_eq!(super::host("::ffff:8.8.8.8"), "8.8.8.8");
        assert_eq!(super::host("2a00::1"), "2a00::1");
    }
}
