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
use crate::app::exec::ADMIN;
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

/// What can be offered for a tool that is not installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Offer {
    Install,
    /// Not in the repositories: open the official download page.
    Site,
    /// Windows without winget: it comes with App Installer.
    AppInstaller,
    /// Explain why it cannot be installed.
    Explain,
    Nothing,
}

/// On Windows a tool without a verified winget ID gets no button at all, in the Store edition none does.
fn offer(windows: bool, m: Option<PkgManager>, t: &Tool) -> Offer {
    if !ADMIN {
        return Offer::Nothing;
    }
    let known = |m| t.packages_for(m).is_some();
    match m {
        _ if windows && !known(PkgManager::Winget) => Offer::Nothing,
        None if windows => Offer::AppInstaller,
        Some(m) if known(m) => Offer::Install,
        _ if !t.site.is_empty() => Offer::Site,
        _ => Offer::Explain,
    }
}

const APP_INSTALLER: &str = "https://apps.microsoft.com/detail/9nblggh4nns1";

fn app_installer_button(ui: &mut Ui) {
    let text = tr(format!("{}  App Installer'ı edinin", ic::ARROW_SQUARE_OUT));
    let tip = "Kurulum için winget gerekir; Microsoft Store'daki App Installer ile gelir.";
    if ui.button(text).on_hover_text(tr(tip)).clicked() {
        ui.ctx().open_url(eframe::egui::OpenUrl::new_tab(APP_INSTALLER));
    }
}

/// "Install" button for a catalog tool; asks for confirmation showing the commands.
pub fn button(app: &mut App, ui: &mut Ui, t: &Tool) {
    match offer(cfg!(windows), manager(), t) {
        Offer::Nothing => return,
        Offer::AppInstaller => return app_installer_button(ui),
        Offer::Site => return site_button(ui, t),
        Offer::Install | Offer::Explain => {}
    }
    let p = plan(t);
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
        Some(t) if offer(cfg!(windows), manager(), t) != Offer::Nothing => button(app, ui, t),
        _ if cfg!(windows) => {
            chip(ui, "KURULU DEĞİL", FAINT());
        }
        _ => {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "store")]
    #[test]
    fn the_store_edition_offers_no_installs() {
        for id in ["anydesk", "docker", "fail2ban", "rustdesk"] {
            for (windows, m) in [(true, Some(PkgManager::Winget)), (true, None), (false, None)] {
                assert_eq!(offer(windows, m, tool(id).unwrap()), Offer::Nothing, "{id}");
            }
        }
    }

    #[cfg(not(feature = "store"))]
    #[cfg(not(feature = "store"))]
    #[test]
    fn windows_offers_only_verified_packages() {
        let o = |w, m, id| offer(w, m, tool(id).unwrap());
        let winget = Some(PkgManager::Winget);
        assert_eq!(o(true, winget, "anydesk"), Offer::Install);
        assert_eq!(o(true, None, "anydesk"), Offer::AppInstaller);
        assert_eq!(o(true, winget, "rustdesk"), Offer::Nothing);
        assert_eq!(o(true, None, "fail2ban"), Offer::Nothing);
        assert_eq!(o(false, Some(PkgManager::Zypper), "fail2ban"), Offer::Install);
        assert_eq!(o(false, Some(PkgManager::Zypper), "anydesk"), Offer::Site);
        assert_eq!(o(false, None, "auditd"), Offer::Explain);
    }
}
