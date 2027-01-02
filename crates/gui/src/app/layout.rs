/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/layout.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Window chrome: top bar, navigation sidebar, detail panel and    */
/*            page routing.                                                   */
/*                                                                            */
/* ************************************************************************** */

//! Window chrome: top bar, navigation sidebar, detail panel and page routing.

use super::{App, Job, detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::Sev;
use cp_core::text::rel;
use eframe::egui::{self, CornerRadius, Frame, Margin, Sense, Stroke, Vec2};
use egui_phosphor::regular as ic;

impl App {
    pub(super) fn frame(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top")
            .frame(
                Frame::new()
                    .fill(PANEL())
                    .inner_margin(Margin::symmetric(12, 9))
                    .stroke(Stroke::new(1.0, LINE())),
            )
            .show(ui, |ui| self.top_bar(ui));
        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(240.0)
            .frame(
                Frame::new()
                    .fill(PANEL())
                    .inner_margin(Margin::symmetric(10, 8))
                    .stroke(Stroke::new(1.0, LINE())),
            )
            .show(ui, |ui| self.sidebar(ui));
        if self.detail.is_some() {
            egui::Panel::right("detail")
                .resizable(true)
                .default_size(420.0)
                .min_size(320.0)
                .frame(
                    Frame::new()
                        .fill(PANEL())
                        .inner_margin(Margin::same(16))
                        .stroke(Stroke::new(1.0, LINE())),
                )
                .show(ui, |ui| {
                    if self.detail.as_ref().is_some_and(|d| detail::show(ui, d)) {
                        self.detail = None;
                    }
                });
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG()).inner_margin(Margin::symmetric(24, 18)))
            .show(ui, |ui| self.central(ui));
    }

    fn central(&mut self, ui: &mut egui::Ui) {
        #[cfg(not(feature = "store"))]
        self.update_banner(ui);
        self.helper_banner(ui);
        if !self.page.exists_on(self.platform()) {
            self.go(super::Page::Overview, None);
        }
        if self.page.needs_report() && self.report.is_none() {
            self.waiting(ui);
            return;
        }
        crate::pages::show(self, ui);
    }

    fn waiting(&mut self, ui: &mut egui::Ui) {
        if let Some(e) = self.error.clone() {
            hero(ui, ic::LOCK_KEY, AMBER(), "Veriler alınamadı", &e);
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                if ui.button(tr(format!("{} Tekrar dene", ic::ARROWS_CLOCKWISE))).clicked() {
                    self.reload();
                }
                ui.label(faint(
                    "Canlı Ağ, Servisler, Başlangıç, Zamanlanmış Görevler ve Docker yetki olmadan da \
                    çalışır.",
                ));
            });
            return;
        }
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.3);
            ui.add(egui::Spinner::new().size(48.0).color(ACCENT()));
            ui.add_space(14.0);
            ui.label(title("Sistem taranıyor", 21.0));
            ui.label(dim("Kayıtlar, ayarlar ve ağ inceleniyor."));
            if super::exec::ADMIN {
                ui.label(dim("Yönetici şifresi istenebilir."));
            }
            ui.add_space(6.0);
            ui.label(faint("Bu sırada Canlı Ağ ve yönetim sayfalarını kullanabilirsiniz."));
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            self.brand(ui);
            ui.add_space(26.0);
            ui.label(icon(ic::CLOCK, 15.0, DIM()));
            let prev = self.range;
            egui::ComboBox::from_id_salt("range")
                .width(250.0)
                .selected_text(tr(self.ranges[self.range].0.clone()))
                .show_ui(ui, |ui| {
                    for (i, (l, _)) in self.ranges.iter().enumerate() {
                        ui.selectable_value(&mut self.range, i, tr(l));
                    }
                });
            if prev != self.range {
                self.reload();
            }
            let refresh = ui.add_enabled(
                !self.loading(),
                egui::Button::new(tr(format!("{} Yenile", ic::ARROWS_CLOCKWISE))),
            );
            if refresh.on_hover_text(tr("Raporu yeniden topla (F5)")).clicked()
                || ui.input(|i| i.key_pressed(egui::Key::F5))
            {
                self.reload();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.status(ui));
        });
    }

    fn brand(&self, ui: &mut egui::Ui) {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
        let lvl = self.analysis.level.unwrap_or(Sev::Ok);
        let col = if self.report.is_some() { sev_color(lvl) } else { ACCENT() };
        ui.painter().rect_filled(r, CornerRadius::same(10), col.gamma_multiply(0.16));
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            ic::SHIELD_CHECKERED,
            font(20.0, fill()),
            col,
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(strong("SECURITY MANAGER", 14.0));
            let host = self
                .report
                .as_ref()
                .map(|r| format!("{} · {}", r.meta.host, r.meta.os))
                .unwrap_or_else(|| "sistem yönetimi".into());
            ui.label(dim(cp_core::text::short(&host, 60)).size(11.0));
        });
    }

    fn status(&self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        if self.loading() {
            ui.spinner();
            ui.label(dim(format!("veriler toplanıyor… {:.0} sn", self.load_started.elapsed().as_secs_f32())));
        } else if let Some(r) = &self.report {
            let txt = format!(
                "{} · {:.1} sn'de toplandı",
                rel(&r.meta.generated),
                r.meta.collect_ms as f32 / 1000.0
            );
            ui.label(dim(txt).size(12.0));
            sev_chip(ui, self.analysis.level.unwrap_or(Sev::Ok));
            ui.label(dim("Durum").size(12.0));
        }
        if self.jobs.busy(Job::Action) {
            ui.add_space(10.0);
            ui.spinner();
            ui.label(dim("işlem yapılıyor…").size(12.0));
        }
    }
}
