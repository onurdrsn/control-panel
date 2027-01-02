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

use crate::app::exec::ADMIN;
use crate::app::{App, Detail};
use crate::pages::{View, install};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::choices::LOG_DENIED;
use cp_core::action::{Action, Priv};
use cp_core::model::{Feature, Firewall};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    if v.r.lacks(Feature::Firewall) {
        unavailable(ui, false, "Güvenlik duvarı bilgisi");
    }
    for fw in &v.r.security.firewalls {
        firewall(app, fw, ui);
        ui.add_space(8.0);
    }
}

fn firewall(app: &mut App, fw: &Firewall, ui: &mut Ui) {
    let (c, state) = match (fw.installed, fw.active) {
        (true, true) => (GREEN(), "ETKİN"),
        (true, false) => (AMBER(), "KAPALI"),
        _ => (FAINT(), "KURULU DEĞİL"),
    };
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr(ic::WALL)).family(fill()).size(22.0).color(c));
            ui.label(title(&fw.name, 15.0));
            chip(ui, state, c);
            ui.label(dim(&fw.summary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| power(app, fw, ui));
        });
        if fw.name == "firewalld" && fw.installed && fw.active {
            log_denied(app, fw, ui);
        }
        for z in &fw.zones {
            ui.add_space(6.0);
            egui::CollapsingHeader::new(
                egui::RichText::new(tr(format!(
                    "{}{}",
                    z.name,
                    if z.default { "  (varsayılan)" } else { "" }
                )))
                .family(semibold()),
            )
            .id_salt((&fw.name, &z.name))
            .default_open(z.default)
            .show(ui, |ui| zone(app, fw, z, ui));
        }
    });
}

/// Catalog id of a firewall that can be installed with one click.
fn tool_id(fw: &Firewall) -> Option<&'static str> {
    match fw.name.as_str() {
        "firewalld" => Some("firewalld"),
        "ufw" | "UFW" => Some("ufw"),
        _ => None,
    }
}

/// On/off switch (or install button) for a firewall.
fn power(app: &mut App, fw: &Firewall, ui: &mut Ui) {
    if !ADMIN {
        return;
    }
    if !fw.installed {
        if let Some(id) = tool_id(fw) {
            install::for_tool(app, ui, id);
        }
        return;
    }
    let tip = if fw.active {
        "Güvenlik duvarını kapat"
    } else {
        "Güvenlik duvarını aç (açılışta da başlar)"
    };
    if switch(ui, fw.active, true).on_hover_text(tr(tip)).clicked() {
        let on = !fw.active;
        let body = if on {
            format!(
                "{} açılacak ve açılışta otomatik başlayacak. Varsayılan bölge kuralları uygulanır.",
                fw.name
            )
        } else {
            format!("{} kapatılacak: bilgisayarınızdaki bütün dinleyen portlar ağa açık kalır.", fw.name)
        };
        let a = Action::admin(
            Priv::Firewall { on },
            format!("{} {}", fw.name, if on { "açıldı" } else { "kapatıldı" }),
        );
        app.request(
            a,
            format!("Güvenlik duvarı — {}", if on { "aç" } else { "kapat" }),
            body,
            if on { "Aç" } else { "Kapat" },
        );
    }
    ui.label(faint(if fw.active { "açık" } else { "kapalı" }));
}

/// firewalld: log rejected packets (makes port scans visible to the threat analysis).
fn log_denied(app: &mut App, fw: &Firewall, ui: &mut Ui) {
    let labels = ["hepsi", "tekil (unicast)", "yayın", "çoklu yayın", "kapalı"];
    let mut v = if fw.log_denied.is_empty() { "off".to_string() } else { fw.log_denied.clone() };
    ui.horizontal(|ui| {
        ui.label(icon(ic::NOTE_PENCIL, 14.0, DIM()));
        ui.label(dim("Engellenen bağlantıları kaydet").size(12.5));
        if choice(ui, "log-denied", &mut v, LOG_DENIED, &labels) {
            let a = Action::admin(
                Priv::LogDenied { value: v.clone() },
                format!("Engellenen bağlantı kaydı: {v}"),
            );
            app.request(
                a,
                "Engellenen bağlantı kaydı".into(),
                format!("firewalld --set-log-denied={v}"),
                "Uygula",
            );
        }
        ui.label(faint("port taramalarını tespit etmek için \"hepsi\" önerilir").size(11.5));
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
                        egui::RichText::new(tr(if v.is_empty() { "—" } else { v })).monospace().size(12.0),
                    )
                    .sense(egui::Sense::click()),
                );
                if r.clicked() {
                    app.open(
                        Detail::new(format!("{} · {}", fw.name, z.name), ic::WALL, ACCENT())
                            .field("Alan", k)
                            .body(v),
                    );
                }
                ui.end_row();
            }
        },
    );
}
