/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/system_changes.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows: changes of critical system settings, found by          */
/*            comparing snapshots.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Windows: changes of critical system settings, found by comparing snapshots.

use super::{View, count_line, fill_height};
use crate::app::{App, Detail};
use crate::i18n::t;
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{Area, ChangeKind, SystemChange};
use cp_core::text::{num, rel};
use eframe::egui::{Color32, Ui};
use egui_phosphor::regular as ic;

fn area(a: Area) -> &'static str {
    match a {
        Area::Hosts => "hosts dosyası",
        Area::StartupFolder => "Başlangıç klasörü",
        Area::Tasks => "Zamanlanmış görev",
        Area::Services => "Servis",
        Area::RunKeys => "Başlangıç kaydı (Run)",
        Area::Winlogon => "Oturum açma (Winlogon)",
        Area::ImageOptions => "Program yönlendirme (IFEO)",
    }
}

fn kind(k: ChangeKind) -> (&'static str, Color32) {
    match k {
        ChangeKind::Added => ("EKLENDİ", AMBER()),
        ChangeKind::Removed => ("SİLİNDİ", RED()),
        ChangeKind::Changed => ("DEĞİŞTİ", ACCENT()),
    }
}

/// Old and new value on one line.
fn values(c: &SystemChange) -> String {
    match c.kind {
        ChangeKind::Added => c.new.clone(),
        ChangeKind::Removed => c.old.clone(),
        ChangeKind::Changed => format!("{} → {}", c.old, c.new),
    }
}

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let s = &v.r.activity.system;
    let sub = format!("{} değişiklik fark edildi", num(s.items.len()));
    page_header(ui, ic::FILE_MAGNIFYING_GLASS, "Sistem Değişiklikleri", &sub, |_| {});
    let text = "Her taramada hosts, başlangıç, görev, servis ve kritik kayıt defteri girdileri öncekiyle \
                karşılaştırılır. Zaman, değişikliğin yapıldığı değil fark edildiği andır.";
    note(ui, ic::INFO, ACCENT(), text);
    if !s.unread.is_empty() {
        let names: Vec<String> = s.unread.iter().map(|a| t(area(*a))).collect();
        note(ui, ic::WARNING, AMBER(), &format!("Bu taramada okunamadı: {}", names.join(", ")));
    }
    ui.add_space(8.0);
    if s.first_run {
        return empty(ui, "İlk kayıt oluşturuldu; değişiklikler sonraki taramalarda görünür.");
    }
    ui.label(dim(format!("İlk kayıt: {}", s.baseline)).size(12.0));
    search(ui, app.filters.text("sys"), "ad, değer ara…");
    let q = app.filters.get("sys");
    let hit = |c: &&SystemChange| matches(&q, &[&c.item, &c.old, &c.new, &t(area(c.area))]);
    let rows: Vec<&SystemChange> = s.items.iter().rev().filter(hit).collect();
    count_line(ui, rows.len(), s.items.len());
    let cols: &[Col] =
        &[("Fark edildi", 130.0), ("İşlem", 100.0), ("Yer", 190.0), ("Ad", 320.0), ("Değer", 0.0)];
    let spec = TableSpec::new("system-changes", cols, fill_height(ui));
    if let Some(c) = table(ui, &spec, &mut app.filters.sort, rows, key, draw) {
        let (l, col) = kind(c.kind);
        let d = Detail::new(&c.item, ic::FILE_MAGNIFYING_GLASS, col)
            .field("Yer", area(c.area))
            .field("İşlem", l)
            .field("Fark edildi", &c.time)
            .field("Eski değer", &c.old);
        app.open(d.field("Yeni değer", &c.new));
    }
}

fn key(c: &SystemChange, col: usize) -> String {
    match col {
        0 => format!("{:012}", c.epoch),
        1 => format!("{:?}", c.kind),
        2 => format!("{:?}", c.area),
        3 => c.item.clone(),
        _ => values(c),
    }
}

fn draw(ui: &mut Ui, col: usize, c: &SystemChange) {
    match col {
        0 => cell_dim(ui, &rel(&c.time)),
        1 => {
            let (l, color) = kind(c.kind);
            chip(ui, l, color);
        }
        2 => cell(ui, area(c.area)),
        3 => mono(ui, &c.item),
        _ => mono(ui, &values(c)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_shows_old_and_new() {
        let c = |kind| SystemChange { kind, old: "a".into(), new: "b".into(), ..Default::default() };
        assert_eq!(values(&c(ChangeKind::Changed)), "a → b");
        assert_eq!(
            (values(&c(ChangeKind::Added)), values(&c(ChangeKind::Removed))),
            ("b".into(), "a".into())
        );
    }
}
