/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/kpi.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Clickable KPI tiles and the helper that sizes a row of them.    */
/*                                                                            */
/* ************************************************************************** */

//! Clickable KPI tiles and the helper that sizes a row of them.

use crate::theme::*;
use eframe::egui::{self, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, Ui, Vec2};

pub struct Kpi<'a> {
    pub glyph: &'a str,
    pub value: String,
    pub label: &'a str,
    pub sub: String,
    pub color: Color32,
}

impl<'a> Kpi<'a> {
    pub fn new(glyph: &'a str, value: impl Into<String>, label: &'a str, color: Color32) -> Self {
        Kpi { glyph, value: value.into(), label, sub: String::new(), color }
    }

    /// Secondary line under the value.
    pub fn sub(mut self, s: impl Into<String>) -> Self {
        self.sub = s.into();
        self
    }
}

/// Width of each tile so `n` tiles fill the row.
pub fn kpi_width(ui: &Ui, n: usize) -> f32 {
    let gap = ui.spacing().item_spacing.x;
    ((ui.available_width() - gap * (n as f32 - 1.0)) / n as f32).floor().max(150.0)
}

pub fn kpi(ui: &mut Ui, w: f32, k: &Kpi) -> Response {
    let h = 100.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hov = resp.hovered();
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(14), if hov { CARD_HI() } else { CARD() });
    let edge = if hov { k.color.gamma_multiply(0.7) } else { LINE() };
    p.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    p.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(0.0, 16.0), Vec2::new(3.0, h - 32.0)),
        CornerRadius::same(2),
        k.color,
    );
    let tile = Rect::from_min_size(rect.right_top() + Vec2::new(-46.0, 14.0), Vec2::splat(32.0));
    p.rect_filled(tile, CornerRadius::same(9), k.color.gamma_multiply(0.14));
    p.text(tile.center(), Align2::CENTER_CENTER, k.glyph, font(17.0, fill()), k.color);
    p.text(
        rect.min + Vec2::new(18.0, 15.0),
        Align2::LEFT_TOP,
        crate::i18n::t(k.label),
        font(12.0, medium()),
        DIM(),
    );
    p.text(rect.min + Vec2::new(18.0, 34.0), Align2::LEFT_TOP, &k.value, font(29.0, bold()), STRONG());
    if !k.sub.is_empty() {
        p.text(
            rect.min + Vec2::new(18.0, 76.0),
            Align2::LEFT_TOP,
            crate::i18n::t(&k.sub),
            font(11.5, medium()),
            k.color.gamma_multiply(0.95),
        );
    }
    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Lay out tiles in one row; returns the index of a clicked tile.
pub fn kpi_row(ui: &mut Ui, tiles: &[Kpi]) -> Option<usize> {
    let w = kpi_width(ui, tiles.len());
    let mut clicked = None;
    ui.horizontal(|ui| {
        for (i, k) in tiles.iter().enumerate() {
            if kpi(ui, w, k).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}
