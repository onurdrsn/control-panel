/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/firewall.rs                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Firewall tab (every installed firewall and its zones) and the   */
/*            listening-ports tab.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Firewall tab (every installed firewall and its zones) and the listening-ports tab.

use crate::app::{App, Detail};
use crate::pages::View;
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::Exposure;
use cp_core::model::{Feature, Firewall};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    if v.r.lacks(Feature::Firewall) {
        unavailable(ui, "Güvenlik duvarı bilgisi");
    }
    for fw in &v.r.security.firewalls {
        firewall(app, fw, ui);
        ui.add_space(8.0);
    }
}

fn firewall(app: &mut App, fw: &Firewall, ui: &mut Ui) {
    let (c, state) = match (fw.installed, fw.active) {
        (true, true) => (GREEN, "ETKİN"),
        (true, false) => (AMBER, "KAPALI"),
        _ => (FAINT, "KURULU DEĞİL"),
    };
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(ic::WALL).family(fill()).size(22.0).color(c));
            ui.label(title(&fw.name, 15.0));
            chip(ui, state, c);
            ui.label(dim(&fw.summary));
            if !fw.log_denied.is_empty() {
                ui.label(faint(format!("engellenenleri kaydet: {}", fw.log_denied)));
            }
        });
        for z in &fw.zones {
            ui.add_space(6.0);
            egui::CollapsingHeader::new(
                egui::RichText::new(format!("{}{}", z.name, if z.default { "  (varsayılan)" } else { "" }))
                    .family(semibold()),
            )
            .id_salt((&fw.name, &z.name))
            .default_open(z.default)
            .show(ui, |ui| zone(app, fw, z, ui));
        }
    });
}

fn zone(app: &mut App, fw: &Firewall, z: &cp_core::model::Zone, ui: &mut Ui) {
    egui::Grid::new((&fw.name, &z.name, "g")).num_columns(2).spacing([16.0, 5.0]).striped(true).show(
        ui,
        |ui| {
            for (k, v) in &z.fields {
                if !k.is_empty() {
                    ui.label(dim(k).size(12.0));
                }
                let r = ui.add(
                    egui::Label::new(
                        egui::RichText::new(if v.is_empty() { "—" } else { v }).monospace().size(12.0),
                    )
                    .sense(egui::Sense::click()),
                );
                if r.clicked() {
                    app.open(
                        Detail::new(format!("{} · {}", fw.name, z.name), ic::WALL, ACCENT)
                            .field("Alan", k)
                            .body(v),
                    );
                }
                ui.end_row();
            }
        },
    );
}

pub fn ports(app: &mut App, v: &View, ui: &mut Ui) {
    let ex = &v.a.exposure;
    let open = ex.iter().filter(|e| e.port.public && e.allowed).count();
    section(
        ui,
        ic::PLUGS,
        "Dinleyen portlar",
        &format!("{} port · {open} tanesi dışarıdan erişilebilir", ex.len()),
    );
    if ex.is_empty() {
        return empty(ui, "Dinleyen port yok.");
    }
    let cols: &[Col] =
        &[("Erişim", 130.0), ("Port", 90.0), ("Adres", 170.0), ("Program", 160.0), ("Güvenlik duvarı", 0.0)];
    let spec = TableSpec::new("ports", cols, 520.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        ex.iter().collect(),
        |e, c| match c {
            0 => format!("{}{}", e.port.public, e.allowed),
            1 => format!("{:05}", e.port.port),
            2 => e.port.addr.clone(),
            3 => e.port.process.clone(),
            _ => e.via.clone(),
        },
        |ui, c, e| match c {
            0 => {
                let (l, col) = exposure_label(e);
                chip(ui, l, col);
            }
            1 => {
                ui.label(strong(format!("{}/{}", e.port.port, e.port.proto), 13.0));
            }
            2 => mono(ui, &e.port.addr),
            3 => cell(ui, &e.port.process),
            _ => cell_dim(ui, &e.via),
        },
    );
    if let Some(e) = clicked {
        let (l, col) = exposure_label(e);
        let d = Detail::new(format!("Port {}/{}", e.port.port, e.port.proto), ic::PLUGS, col)
            .field("Durum", l)
            .field("Adres", &e.port.addr)
            .field("Program", &e.port.process)
            .field("PID", &e.port.pid)
            .field("Güvenlik duvarı", &e.via);
        app.open(d);
    }
}

fn exposure_label(e: &Exposure) -> (&'static str, egui::Color32) {
    match (e.port.public, e.allowed) {
        (true, true) => ("DIŞARI AÇIK", RED),
        (true, false) => ("ENGELLİ", GREEN),
        _ => ("YEREL", FAINT),
    }
}
