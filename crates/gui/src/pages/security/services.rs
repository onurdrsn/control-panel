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

use crate::app::App;
use crate::app::exec::ADMIN;
use crate::forms::{Modal, unit_view::UnitView};
use crate::pages::View;
use crate::pages::install;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, UnitOp};
use cp_core::model::{Scope, Service, ServiceCategory, Unit};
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
            if let Some(op) = row(app, ui, s) {
                req = Some((op, s.clone()));
            }
        }
        ui.add_space(8.0);
    }
    ui.label(faint(
        "Bir servise tıklayınca ayrıntı, unit dosyası ve günlükleri açılır. Tüm servisler: Yönetim › Servisler.",
    ));
    if let Some((op, s)) = req {
        let body = format!(
            "{} ({}) için \"{}\" uygulanacak. Yönetici şifresi istenecek.",
            s.title,
            s.unit,
            op.label()
        );
        let a = Action::Unit { scope: Scope::System, op, name: s.unit.clone() };
        app.request(a, format!("{} — {}", op.label(), s.title), body, op.label());
    }
}

/// The service as a unit, for the detail window.
pub fn as_unit(s: &Service) -> Unit {
    Unit {
        name: s.unit.clone(),
        description: s.title.clone(),
        kind: "service".into(),
        load: "loaded".into(),
        active: s.active.clone(),
        file_state: s.enabled.clone(),
        scope: Scope::System,
        trigger: s.trigger.clone(),
        ..Default::default()
    }
}

/// Status chip: running, ready on a socket, stopped, failed.
pub fn status(ui: &mut Ui, s: &Service) {
    if s.is_on_demand() {
        chip(ui, "SOKETLE HAZIR", TEAL())
            .on_hover_text(tr(format!("Şu an çalışmıyor; {} etkin, ilk istekte başlar.", s.trigger)));
    } else {
        state_chip(ui, &s.active);
    }
}

fn color(s: &Service) -> egui::Color32 {
    match () {
        _ if !s.installed => FAINT(),
        _ if s.is_running() => GREEN(),
        _ if s.is_on_demand() => TEAL(),
        _ if s.active == "failed" => RED(),
        _ => AMBER(),
    }
}

fn row(app: &mut App, ui: &mut Ui, s: &Service) -> Option<UnitOp> {
    let mut req = None;
    let on = s.is_running() || s.is_on_demand();
    let enabled = s.enabled == "enabled";
    card_frame().inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            dot(ui, color(s));
            let name = ui.add(egui::Label::new(title(&s.title, 13.5)).sense(egui::Sense::click()));
            let tip = "Ayrıntı, unit dosyası ve günlükler";
            let more = s.installed && icon_button(ui, ic::ARROW_SQUARE_OUT, tip, ACCENT(), true).clicked();
            if s.installed && (name.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() || more) {
                app.dialog(Modal::Unit(UnitView::new(as_unit(s))));
            }
            ui.label(egui::RichText::new(tr(&s.unit)).monospace().size(11.5).color(FAINT()));
            ui.label(dim(&s.description).size(12.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !s.installed {
                    install::for_unit(app, ui, &s.unit);
                    return;
                }
                if !ADMIN {
                    ui.label(faint(if enabled { "açılışta açık" } else { "açılışta kapalı" }));
                    return status(ui, s);
                }
                let toggleable =
                    matches!(s.enabled.as_str(), "enabled" | "disabled" | "manual" | "auto" | "demand");
                let tip = if on && enabled {
                    "Kapat: şimdi durdur ve açılışta başlatma"
                } else {
                    "Aç: şimdi başlat ve açılışta başlat"
                };
                if switch(ui, on && enabled, toggleable).on_hover_text(tr(tip)).clicked() {
                    req = Some(if on && enabled { UnitOp::DisableNow } else { UnitOp::EnableNow });
                }
                ui.label(faint(if enabled { "açılışta açık" } else { "açılışta kapalı" }));
                if icon_button(ui, ic::ARROW_CLOCKWISE, "Yeniden başlat", AMBER(), s.is_running()).clicked()
                {
                    req = Some(UnitOp::Restart);
                }
                if icon_button(ui, ic::STOP, "Şimdilik durdur", RED(), s.is_running()).clicked() {
                    req = Some(UnitOp::Stop);
                }
                if icon_button(ui, ic::PLAY, "Şimdilik başlat", GREEN(), !s.is_running()).clicked() {
                    req = Some(UnitOp::Start);
                }
                status(ui, s);
            });
        });
    });
    req
}
