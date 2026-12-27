/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/overview.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Overview: score, protection layers, key figures, findings and   */
/*            an activity timeline.                                           */
/*                                                                            */
/* ************************************************************************** */

//! Overview: score, protection layers, key figures, findings and an activity timeline.

use super::{View, controls, topic_icon};
use crate::app::{App, Page, nav};
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::{Sev, Target};
use cp_core::text::num;
use eframe::egui::{self, CornerRadius, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let m = &v.r.meta;
    let sub = format!("{} · {} — {} tarihinden beri", m.host, m.os, cp_core::text::rel(&m.since));
    page_header(ui, ic::GAUGE, "Genel Bakış", &sub, |_| {});
    hero_row(app, v, ui);
    ui.add_space(14.0);
    kpis(app, v, ui);
    ui.add_space(14.0);
    section(ui, ic::STACK, "Koruma katmanları", "tıklayınca ilgili ayara gider");
    layers(app, v, ui);
    ui.add_space(14.0);
    section(ui, ic::CHART_BAR, "Etkinlik", "seçili zaman aralığı boyunca");
    card(ui, |ui| timeline(v, ui));
    ui.add_space(14.0);
    section(ui, ic::LIST_CHECKS, "Bulgular", &format!("{} bulgu", v.a.findings.len()));
    findings(app, v, ui);
}

fn hero_row(app: &mut App, v: &View, ui: &mut Ui) {
    let a = v.a;
    let lvl = a.level.unwrap_or(Sev::Ok);
    ui.horizontal(|ui| {
        card(ui, |ui| score_ring(ui, a.score, 170.0));
        let w = ui.available_width();
        callout(ui, sev_color(lvl), |ui| {
            ui.set_width(w - 34.0);
            ui.set_min_height(160.0);
            ui.vertical(|ui| summary(app, v, lvl, ui));
        });
    });
}

fn summary(app: &mut App, v: &View, lvl: Sev, ui: &mut Ui) {
    let a = v.a;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(sev_icon(lvl)).family(fill()).size(28.0).color(sev_color(lvl)));
        ui.label(title(headline(lvl), 19.0));
    });
    ui.add_space(4.0);
    let (c, w) = (a.count(Sev::Crit), a.count(Sev::Warn));
    ui.label(dim(format!(
        "{c} kritik · {w} dikkat gerektiren bulgu · {} saldırı göstergesi incelendi",
        a.verdicts.len()
    )));
    ui.add_space(8.0);
    for f in a.findings.iter().filter(|f| f.sev <= Sev::Warn).take(4) {
        let text = egui::RichText::new(format!("{}  {}", sev_icon(f.sev), f.title)).color(sev_color(f.sev));
        let r = ui.add(egui::Label::new(text).truncate().sense(Sense::click()));
        if r.on_hover_text("İlgili sayfaya git").clicked() {
            let (p, t) = nav::resolve(f.target);
            app.go(p, t);
        }
    }
}

fn headline(s: Sev) -> &'static str {
    match s {
        Sev::Crit => "Hemen ilgilenilmesi gereken sorunlar var",
        Sev::Warn => "Bazı ayarlar iyileştirilebilir",
        Sev::Info => "Sistem iyi durumda, bilgi notları var",
        Sev::Ok => "Her şey yolunda görünüyor",
    }
}

fn kpis(app: &mut App, v: &View, ui: &mut Ui) {
    let act = &v.r.activity;
    let public = v.a.exposure.iter().filter(|e| e.port.public && e.allowed).count();
    let tiles = [
        Kpi::new(ic::LOCK_KEY, num(act.sudo.len()), "sudo komutu", VIOLET)
            .sub(format!("{} reddedildi", act.sudo.iter().filter(|s| s.denied).count())),
        Kpi::new(ic::TERMINAL_WINDOW, num(act.terminal_total), "terminal komutu", ACCENT).sub("audit kaydı"),
        Kpi::new(ic::USER_CIRCLE_MINUS, num(act.auth_failures.len()), "başarısız giriş", AMBER)
            .sub(format!("{} kaynak", v.r.threats.brute.len())),
        Kpi::new(ic::FILE_MAGNIFYING_GLASS, num(v.a.crit_changes), "kritik dosya değişikliği", PINK)
            .sub(format!("{} kategori", act.changes.len())),
        Kpi::new(ic::PLUGS, num(public), "dışarı açık port", TEAL)
            .sub(format!("{} dinleyen", v.r.security.ports.len())),
    ];
    let pages = [Page::Sudo, Page::Terminal, Page::Sessions, Page::Changes, Page::Security];
    if let Some(i) = kpi_row(ui, &tiles) {
        let tab = (i == 4).then_some(cp_core::analysis::SecTab::Ports);
        app.go(pages[i], tab);
    }
}

