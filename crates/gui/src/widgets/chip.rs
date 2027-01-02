/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/chip.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Small status marks: pill chips, severity chips, state dots and  */
/*            counters.                                                       */
/*                                                                            */
/* ************************************************************************** */

//! Small status marks: pill chips, severity chips, state dots and counters.

use crate::theme::*;
use cp_core::analysis::Sev;
use eframe::egui::{self, Color32, CornerRadius, Response, Sense, Stroke, Ui, Vec2};

/// Rounded pill with tinted fill.
pub fn chip(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let g = ui.painter().layout_no_wrap(crate::i18n::t(text), font(10.5, semibold()), color);
    let size = g.size() + Vec2::new(16.0, 7.0);
    let (r, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(255), color.gamma_multiply(0.15));
    p.rect_stroke(
        r,
        CornerRadius::same(255),
        Stroke::new(1.0, color.gamma_multiply(0.42)),
        egui::StrokeKind::Inside,
    );
    p.galley(r.center() - g.size() / 2.0, g, color);
    resp
}

pub fn sev_chip(ui: &mut Ui, s: Sev) -> Response {
    chip(ui, sev_label(s), sev_color(s))
}

/// Haloed dot for running/stopped states.
pub fn dot(ui: &mut Ui, color: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 4.0, color);
    ui.painter().circle_stroke(r.center(), 6.5, Stroke::new(2.0, color.gamma_multiply(0.22)));
    resp
}

/// Unit state chip: running / failed / stopped.
pub fn state_chip(ui: &mut Ui, active: &str) -> Response {
    let (label, c) = match active {
        "active" | "running" => ("ÇALIŞIYOR", GREEN()),
        "failed" => ("HATALI", RED()),
        "activating" | "reloading" | "restarting" => ("BAŞLIYOR", AMBER()),
        "paused" => ("DURAKLATILDI", AMBER()),
        "exited" | "created" => ("ÇIKTI", DIM()),
        _ => ("DURDU", FAINT()),
    };
    chip(ui, label, c)
}

/// Badge painted at the right side of a rect (sidebar counters).
pub fn paint_badge(ui: &Ui, rect: egui::Rect, text: &str, color: Color32) {
    let p = ui.painter();
    let g = p.layout_no_wrap(crate::i18n::t(text), font(10.5, bold()), color);
    let size = g.size() + Vec2::new(12.0, 4.0);
    let center = rect.right_center() - Vec2::new(10.0 + size.x / 2.0, 0.0);
    let br = egui::Rect::from_center_size(center, size);
    p.rect_filled(br, CornerRadius::same(255), color.gamma_multiply(0.17));
    p.galley(br.center() - g.size() / 2.0, g, color);
}
