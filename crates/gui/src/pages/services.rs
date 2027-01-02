/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/services.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Service manager: list every unit and                            */
/*            start/stop/restart/enable/disable it.                           */
/*                                                                            */
/* ************************************************************************** */

//! Service manager: list every unit and start/stop/restart/enable/disable it.

use super::{count_line, fill_height};
use crate::app::exec::ADMIN;
use crate::app::{App, Job};
use crate::forms::{Modal, create::ServiceForm, unit_view::UnitView};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, UnitOp};
use cp_core::model::{Scope, Unit};
use cp_core::text::num;
use cp_platform::manage::units::has_user_scope;
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

/// Units whose interruption usually breaks the desktop or remote access.
const VITAL: &[&str] = &[
    "dbus",
    "systemd-journald",
    "systemd-logind",
    "polkit",
    "NetworkManager",
    "display-manager",
    "gdm",
    "sddm",
    "sshd",
    "ssh",
    "EventLog",
    "RpcSs",
    "Winmgmt",
];

#[derive(Clone, Copy, PartialEq)]
enum Show {
    All,
    Running,
    Stopped,
    Failed,
    Enabled,
}

pub fn page(app: &mut App, ui: &mut Ui) {
    let scope = app.manage.scope;
    let busy = app.jobs.busy(Job::Units(scope));
    if !app.manage.units.contains_key(&scope) && !busy && !app.manage.unit_errors.contains_key(&scope) {
        app.jobs.refresh(Job::Units(scope));
    }
    page_header(ui, ic::GEAR_SIX, "Servisler", "sistem ve kullanıcı servislerini yönetin", |ui| {
        if ui
            .add_enabled(!busy, eframe::egui::Button::new(tr(format!("{} Yenile", ic::ARROWS_CLOCKWISE))))
            .clicked()
        {
            app.jobs.refresh(Job::Units(scope));
        }
        if busy {
            ui.spinner();
        }
        if ADMIN
            && scope == Scope::System
            && cfg!(target_os = "linux")
            && action_button(ui, ic::PLUS, "Yeni servis", ACCENT()).clicked()
        {
            app.dialog(Modal::Service(ServiceForm::new()));
        }
    });
    if has_user_scope() {
        let items = [
            (Scope::System, ic::DESKTOP_TOWER, "Sistem servisleri".to_string()),
            (Scope::User, ic::USER, "Kullanıcı servisleri".to_string()),
        ];
        tabs(ui, &mut app.manage.scope, &items);
    }
    if let Some(e) = app.manage.unit_errors.get(&scope) {
        callout(ui, RED(), |ui| ui.label(tr(e.as_str())));
    }
    let units = app.manage.units.get(&scope).cloned().unwrap_or_default();
    kpis(ui, &units);
    ui.add_space(10.0);
    let show = filters(app, ui);
    let q = app.filters.get("units");
    let rows: Vec<&Unit> =
        units.iter().filter(|u| keep(u, show) && matches(&q, &[&u.name, &u.description])).collect();
    count_line(ui, rows.len(), units.len());
    if let Some((a, u)) = unit_table(app, ui, rows) {
        ask(app, a, &u);
    }
}

fn keep(u: &Unit, s: Show) -> bool {
    match s {
        Show::All => true,
        Show::Running => u.is_running(),
        Show::Stopped => !u.is_running() && !u.is_failed() && !u.is_on_demand(),
        Show::Failed => u.is_failed(),
        Show::Enabled => u.is_enabled(),
    }
}

fn kpis(ui: &mut Ui, units: &[Unit]) {
    let n = |f: &dyn Fn(&Unit) -> bool| num(units.iter().filter(|u| f(u)).count());
    let tiles = [
        Kpi::new(ic::LIST, num(units.len()), "birim", ACCENT()).sub("servis · zamanlayıcı · soket"),
        Kpi::new(ic::PLAY_CIRCLE, n(&|u| u.is_running()), "çalışıyor", GREEN()),
        Kpi::new(ic::WARNING_OCTAGON, n(&|u| u.is_failed()), "hatalı", RED()),
        Kpi::new(ic::POWER, n(&|u| u.is_enabled()), "açılışta başlar", VIOLET()),
    ];
    kpi_row(ui, &tiles);
}

