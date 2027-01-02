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
mod controls;
mod docker;
mod findings;
pub mod fwdetail;
pub mod geo;
mod images;
pub mod install;
mod integrity;
mod live;
mod overview;
mod packages;
mod peers;
mod preferences;
mod programs;
mod schedule;
pub mod security;
mod services;
mod sessions;
pub mod settings;
mod startup;
mod sudo;
mod system_changes;
mod terminal;
mod threats;

use crate::app::{App, Page};
use crate::i18n::tr;
use crate::widgets::*;
use cp_core::analysis::{Analysis, Topic};
use cp_core::model::{KnownAccount, Platform, Report, known_account};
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
        (Page::Settings, _) => preferences::page(app, ui),
        (Page::Services, _) => services::page(app, ui),
        (Page::Startup, _) => startup::page(app, ui),
        (Page::Docker, _) => docker::page(app, ui),
        (Page::Schedule, _) => schedule::page(app, v, ui),
        (Page::Overview, Some(v)) => overview::page(app, v, ui),
        (Page::Threats, Some(v)) => threats::page(app, v, ui),
        (Page::Sudo, Some(v)) => sudo::page(app, v, ui),
        (Page::Terminal, Some(v)) => terminal::page(app, v, ui),
        (Page::Sessions, Some(v)) => sessions::page(app, v, ui),
        (Page::Changes, Some(v)) if v.r.meta.platform == Platform::Windows => {
            system_changes::page(app, v, ui)
        }
        (Page::Changes, Some(v)) => changes::page(app, v, ui),
        (Page::Packages, Some(v)) if v.r.meta.platform == Platform::Windows => programs::page(app, v, ui),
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
        Topic::Fail2ban | Topic::Lockout => ic::PROHIBIT,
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

/// Dimmed explanation after a system account's name; says so when only the name matched.
pub fn account_note(ui: &mut Ui, p: Platform, name: &str, sid: &str) {
    let Some(n) = known_account(p, name, sid) else { return };
    let text = match n.kind {
        KnownAccount::FontDriver => "(Windows yazı tipi sürücüsü)",
        KnownAccount::WindowManager => "(Windows pencere yöneticisi)",
        KnownAccount::CodexSandbox => "(OpenAI Codex korumalı alan hesabı)",
    };
    let r = ui.add(egui::Label::new(dim(text).size(12.0)).truncate());
    if n.by_name {
        r.on_hover_text(tr("Yalnızca adına göre eşleştirildi; hesabın kimliği doğrulanmadı."));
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
