/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/packages.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Package manager history: installs, removals and package-manager */
/*            commands.                                                       */
/*                                                                            */
/* ************************************************************************** */

//! Package manager history: installs, removals and package-manager commands.

use super::{View, count_line, fill_height};
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{Feature, Pkg};
use cp_core::text::{num, rel};
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

fn action_label(a: &str) -> (&'static str, eframe::egui::Color32) {
    match a {
        "install" => ("KURULDU", GREEN()),
        "remove" => ("KALDIRILDI", RED()),
        "command" => ("KOMUT", VIOLET()),
        _ => ("DİĞER", DIM()),
    }
}

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let act = &v.r.activity;
    page_header(ui, ic::PACKAGE, "Paketler", &format!("{} paket işlemi", num(act.packages_total)), |_| {});
    if v.r.lacks(Feature::Packages) {
        return unavailable(ui, false, "Paket geçmişi");
    }
    history(app, v, ui);
}

/// Install and removal events (also shown below the Windows program list).
pub fn history(app: &mut App, v: &View, ui: &mut Ui) {
    let act = &v.r.activity;
    kpis(&act.packages, ui);
    ui.add_space(12.0);
    search(ui, app.filters.text("pkg"), "paket, sürüm, kullanıcı ara…");
    let q = app.filters.get("pkg");
    let rows: Vec<&Pkg> = act
        .packages
        .iter()
        .rev()
        .filter(|p| matches(&q, &[&p.name, &p.version, &p.user, &p.action]))
        .collect();
    count_line(ui, rows.len(), act.packages.len());
    if let Some(p) = list(app, ui, rows) {
        let (l, col) = action_label(&p.action);
        let d = Detail::new(&p.name, ic::PACKAGE, col).field("İşlem", l).field("Zaman", &p.time);
        app.open(d.field("Sürüm", &p.version).field("Kullanıcı", &p.user));
    }
}

fn kpis(pk: &[Pkg], ui: &mut Ui) {
    let count = |a: &str| num(pk.iter().filter(|p| p.action == a).count());
    let tiles = [
        Kpi::new(ic::DOWNLOAD_SIMPLE, count("install"), "kurulan", GREEN()),
        Kpi::new(ic::TRASH, count("remove"), "kaldırılan", RED()),
        Kpi::new(ic::TERMINAL, count("command"), "paket yöneticisi komutu", VIOLET()),
    ];
    kpi_row(ui, &tiles);
}

fn key(p: &Pkg, c: usize) -> String {
    match c {
        0 => p.time.clone(),
        1 => p.action.clone(),
        2 => p.name.clone(),
        3 => p.version.clone(),
        _ => p.user.clone(),
    }
}

fn draw(ui: &mut Ui, c: usize, p: &Pkg) {
    match c {
        0 => cell_dim(ui, &rel(&p.time)),
        1 => {
            let (l, col) = action_label(&p.action);
            chip(ui, l, col);
        }
        2 => mono(ui, &p.name),
        3 => cell_dim(ui, &p.version),
        _ => cell_dim(ui, &p.user),
    }
}

fn list<'a>(app: &mut App, ui: &mut Ui, rows: Vec<&'a Pkg>) -> Option<&'a Pkg> {
    let cols: &[Col] =
        &[("Zaman", 130.0), ("İşlem", 110.0), ("Paket", 300.0), ("Sürüm", 200.0), ("Kullanıcı", 0.0)];
    let spec = TableSpec::new("packages", cols, fill_height(ui));
    table(ui, &spec, &mut app.filters.sort, rows, key, draw)
}
