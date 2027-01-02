/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/terminal.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Ordinary terminal commands recorded by the audit subsystem      */
/*            (execve of interactive sessions).                               */
/*                                                                            */
/* ************************************************************************** */

//! Ordinary terminal commands recorded by the audit subsystem (execve of interactive sessions).

use super::{View, count_line, fill_height};
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{Feature, Platform, TermCmd};
use cp_core::text::{num, rel};
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let act = &v.r.activity;
    let windows = v.r.meta.platform == Platform::Windows;
    let sub = format!(
        "terminalde çalıştırılan komutlar · {} kayıt (son {} gösteriliyor)",
        num(act.terminal_total),
        num(act.terminal.len())
    );
    page_header(ui, ic::TERMINAL_WINDOW, "Terminal Komutları", &sub, |_| {});
    if v.r.lacks(Feature::Terminal) {
        return unavailable(ui, false, "Komut denetimi (auditd)");
    }
    if windows {
        note(
            ui,
            ic::INFO,
            ACCENT(),
            "Kendi PowerShell geçmişiniz okunur. Bu dosyada zaman bilgisi yoktur; zamanlı kayıtlar yalnızca \
             betik bloğu günlüğü (olay 4104) açıksa görünür. Şifre olabilecek değerler gizlenir.",
        );
        ui.add_space(6.0);
    }
    ui.horizontal(|ui| {
        search(ui, app.filters.text("term"), "komut, kullanıcı, klasör ara…");
        if !windows {
            toggle(ui, app.filters.flag("term_fail"), "Yalnızca başarısızlar");
            toggle(ui, app.filters.flag("term_root"), "Yalnızca root");
        }
    });
    let q = app.filters.get("term");
    let on = |k| !windows && app.filters.is(k);
    let (fail, root) = (on("term_fail"), on("term_root"));
    let rows: Vec<&TermCmd> = act
        .terminal
        .iter()
        .rev()
        .filter(|t| {
            (!fail || !t.success)
                && (!root || t.uid == "root")
                && matches(&q, &[&t.command, &t.auid, &t.cwd, &t.exe])
        })
        .collect();
    count_line(ui, rows.len(), act.terminal.len());
    let cols: &[Col] =
        &[("Zaman", 130.0), ("Kullanıcı", 110.0), ("Terminal", 110.0), ("Klasör", 200.0), ("Komut", 0.0)];
    let spec = TableSpec::new("terminal", cols, fill_height(ui));
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key_term, draw_term);
    if let Some(t) = clicked {
        app.open(detail(t, windows));
    }
}

/// "alice" or "alice → root" when the effective user differs.
fn user_label(t: &TermCmd) -> String {
    if t.uid.is_empty() || t.uid == t.auid { t.auid.clone() } else { format!("{} → {}", t.auid, t.uid) }
}

/// The PowerShell history file records no times; they are never made up.
fn time_label(t: &TermCmd) -> String {
    if t.epoch == 0 { "zaman bilgisi yok".into() } else { rel(&t.time) }
}

fn detail(t: &TermCmd, windows: bool) -> Detail {
    let d = Detail::new(
        cp_core::text::short(&t.command, 80),
        ic::TERMINAL_WINDOW,
        if t.success { ACCENT() } else { RED() },
    )
    .field("Zaman", if t.epoch == 0 { "zaman bilgisi yok" } else { &t.time })
    .field("Giriş yapan", &t.auid)
    .field("Etkin kullanıcı", &t.uid)
    .field("Terminal", &t.tty)
    .field("Klasör", &t.cwd)
    .field("Program", &t.exe)
    .body(&t.command);
    // PowerShell does not record whether a command succeeded.
    if windows { d } else { d.field("Sonuç", if t.success { "başarılı" } else { "başarısız" }) }
}

fn key_term(t: &TermCmd, c: usize) -> String {
    match c {
        0 => format!("{:012}", t.epoch),
        1 => t.auid.clone(),
        2 => t.tty.clone(),
        3 => t.cwd.clone(),
        _ => t.command.clone(),
    }
}

fn draw_term(ui: &mut Ui, c: usize, t: &TermCmd) {
    match c {
        0 => cell_dim(ui, &time_label(t)),
        1 => {
            if !t.success {
                ui.label(icon(ic::X_CIRCLE, 13.0, RED())).on_hover_text(tr("başarısız"));
            }
            cell(ui, &user_label(t));
        }
        2 => cell_dim(ui, &t.tty),
        3 => mono(ui, &t.cwd),
        _ => mono(ui, &t.command),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_times_are_not_invented() {
        assert_eq!(time_label(&TermCmd::default()), "zaman bilgisi yok");
    }

    #[test]
    fn user_label_shows_switches() {
        let t = TermCmd { auid: "alice".into(), uid: "root".into(), ..Default::default() };
        assert_eq!(user_label(&t), "alice → root");
        let same = TermCmd { auid: "alice".into(), uid: "alice".into(), ..Default::default() };
        assert_eq!(user_label(&same), "alice");
    }
}
