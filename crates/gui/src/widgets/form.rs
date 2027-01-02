/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/form.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Building blocks of the editor dialogs: framed modal, labelled   */
/*            fields, previews, problems and footer.                          */
/*                                                                            */
/* ************************************************************************** */

//! Building blocks of the editor dialogs: framed modal, labelled fields, previews, problems and footer.

use super::text::*;
use crate::i18n::tr;
use crate::theme::*;
use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, Stroke, Ui};
use egui_phosphor::regular as ic;

/// What a dialog asked for this frame.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Reply {
    Keep,
    Close,
    Submit,
}

/// Modal window with an icon header; `body` draws the content and returns the reply.
pub fn dialog(
    ctx: &egui::Context,
    head: (&str, Color32, &str, &str),
    width: f32,
    body: impl FnOnce(&mut Ui) -> Reply,
) -> Reply {
    let (glyph, color, name, sub) = head;
    let mut reply = Reply::Keep;
    let frame = Frame::new()
        .fill(PANEL())
        .stroke(Stroke::new(1.0, LINE()))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(20));
    let m = egui::Modal::new(egui::Id::unique("editor-dialog")).frame(frame).show(ctx, |ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            Frame::new()
                .fill(color.gamma_multiply(0.16))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(8))
                .show(ui, |ui| ui.label(RichText::new(tr(glyph)).family(fill()).size(22.0).color(color)));
            ui.vertical(|ui| {
                ui.label(title(name, 17.0));
                if !sub.is_empty() {
                    ui.label(dim(sub).size(12.0));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if ui.button(tr(ic::X)).on_hover_text(tr("Kapat (Esc)")).clicked() {
                    reply = Reply::Close;
                }
            });
        });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        // min_scrolled_height too: inside a modal the available height is unknown on the first frames
        // and the area would otherwise collapse to a sliver (clipping maps, tabs and logs).
        let h = ctx.content_rect().height() * 0.72;
        let r = egui::ScrollArea::vertical().max_height(h).min_scrolled_height(h).show(ui, body).inner;
        if reply == Reply::Keep {
            reply = r;
        }
    });
    if m.should_close() && reply == Reply::Keep { Reply::Close } else { reply }
}

/// Caption above an input, with an optional help line under it.
pub fn label(ui: &mut Ui, name: &str, help: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(tr(name)).family(semibold()).size(12.5).color(TEXT()));
    if !help.is_empty() {
        ui.label(faint(help).size(11.5));
    }
}

/// Labelled single-line text field.
pub fn field(ui: &mut Ui, name: &str, help: &str, text: &mut String, hint: &str) -> egui::Response {
    label(ui, name, help);
    ui.add(
        egui::TextEdit::singleline(text)
            .hint_text(tr(hint))
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(8, 5)),
    )
}

/// Switch followed by its label; flips `on` when clicked.
pub fn labeled_switch(ui: &mut Ui, on: &mut bool, text: &str) {
    ui.horizontal(|ui| {
        if super::switch(ui, *on, true).clicked() {
            *on = !*on;
        }
        ui.label(tr(text));
    });
}

/// Password field (masked).
pub fn secret(ui: &mut Ui, name: &str, text: &mut String) -> egui::Response {
    label(ui, name, "");
    ui.add(
        egui::TextEdit::singleline(text)
            .password(true)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(8, 5)),
    )
}

/// Monospace multi-line editor (configuration files).
pub fn code_area(ui: &mut Ui, text: &mut String, rows: usize) -> egui::Response {
    Frame::new()
        .fill(WELL())
        .stroke(Stroke::new(1.0, LINE()))
        .corner_radius(CornerRadius::same(8))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(text)
                    .code_editor()
                    .desired_rows(rows)
                    .desired_width(f32::INFINITY)
                    .frame(Frame::NONE),
            )
        })
        .inner
}

/// Combo box over fixed choices; `labels` (same length) are shown instead of raw values when given.
pub fn choice(ui: &mut Ui, id: &str, value: &mut String, values: &[&str], labels: &[&str]) -> bool {
    let shown = |v: &str| {
        values.iter().position(|x| *x == v).and_then(|i| labels.get(i)).copied().unwrap_or(v).to_string()
    };
    let before = value.clone();
    egui::ComboBox::from_id_salt(id).selected_text(tr(shown(value))).width(220.0).show_ui(ui, |ui| {
        for v in values {
            ui.selectable_value(value, v.to_string(), tr(shown(v)));
        }
    });
    before != *value
}

/// Read-only preview of what will be written.
pub fn preview(ui: &mut Ui, head: &str, text: &str) {
    label(ui, head, "");
    Frame::new()
        .fill(WELL())
        .stroke(Stroke::new(1.0, LINE()))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(tr(text)).monospace().size(12.0).color(TEAL())).wrap());
        });
}

/// List of blocking problems (red) — empty list draws nothing.
pub fn problems<S: AsRef<str>>(ui: &mut Ui, list: &[S]) {
    for p in list {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tr(ic::WARNING_CIRCLE)).color(RED()));
            ui.label(RichText::new(tr(p.as_ref())).size(12.0).color(RED()));
        });
    }
}

/// Informational note with an icon.
pub fn note(ui: &mut Ui, glyph: &str, color: Color32, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tr(glyph)).family(fill()).color(color));
        ui.label(RichText::new(tr(text)).size(12.0).color(DIM()));
    });
}

/// Primary + cancel buttons; returns Submit/Close when pressed.
pub fn footer(ui: &mut Ui, ok: &str, color: Color32, enabled: bool) -> Reply {
    ui.add_space(12.0);
    let mut r = Reply::Keep;
    ui.horizontal(|ui| {
        let b = egui::Button::new(RichText::new(tr(ok)).family(semibold()).color(STRONG()))
            .fill(color.gamma_multiply(if enabled { 0.6 } else { 0.2 }))
            .min_size(egui::vec2(140.0, 32.0))
            .corner_radius(CornerRadius::same(9));
        if ui.add_enabled(enabled, b).clicked() {
            r = Reply::Submit;
        }
        if ui.add(egui::Button::new(tr("Vazgeç")).min_size(egui::vec2(90.0, 32.0))).clicked() {
            r = Reply::Close;
        }
    });
    r
}

/// Pencil + trash buttons of a table row: `Some(false)` = edit, `Some(true)` = delete.
pub fn edit_delete(ui: &mut Ui, enabled: bool) -> Option<bool> {
    let mut r = None;
    if super::icon_button(ui, ic::PENCIL_SIMPLE, "Düzenle", ACCENT(), enabled).clicked() {
        r = Some(false);
    }
    if super::icon_button(ui, ic::TRASH, "Sil", RED(), enabled).clicked() {
        r = Some(true);
    }
    r
}

/// Button with icon and label in an accent color (page toolbars).
pub fn action_button(ui: &mut Ui, glyph: &str, text: &str, color: Color32) -> egui::Response {
    let b = egui::Button::new(RichText::new(tr(format!("{glyph}  {text}"))).color(STRONG()))
        .fill(color.gamma_multiply(0.32))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.6)))
        .corner_radius(CornerRadius::same(8));
    ui.add(b)
}
