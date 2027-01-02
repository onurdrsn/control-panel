/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/findings.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Finding lists with "seen" (acknowledge) and "undo" buttons,     */
/*            shared by several pages.                                        */
/*                                                                            */
/* ************************************************************************** */

//! Finding lists with "seen" (acknowledge) and "undo" buttons, shared by several pages.

use crate::app::{App, nav};
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::{Finding, Sev, Target};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

/// What the user asked for on a finding row.
enum Req {
    Open(Target),
    Ack(Finding),
    Unack(Finding),
}

fn ack_tip(f: &Finding) -> &'static str {
    if f.is_change() {
        "Gördüm: bu ana kadarki değişiklikler incelendi sayılır; yeni bir değişiklik olursa yeniden uyarır"
    } else {
        "Gördüm: bilinçli bir tercih olarak kabul et; puanı düşürmez, “Onaylananlar”dan geri alınabilir"
    }
}

/// One finding card; `reviewed` rows show "undo" instead of "seen".
fn row(ui: &mut Ui, f: &Finding, reviewed: bool) -> Option<Req> {
    let mut req = None;
    card_frame().inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            if reviewed {
                chip(ui, "ONAYLANDI", FAINT());
            } else {
                sev_chip(ui, f.sev);
            }
            ui.label(faint(f.cat));
            ui.label(title(&f.title, 13.5));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if reviewed {
                    if ui.button(tr(format!("{} Geri al", ic::ARROW_COUNTER_CLOCKWISE))).clicked() {
                        req = Some(Req::Unack(f.clone()));
                    }
                } else if f.sev != Sev::Ok
                    && ui.button(tr(format!("{} Gördüm", ic::CHECK))).on_hover_text(tr(ack_tip(f))).clicked()
                {
                    req = Some(Req::Ack(f.clone()));
                }
                if f.target != Target::Overview
                    && ui
                        .button(tr(format!("{} İncele", ic::ARROW_RIGHT)))
                        .on_hover_text(tr("İlgili sayfaya git"))
                        .clicked()
                {
                    req = Some(Req::Open(f.target));
                }
                if !f.detail.is_empty() {
                    ui.add(egui::Label::new(dim(&f.detail).size(12.0)).truncate());
                }
            });
        });
    });
    req
}

fn apply(app: &mut App, req: Option<Req>) {
    match req {
        Some(Req::Open(t)) => {
            let (p, tab) = nav::resolve(t);
            app.go(p, tab);
        }
        Some(Req::Ack(f)) => app.ack(&f),
        Some(Req::Unack(f)) => app.unack(&f),
        None => {}
    }
}

/// Open findings, then the acknowledged ones in a collapsed group.
pub fn list<'a>(app: &mut App, ui: &mut Ui, open: impl Iterator<Item = &'a Finding>, reviewed: &[&Finding]) {
    let mut req = None;
    let mut any = false;
    for f in open {
        any = true;
        req = row(ui, f, false).or(req);
        ui.add_space(4.0);
    }
    if !any {
        empty(ui, "Açık bulgu yok.");
    }
    if !reviewed.is_empty() {
        let head = format!("{} Onaylananlar ({}) — puanı etkilemez", ic::CHECK_CIRCLE, reviewed.len());
        egui::CollapsingHeader::new(tr(head)).id_salt("reviewed-findings").show(ui, |ui| {
            for f in reviewed {
                req = row(ui, f, true).or(req.take());
                ui.add_space(4.0);
            }
        });
    }
    apply(app, req);
}
