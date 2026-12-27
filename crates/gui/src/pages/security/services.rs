/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/services.rs                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Security-relevant services: protection, remote access and       */
/*            network exposure — with controls.                               */
/*                                                                            */
/* ************************************************************************** */

//! Security-relevant services: protection, remote access and network exposure — with controls.

use crate::app::{App, Detail};
use crate::pages::View;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, UnitOp};
use cp_core::model::{Scope, Service, ServiceCategory};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

const GROUPS: &[(ServiceCategory, &str, &str, &str)] = &[
    (ServiceCategory::Protection, ic::SHIELD_CHECK, "Koruma", "açık olması önerilir"),
    (ServiceCategory::Remote, ic::DESKTOP_TOWER, "Uzaktan erişim", "kullanmıyorsanız kapatın"),
    (ServiceCategory::Network, ic::NETWORK, "Ağ servisleri", "dışarıya hizmet verebilir"),
    (ServiceCategory::System, ic::GEAR, "Sistem", ""),
];

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    let mut req = None;
    for (cat, glyph, name, sub) in GROUPS {
        let list: Vec<&Service> = v.r.security.services.iter().filter(|s| s.category == *cat).collect();
        if list.is_empty() {
            continue;
        }
        section(ui, glyph, name, sub);
        for s in list {
            if let Some(a) = row(app, ui, s) {
                req = Some((a, s.clone()));
            }
        }
        ui.add_space(8.0);
    }
    ui.label(faint(
        "Değişikliklerin bu listeye yansıması için raporu yenileyin (F5). Tüm servisler için: \
        Yönetim › Servisler.",
    ));
    if let Some((a, s)) = req {
        let op = match &a {
            Action::Unit { op, .. } => *op,
            _ => return,
        };
        let body = format!(
            "{} ({}) için \"{}\" işlemi uygulanacak. Yönetici şifresi istenecek.",
            s.title,
            s.unit,
            op.label()
        );
        app.request(a, format!("{} — {}", op.label(), s.title), body, op.label());
    }
}

fn row(app: &mut App, ui: &mut Ui, s: &Service) -> Option<Action> {
    let mut req = None;
    let running = s.active == "active";
    let enabled = s.enabled == "enabled";
    let act = |op| Some(Action::Unit { scope: Scope::System, op, name: s.unit.clone() });
    let r = card_frame().inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            dot(
                ui,
                if !s.installed {
                    FAINT
                } else if running {
                    GREEN
                } else {
                    AMBER
                },
            );
            ui.label(title(&s.title, 13.5));
            ui.label(egui::RichText::new(&s.unit).monospace().size(11.5).color(FAINT));
            ui.label(dim(&s.description).size(12.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !s.installed {
                    chip(ui, "KURULU DEĞİL", FAINT);
                    return;
                }
                if switch(ui, enabled, matches!(s.enabled.as_str(), "enabled" | "disabled" | "manual"))
                    .on_hover_text("Açılışta başlat")
                    .clicked()
                {
                    req = act(if enabled { UnitOp::Disable } else { UnitOp::Enable });
                }
                ui.label(faint("açılışta"));
                if icon_button(ui, ic::STOP, "Durdur", RED, running).clicked() {
                    req = act(UnitOp::Stop);
                }
                if icon_button(ui, ic::PLAY, "Başlat", GREEN, !running).clicked() {
                    req = act(UnitOp::Start);
                }
                state_chip(ui, &s.active);
            });
        });
    });
    if r.response.interact(egui::Sense::click()).clicked() {
        app.open(detail(s));
    }
    req
}

fn detail(s: &Service) -> Detail {
    Detail::new(&s.title, ic::GEAR_SIX, if s.active == "active" { GREEN } else { DIM })
        .field("Birim", &s.unit)
        .field("Açıklama", &s.description)
        .field("Durum", &s.active)
        .field("Açılış", &s.enabled)
}
