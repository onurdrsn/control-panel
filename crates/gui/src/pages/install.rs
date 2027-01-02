/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/install.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: One-click install buttons: the tool catalog resolved against    */
/*            this system's package manager.                                  */
/*                                                                            */
/* ************************************************************************** */

//! One-click install buttons: the tool catalog resolved against this system's package manager.

use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::Action;
use cp_core::action::install::{PkgManager, Tool, install_steps, render, tool, tool_for_unit};
use eframe::egui::Ui;
use egui_phosphor::regular as ic;
use std::sync::OnceLock;

/// The package manager installs will use (detected once).
pub fn manager() -> Option<PkgManager> {
    static M: OnceLock<Option<PkgManager>> = OnceLock::new();
    *M.get_or_init(cp_platform::admin::install::detect)
}

/// Exact commands that will run, for the tooltip and the confirmation.
pub fn plan(t: &Tool) -> Result<String, String> {
    let m = manager().ok_or("Bu sistemde desteklenen bir paket yöneticisi bulunamadı")?;
    let pkgs =
        t.packages_for(m).ok_or_else(|| format!("{} için {} paketi tanımlı değil", t.title, m.binary()))?;
    Ok(render(&install_steps(m, pkgs, "<geçici önbellek>")))
}

/// "Install" button for a catalog tool; asks for confirmation showing the commands.
pub fn button(app: &mut App, ui: &mut Ui, t: &Tool) {
    let p = plan(t);
    if p.is_err() && !t.site.is_empty() {
        return site_button(ui, t);
    }
    let label = match manager() {
        Some(m) => format!("{}  Kur ({})", ic::DOWNLOAD_SIMPLE, m.binary()),
        None => format!("{}  Kur", ic::DOWNLOAD_SIMPLE),
    };
    let tip = match &p {
        Ok(cmds) => format!("Tek tıkla kurulum — çalışacak komutlar:\n{cmds}"),
        Err(e) => e.clone(),
    };
    let busy = app.jobs.busy(crate::app::Job::Action);
    let r = ui.add_enabled(
        p.is_ok() && !busy,
        eframe::egui::Button::new(eframe::egui::RichText::new(tr(label)).color(STRONG()))
            .fill(ACCENT().gamma_multiply(0.35)),
    );
    if r.on_hover_text(tr(&tip)).on_disabled_hover_text(tr(&tip)).clicked() {
        let body = format!(
            "{} kurulacak. Onaylanmış paketler otomatik olarak “evet” yanıtıyla, önbellek tutulmadan kurulur:\n\n{}",
            t.title,
            p.unwrap_or_default()
        );
        let a = Action::Install { tool: t.id.to_string() };
        app.request(a, format!("Kur — {}", t.title), body, "Kur");
    }
}

/// Not in this system's repositories: open the official download page in the browser.
fn site_button(ui: &mut Ui, t: &Tool) {
    let label = format!("{}  İndirme sayfası", ic::ARROW_SQUARE_OUT);
    let tip = format!("{} bu sistemin depolarında yok; resmi indirme sayfası açılır:\n{}", t.title, t.site);
    let b = eframe::egui::Button::new(eframe::egui::RichText::new(tr(label)).color(STRONG()))
        .fill(ACCENT().gamma_multiply(0.2));
    if ui.add(b).on_hover_text(tr(tip)).clicked() {
        ui.ctx().open_url(eframe::egui::OpenUrl::new_tab(t.site));
    }
}

/// Install button for the tool providing `unit`, or a "not installed" chip when there is none.
pub fn for_unit(app: &mut App, ui: &mut Ui, unit: &str) {
    match tool_for_unit(unit) {
        Some(t) => button(app, ui, t),
        None => {
            chip(ui, "KURULU DEĞİL", FAINT())
                .on_hover_text(tr("Güvensiz ya da eski bir servis; kurulması önerilmez."));
        }
    }
}

/// Install button for a catalog id (used by threat cards).
pub fn for_tool(app: &mut App, ui: &mut Ui, id: &str) {
    if let Some(t) = tool(id) {
        button(app, ui, t);
    }
}
