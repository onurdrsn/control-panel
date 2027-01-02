/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/integrity.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: AIDE integrity panel: what changed (with AIDE's details),       */
/*            ignore noisy paths, accept the state.                           */
/*                                                                            */
/* ************************************************************************** */

//! AIDE integrity panel: what changed (with AIDE's details), ignore noisy paths, accept the state.

use super::{View, count_line};
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, Priv};
use cp_core::analysis::Sev;
use cp_core::model::{Integrity, IntegrityEntry, IntegrityState};
use cp_core::text::rel;
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;
use std::collections::BTreeMap;

pub fn panel(app: &mut App, v: &View, ui: &mut Ui) {
    let i = &v.r.activity.integrity;
    summary(app, ui, i);
    if i.state != IntegrityState::Differences {
        return;
    }
    let entries = entries_of(i);
    ui.add_space(8.0);
    noisy_dirs(app, ui, &entries);
    ui.add_space(8.0);
    table_of(app, ui, &entries);
}

/// Old reports only carry paths; show them as "changed" without details.
fn entries_of(i: &Integrity) -> Vec<IntegrityEntry> {
    if !i.entries.is_empty() {
        return i.entries.clone();
    }
    i.files
        .iter()
        .map(|p| IntegrityEntry { kind: "changed".into(), path: p.clone(), detail: Vec::new() })
        .collect()
}

fn summary(app: &mut App, ui: &mut Ui, i: &Integrity) {
    let (sev, text) = match i.state {
        IntegrityState::Clean => (Sev::Ok, "Sistem dosyaları temiz"),
        IntegrityState::Differences => (Sev::Crit, "Değişmiş sistem dosyaları var"),
        IntegrityState::Interrupted => (Sev::Warn, "Son kontrol yarıda kaldı"),
        IntegrityState::Missing => (Sev::Info, "AIDE kurulu değil veya hiç çalışmadı"),
        IntegrityState::Unknown => (Sev::Info, "Sonuç okunamadı"),
    };
    callout(ui, sev_color(sev), |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr(sev_icon(sev))).family(fill()).size(20.0).color(sev_color(sev)));
            ui.label(title(text, 14.0));
            if !i.time.is_empty() {
                ui.label(dim(format!("son kontrol: {}", rel(&i.time))));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let tip = "Şu anki dosyaları doğru kabul et: yeni AIDE veritabanı oluştur ve hemen yeniden kontrol et";
                let b = format!("{} Temeli yenile", ic::ARROWS_CLOCKWISE);
                if i.state != IntegrityState::Missing && ui.button(tr(b)).on_hover_text(tr(tip)).clicked() {
                    rebase(app);
                }
            });
        });
        ui.label(dim(format!("{} eklenen · {} silinen · {} değişen", i.added, i.removed, i.changed)));
        if i.state == IntegrityState::Differences {
            let tip = "Değişiklikleri siz yaptıysanız “Temeli yenile” ile kabul edin; sürekli değişen ve önemsiz \
                       yolları (ör. /dev) “Yoksay” ile kontrol dışı bırakın.";
            ui.label(faint(tip).size(12.0));
        }
    });
}

fn rebase(app: &mut App) {
    let body = "AIDE şu anki dosyaları “doğru” kabul eden yeni bir veritabanı oluşturacak (eskisi .bak olarak \
        saklanır) ve hemen yeni bir kontrol yapacak. Sistem büyüklüğüne göre birkaç dakikadan uzun sürebilir.\n\n\
        Yalnızca değişikliklerin size ait olduğundan eminseniz onaylayın: kötü amaçlı bir değişiklik de kabul \
        edilmiş olur.";
    let a = Action::admin(Priv::AideRebase, "AIDE temeli yenilendi");
    app.request(a, "AIDE temelini yenile".into(), body.into(), "Yenile");
}