fn layers(app: &mut App, v: &View, ui: &mut Ui) {
    let per_row = 3;
    let w = kpi_width(ui, per_row);
    for row in v.a.layers.chunks(per_row) {
        ui.horizontal(|ui| {
            for l in row {
                let ctl = controls::has_control(l.topic);
                let r = layer_tile(ui, w, l, if ctl { 150.0 } else { 0.0 });
                if ctl {
                    let area = egui::Rect::from_min_max(
                        r.rect.right_top() - Vec2::new(178.0, 0.0),
                        r.rect.right_bottom() - Vec2::new(28.0, 0.0),
                    );
                    let layout = egui::Layout::right_to_left(egui::Align::Center);
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(layout));
                    controls::control(app, v, &mut child, l.topic);
                }
                if r.clicked() {
                    let (p, t) = nav::resolve(l.target);
                    app.go(p, t);
                }
            }
        });
    }
}

fn layer_tile(ui: &mut Ui, w: f32, l: &cp_core::analysis::Layer, reserve: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 62.0), Sense::click());
    let c = sev_color(l.sev);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), if resp.hovered() { CARD_HI } else { CARD });
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, if resp.hovered() { c.gamma_multiply(0.6) } else { LINE }),
        egui::StrokeKind::Inside,
    );
    let tile = egui::Rect::from_min_size(rect.min + Vec2::new(12.0, 13.0), Vec2::splat(36.0));
    p.rect_filled(tile, CornerRadius::same(10), c.gamma_multiply(0.14));
    p.text(tile.center(), egui::Align2::CENTER_CENTER, topic_icon(l.topic), font(18.0, fill()), c);
    p.text(rect.min + Vec2::new(60.0, 13.0), egui::Align2::LEFT_TOP, l.name, font(13.0, semibold()), STRONG);
    let val = cp_core::text::short(&l.value, ((w - 90.0 - reserve) / 6.5).max(8.0) as usize);
    p.text(rect.min + Vec2::new(60.0, 33.0), egui::Align2::LEFT_TOP, val, font(12.0, medium()), c);
    p.circle_filled(rect.right_center() - Vec2::new(16.0, 0.0), 4.0, c);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn timeline(v: &View, ui: &mut Ui) {
    let act = &v.r.activity;
    let changes: Vec<i64> = act.changes.values().flat_map(|k| k.items.iter().map(|c| c.epoch)).collect();
    let series = vec![
        ("sudo", VIOLET, act.sudo.iter().map(|s| s.epoch).collect()),
        ("terminal", ACCENT, act.terminal.iter().map(|t| t.epoch).collect()),
        ("başarısız giriş", AMBER, act.auth_failures.iter().map(|f| f.epoch).collect()),
        ("dosya değişikliği", PINK, changes),
    ];
    activity_chart(ui, "overview-activity", v.r.meta.since_epoch, v.r.meta.generated_epoch, series, 190.0);
}

fn findings(app: &mut App, v: &View, ui: &mut Ui) {
    if v.a.findings.is_empty() {
        empty(ui, "Bulgu yok.");
        return;
    }
    for f in &v.a.findings {
        let r = card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                sev_chip(ui, f.sev);
                ui.label(faint(f.cat));
                ui.label(title(&f.title, 13.5));
                if !f.detail.is_empty() {
                    ui.add(egui::Label::new(dim(&f.detail).size(12.0)).truncate());
                }
            });
        });
        let resp = r.response.interact(Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() && f.target != Target::Overview {
            let (p, t) = nav::resolve(f.target);
            app.go(p, t);
        }
    }
}
