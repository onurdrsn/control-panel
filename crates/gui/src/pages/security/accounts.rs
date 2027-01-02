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

use crate::app::exec::ADMIN;
use crate::app::{App, Detail};
use crate::forms::Modal;
use crate::forms::people::{KeyForm, PasswordForm, UserForm};
use crate::pages::{View, account_note};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, Priv, UserOp};
use cp_core::model::{Account, PasswordState, SshKey};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

fn password(p: PasswordState) -> (&'static str, eframe::egui::Color32) {
    match p {
        PasswordState::Set => ("ŞİFRELİ", GREEN()),
        PasswordState::Locked => ("KİLİTLİ", FAINT()),
        PasswordState::Empty => ("ŞİFRESİZ", RED()),
        PasswordState::Unknown => ("BİLİNMİYOR", DIM()),
    }
}

fn new_account(app: &mut App, ui: &mut Ui) {
    let can = ADMIN && cfg!(target_os = "linux");
    if can && action_button(ui, ic::USER_PLUS, "Yeni hesap", ACCENT()).clicked() {
        app.dialog(Modal::User(UserForm::default()));
    }
}

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    let acc = &v.r.security.accounts;
    ui.horizontal(|ui| {
        new_account(app, ui);
        toggle(ui, app.filters.flag("acc_all"), "Sistem hesaplarını da göster");
    });
    let all = app.filters.is("acc_all");
    let rows: Vec<&Account> = acc.iter().filter(|a| all || a.can_login || a.uid0).collect();
    section(ui, ic::USERS_THREE, "Hesaplar", &format!("{} / {} hesap", rows.len(), acc.len()));
    let cols: &[Col] = &[
        ("Kullanıcı", 240.0),
        ("UID", 70.0),
        ("Şifre", 110.0),
        ("Yetki", 120.0),
        ("İşlemler", 150.0),
        ("Kabuk", 140.0),
        ("Gruplar", 0.0),
    ];
    let spec = TableSpec { row_h: 32.0, ..TableSpec::new("accounts", cols, 420.0).admin_col(4) };
    let me = cp_platform::paths::user_name();
    let platform = v.r.meta.platform;
    let mut req: Option<(UserOp, String)> = None;
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key_acc, |ui, c, a| {
        if c == 4 {
            if let Some(op) = acc_ops(ui, a, &me) {
                req = Some((op, a.name.clone()));
            }
        } else {
            draw_acc(ui, if c > 4 { c - 1 } else { c }, a);
            if c == 0 {
                account_note(ui, platform, &a.name, &a.sid);
            }
        }
    });
    if let Some((op, name)) = req {
        return user_op(app, op, name);
    }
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
    let me = cp_platform::paths::user_name();
    if action_button(ui, ic::PLUS, "Anahtar ekle", TEAL()).clicked() {
        let users: Vec<String> =
            v.r.security
                .accounts
                .iter()
                .filter(|a| a.can_login && (ADMIN || a.name == me))
                .map(|a| a.name.clone())
                .collect();
        app.dialog(Modal::Key(KeyForm::new(&me, users)));
    }
    if k.is_empty() {
        return empty(ui, "authorized_keys dosyasında anahtar yok.");
    }
    let cols: &[Col] =
        &[("Kullanıcı", 130.0), ("Tür", 140.0), ("Açıklama", 260.0), ("", 40.0), ("Dosya", 0.0)];
    let spec = TableSpec::new("ssh-keys", cols, 260.0);
    let mut del: Option<SshKey> = None;
    let clicked = table(ui, &spec, &mut app.filters.sort, k.iter().collect(), key_ssh, |ui, c, x| match c {
        3 => {
            let allowed = !x.key.is_empty() && (ADMIN || x.user == me);
            if icon_button(ui, ic::TRASH, "Anahtarı kaldır", RED(), allowed).clicked() {
                del = Some(x.clone());
            }
        }
        _ => draw_ssh(ui, c, x),
    });
    if let Some(x) = del {
        return remove_key(app, &x, &me);
    }
    if let Some(x) = clicked {
        app.open(
            Detail::new(format!("{} · {}", x.user, x.kind), ic::KEY, ACCENT())
                .field("Açıklama", &x.comment)
                .field("Dosya", &x.file),
        );
    }
}

fn key_ssh(x: &SshKey, c: usize) -> String {
    match c {
        0 => x.user.clone(),
        1 => x.kind.clone(),
        2 => x.comment.clone(),
        3 => String::new(),
        _ => x.file.clone(),
    }
}

fn draw_ssh(ui: &mut Ui, c: usize, x: &SshKey) {
    match c {
        0 => cell(ui, &x.user),
        1 => {
            let weak = x.kind.contains("rsa") || x.kind.contains("dss");
            chip(ui, &x.kind, if weak { AMBER() } else { GREEN() });
        }
        2 => cell(ui, &x.comment),
        _ => mono(ui, &x.file),
    }
}

