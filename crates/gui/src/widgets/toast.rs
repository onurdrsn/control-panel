/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/toast.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Transient notifications shown at the bottom-right after an      */
/*            action finishes.                                                */
/*                                                                            */
/* ************************************************************************** */

//! Transient notifications shown at the bottom-right after an action finishes.

use super::text::*;
use crate::i18n::tr;
use crate::theme::*;
use eframe::egui::{self, Align2, CornerRadius, Frame, Margin, Stroke};
use egui_phosphor::regular as ic;
use std::time::{Duration, Instant};

const LIFETIME: Duration = Duration::from_secs(6);

pub struct Toast {
    pub ok: bool,
    pub text: String,
    born: Instant,
}

#[derive(Default)]
pub struct Toasts(Vec<Toast>);

impl Toasts {
    pub fn push(&mut self, ok: bool, text: impl Into<String>) {
        self.0.push(Toast { ok, text: text.into(), born: Instant::now() });
        if self.0.len() > 5 {
            self.0.remove(0);
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        self.0.retain(|t| t.born.elapsed() < LIFETIME);
        if self.0.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::unique("toasts"))
            .anchor(Align2::RIGHT_BOTTOM, [-18.0, -18.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                for t in &self.0 {
                    let c = if t.ok { GREEN() } else { RED() };
                    Frame::new()
                        .fill(PANEL())
                        .stroke(Stroke::new(1.0, c.gamma_multiply(0.6)))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_max_width(420.0);
                            ui.horizontal(|ui| {
                                ui.label(icon(if t.ok { ic::CHECK_CIRCLE } else { ic::X_CIRCLE }, 18.0, c));
                                ui.add(egui::Label::new(egui::RichText::new(tr(&t.text)).size(13.0)).wrap());
                            });
                        });
                    ui.add_space(6.0);
                }
            });
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}
