/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/text.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Typography helpers: weighted rich text and common label kinds.  */
/*                                                                            */
/* ************************************************************************** */

//! Typography helpers: weighted rich text and common label kinds.

use crate::i18n::t as tl;
use crate::theme::*;
use eframe::egui::{RichText, Ui};

/// Title text in the given weight family.
pub fn title(t: impl Into<String>, size: f32) -> RichText {
    RichText::new(tl(&t.into())).family(semibold()).size(size).color(STRONG())
}

pub fn strong(t: impl Into<String>, size: f32) -> RichText {
    RichText::new(tl(&t.into())).family(bold()).size(size).color(STRONG())
}

pub fn dim(t: impl Into<String>) -> RichText {
    RichText::new(tl(&t.into())).color(DIM())
}

pub fn faint(t: impl Into<String>) -> RichText {
    RichText::new(tl(&t.into())).color(FAINT()).size(11.0)
}

/// Small upper-case label above a group.
pub fn caption(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(tl(t).to_uppercase()).family(semibold()).size(10.5).color(FAINT()));
}

/// Monospace cell, truncated with a full hover text.
pub fn mono(ui: &mut Ui, s: &str) {
    ui.add(
        eframe::egui::Label::new(RichText::new(cp_core::text::short(s, 400)).monospace().size(12.0))
            .truncate(),
    )
    .on_hover_text(s);
}

/// Ordinary single-line cell.
pub fn cell(ui: &mut Ui, s: &str) {
    ui.add(eframe::egui::Label::new(RichText::new(tl(s)).size(13.0)).truncate());
}

/// Secondary single-line cell.
pub fn cell_dim(ui: &mut Ui, s: &str) {
    ui.add(eframe::egui::Label::new(RichText::new(tl(s)).size(12.0).color(DIM())).truncate());
}

/// Icon glyph in a color.
pub fn icon(ic: &str, size: f32, color: eframe::egui::Color32) -> RichText {
    RichText::new(ic).size(size).color(color)
}
