/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/accounts.rs                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Accounts tab (login-capable users, password state, admin        */
/*            rights) and authorized SSH keys.                                */
/*                                                                            */
/* ************************************************************************** */

//! Accounts tab (login-capable users, password state, admin rights) and authorized SSH keys.

use crate::app::{App, Detail};
use crate::pages::View;
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{Account, PasswordState};
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

fn password(p: PasswordState) -> (&'static str, eframe::egui::Color32) {
    match p {
        PasswordState::Set => ("ŞİFRELİ", GREEN),
        PasswordState::Locked => ("KİLİTLİ", FAINT),
        PasswordState::Empty => ("ŞİFRESİZ", RED),
        PasswordState::Unknown => ("BİLİNMİYOR", DIM),
    }
}

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    let acc = &v.r.security.accounts;
    toggle(ui, app.filters.flag("acc_all"), "Sistem hesaplarını da göster");
    let all = app.filters.is("acc_all");
    let rows: Vec<&Account> = acc.iter().filter(|a| all || a.can_login || a.uid0).collect();
    section(ui, ic::USERS_THREE, "Hesaplar", &format!("{} / {} hesap", rows.len(), acc.len()));
    let cols: &[Col] = &[
        ("Kullanıcı", 160.0),
        ("UID", 70.0),
        ("Şifre", 110.0),
        ("Yetki", 120.0),
        ("Kabuk", 160.0),
        ("Gruplar", 0.0),
    ];
    let spec = TableSpec::new("accounts", cols, 420.0);
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key_acc, draw_acc);
    if let Some(a) = clicked {
        let (l, col) = password(a.password);
        let d = Detail::new(&a.name, ic::USER, col)
            .field("UID", a.uid.to_string())
            .field("Ev", &a.home)
            .field("Kabuk", &a.shell)
            .field("Şifre", l)
            .field("Son şifre değişimi", &a.last_change)
            .field("Yönetici", if a.admin { "evet" } else { "hayır" })
            .body(a.groups.join("\n"));
        app.open(d);
    }
}

pub fn ssh_keys(app: &mut App, v: &View, ui: &mut Ui) {
    let k = &v.r.security.ssh_keys;
    section(ui, ic::KEY, "Yetkili SSH anahtarları", "bu anahtarlarla şifresiz giriş yapılabilir");
    if k.is_empty() {
        return empty(ui, "authorized_keys dosyasında anahtar yok.");
    }
    let cols: &[Col] = &[("Kullanıcı", 130.0), ("Tür", 140.0), ("Açıklama", 260.0), ("Dosya", 0.0)];
    let spec = TableSpec::new("ssh-keys", cols, 260.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        k.iter().collect(),
        |x, c| match c {
            0 => x.user.clone(),
            1 => x.kind.clone(),
            2 => x.comment.clone(),
            _ => x.file.clone(),
        },
        |ui, c, x| match c {
            0 => cell(ui, &x.user),
            1 => {
                chip(
                    ui,
                    &x.kind,
                    if x.kind.contains("rsa") || x.kind.contains("dss") { AMBER } else { GREEN },
                );
            }
            2 => cell(ui, &x.comment),
            _ => mono(ui, &x.file),
        },
    );
    if let Some(x) = clicked {
        app.open(
            Detail::new(format!("{} · {}", x.user, x.kind), ic::KEY, ACCENT)
                .field("Açıklama", &x.comment)
                .field("Dosya", &x.file),
        );
    }
}

fn key_acc(a: &Account, c: usize) -> String {
    match c {
        0 => a.name.clone(),
        1 => format!("{:010}", a.uid),
        2 => format!("{:?}", a.password),
        3 => format!("{}{}", a.uid0, a.admin),
        4 => a.shell.clone(),
        _ => a.groups.join(","),
    }
}

fn draw_acc(ui: &mut Ui, c: usize, a: &Account) {
    match c {
        0 => {
            ui.label(icon(
                if a.can_login { ic::USER } else { ic::ROBOT },
                14.0,
                if a.can_login { ACCENT } else { FAINT },
            ));
            cell(ui, &a.name);
        }
        1 => cell_dim(ui, &a.uid.to_string()),
        2 => {
            let (l, col) = password(a.password);
            chip(ui, l, col);
        }
        3 => {
            if a.uid0 {
                chip(ui, "UID 0", if a.name == "root" { AMBER } else { RED });
            } else if a.admin {
                chip(ui, "YÖNETİCİ", AMBER);
            }
        }
        4 => mono(ui, &a.shell),
        _ => cell_dim(ui, &a.groups.join(", ")),
    }
}
