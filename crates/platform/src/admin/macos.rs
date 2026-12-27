/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/macos.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: macOS implementations of the administrator actions (sudoers,    */
/*            processes, keys, firewall, accounts).                           */
/*                                                                            */
/* ************************************************************************** */

//! macOS implementations of the administrator actions (sudoers, processes, keys, firewall, accounts).

use super::{Ctx, UNSUPPORTED, sh, unix};
use cp_core::action::{FileKind, Priv, UserOp};

const SOCKETFILTERFW: &str = "/usr/libexec/ApplicationFirewall/socketfilterfw";

pub fn run(p: &Priv, ctx: &Ctx) -> Result<String, String> {
    match p {
        Priv::Kill { pid, comm } => unix::kill(*pid, comm),
        Priv::FileWrite { kind: FileKind::Sudoers, name } => unix::sudoers_write(name, ctx),
        Priv::FileDelete { kind: FileKind::Sudoers, name } => unix::sudoers_delete(name),
        Priv::SshKeyAdd { user } => unix::ssh_key(user, Some(ctx.input()?.trim()), None),
        Priv::SshKeyDel { user, key } => unix::ssh_key(user, None, Some(key)),
        Priv::Firewall { on } => {
            sh(SOCKETFILTERFW, &["--setglobalstate", if *on { "on" } else { "off" }])?;
            Ok(format!("Uygulama güvenlik duvarı {}", if *on { "açıldı" } else { "kapatıldı" }))
        }
        Priv::User { op, name } => user(*op, name, ctx),
        Priv::UserAdd { .. } => {
            Err("macOS'ta yeni hesap Sistem Ayarları > Kullanıcılar ve Gruplar'dan açılır.".into())
        }
        _ => Err(UNSUPPORTED.into()),
    }
}

fn user(op: UserOp, name: &str, ctx: &Ctx) -> Result<String, String> {
    if op.refused_on_self() && name == ctx.caller {
        return Err("Kendi hesabınızda bu işlem yapılamaz.".into());
    }
    let r = match op {
        UserOp::Lock => sh("pwpolicy", &["-u", name, "-disableuser"]).map(|_| "kilitlendi"),
        UserOp::Unlock => sh("pwpolicy", &["-u", name, "-enableuser"]).map(|_| "kilidi açıldı"),
        UserOp::GrantAdmin => {
            sh("dseditgroup", &["-o", "edit", "-a", name, "-t", "user", "admin"]).map(|_| "yönetici yapıldı")
        }
        UserOp::RevokeAdmin => sh("dseditgroup", &["-o", "edit", "-d", name, "-t", "user", "admin"])
            .map(|_| "yönetici yetkisi alındı"),
        UserOp::Delete => {
            sh("sysadminctl", &["-deleteUser", name, "-keepHome"]).map(|_| "silindi (ev klasörü korundu)")
        }
        UserOp::DeleteWithHome => sh("sysadminctl", &["-deleteUser", name]).map(|_| "silindi"),
        UserOp::Password => return Err("macOS'ta şifre Sistem Ayarları'ndan değiştirilir.".into()),
    };
    r.map(|m| format!("{name}: {m}"))
}
