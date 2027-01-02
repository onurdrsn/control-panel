/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/forms/people.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Account dialogs: new user, password change and SSH              */
/*            authorized-key addition.                                        */
/*                                                                            */
/* ************************************************************************** */

//! Account dialogs: new user, password change and SSH authorized-key addition.

use super::Out;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, Priv, UserOp, valid_account_name};
use cp_core::edit::files::key_parts;
use eframe::egui;
use egui_phosphor::regular as ic;

fn password_problems(pw: &str, again: &str) -> Vec<&'static str> {
    let mut p = Vec::new();
    if pw.chars().count() < 8 {
        p.push("Şifre en az 8 karakter olmalı");
    }
    if pw.contains(':') || pw.contains('\n') {
        p.push("Şifre ':' veya satır sonu içeremez");
    }
    if pw != again {
        p.push("Şifreler aynı değil");
    }
    p
}

#[derive(Default)]
pub struct UserForm {
    pub name: String,
    pub admin: bool,
    pub with_password: bool,
    pub password: String,
    pub again: String,
}

impl UserForm {
    /// Inputs; returns the problems that block saving.
    fn inputs(&mut self, ui: &mut egui::Ui) -> Vec<&'static str> {
        let help = "küçük harf, rakam, - ve _ (en fazla 32)";
        field(ui, "Kullanıcı adı", help, &mut self.name, "ör. ayse");
        ui.add_space(8.0);
        labeled_switch(ui, &mut self.admin, "Yönetici (sudo kullanabilir)");
        labeled_switch(ui, &mut self.with_password, "Şimdi şifre belirle");
        let mut bad: Vec<&str> = Vec::new();
        if !valid_account_name(&self.name) {
            bad.push("Kullanıcı adı geçersiz");
        }
        if self.with_password {
            secret(ui, "Şifre", &mut self.password);
            secret(ui, "Şifre (tekrar)", &mut self.again);
            bad.extend(password_problems(&self.password, &self.again));
        } else {
            let text = "Şifresiz hesap kilitli başlar; şifreyi sonra “Şifre değiştir” ile verebilirsiniz.";
            note(ui, ic::INFO, ACCENT(), text);
        }
        bad
    }

    fn action(&self) -> Action {
        let req = Priv::UserAdd { name: self.name.clone(), admin: self.admin };
        let label = format!("{} hesabı", self.name);
        match self.with_password {
            true => Action::admin_with(req, self.password.clone(), label),
            false => Action::admin(req, label),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let mut out = Out::Keep;
        let head = (ic::USER_PLUS, ACCENT(), "Yeni hesap", "ev klasörüyle birlikte oluşturulur");
        let r = dialog(ctx, head, 480.0, |ui| {
            let bad = self.inputs(ui);
            problems(ui, &bad);
            let r = footer(ui, "Hesabı oluştur", ACCENT(), bad.is_empty());
            if r == Reply::Submit {
                out = Out::Run(self.action());
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}

pub struct PasswordForm {
    pub user: String,
    pub password: String,
    pub again: String,
}

impl PasswordForm {
    pub fn new(user: &str) -> Self {
        PasswordForm { user: user.into(), password: String::new(), again: String::new() }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let mut out = Out::Keep;
        let sub = format!("{} hesabı", self.user);
        let r = dialog(ctx, (ic::PASSWORD, AMBER(), "Şifre değiştir", &sub), 440.0, |ui| {
            secret(ui, "Yeni şifre", &mut self.password);
            secret(ui, "Yeni şifre (tekrar)", &mut self.again);
            let bad = password_problems(&self.password, &self.again);
            problems(ui, &bad);
            note(
                ui,
                ic::LOCK,
                GREEN(),
                "Şifre komut satırına yazılmaz; yalnızca yöneticinin okuyabildiği geçici dosyayla iletilir.",
            );
            let r = footer(ui, "Şifreyi değiştir", AMBER(), bad.is_empty());
            if r == Reply::Submit {
                let req = Priv::User { op: UserOp::Password, name: self.user.clone() };
                out = Out::Run(Action::admin_with(
                    req,
                    self.password.clone(),
                    format!("{} şifresi", self.user),
                ));
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}

/// Add a public key to someone's `authorized_keys` (own account: no password needed).
pub struct KeyForm {
    pub user: String,
    /// The signed-in user (no password needed for their own file).
    pub me: String,
    pub users: Vec<String>,
    pub line: String,
}

impl KeyForm {
    pub fn new(me: &str, users: Vec<String>) -> Self {
        KeyForm { user: me.into(), me: me.into(), users, line: String::new() }
    }
}

impl KeyForm {
    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let mut out = Out::Keep;
        let sub = format!("{} → ~/.ssh/authorized_keys", self.user);
        let r = dialog(ctx, (ic::KEY, TEAL(), "SSH anahtarı ekle", &sub), 620.0, |ui| {
            if self.users.len() > 1 {
                label(ui, "Hesap", "anahtar bu hesabın authorized_keys dosyasına eklenir");
                let names: Vec<&str> = self.users.iter().map(String::as_str).collect();
                choice(ui, "key-user", &mut self.user, &names, &[]);
            }
            label(ui, "Açık anahtar", "ssh-ed25519 AAAA… yorum  (id_ed25519.pub içeriği)");
            code_area(ui, &mut self.line, 4);
            let line = self.line.trim().replace(['\n', '\r'], "");
            let parsed = key_parts(&line);
            match &parsed {
                Some((kind, body)) => {
                    let tail = &body[body.len().saturating_sub(16)..];
                    note(ui, ic::CHECK_CIRCLE, GREEN(), &format!("{kind} anahtarı · …{tail}"));
                }
                None if !line.is_empty() => problems(ui, &["Bu bir SSH açık anahtarı gibi görünmüyor"]),
                None => {}
            }
            let r = footer(ui, "Anahtarı ekle", TEAL(), parsed.is_some());
            if r == Reply::Submit {
                out = Out::Run(match self.user == self.me {
                    true => Action::OwnKey { add: true, line },
                    false => {
                        Action::admin_with(Priv::SshKeyAdd { user: self.user.clone() }, line, "SSH anahtarı")
                    }
                });
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}
