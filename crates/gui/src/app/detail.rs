/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/detail.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Right-hand detail panel: key/value fields plus a monospace      */
/*            body, copyable.                                                 */
/*                                                                            */
/* ************************************************************************** */

//! Right-hand detail panel: key/value fields plus a monospace body, copyable.

use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, Ui};
use egui_phosphor::regular as ic;

pub struct Detail {
    pub title: String,
    pub icon: &'static str,
    pub color: Color32,
    pub fields: Vec<(String, String)>,
    pub body: String,
}

impl Detail {
    pub fn new(title: impl Into<String>, icon: &'static str, color: Color32) -> Self {
        Detail { title: title.into(), icon, color, fields: Vec::new(), body: String::new() }
    }

    pub fn field(mut self, k: &str, v: impl Into<String>) -> Self {
        let v = v.into();
        if !v.is_empty() {
            self.fields.push((k.into(), v));
        }
        self
    }

    pub fn body(mut self, b: impl Into<String>) -> Self {
        self.body = b.into();
        self
    }

    fn as_text(&self) -> String {
        use crate::i18n::t;
        let mut s = format!("{}\n", t(&self.title));
        for (k, v) in &self.fields {
            s += &format!("{}: {}\n", t(k), t(v));
        }
        if !self.body.is_empty() {
            s += &format!("\n{}\n", t(&self.body));
        }
        s
    }
}

/// Draw the panel; returns true when it should close.
pub fn show(ui: &mut Ui, d: &Detail) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr(d.icon)).family(fill()).size(20.0).color(d.color));
        ui.label(title("Ayrıntı", 15.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close |= ui.button(tr(ic::X)).on_hover_text(tr("Kapat (Esc)")).clicked();
            if ui.button(tr(format!("{} Kopyala", ic::COPY))).clicked() {
                ui.ctx().copy_text(d.as_text());
            }
        });
    });
    ui.separator();
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add(egui::Label::new(title(d.title.clone(), 14.5)).wrap());
        ui.add_space(8.0);
        egui::Grid::new("detail").num_columns(2).spacing([12.0, 8.0]).striped(true).show(ui, |ui| {
            for (k, v) in &d.fields {
                ui.label(dim(k.clone()).size(12.0));
                ui.add(egui::Label::new(RichText::new(tr(v)).monospace().size(12.0)).wrap().selectable(true));
                ui.end_row();
            }
        });
        if !d.body.is_empty() {
            ui.add_space(10.0);
            Frame::new()
                .fill(WELL())
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(tr(&d.body)).monospace().size(12.0))
                            .wrap()
                            .selectable(true),
                    );
                });
        }
    });
    close || ui.input(|i| i.key_pressed(egui::Key::Escape))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_fields_are_skipped_and_copy_text_is_complete() {
        let d = Detail::new("sshd", ic::GEAR, ACCENT()).field("Durum", "active").field("Boş", "").body("log");
        assert_eq!(d.fields.len(), 1);
        assert_eq!(d.as_text(), "sshd\nDurum: active\n\nlog\n");
    }
}
