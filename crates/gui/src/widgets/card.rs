/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/card.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Surfaces: cards, page and section headers, empty and "not       */
/*            available" states.                                              */
/*                                                                            */
/* ************************************************************************** */

//! Surfaces: cards, page and section headers, empty and "not available" states.

use super::text::*;
use crate::i18n::tr;
use crate::theme::*;
use eframe::egui::{self, Align2, CornerRadius, Frame, Margin, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as ic;

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD())
        .stroke(Stroke::new(1.0, LINE()))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(16))
}

/// Card whose content is always laid out top-to-bottom, even inside a horizontal row.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame().show(ui, |ui| ui.vertical(add).inner).inner
}

/// Card with a colored left accent and a tinted background.
pub fn callout<R>(ui: &mut Ui, color: egui::Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let r = Frame::new()
        .fill(color.gamma_multiply(0.08))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin { left: 18, right: 14, top: 12, bottom: 12 })
        .show(ui, |ui| ui.vertical(add).inner);
    let rect = r.response.rect;
    let strip = egui::Rect::from_min_size(
        rect.min + Vec2::new(0.0, 10.0),
        Vec2::new(3.0, (rect.height() - 20.0).max(4.0)),
    );
    ui.painter().rect_filled(strip, CornerRadius::same(2), color);
    r.inner
}

/// Icon tile + title + subtitle at the top of a page; `right` renders actions on the right.
pub fn page_header(ui: &mut Ui, glyph: &str, name: &str, sub: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(12), ACCENT().gamma_multiply(0.13));
        ui.painter().rect_stroke(
            r,
            CornerRadius::same(12),
            Stroke::new(1.0, ACCENT().gamma_multiply(0.3)),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, font(23.0, fill()), ACCENT());
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(title(name, 22.0));
            ui.label(dim(sub).size(12.5));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
    });
    ui.add_space(12.0);
}

/// Icon + title + optional subtitle for a group inside a page.
pub fn section(ui: &mut Ui, glyph: &str, name: &str, sub: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(icon(glyph, 17.0, ACCENT()));
        ui.label(title(name, 15.5));
        if !sub.is_empty() {
            ui.label(dim(sub).size(12.0));
        }
    });
    ui.add_space(4.0);
}

/// Green "nothing to show" line.
pub fn empty(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.label(icon(ic::CHECK_CIRCLE, 15.0, GREEN()));
        ui.label(dim(text));
    });
}

/// Notice for a section without data: readable only with administrator rights, or not installed.
/// (Sections the platform does not have are not shown at all.)
pub fn unavailable(ui: &mut Ui, denied: bool, what: &str) {
    let text = if denied {
        format!("{what}: okumak için yönetici yetkisi gerekir.")
    } else {
        format!("{what}: bu bilgisayarda kurulu ya da etkin değil.")
    };
    callout(ui, FAINT(), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(icon(ic::PROHIBIT, 16.0, DIM()));
            ui.label(dim(text));
        });
    });
}

/// Centered large state (loading / error) for a whole page.
pub fn hero(ui: &mut Ui, glyph: &str, color: egui::Color32, head: &str, body: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(ui.available_height() * 0.28);
        ui.label(egui::RichText::new(tr(glyph)).family(fill()).size(56.0).color(color));
        ui.add_space(6.0);
        ui.label(title(head, 21.0));
        ui.add_space(2.0);
        ui.label(dim(body));
    });
}
