/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/confirm.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Modal confirmation dialog used before disruptive management     */
/*            actions.                                                        */
/*                                                                            */
/* ************************************************************************** */

//! Modal confirmation dialog used before disruptive management actions.

use super::text::*;
use crate::i18n::tr;
use crate::theme::*;
use eframe::egui::{self, RichText};
use egui_phosphor::regular as ic;

/// What the user is asked to confirm, with the payload to run on "yes".
pub struct Confirm<A> {
    pub title: String,
    pub body: String,
    pub danger: bool,
    pub yes: String,
    pub action: A,
}

/// Show the dialog; returns `Some(true)` on confirm, `Some(false)` on cancel.
pub fn confirm_dialog<A>(ctx: &egui::Context, c: &Confirm<A>) -> Option<bool> {
    let mut out = None;
    let modal = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
        ui.set_width(440.0);
        let color = if c.danger { RED() } else { AMBER() };
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr(ic::WARNING)).family(fill()).size(26.0).color(color));
            ui.label(title(&c.title, 17.0));
        });
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(tr(&c.body)).color(DIM())).wrap());
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            let yes =
                egui::Button::new(RichText::new(tr(&c.yes)).color(STRONG())).fill(color.gamma_multiply(0.55));
            if ui.add(yes).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                out = Some(true);
            }
            if ui.button(tr("Vazgeç")).clicked() {
                out = Some(false);
            }
        });
    });
    if modal.should_close() && out.is_none() {
        out = Some(false);
    }
    out
}
