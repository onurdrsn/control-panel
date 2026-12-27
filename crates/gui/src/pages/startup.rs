/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/startup.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Startup applications: see every program launched at login and   */
/*            switch each one on or off.                                      */
/*                                                                            */
/* ************************************************************************** */

//! Startup applications: see every program launched at login and switch each one on or off.

use super::count_line;
use crate::app::{App, Detail, Job};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::Action;
use cp_core::model::{Scope, StartupItem};
use cp_core::text::num;
use eframe::egui::{self, Sense, Ui};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, ui: &mut Ui) {
    let busy = app.jobs.busy(Job::Startup);
    if app.manage.startup.is_none() && !busy {
        app.jobs.refresh(Job::Startup);
    }
    page_header(
        ui,
        ic::ROCKET_LAUNCH,
        "Başlangıç Uygulamaları",
        "oturum açıldığında otomatik çalışan programlar",
        |ui| {
            if ui.add_enabled(!busy, egui::Button::new(format!("{} Yenile", ic::ARROWS_CLOCKWISE))).clicked()
            {
                app.jobs.refresh(Job::Startup);
            }
            if busy {
                ui.spinner();
            }
        },
    );
    let items = app.manage.startup.clone().unwrap_or_default();
    let on = items.iter().filter(|i| i.enabled).count();
    let tiles = [
        Kpi::new(ic::ROCKET_LAUNCH, num(items.len()), "kayıt", ACCENT),
        Kpi::new(ic::TOGGLE_RIGHT, num(on), "açık", GREEN).sub("girişte çalışır"),
        Kpi::new(ic::TOGGLE_LEFT, num(items.len() - on), "kapalı", FAINT),
    ];
    kpi_row(ui, &tiles);
    ui.add_space(10.0);
    note(ui);
    search(ui, app.filters.text("startup"), "uygulama veya komut ara…");
    let q = app.filters.get("startup");
    let rows: Vec<&StartupItem> =
        items.iter().filter(|i| matches(&q, &[&i.name, &i.command, &i.comment, &i.id])).collect();
    count_line(ui, rows.len(), items.len());
    let mut req = None;
    for it in rows {
        if let Some(a) = row(app, ui, it) {
            req = Some(a);
        }
    }
    if let Some(a) = req {
        app.request(a, String::new(), String::new(), "Uygula");
    }
}

fn note(ui: &mut Ui) {
    callout(ui, ACCENT, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(icon(ic::INFO, 15.0, ACCENT));
            ui.label(dim(
                "Sistem genelindeki kayıtlar silinmez; yalnızca sizin oturumunuz için kapatılır ve \
                istediğiniz an geri açılır.",
            ));
        });
    });
    ui.add_space(6.0);
}

fn row(app: &mut App, ui: &mut Ui, it: &StartupItem) -> Option<Action> {
    let mut req = None;
    let r = card_frame().inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let c = if it.enabled { GREEN } else { FAINT };
            ui.label(egui::RichText::new(ic::APP_WINDOW).family(fill()).size(24.0).color(c));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.label(title(if it.name.is_empty() { &it.id } else { &it.name }, 14.0));
                    chip(
                        ui,
                        if it.scope == Scope::User { "KULLANICI" } else { "SİSTEM" },
                        if it.scope == Scope::User { VIOLET } else { ACCENT },
                    );
                    ui.label(faint(&it.source));
                });
                if !it.comment.is_empty() {
                    ui.label(dim(&it.comment).size(12.0));
                }
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(cp_core::text::short(&it.command, 140))
                            .monospace()
                            .size(11.5)
                            .color(DIM),
                    )
                    .truncate(),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if switch(ui, it.enabled, true)
                    .on_hover_text(if it.enabled { "Kapat" } else { "Aç" })
                    .clicked()
                {
                    req = Some(Action::Startup { id: it.id.clone(), enable: !it.enabled });
                }
                ui.label(dim(if it.enabled { "açık" } else { "kapalı" }).size(12.0));
            });
        });
    });
    if r.response.interact(Sense::click()).clicked() {
        app.open(detail(it));
    }
    req
}

fn detail(it: &StartupItem) -> Detail {
    Detail::new(
        if it.name.is_empty() { &it.id } else { &it.name },
        ic::ROCKET_LAUNCH,
        if it.enabled { GREEN } else { DIM },
    )
    .field("Kimlik", &it.id)
    .field("Kaynak", &it.source)
    .field("Dosya", &it.file)
    .field("Kapsam", if it.scope == Scope::User { "kullanıcı" } else { "sistem" })
    .field("Durum", if it.enabled { "açık" } else { "kapalı" })
    .field("Açıklama", &it.comment)
    .body(&it.command)
}
