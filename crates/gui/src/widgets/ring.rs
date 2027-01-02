/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/ring.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Gauges: the security score ring and horizontal meters.          */
/*                                                                            */
/* ************************************************************************** */

//! Gauges: the security score ring and horizontal meters.

use crate::i18n::tr;
use crate::theme::*;
use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

fn arc(c: Pos2, rad: f32, from: f32, span: f32, frac: f32) -> Vec<Pos2> {
    let seg = 140;
    let n = ((seg as f32 * frac) as usize).max(1);
    (0..=n)
        .map(|i| {
            let a = from + span * (i as f32 / seg as f32);
            c + Vec2::new(a.cos(), a.sin()) * rad
        })
        .collect()
}

/// 270° ring with the score in the middle.
pub fn score_ring(ui: &mut Ui, score: u32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let (c, rad) = (rect.center(), size / 2.0 - 12.0);
    let color = score_color(score);
    let (from, span) = (std::f32::consts::PI * 0.75, std::f32::consts::PI * 1.5);
    p.add(Shape::line(arc(c, rad, from, span, 1.0), Stroke::new(13.0, LINE())));
    let frac = score.min(100) as f32 / 100.0;
    if frac > 0.0 {
        p.add(Shape::line(arc(c, rad, from, span, frac), Stroke::new(13.0, color)));
    }
    p.text(
        c - Vec2::new(0.0, 8.0),
        Align2::CENTER_CENTER,
        score.to_string(),
        font(size * 0.28, bold()),
        STRONG(),
    );
    p.text(
        c + Vec2::new(0.0, size * 0.18),
        Align2::CENTER_CENTER,
        crate::i18n::t("GÜVENLİK PUANI"),
        font(10.0, semibold()),
        DIM(),
    );
}

pub fn score_color(score: u32) -> Color32 {
    match score {
        85.. => GREEN(),
        65..=84 => AMBER(),
        _ => RED(),
    }
}

/// Thin progress bar (0..=1) with a label on the left and value on the right.
pub fn meter(ui: &mut Ui, label: &str, value: &str, frac: f32, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr(label)).size(12.0).color(DIM()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(tr(value)).family(semibold()).size(12.0));
        });
    });
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::same(3), WELL());
    let fr = Rect::from_min_size(r.min, Vec2::new(r.width() * frac.clamp(0.0, 1.0), r.height()));
    ui.painter().rect_filled(fr, CornerRadius::same(3), color);
}
