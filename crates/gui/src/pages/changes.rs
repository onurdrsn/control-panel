/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/changes.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Watched-file changes from audit keys, /etc history (etckeeper)  */
/*            and AIDE integrity results.                                     */
/*                                                                            */
/* ************************************************************************** */

//! Watched-file changes from audit keys, /etc history (etckeeper) and AIDE integrity results.

use super::{View, count_line};
use crate::app::{App, Detail};
use crate::i18n::t;
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::{Sev, key_info};
use cp_core::model::{Change, Feature};
use cp_core::text::{num, rel};
use eframe::egui::{self, Sense, Ui};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let act = &v.r.activity;
    let total: usize = act.changes.values().map(|k| k.count).sum();
    page_header(
        ui,
        ic::FILE_MAGNIFYING_GLASS,
        "Dosya Değişiklikleri",
        &format!("{} izlenen değişiklik", num(total)),
        |_| {},
    );
    if v.r.lacks(Feature::Changes) {
        unavailable(ui, false, "Dosya izleme (auditd)");
    } else {
        keys(app, v, ui);
        ui.add_space(10.0);
        items(app, v, ui);
    }
    if v.r.has(Feature::Integrity) {
        ui.add_space(14.0);
        section(ui, ic::FINGERPRINT, "Bütünlük denetimi", "AIDE");
        super::integrity::panel(app, v, ui);
    }
    if v.r.has(Feature::EtcHistory) {
        ui.add_space(14.0);
        section(ui, ic::GIT_BRANCH, "/etc geçmişi", "etckeeper");
        etc(app, v, ui);
    }
}

fn keys(app: &mut App, v: &View, ui: &mut Ui) {
    let sel = app.filters.get("chg_key");
    ui.horizontal_wrapped(|ui| {
        for (k, ch) in &v.r.activity.changes {
            let info = key_info(k);
            let on = sel == *k;
            let c = sev_color(info.sev);
            let text = egui::RichText::new(tr(format!(
                "{}  {}  ·  {}",
                if info.sev <= Sev::Warn { ic::WARNING } else { ic::FILE },
                info.name,
                num(ch.count)
            )))
            .color(if on { STRONG() } else { c });
            let b = egui::Button::new(tr(text))
                .fill(if on { c.gamma_multiply(0.3) } else { CARD() })
                .stroke(egui::Stroke::new(1.0, c.gamma_multiply(0.5)));
            if ui.add(b).on_hover_text(tr(info.what)).clicked() {
                *app.filters.text("chg_key") = if on { String::new() } else { k.clone() };
            }
        }
    });
}

fn items(app: &mut App, v: &View, ui: &mut Ui) {
    let sel = app.filters.get("chg_key");
    search(ui, app.filters.text("chg"), "dosya, program, kullanıcı ara…");
    let q = app.filters.get("chg");
    let mut rows: Vec<(&str, &Change)> =
        v.r.activity
            .changes
            .iter()
            .filter(|(k, _)| sel.is_empty() || **k == sel)
            .flat_map(|(k, ch)| ch.items.iter().map(move |c| (k.as_str(), c)))
            .filter(|(_, c)| matches(&q, &[&c.comm, &c.exe, &c.auid, &c.paths.join(" ")]))
            .collect();
    rows.sort_by_key(|(_, c)| std::cmp::Reverse(c.epoch));
    count_line(ui, rows.len(), v.r.activity.changes.values().map(|k| k.items.len()).sum());
    let cols: &[Col] =
        &[("Zaman", 130.0), ("Kategori", 170.0), ("Kullanıcı", 110.0), ("Program", 140.0), ("Dosya", 0.0)];
    let spec = TableSpec::new("changes", cols, 420.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows.iter().collect(),
        |(k, c), col| match col {
            0 => format!("{:012}", c.epoch),
            1 => k.to_string(),
            2 => c.auid.clone(),
            3 => c.comm.clone(),
            _ => c.paths.join(" "),
        },
        |ui, col, (k, c)| match col {
            0 => cell_dim(ui, &rel(&c.time)),
            1 => {
                let info = key_info(k);
                chip(ui, info.name, sev_color(info.sev));
            }
            2 => cell(ui, &c.auid),
            3 => {
                if cp_core::analysis::is_own(c) {
                    chip(ui, "SİZ", TEAL())
                        .on_hover_text(tr("Security Manager ile, sizin onayınızla yapıldı"));
                }
                mono(ui, &c.comm);
            }
            _ => mono(ui, &c.paths.join("  ")),
        },
    );
    if let Some((k, c)) = clicked {
        app.open(change_detail(k, c));
    }
}