fn ignore(app: &mut App, path: &str) {
    let body = format!(
        "{path} ve altındaki her şey AIDE kontrolünden çıkarılacak (/etc/aide.conf, yedek alınır).\n\n\
         Buradaki değişiklikler artık hiç uyarı üretmez; yalnızca önemsiz, sürekli değişen yollar için kullanın."
    );
    let a = Action::admin(Priv::AideIgnore { path: path.into() }, format!("{path} yoksayıldı"));
    app.request(a, "AIDE'de yoksay".into(), body, "Yoksay");
}

/// Directories behind most entries (two levels deep): the usual source of noise.
fn noisy_dirs(app: &mut App, ui: &mut Ui, entries: &[IntegrityEntry]) {
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for e in entries {
        let parts: Vec<&str> = e.path.split('/').filter(|c| !c.is_empty()).take(2).collect();
        if parts.len() == 2 {
            *by.entry(format!("/{}/{}", parts[0], parts[1])).or_default() += 1;
        }
    }
    let mut top: Vec<(String, usize)> = by.into_iter().filter(|(_, n)| *n >= 5).collect();
    top.sort_by_key(|d| std::cmp::Reverse(d.1));
    if top.is_empty() {
        return;
    }
    ui.label(faint("En çok değişen klasörler").size(12.0));
    let mut req = None;
    ui.horizontal_wrapped(|ui| {
        for (dir, n) in top.iter().take(8) {
            let ok = cp_core::parse::aide::ignore_rule(dir).is_some();
            let b = ui.add_enabled(ok, egui::Button::new(tr(format!("{} {dir} · {n}", ic::EYE_SLASH))));
            if b.on_hover_text(tr(format!("{dir} klasörünü yoksay")))
                .on_disabled_hover_text(tr("Bu klasör yoksayılamaz (kritik)"))
                .clicked()
            {
                req = Some(dir.clone());
            }
        }
    });
    if let Some(d) = req {
        ignore(app, &d);
    }
}

fn table_of(app: &mut App, ui: &mut Ui, entries: &[IntegrityEntry]) {
    search(ui, app.filters.text("aide"), "yol ara…");
    let q = app.filters.get("aide");
    let rows: Vec<&IntegrityEntry> = entries.iter().filter(|e| matches(&q, &[&e.path, &e.kind])).collect();
    count_line(ui, rows.len(), entries.len());
    let cols: &[Col] = &[("Tür", 90.0), ("Yol", 520.0), ("Ayrıntı", 260.0), ("", 0.0)];
    let spec = TableSpec::new("aide", cols, 420.0);
    let mut ign = None;
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key, |ui, c, e| match c {
        0 => {
            let (t, col) = kind_chip(&e.kind);
            chip(ui, t, col);
        }
        1 => mono(ui, &e.path),
        2 => cell_dim(ui, e.detail.first().map(String::as_str).unwrap_or("")),
        _ => {
            let ok = cp_core::parse::aide::ignore_rule(&e.path).is_some();
            if icon_button(ui, ic::EYE_SLASH, "Bu yolu yoksay", AMBER(), ok).clicked() {
                ign = Some(e.path.clone());
            }
        }
    });
    if let Some(p) = ign {
        return ignore(app, &p);
    }
    if let Some(e) = clicked {
        let (t, col) = kind_chip(&e.kind);
        let body = if e.detail.is_empty() {
            "AIDE bu dosya için ayrıntı vermedi.".into()
        } else {
            e.detail.join("\n")
        };
        app.open(Detail::new(&e.path, ic::FINGERPRINT, col).field("Tür", t).body(body));
    }
}

fn key(e: &IntegrityEntry, c: usize) -> String {
    match c {
        0 => e.kind.clone(),
        2 => e.detail.join(" "),
        _ => e.path.clone(),
    }
}

fn kind_chip(k: &str) -> (&'static str, egui::Color32) {
    match k {
        "added" => ("EKLENDİ", GREEN()),
        "removed" => ("SİLİNDİ", RED()),
        _ => ("DEĞİŞTİ", AMBER()),
    }
}