fn key_acc(a: &Account, c: usize) -> String {
    match c {
        0 => a.name.clone(),
        1 => format!("{:010}", a.uid),
        2 => format!("{:?}", a.password),
        3 => format!("{}{}", a.uid0, a.admin),
        4 => String::new(),
        5 => a.shell.clone(),
        _ => a.groups.join(","),
    }
}

fn draw_acc(ui: &mut Ui, c: usize, a: &Account) {
    match c {
        0 => {
            ui.label(icon(
                if a.can_login { ic::USER } else { ic::ROBOT },
                14.0,
                if a.can_login { ACCENT() } else { FAINT() },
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
                chip(ui, "UID 0", if a.name == "root" { AMBER() } else { RED() });
            } else if a.admin {
                chip(ui, "YÖNETİCİ", AMBER());
            }
        }
        4 => mono(ui, &a.shell),
        _ => cell_dim(ui, &a.groups.join(", ")),
    }
}

fn remove_key(app: &mut App, x: &SshKey, me: &str) {
    let a = if x.user == me {
        Action::OwnKey { add: false, line: x.key.clone() }
    } else {
        Action::admin(Priv::SshKeyDel { user: x.user.clone(), key: x.key.clone() }, "SSH anahtarı kaldırıldı")
    };
    let body = format!(
        "{} hesabının {} anahtarı ({}) kaldırılacak; bu anahtarla artık giriş yapılamaz.",
        x.user, x.kind, x.comment
    );
    app.request(a, "SSH anahtarını kaldır".into(), body, "Kaldır");
}

/// Account action buttons; refused ones on the signed-in user or system accounts are disabled.
fn acc_ops(ui: &mut Ui, a: &Account, me: &str) -> Option<UserOp> {
    let human = a.uid >= 1000 && !a.uid0;
    let other = a.name != me;
    let locked = a.password == PasswordState::Locked;
    let mut op = None;
    ui.horizontal(|ui| {
        let (glyph, tip, lop) = if locked {
            (ic::LOCK_OPEN, "Kilidi aç", UserOp::Unlock)
        } else {
            (ic::LOCK, "Kilitle (giriş yapamaz)", UserOp::Lock)
        };
        if icon_button(ui, glyph, tip, AMBER(), human && (other || locked)).clicked() {
            op = Some(lop);
        }
        let (tip, aop) = if a.admin {
            ("Yönetici yetkisini al", UserOp::RevokeAdmin)
        } else {
            ("Yönetici yap", UserOp::GrantAdmin)
        };
        if icon_button(
            ui,
            ic::CROWN,
            tip,
            if a.admin { AMBER() } else { DIM() },
            human && (other || !a.admin),
        )
        .clicked()
        {
            op = Some(aop);
        }
        if icon_button(ui, ic::PASSWORD, "Şifre değiştir", ACCENT(), human || a.name == "root").clicked() {
            op = Some(UserOp::Password);
        }
        ui.add_enabled_ui(human && other, |ui| {
            ui.menu_button(egui::RichText::new(tr(ic::TRASH)).color(RED()), |ui| {
                if ui.button(tr("Hesabı sil (ev klasörü kalsın)")).clicked() {
                    op = Some(UserOp::Delete);
                }
                if ui.button(egui::RichText::new(tr("Hesabı ev klasörüyle sil")).color(RED())).clicked() {
                    op = Some(UserOp::DeleteWithHome);
                }
            })
            .response
            .on_hover_text(tr("Sil"));
        });
    });
    op
}

fn user_op(app: &mut App, op: UserOp, name: String) {
    if op == UserOp::Password {
        return app.dialog(Modal::Password(PasswordForm::new(&name)));
    }
    let (title, body) = match op {
        UserOp::Lock => (
            "Hesabı kilitle",
            format!("{name} artık giriş yapamayacak (şifre ve SSH dahil). Kilidi sonra açabilirsiniz."),
        ),
        UserOp::Unlock => ("Kilidi aç", format!("{name} yeniden giriş yapabilecek.")),
        UserOp::GrantAdmin => ("Yönetici yap", format!("{name} sudo ile root yetkisi kullanabilecek.")),
        UserOp::RevokeAdmin => ("Yönetici yetkisini al", format!("{name} artık sudo kullanamayacak.")),
        UserOp::Delete => ("Hesabı sil", format!("{name} silinecek; ev klasörü yerinde kalır.")),
        _ => (
            "Hesabı ev klasörüyle sil",
            format!("{name} ve TÜM dosyaları kalıcı olarak silinecek. Bu geri alınamaz."),
        ),
    };
    let a = Action::admin(Priv::User { op, name: name.clone() }, format!("{name}: {title}"));
    app.request(a, format!("{title} — {name}"), body, title);
}
