/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/linux/users.rs                        */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Local accounts: create, lock/unlock, grant/revoke admin,        */
/*            delete, change password.                                        */
/*                                                                            */
/* ************************************************************************** */

//! Local accounts: create, lock/unlock, grant/revoke admin, delete, change password.

use super::super::{Ctx, sh, sh_in};
use crate::fsx;
use cp_core::action::UserOp;
use std::time::Duration;

/// Group that grants sudo on this distribution.
fn admin_group() -> &'static str {
    let groups = fsx::read("/etc/group");
    let has = |g: &str| groups.lines().any(|l| l.starts_with(&format!("{g}:")));
    ["wheel", "sudo", "admin"].into_iter().find(|g| has(g)).unwrap_or("wheel")
}

fn uid_of(name: &str) -> Option<u32> {
    fsx::read("/etc/passwd").lines().find_map(|l| {
        let f: Vec<&str> = l.split(':').collect();
        (f.first() == Some(&name)).then(|| f.get(2).and_then(|u| u.parse().ok())).flatten()
    })
}

fn set_password(name: &str, ctx: &Ctx) -> Result<(), String> {
    let pw = ctx.input()?.trim_end_matches(['\n', '\r']);
    if pw.len() < 8 || pw.contains(':') || pw.contains('\n') {
        return Err("Şifre en az 8 karakter olmalı ve ':' içermemeli".into());
    }
    sh_in("chpasswd", &[], Some(&format!("{name}:{pw}\n")), Duration::from_secs(30)).map(|_| ())
}

pub fn add(name: &str, admin: bool, ctx: &Ctx) -> Result<String, String> {
    if uid_of(name).is_some() {
        return Err(format!("{name} adında bir hesap zaten var"));
    }
    let shell = if std::path::Path::new("/bin/bash").exists() { "/bin/bash" } else { "/bin/sh" };
    sh("useradd", &["--create-home", "--shell", shell, "--", name])?;
    if ctx.input.is_some()
        && let Err(e) = set_password(name, ctx)
    {
        let _ = sh("userdel", &["-r", "--", name]);
        return Err(e);
    }
    if admin {
        sh("gpasswd", &["-a", name, admin_group()])?;
    }
    let role = if admin { format!(" ({} grubunda, yönetici)", admin_group()) } else { String::new() };
    Ok(format!("{name} hesabı oluşturuldu{role}"))
}

pub fn change(op: UserOp, name: &str, ctx: &Ctx) -> Result<String, String> {
    let uid = uid_of(name).ok_or_else(|| format!("{name} hesabı bulunamadı"))?;
    if op.refused_on_self() && name == ctx.caller {
        return Err("Kendi hesabınızda bu işlem yapılamaz (kendinizi kilitlemeyi önlemek için).".into());
    }
    if matches!(op, UserOp::Delete | UserOp::DeleteWithHome | UserOp::Lock) && uid < 1000 {
        return Err(format!("{name} bir sistem hesabı (uid {uid}); silinmez/kilitlenmez"));
    }
    let g = admin_group();
    match op {
        UserOp::Lock => sh("usermod", &["--lock", "--expiredate", "1", "--", name]).map(|_| "kilitlendi"),
        UserOp::Unlock => {
            sh("usermod", &["--unlock", "--expiredate", "", "--", name]).map(|_| "kilidi açıldı")
        }
        UserOp::GrantAdmin => sh("gpasswd", &["-a", name, g]).map(|_| "yönetici yapıldı"),
        UserOp::RevokeAdmin => sh("gpasswd", &["-d", name, g]).map(|_| "yönetici yetkisi alındı"),
        UserOp::Delete => sh("userdel", &["--", name]).map(|_| "silindi (ev klasörü korundu)"),
        UserOp::DeleteWithHome => {
            sh("userdel", &["--remove", "--", name]).map(|_| "ev klasörüyle birlikte silindi")
        }
        UserOp::Password => set_password(name, ctx).map(|_| "şifresi değiştirildi"),
    }
    .map(|m| format!("{name}: {m}"))
}