fn change_detail(k: &str, c: &Change) -> Detail {
    let info = key_info(k);
    Detail::new(format!("{} · {}", info.name, c.comm), ic::FILE_MAGNIFYING_GLASS, sev_color(info.sev))
        .field("Zaman", &c.time)
        .field("Neden önemli", info.what)
        .field("Giriş yapan", &c.auid)
        .field("Etkin kullanıcı", &c.uid)
        .field("Program", &c.exe)
        .field("Komut", if c.command.is_empty() { "—" } else { &c.command })
        .field("Klasör", if c.cwd.is_empty() { "—" } else { &c.cwd })
        .field("Ne yaptı", if c.action.is_empty() { "—" } else { &c.action })
        .field("Sistem çağrısı", &c.syscall)
        .body(change_body(c))
}

/// Touched files with a legend for the + / − marks and a note for package installs.
fn change_body(c: &Change) -> String {
    let mut lines: Vec<String> = vec![t("Değişen dosyalar:")];
    if c.paths.is_empty() {
        lines.push(format!("  {}", t("(denetim kaydında dosya adı yok)")));
    }
    lines.extend(c.paths.iter().map(|p| format!("  {p}")));
    if c.paths.iter().any(|p| p.ends_with(" (+)") || p.ends_with(" (−)")) {
        lines.push(format!("\n{}", t("(+) oluşturuldu, (−) silindi")));
    }
    if ["rpm", "dnf", "zypper", "apt", "dpkg", "packagekitd"].iter().any(|x| c.comm.starts_with(x)) {
        lines.push(format!(
            "\n{}",
            t("Paket yöneticisi bir paketi kurarken ya da güncellerken yazdı; genellikle olağandır.")
        ));
    } else if c.comm.starts_with("systemd-tmpfiles") {
        lines.push(format!(
            "\n{}",
            t("systemd-tmpfiles açılışta ve zamanlayıcıyla tmpfiles.d kurallarını uygular; genellikle olağandır.")
        ));
    }
    lines.join("\n")
}

fn etc(app: &mut App, v: &View, ui: &mut Ui) {
    let e = &v.r.activity.etc;
    if !e.available {
        return unavailable(ui, false, "etckeeper");
    }
    if !e.uncommitted.is_empty() {
        callout(ui, AMBER(), |ui| {
            ui.label(title(format!("{} kaydedilmemiş değişiklik", e.uncommitted.len()), 13.0));
            for f in e.uncommitted.iter().take(8) {
                ui.label(egui::RichText::new(tr(format!("{} {}", f.status, f.path))).monospace().size(12.0));
            }
        });
    }
    if e.commits.is_empty() {
        return empty(ui, "Bu aralıkta /etc kaydı yok.");
    }
    for c in &e.commits {
        let r = card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(icon(ic::GIT_COMMIT, 15.0, VIOLET()));
                ui.label(title(cp_core::text::short(&c.subject, 70), 13.0));
                ui.label(dim(format!("{} · {} dosya", rel(&c.time), c.files.len())).size(12.0));
            });
        });
        if r.response.interact(Sense::click()).clicked() {
            let body: Vec<String> = c.files.iter().map(|f| format!("{}  {}", f.status, f.path)).collect();
            app.open(
                Detail::new(&c.subject, ic::GIT_COMMIT, VIOLET())
                    .field("Zaman", &c.time)
                    .body(body.join("\n")),
            );
        }
    }
}
