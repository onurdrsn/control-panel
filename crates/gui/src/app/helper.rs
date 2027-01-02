/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/helper.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Banner shown while the privileged helper is missing or older    */
/*            than this app.                                                  */
/*                                                                            */
/* ************************************************************************** */

//! Banner shown while the privileged helper is missing or older than this app.

use super::App;
use super::jobs::{Job, Msg};
use crate::theme::*;
use crate::widgets::*;
use cp_platform::helper_setup::{self, HelperState};
use eframe::egui;
use egui_phosphor::regular as ic;

impl App {
    /// Warn about a missing/outdated helper; offers to install the copy shipped with the app.
    pub(super) fn helper_banner(&mut self, ui: &mut egui::Ui) {
        let text = match &self.helper {
            // The Store edition carries its helper in the package and cannot install another one.
            _ if !super::exec::ADMIN => return,
            HelperState::Ready => return,
            HelperState::Missing => {
                "Yetkili yardımcı kurulu değil: tarama ve yönetici işlemleri çalışmaz.".into()
            }
            HelperState::Outdated(v) => {
                format!(
                    "Yetkili yardımcı bu sürümden eski ({v}); yeni işlemler reddedilir ya da yanlış çalışır."
                )
            }
        };
        let bundled = helper_setup::bundled();
        let busy = self.jobs.busy(Job::Helper);
        callout(ui, AMBER(), |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(tr(ic::WARNING)).family(fill()).size(18.0).color(AMBER()));
                ui.add(egui::Label::new(title(&text, 13.5)).wrap());
            });
            ui.horizontal(|ui| match &bundled {
                Some((h, p)) => {
                    let b =
                        egui::Button::new(tr(format!("{} Yardımcıyı kur / güncelle", ic::DOWNLOAD_SIMPLE)));
                    if ui
                        .add_enabled(!busy, b)
                        .on_hover_text(tr("Yönetici şifresi bir kez sorulur"))
                        .clicked()
                    {
                        let (h, p) = (h.clone(), p.clone());
                        self.jobs.spawn(Job::Helper, move || {
                            let r = helper_setup::install(&h, &p);
                            Msg::Helper(helper_setup::state(), r)
                        });
                    }
                    if busy {
                        ui.spinner();
                    }
                }
                None => {
                    ui.label(dim("Kurmak için proje klasöründe: make install").size(12.5));
                }
            });
        });
        ui.add_space(10.0);
    }

    pub(super) fn helper_done(&mut self, state: HelperState, r: Result<String, String>) {
        let ok = r.is_ok() && state == HelperState::Ready;
        self.toasts.push(ok, r.unwrap_or_else(|e| e));
        let reload = ok && self.report.is_none();
        self.helper = state;
        if reload {
            self.reload();
        }
    }
}
