/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/input.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Inputs: search field, animated switch, tab strip and            */
/*            checkbox-style toggles.                                         */
/*                                                                            */
/* ************************************************************************** */

//! Inputs: search field, animated switch, tab strip and checkbox-style toggles.

use crate::i18n::tr;
use crate::theme::*;
use eframe::egui::{self, CornerRadius, Frame, Margin, Response, RichText, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as ic;

/// Search box with icon and clear button.
pub fn search(ui: &mut Ui, text: &mut String, hint: &str) -> Response {
    Frame::new()
        .fill(WELL())
        .stroke(Stroke::new(1.0, LINE()))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(ic::MAGNIFYING_GLASS)).color(DIM()));
                let r = ui.add(
                    egui::TextEdit::singleline(text)
                        .hint_text(tr(hint))
                        .frame(Frame::NONE)
                        .desired_width(300.0),
                );
                if !text.is_empty() && ui.small_button(tr(ic::X)).on_hover_text(tr("Temizle")).clicked() {
                    text.clear();
                }
                r
            })
            .inner
        })
        .inner
}

/// iOS-style on/off switch. Returns the response; `clicked()` means the user asked to flip it.
pub fn switch(ui: &mut Ui, on: bool, enabled: bool) -> Response {
    let size = Vec2::new(38.0, 21.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let t = ui.ctx().animate_bool_responsive(resp.id, on);
    let col = if on { GREEN() } else { LINE() };
    let fill = if enabled { col } else { col.gamma_multiply(0.45) };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(255), fill.gamma_multiply(if on { 0.85 } else { 1.0 }));
    let x = egui::lerp(rect.left() + 10.5..=rect.right() - 10.5, t);
    p.circle_filled(egui::pos2(x, rect.center().y), 8.0, if enabled { STRONG() } else { DIM() });
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Horizontal tab strip; returns true when the selection changed.
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, cur: &mut T, items: &[(T, &str, String)]) -> bool {
    let before = *cur;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (v, glyph, label) in items {
            let sel = *cur == *v;
            let text = RichText::new(tr(format!("{glyph}  {label}"))).size(13.0).color(if sel {
                STRONG()
            } else {
                DIM()
            });
            let b = egui::Button::new(tr(text))
                .fill(if sel { ACCENT().gamma_multiply(0.2) } else { CARD() })
                .stroke(Stroke::new(1.0, if sel { ACCENT().gamma_multiply(0.65) } else { LINE() }))
                .corner_radius(CornerRadius::same(9));
            if ui.add(b).clicked() {
                *cur = *v;
            }
        }
    });
    ui.add_space(8.0);
    before != *cur
}

/// Selectable checkbox-like filter.
pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let glyph = if *on { ic::CHECK_SQUARE } else { ic::SQUARE };
    let r = ui.selectable_label(*on, tr(format!("{glyph} {label}")));
    if r.clicked() {
        *on = !*on;
    }
    r
}

/// Small icon button with a tooltip; disabled when `enabled` is false.
pub fn icon_button(ui: &mut Ui, glyph: &str, tip: &str, color: egui::Color32, enabled: bool) -> Response {
    let b =
        egui::Button::new(RichText::new(tr(glyph)).size(15.0).color(if enabled { color } else { FAINT() }))
            .fill(CARD_HI())
            .min_size(Vec2::new(28.0, 26.0));
    ui.add_enabled(enabled, b).on_hover_text(tr(tip)).on_disabled_hover_text(tr(tip))
}
