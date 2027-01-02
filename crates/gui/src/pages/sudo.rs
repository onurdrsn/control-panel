/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/sudo.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: sudo history (privileged commands only), kept apart from        */
/*            ordinary terminal commands.                                     */
/*                                                                            */
/* ************************************************************************** */

//! sudo history (privileged commands only), kept apart from ordinary terminal commands.

use super::{View, count_line, fill_height};
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::SudoCmd;
use cp_core::text::{num, rel};
use eframe::egui::Ui;
use egui_phosphor::regular as ic;
use std::collections::BTreeMap;

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let all = &v.r.activity.sudo;
    page_header(
        ui,
        ic::LOCK_KEY,
        "sudo Komutları",
        "yönetici yetkisiyle çalıştırılan her komut — terminal komutlarından ayrı",
        |_| {},
    );
    if v.r.lacks(cp_core::model::Feature::Sudo) {
        return unavailable(ui, false, "sudo geçmişi");
    }
    kpis(all, ui);
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        search(ui, app.filters.text("sudo"), "komut, kullanıcı, klasör ara…");
        toggle(ui, app.filters.flag("sudo_denied"), "Yalnızca reddedilenler");
        toggle(ui, app.filters.flag("sudo_repeat"), "Aynı komutları grupla");
    });
    let q = app.filters.get("sudo");
    let only_denied = app.filters.is("sudo_denied");
    let rows: Vec<&SudoCmd> = all
        .iter()
        .rev()
        .filter(|s| (!only_denied || s.denied) && matches(&q, &[&s.command, &s.user, &s.cwd, &s.run_as]))
        .collect();
    count_line(ui, rows.len(), all.len());
    if app.filters.is("sudo_repeat") {
        grouped(app, ui, &rows);
    } else {
        list(app, ui, rows);
    }
}

fn kpis(all: &[SudoCmd], ui: &mut Ui) {
    let denied = all.iter().filter(|s| s.denied).count();
    let mut users: Vec<&str> = all.iter().map(|s| s.user.as_str()).collect();
    users.sort_unstable();
    users.dedup();
    let as_root = all.iter().filter(|s| s.run_as == "root").count();
    let tiles = [
        Kpi::new(ic::LOCK_KEY, num(all.len()), "toplam sudo", VIOLET()),
        Kpi::new(ic::PROHIBIT, num(denied), "reddedilen", if denied > 0 { RED() } else { GREEN() })
            .sub("yanlış şifre / yetkisiz"),
        Kpi::new(ic::USERS, num(users.len()), "kullanıcı", ACCENT()).sub(users.join(", ")),
        Kpi::new(ic::CROWN, num(as_root), "root olarak", AMBER()),
    ];
    kpi_row(ui, &tiles);
}

fn list(app: &mut App, ui: &mut Ui, rows: Vec<&SudoCmd>) {
    let cols: &[Col] =
        &[("Zaman", 130.0), ("Kullanıcı", 100.0), ("Hedef", 70.0), ("Klasör", 190.0), ("Komut", 0.0)];
    let spec = TableSpec::new("sudo", cols, fill_height(ui));
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows,
        |s, c| match c {
            0 => format!("{:012}", s.epoch),
            1 => s.user.clone(),
            2 => s.run_as.clone(),
            3 => s.cwd.clone(),
            _ => s.command.clone(),
        },
        |ui, c, s| match c {
            0 => cell_dim(ui, &rel(&s.time)),
            1 => {
                if s.denied {
                    ui.label(icon(ic::PROHIBIT, 13.0, RED())).on_hover_text(tr(&s.reason));
                }
                cell(ui, &s.user);
            }
            2 => cell_dim(ui, &s.run_as),
            3 => mono(ui, &s.cwd),
            _ => mono(ui, &s.command),
        },
    );
    if let Some(s) = clicked {
        app.open(detail(s));
    }
}

fn grouped(app: &mut App, ui: &mut Ui, rows: &[&SudoCmd]) {
    let mut g: BTreeMap<(&str, &str), (usize, &SudoCmd)> = BTreeMap::new();
    for s in rows {
        let e = g.entry((s.command.as_str(), s.user.as_str())).or_insert((0, s));
        e.0 += 1;
    }
    let mut items: Vec<(usize, &SudoCmd)> = g.into_values().collect();
    items.sort_by_key(|x| std::cmp::Reverse(x.1.epoch));
    let cols: &[Col] = &[("Son", 130.0), ("Adet", 70.0), ("Kullanıcı", 100.0), ("Komut", 0.0)];
    let spec = TableSpec::new("sudo-grouped", cols, fill_height(ui));
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        items.iter().collect(),
        |x, c| match c {
            0 => format!("{:012}", x.1.epoch),
            1 => format!("{:08}", x.0),
            2 => x.1.user.clone(),
            _ => x.1.command.clone(),
        },
        |ui, c, x| match c {
            0 => cell_dim(ui, &rel(&x.1.time)),
            1 => {
                chip(ui, &format!("×{}", x.0), if x.0 > 1 { VIOLET() } else { FAINT() });
            }
            2 => cell(ui, &x.1.user),
            _ => mono(ui, &x.1.command),
        },
    );
    if let Some(x) = clicked {
        app.open(detail(x.1).field("Tekrar", num(x.0)));
    }
}

fn detail(s: &SudoCmd) -> Detail {
    let (glyph, color) = if s.denied { (ic::PROHIBIT, RED()) } else { (ic::LOCK_KEY, VIOLET()) };
    Detail::new(cp_core::text::short(&s.command, 80), glyph, color)
        .field("Zaman", &s.time)
        .field("Kullanıcı", &s.user)
        .field("Hedef kullanıcı", &s.run_as)
        .field("Terminal", &s.tty)
        .field("Klasör", &s.cwd)
        .field("Sonuç", if s.denied { format!("REDDEDİLDİ · {}", s.reason) } else { "izin verildi".into() })
        .body(&s.command)
}
