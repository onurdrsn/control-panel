/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/access.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Access control tab: LSM stack, AppArmor profiles and confined   */
/*            processes, SELinux state.                                       */
/*                                                                            */
/* ************************************************************************** */

//! Access control tab: LSM stack, AppArmor profiles and confined processes, SELinux state.

use crate::app::{App, Detail};
use crate::pages::View;
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{ConfinedProc, Feature, Profile};
use cp_core::text::num;
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

fn mode_color(m: &str) -> eframe::egui::Color32 {
    match m {
        "enforce" => GREEN,
        "complain" => AMBER,
        "kill" | "unconfined" => RED,
        _ => DIM,
    }
}

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    if v.r.lacks(Feature::AccessControl) {
        return unavailable(ui, "Zorunlu erişim denetimi (AppArmor/SELinux)");
    }
    let a = &v.r.security.access;
    let enforce = a.profiles.iter().filter(|p| p.mode == "enforce").count();
    let complain = a.profiles.iter().filter(|p| p.mode == "complain").count();
    let tiles = [
        Kpi::new(
            ic::SHIELD_CHEVRON,
            on_off(a.apparmor_enabled),
            "AppArmor",
            if a.apparmor_enabled { GREEN } else { RED },
        )
        .sub(format!("SELinux: {}", a.selinux)),
        Kpi::new(ic::SHIELD_CHECK, num(enforce), "zorunlu profil", ACCENT)
            .sub(format!("{complain} şikâyet modunda")),
        Kpi::new(ic::CPU, num(a.processes.len()), "kısıtlanan süreç", VIOLET),
        Kpi::new(ic::LOCK, lockdown(&a.lockdown), "çekirdek kilidi", TEAL).sub(a.lsm.clone()),
    ];
    kpi_row(ui, &tiles);
    ui.add_space(10.0);
    search(ui, app.filters.text("aa"), "profil veya program ara…");
    let q = app.filters.get("aa");
    ui.columns(2, |c| {
        section(&mut c[0], ic::LIST_BULLETS, "Profiller", &format!("{} profil", a.profiles.len()));
        profiles(app, &mut c[0], a.profiles.iter().filter(|p| matches(&q, &[&p.name, &p.mode])).collect());
        section(&mut c[1], ic::CPU, "Kısıtlanan süreçler", "");
        processes(
            app,
            &mut c[1],
            a.processes.iter().filter(|p| matches(&q, &[&p.exe, &p.profile])).collect(),
        );
    });
}

fn on_off(b: bool) -> &'static str {
    if b { "AÇIK" } else { "KAPALI" }
}

/// "none [integrity] confidentiality" → "integrity".
fn lockdown(s: &str) -> &str {
    s.split('[').nth(1).and_then(|r| r.split(']').next()).unwrap_or(if s.is_empty() { "—" } else { s })
}

fn profiles(app: &mut App, ui: &mut Ui, rows: Vec<&Profile>) {
    let cols: &[Col] = &[("Mod", 100.0), ("Profil", 0.0)];
    let spec = TableSpec::new("aa-profiles", cols, 460.0);
    table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows,
        |p, c| if c == 0 { p.mode.clone() } else { p.name.clone() },
        |ui, c, p| {
            if c == 0 {
                chip(ui, &p.mode.to_uppercase(), mode_color(&p.mode));
            } else {
                mono(ui, &p.name);
            }
        },
    );
}

fn processes(app: &mut App, ui: &mut Ui, rows: Vec<&ConfinedProc>) {
    if rows.is_empty() {
        return empty(ui, "Kısıtlanan süreç yok.");
    }
    let cols: &[Col] = &[("PID", 70.0), ("Mod", 100.0), ("Program", 0.0)];
    let spec = TableSpec::new("aa-procs", cols, 460.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows,
        |p, c| match c {
            0 => format!("{:>10}", p.pid),
            1 => p.mode.clone(),
            _ => p.exe.clone(),
        },
        |ui, c, p| match c {
            0 => cell_dim(ui, &p.pid),
            1 => {
                chip(ui, &p.mode.to_uppercase(), mode_color(&p.mode));
            }
            _ => mono(ui, &p.exe),
        },
    );
    if let Some(p) = clicked {
        app.open(
            Detail::new(&p.exe, ic::CPU, mode_color(&p.mode))
                .field("PID", &p.pid)
                .field("Profil", &p.profile)
                .field("Mod", &p.mode),
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn lockdown_mode_is_extracted() {
        assert_eq!(super::lockdown("none [integrity] confidentiality"), "integrity");
        assert_eq!(super::lockdown(""), "—");
    }
}
