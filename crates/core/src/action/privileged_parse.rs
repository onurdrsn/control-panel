/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/privileged_parse.rs                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Decoding of helper arguments into a [`Priv`] (shape only;       */
/*            values are checked by `Priv::check`).                           */
/*                                                                            */
/* ************************************************************************** */

//! Decoding of helper arguments into a [`Priv`] (shape only; values are checked by `Priv::check`).

use super::install::PkgManager;
use super::ops::UnitOp;
use super::priv_types::{Proto, file_kind, user_op};
use super::privileged::Priv;

pub const USAGE: &str = "kullanım: unit <işlem> <birim> | sysctl <anahtar> <değer> | sshd <anahtar> <değer> | \
    log-denied <değer> | lockdown <kip> | port <close|open> <port/tcp|udp> | kill <pid> <ad> | \
    install <araç> <yönetici> | \
    file <write|delete> <sudoers|cron|unit|dropin> <ad> | user add <ad> <admin|standard> | user <işlem> <ad> | \
    apparmor <enforce|complain> <profil> | promisc-off <arayüz> | firewall <on|off> | sshkey <add|del> <kullanıcı> \
    [anahtar] | aide <ignore <yol>|rebase> | lockout <sayı>";

fn port_spec(spec: &str) -> Result<(u16, Proto), String> {
    let (p, proto) = spec.split_once('/').ok_or("port/protokol bekleniyor")?;
    let proto = match proto {
        "tcp" => Proto::Tcp,
        "udp" => Proto::Udp,
        _ => return Err(format!("bilinmeyen protokol: {proto}")),
    };
    Ok((p.parse().map_err(|_| format!("geçersiz port: {p}"))?, proto))
}

fn on_off(v: &str, on: &str, off: &str) -> Result<bool, String> {
    match v {
        x if x == on => Ok(true),
        x if x == off => Ok(false),
        _ => Err(format!("{on} veya {off} bekleniyor: {v}")),
    }
}

/// Map the argument vector onto a request.
pub fn decode(v: &[&str]) -> Result<Priv, String> {
    let o = |x: &str| x.to_string();
    Ok(match v {
        ["unit", op, name] => {
            Priv::Unit { op: UnitOp::parse(op).ok_or(format!("bilinmeyen işlem: {op}"))?, name: o(name) }
        }
        ["sysctl", k, val] => Priv::Sysctl { key: o(k), value: o(val) },
        ["sshd", k, val] => Priv::Sshd { key: o(k), value: o(val) },
        ["log-denied", val] => Priv::LogDenied { value: o(val) },
        ["lockdown", m] => Priv::Lockdown { mode: o(m) },
        ["port", dir, spec] => {
            let (port, proto) = port_spec(spec)?;
            Priv::Port { close: on_off(dir, "close", "open")?, port, proto }
        }
        ["kill", pid, comm] => {
            Priv::Kill { pid: pid.parse().map_err(|_| format!("geçersiz pid: {pid}"))?, comm: o(comm) }
        }
        ["install", t, m] => Priv::Install {
            tool: o(t),
            manager: PkgManager::from_binary(m).ok_or(format!("bilinmeyen paket yöneticisi: {m}"))?,
        },
        ["file", op, kind, name] => {
            let kind = file_kind(kind)?;
            match on_off(op, "write", "delete")? {
                true => Priv::FileWrite { kind, name: o(name) },
                false => Priv::FileDelete { kind, name: o(name) },
            }
        }
        ["user", "add", name, role] => {
            Priv::UserAdd { name: o(name), admin: on_off(role, "admin", "standard")? }
        }
        ["user", op, name] => Priv::User { op: user_op(op)?, name: o(name) },
        ["apparmor", mode, p] => {
            Priv::AppArmor { profile: o(p), enforce: on_off(mode, "enforce", "complain")? }
        }
        ["promisc-off", i] => Priv::PromiscOff { iface: o(i) },
        ["firewall", st] => Priv::Firewall { on: on_off(st, "on", "off")? },
        ["sshkey", "add", user] => Priv::SshKeyAdd { user: o(user) },
        ["sshkey", "del", user, key] => Priv::SshKeyDel { user: o(user), key: o(key) },
        ["aide", "ignore", path] => Priv::AideIgnore { path: o(path) },
        ["lockout", n] => {
            Priv::Lockout { threshold: n.parse().map_err(|_| format!("geçersiz sayı: {n}"))? }
        }
        ["aide", "rebase"] => Priv::AideRebase,
        _ => return Err(USAGE.into()),
    })
}
