/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/mod.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Page routing and helpers shared by several pages (icons,        */
/*            settings tables, filter bars).                                  */
/*                                                                            */
/* ************************************************************************** */

//! Page routing and helpers shared by several pages (icons, settings tables, filter bars).

mod changes;
mod docker;
mod live;
mod overview;
mod packages;
mod schedule;
pub mod security;
mod services;
mod sessions;
mod startup;
mod sudo;
mod terminal;
mod threats;

use crate::app::{App, Detail, Page};
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::{Analysis, Topic};
use cp_core::model::{Report, Setting};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

/// Read-only data a report page renders.
pub struct View<'a> {
    pub r: &'a Report,
    pub a: &'a Analysis,
}

/// Render the current page. The report is moved out for the frame so pages
/// can read it while mutating the rest of the application state.
pub fn show(app: &mut App, ui: &mut Ui) {
    let report = app.report.take();
    let analysis = std::mem::take(&mut app.analysis);
    let view = report.as_ref().map(|r| View { r, a: &analysis });
    egui::ScrollArea::vertical()
        .id_salt(app.page)
        .auto_shrink(false)
        .show(ui, |ui| route(app, view.as_ref(), ui));
    app.analysis = analysis;
    app.report = report;
}

fn route(app: &mut App, v: Option<&View>, ui: &mut Ui) {
    match (app.page, v) {
        (Page::Live, _) => live::page(app, ui),
        (Page::Services, _) => services::page(app, ui),
        (Page::Startup, _) => startup::page(app, ui),
        (Page::Docker, _) => docker::page(app, ui),
        (Page::Schedule, _) => schedule::page(app, v, ui),
        (Page::Overview, Some(v)) => overview::page(app, v, ui),
        (Page::Threats, Some(v)) => threats::page(app, v, ui),
        (Page::Sudo, Some(v)) => sudo::page(app, v, ui),
        (Page::Terminal, Some(v)) => terminal::page(app, v, ui),
        (Page::Sessions, Some(v)) => sessions::page(app, v, ui),
        (Page::Changes, Some(v)) => changes::page(app, v, ui),
        (Page::Packages, Some(v)) => packages::page(app, v, ui),
        (Page::Security, Some(v)) => security::page(app, v, ui),
        _ => {}
    }
}

pub fn topic_icon(t: Topic) -> &'static str {
    match t {
        Topic::Firewall => ic::WALL,
        Topic::AccessControl => ic::SHIELD_CHEVRON,
        Topic::Audit => ic::EYE,
        Topic::Integrity => ic::FINGERPRINT,
        Topic::Sudo => ic::LOCK_KEY,
        Topic::SecureBoot => ic::POWER,
        Topic::Disk => ic::HARD_DRIVES,
        Topic::Syn => ic::LIGHTNING,
        Topic::Fail2ban => ic::PROHIBIT,
        Topic::Brute => ic::KEY,
        Topic::Ssh => ic::TERMINAL,
        Topic::Ddos => ic::CLOUD_LIGHTNING,
        Topic::Scan => ic::SCAN,
        Topic::Process => ic::BUG,
        Topic::Denial => ic::HAND_PALM,
        Topic::Sniff => ic::BINOCULARS,
        Topic::Kernel => ic::CPU,
        Topic::Remote => ic::DESKTOP_TOWER,
    }
}

/// Table of evaluated settings (SSH, kernel, platform) with a status chip each.
pub fn settings_table(app: &mut App, ui: &mut Ui, id: &str, rows: &[Setting]) {
    let cols: &[Col] =
        &[("Durum", 90.0), ("Ayar", 280.0), ("Değer", 220.0), ("Önerilen", 150.0), ("Açıklama", 0.0)];
    let spec = TableSpec::new(id, cols, 520.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows.iter().collect(),
        |s, c| match c {
            0 => format!("{:?}", status_sev(s.status)),
            1 => s.title.clone(),
            2 => s.value.clone(),
            3 => s.recommended.clone(),
            _ => s.note.clone(),
        },
        |ui, c, s| match c {
            0 => {
                sev_chip(ui, status_sev(s.status));
            }
            1 => cell(ui, &s.title),
            2 => mono(ui, &s.value),
            3 => cell_dim(ui, &s.recommended),
            _ => cell_dim(ui, &s.note),
        },
    );
    if let Some(s) = clicked {
        let sev = status_sev(s.status);
        let d = Detail::new(&s.title, sev_icon(sev), sev_color(sev))
            .field("Anahtar", &s.key)
            .field("Değer", &s.value)
            .field("Önerilen", &s.recommended)
            .field("Açıklama", &s.note);
        app.open(d);
    }
}

/// Count line under a filter bar: "12 / 340 kayıt".
pub fn count_line(ui: &mut Ui, shown: usize, total: usize) {
    let t = if shown == total {
        format!("{} kayıt", cp_core::text::num(total))
    } else {
        format!("{} / {} kayıt", cp_core::text::num(shown), cp_core::text::num(total))
    };
    ui.label(dim(t).size(12.0));
}

/// Remaining height for a table that should fill the page.
pub fn fill_height(ui: &Ui) -> f32 {
    (ui.available_height() - 12.0).clamp(320.0, 760.0)
}
