/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/programs.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows: installed programs, with the MSI install and removal   */
/*            events below as history.                                        */
/*                                                                            */
/* ************************************************************************** */

//! Windows: installed programs, with the MSI install and removal events below as history.

use super::{View, count_line, packages};
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{Program, ProgramScope};
use cp_core::text::num;
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

fn scope(s: ProgramScope) -> &'static str {
    match s {
        ProgramScope::Machine => "tüm kullanıcılar",
        ProgramScope::Machine32 => "tüm kullanıcılar (32 bit)",
        ProgramScope::User => "yalnızca siz",
    }
}

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let all = &v.r.activity.programs;
    page_header(ui, ic::PACKAGE, "Programlar", &format!("{} kurulu program", num(all.len())), |_| {});
    search(ui, app.filters.text("prog"), "program, sürüm, yayıncı ara…");
    let q = app.filters.get("prog");
    let hit = |p: &&Program| matches(&q, &[&p.name, &p.version, &p.publisher]);
    let rows: Vec<&Program> = all.iter().filter(hit).collect();
    count_line(ui, rows.len(), all.len());
    let cols: &[Col] = &[
        ("Program", 360.0),
        ("Sürüm", 150.0),
        ("Yayıncı", 260.0),
        ("Kurulum tarihi", 130.0),
        ("Kapsam", 0.0),
    ];
    let spec = TableSpec::new("programs", cols, 460.0);
    if let Some(p) = table(ui, &spec, &mut app.filters.sort, rows, key, draw) {
        let d = Detail::new(&p.name, ic::PACKAGE, ACCENT())
            .field("Sürüm", &p.version)
            .field("Yayıncı", &p.publisher)
            .field("Kurulum tarihi", &p.installed);
        app.open(d.field("Kapsam", scope(p.scope)));
    }
    ui.add_space(14.0);
    section(ui, ic::CLOCK_COUNTER_CLOCKWISE, "Kurulum geçmişi", "MSI kurma ve kaldırma olayları");
    packages::history(app, v, ui);
}

fn key(p: &Program, c: usize) -> String {
    match c {
        0 => p.name.to_lowercase(),
        1 => p.version.clone(),
        2 => p.publisher.to_lowercase(),
        3 => p.installed.clone(),
        _ => format!("{:?}", p.scope),
    }
}

fn draw(ui: &mut Ui, c: usize, p: &Program) {
    match c {
        0 => mono(ui, &p.name),
        1 => mono(ui, &p.version),
        2 => mono(ui, &p.publisher),
        3 => mono(ui, &p.installed),
        _ => cell_dim(ui, scope(p.scope)),
    }
}