fn filters(app: &mut App, ui: &mut Ui) -> Show {
    let mut show = match app.filters.get("units_show").as_str() {
        "running" => Show::Running,
        "stopped" => Show::Stopped,
        "failed" => Show::Failed,
        "enabled" => Show::Enabled,
        _ => Show::All,
    };
    ui.horizontal(|ui| {
        search(ui, app.filters.text("units"), "servis adı veya açıklama ara…");
        for (s, key, label) in [
            (Show::All, "", "Tümü"),
            (Show::Running, "running", "Çalışan"),
            (Show::Stopped, "stopped", "Durmuş"),
            (Show::Failed, "failed", "Hatalı"),
            (Show::Enabled, "enabled", "Açılışta"),
        ] {
            if ui.selectable_label(show == s, tr(label)).clicked() {
                show = s;
                *app.filters.text("units_show") = key.into();
            }
        }
    });
    show
}

fn toggleable(u: &Unit) -> bool {
    matches!(u.file_state.as_str(), "enabled" | "disabled" | "manual" | "enabled-runtime" | "auto" | "demand")
}

fn unit_color(u: &Unit) -> eframe::egui::Color32 {
    if u.is_on_demand() {
        TEAL()
    } else if u.is_running() {
        GREEN()
    } else if u.is_failed() {
        RED()
    } else {
        FAINT()
    }
}

fn key_unit(u: &Unit, c: usize) -> String {
    match c {
        0 => u.name.clone(),
        1 => u.active.clone(),
        2 => u.file_state.clone(),
        3 => String::new(),
        _ => u.description.clone(),
    }
}

/// Draw one cell; returns the operation the user clicked, if any.
fn draw_unit(ui: &mut Ui, c: usize, u: &Unit) -> Option<UnitOp> {
    let mut op = None;
    match c {
        0 => {
            dot(ui, unit_color(u));
            mono(ui, &u.name);
        }
        1 => {
            if u.is_on_demand() {
                chip(ui, "SOKETLE HAZIR", TEAL()).on_hover_text(tr(format!(
                    "Şu an çalışmıyor; {} etkin, ilk istekte otomatik başlar.",
                    u.trigger
                )));
            } else {
                state_chip(ui, &u.active);
            }
        }
        2 => {
            if !ADMIN {
                cell_dim(ui, if u.is_enabled() { "açık" } else { "kapalı" });
                return None;
            }
            let r = switch(ui, u.is_enabled(), toggleable(u));
            if r.on_hover_text(tr(format!("açılış durumu: {}", u.file_state))).clicked() {
                op = Some(if u.is_enabled() { UnitOp::Disable } else { UnitOp::Enable });
            }
        }
        3 => {
            let run = u.is_running();
            for (o, glyph, tip, col, on) in [
                (UnitOp::Start, ic::PLAY, "Başlat", GREEN(), !run),
                (UnitOp::Stop, ic::STOP, "Durdur", RED(), run),
                (UnitOp::Restart, ic::ARROW_CLOCKWISE, "Yeniden başlat", AMBER(), run),
            ] {
                if icon_button(ui, glyph, tip, col, on).clicked() {
                    op = Some(o);
                }
            }
        }
        _ => cell_dim(ui, &u.description),
    }
    op
}

fn unit_table(app: &mut App, ui: &mut Ui, rows: Vec<&Unit>) -> Option<(Action, Unit)> {
    let cols: &[Col] =
        &[("Birim", 280.0), ("Durum", 110.0), ("Açılışta", 80.0), ("İşlemler", 120.0), ("Açıklama", 0.0)];
    let spec = TableSpec { row_h: 32.0, ..TableSpec::new("units", cols, fill_height(ui)).admin_col(3) };
    let mut req: Option<(Action, Unit)> = None;
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key_unit, |ui, c, u| {
        if let Some(op) = draw_unit(ui, c, u) {
            req = Some((Action::Unit { scope: u.scope, op, name: u.name.clone() }, u.clone()));
        }
    });
    if let Some(u) = clicked {
        app.dialog(Modal::Unit(UnitView::new(u.clone())));
    }
    req
}

fn ask(app: &mut App, a: Action, u: &Unit) {
    let op = match &a {
        Action::Unit { op, .. } => *op,
        _ => return,
    };
    let base = u.name.trim_end_matches(".service");
    let vital = VITAL.iter().any(|v| base.eq_ignore_ascii_case(v));
    let mut body = format!("{} birimi için \"{}\" işlemi uygulanacak.", u.name, op.label());
    if u.scope == Scope::System {
        body += "\nSistem servisi olduğu için yönetici şifresi istenecek.";
    }
    if vital {
        body += "\n\nDİKKAT: Bu servis sistemin veya uzaktan erişimin çalışması için önemlidir.";
    }
    let title = format!("{} — {}", op.label(), u.name);
    app.request(a, title, body, op.label());
}
