/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/linux/mod.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Linux implementations of the administrator actions.             */
/*                                                                            */
/* ************************************************************************** */

//! Linux implementations of the administrator actions.

mod aide;
mod config;
mod files;
mod net;
mod users;

use super::{Ctx, unix};
use cp_core::action::Priv;

pub fn run(p: &Priv, ctx: &Ctx) -> Result<String, String> {
    match p {
        Priv::Sysctl { key, value } => config::sysctl(key, value),
        Priv::Sshd { key, value } => config::sshd(key, value),
        Priv::Lockdown { mode } => config::lockdown(mode),
        Priv::AppArmor { profile, enforce } => config::apparmor(profile, *enforce),
        Priv::LogDenied { value } => net::log_denied(value),
        Priv::Port { close, port, proto } => net::port(*close, *port, *proto),
        Priv::PromiscOff { iface } => net::promisc_off(iface),
        Priv::Firewall { on } => net::power(*on),
        Priv::Kill { pid, comm } => unix::kill(*pid, comm),
        Priv::FileWrite { kind, name } => files::write(*kind, name, ctx),
        Priv::FileDelete { kind, name } => files::delete(*kind, name),
        Priv::UserAdd { name, admin } => users::add(name, *admin, ctx),
        Priv::User { op, name } => users::change(*op, name, ctx),
        Priv::SshKeyAdd { user } => unix::ssh_key(user, Some(ctx.input()?.trim()), None),
        Priv::SshKeyDel { user, key } => unix::ssh_key(user, None, Some(key)),
        Priv::AideIgnore { path } => aide::ignore(path),
        Priv::AideRebase => aide::rebase(),
        Priv::Lockout { .. } => Err(super::UNSUPPORTED.into()),
        Priv::Unit { .. } | Priv::Install { .. } => Err("yanlış yönlendirme".into()),
    }
}
