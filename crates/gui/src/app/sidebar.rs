/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/sidebar.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Navigation sidebar with live counters and a network/system      */
/*            footer.                                                         */
/*                                                                            */
/* ************************************************************************** */

//! Navigation sidebar with live counters and a network/system footer.

use super::{App, Page};
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::{Sev, Target};
use cp_core::text::num;
use eframe::egui::{self, Color32, CornerRadius, Sense, Vec2};
use egui_phosphor::regular as ic;

type Badge = Option<(String, Color32)>;

fn badge(n: usize, c: Color32) -> Badge {
    (n > 0).then(|| (num(n), c))
}

impl App {
    fn nav_item(&mut self, ui: &mut egui::Ui, page: Page, b: Badge) {
        if !page.exists_on(self.platform()) {
            return;
        }
        let sel = self.page == page;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
        let p = ui.painter();
        if sel {
            p.rect_filled(rect, CornerRadius::same(9), ACCENT().gamma_multiply(0.12));
            let bar = egui::Rect::from_min_size(rect.min + Vec2::new(0.0, 9.0), Vec2::new(3.0, 18.0));
            p.rect_filled(bar, CornerRadius::same(2), ACCENT());
        } else if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(9), CARD());
        }
        let (fam, col) = if sel { (fill(), ACCENT()) } else { (egui::FontFamily::Proportional, DIM()) };
        p.text(
            rect.left_center() + Vec2::new(16.0, 0.0),
            egui::Align2::LEFT_CENTER,
            page.icon(),
            font(17.0, fam),
            col,
        );
        let tc = if sel { STRONG() } else { TEXT() };
        p.text(
            rect.left_center() + Vec2::new(43.0, 0.0),
            egui::Align2::LEFT_CENTER,
            crate::i18n::t(page.label_on(self.platform())),
            font(13.0, medium()),
            tc,
        );
        if let Some((t, c)) = b {
            paint_badge(ui, rect, &t, c);
        }
        if resp.clicked() {
            self.go(page, None);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    fn group(&self, ui: &mut egui::Ui, t: &str) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            caption(ui, t);
        });
        ui.add_space(2.0);
    }

    /// Navigation above a fixed footer; the list scrolls when the window is too short for it.
    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) {
        let h = (ui.available_height() - 86.0).max(160.0);
        egui::ScrollArea::vertical().id_salt("nav").max_height(h).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            self.nav_items(ui);
        });
        self.footer(ui);
    }

    fn nav_items(&mut self, ui: &mut egui::Ui) {
        let a = &self.analysis;
        let (crit, warn) = (a.count(Sev::Crit), a.count(Sev::Warn));
        let threat_bad = a.verdicts.iter().filter(|v| v.sev <= Sev::Warn).count();
        let threat_col = if a.verdicts.iter().any(|v| v.sev == Sev::Crit) { RED() } else { AMBER() };
        let is_sec = |t: Target| matches!(t, Target::Security(_));
        let sec_bad = a.findings.iter().filter(|f| is_sec(f.target) && f.sev <= Sev::Warn).count();
        let sec_col =
            if a.findings.iter().any(|f| is_sec(f.target) && f.sev == Sev::Crit) { RED() } else { AMBER() };
        let act = self.report.as_ref().map(|r| {
            (
                r.activity.sudo.len(),
                r.activity.terminal_total,
                r.activity.auth_failures.len(),
                if r.activity.programs.is_empty() {
                    r.activity.packages_total
                } else {
                    r.activity.programs.len()
                },
                a.crit_changes + r.activity.system.items.len(),
            )
        });
        let (sudo_n, term_n, fail_n, pkg_n, change_n) = act.unwrap_or_default();
        let failed_units = self.manage.units.values().flatten().filter(|u| u.is_failed()).count();
        let running = self
            .manage
            .docker
            .as_ref()
            .map(|d| d.containers.iter().filter(|c| c.is_running()).count())
            .unwrap_or(0);
        ui.add_space(4.0);
        self.group(ui, "İzleme");
        self.nav_item(ui, Page::Overview, if crit > 0 { badge(crit, RED()) } else { badge(warn, AMBER()) });
        self.nav_item(ui, Page::Threats, badge(threat_bad, threat_col));
        self.nav_item(ui, Page::Live, Some(("CANLI".into(), GREEN())));
        self.group(ui, "Kim ne yaptı");
        self.nav_item(ui, Page::Sudo, badge(sudo_n, VIOLET()));
        self.nav_item(ui, Page::Terminal, badge(term_n, ACCENT()));
        self.nav_item(ui, Page::Sessions, badge(fail_n, AMBER()));
        self.nav_item(ui, Page::Changes, badge(change_n, AMBER()));
        self.nav_item(ui, Page::Packages, badge(pkg_n, DIM()));
        self.group(ui, "Yönetim");
        self.nav_item(ui, Page::Services, badge(failed_units, RED()));
        self.nav_item(ui, Page::Startup, None);
        self.nav_item(ui, Page::Schedule, None);
        self.nav_item(ui, Page::Docker, badge(running, TEAL()));
        self.group(ui, "Yapılandırma");
        self.nav_item(ui, Page::Security, badge(sec_bad, sec_col));
        self.group(ui, "Uygulama");
        self.nav_item(ui, Page::Settings, None);
    }

    fn footer(&self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(8.0);
            ui.label(faint(format!("  v{} · {}", env!("CARGO_PKG_VERSION"), self.platform().label())));
            let Ok(d) = self.live.lock() else { return };
            if let Some(s) = d.history.back() {
                let mem = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 * 100.0 } else { 0.0 };
                ui.label(dim(format!("  {} CPU %{:.0} · RAM %{mem:.0}", ic::CPU, s.cpu)).size(11.5));
                ui.label(
                    dim(format!(
                        "  {} {}{:.0} KB/s  {}{:.0} KB/s",
                        ic::WIFI_HIGH,
                        ic::ARROW_DOWN,
                        s.rx_kbs,
                        ic::ARROW_UP,
                        s.tx_kbs
                    ))
                    .size(11.5),
                );
                ui.label(
                    dim(format!("  {} {} bağlantı · yük {:.2}", ic::PLUGS_CONNECTED, s.established, s.load1))
                        .size(11.5),
                );
            }
        });
    }
}
