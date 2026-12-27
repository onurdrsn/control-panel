/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/privileges.rs                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Privileges tab: every sudoers rule (NOPASSWD highlighted),      */
/*            sudoers files and administrators.                               */
/*                                                                            */
/* ************************************************************************** */

//! Privileges tab: every sudoers rule (NOPASSWD highlighted), sudoers files and administrators.

use crate::app::{App, Detail};
use crate::pages::View;
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{Feature, Risk, RuleKind, SudoRule};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

fn risk_sev(r: Risk) -> cp_core::analysis::Sev {
    use cp_core::analysis::Sev;
    match r {
        Risk::Critical => Sev::Crit,
        Risk::Warning => Sev::Warn,
        Risk::Normal => Sev::Ok,
    }
}

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    let s = &v.r.security;
    section(ui, ic::CROWN, "Yönetici yetkisi olanlar", "");
    ui.horizontal_wrapped(|ui| {
        if s.admins.is_empty() {
            ui.label(dim("yok"));
        }
        for a in &s.admins {
            chip(ui, a, AMBER);
        }
    });
    if v.r.lacks(Feature::Sudo) {
        return unavailable(ui, "sudoers");
    }
    ui.add_space(10.0);
    let nopass = s.sudoers.iter().filter(|r| r.nopasswd).count();
    section(
        ui,
        ic::LOCK_KEY,
        "sudo kuralları",
        &format!("{} kural · {} şifresiz (NOPASSWD)", s.sudoers.len(), nopass),
    );
    toggle(ui, app.filters.flag("sudo_rules_all"), "Defaults ve takma adları da göster");
    let all = app.filters.is("sudo_rules_all");
    let rows: Vec<&SudoRule> =
        s.sudoers.iter().filter(|r| all || matches!(r.kind, RuleKind::Rule | RuleKind::Include)).collect();
    rules(app, ui, rows);
    ui.add_space(12.0);
    section(ui, ic::FILES, "sudoers dosyaları", "izinler 0440 / sahip 0:0 olmalı");
    files(app, v, ui);
}

fn rules(app: &mut App, ui: &mut Ui, rows: Vec<&SudoRule>) {
    let cols: &[Col] = &[("Risk", 90.0), ("Kim", 140.0), ("Şifre", 110.0), ("Dosya", 230.0), ("Kural", 0.0)];
    let spec = TableSpec::new("sudo-rules", cols, 380.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows,
        |r, c| match c {
            0 => format!("{:?}", risk_sev(r.risk)),
            1 => r.principal.clone(),
            2 => r.nopasswd.to_string(),
            3 => format!("{}:{:05}", r.file, r.line),
            _ => r.text.clone(),
        },
        |ui, c, r| match c {
            0 => {
                sev_chip(ui, risk_sev(r.risk));
            }
            1 => cell(ui, &r.principal),
            2 => {
                if r.nopasswd {
                    chip(ui, "ŞİFRESİZ", RED);
                } else if r.kind == RuleKind::Rule {
                    chip(ui, "şifre ister", GREEN);
                }
            }
            3 => mono(ui, &format!("{}:{}", r.file, r.line)),
            _ => mono(ui, &r.text),
        },
    );
    if let Some(r) = clicked {
        let sev = risk_sev(r.risk);
        let d = Detail::new(format!("{} · {}", r.principal, r.file), ic::LOCK_KEY, sev_color(sev))
            .field("Dosya", format!("{}:{}", r.file, r.line))
            .field("Tür", format!("{:?}", r.kind))
            .field("Şifresiz", if r.nopasswd { "EVET" } else { "hayır" })
            .field("Tüm komutlar", if r.all_cmds { "evet" } else { "hayır" })
            .field("Not", &r.note)
            .body(&r.text);
        app.open(d);
    }
}

fn files(app: &mut App, v: &View, ui: &mut Ui) {
    card(ui, |ui| {
        egui::Grid::new("sudoers-files").num_columns(4).spacing([18.0, 6.0]).striped(true).show(ui, |ui| {
            for h in ["Dosya", "İzin", "Sahip", "Değişiklik"] {
                caption(ui, h);
            }
            ui.end_row();
            for f in &v.r.security.sudoers_files {
                let bad = f.mode != "440" || f.owner != "0:0";
                if ui
                    .add(
                        egui::Label::new(egui::RichText::new(&f.path).monospace().size(12.0))
                            .sense(egui::Sense::click()),
                    )
                    .clicked()
                {
                    app.open(
                        Detail::new(&f.path, ic::FILE_LOCK, if bad { AMBER } else { GREEN })
                            .field("İzin", &f.mode)
                            .field("Sahip", &f.owner)
                            .field("Değişiklik", &f.modified),
                    );
                }
                ui.label(egui::RichText::new(&f.mode).monospace().color(if bad { AMBER } else { GREEN }));
                ui.label(&f.owner);
                ui.label(dim(cp_core::text::rel(&f.modified)));
                ui.end_row();
            }
        });
    });
}
