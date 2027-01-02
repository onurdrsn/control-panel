/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/privileged.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Requests that need administrator rights, encoded as helper      */
/*            arguments and validated on decode.                              */
/*                                                                            */
/* ************************************************************************** */

//! Requests that need administrator rights, encoded as helper arguments and validated on decode.
//!
//! The GUI builds a [`Priv`], turns it into arguments with [`Priv::args`]; the helper turns them back
//! with [`Priv::parse`], which re-checks every value against the allow-lists.

use super::choices::{LOCKDOWN, LOCKOUT, LOG_DENIED, sshd_choices, sysctl_choices};
use super::install::{PkgManager, tool};
use super::ops::UnitOp;
use super::priv_types::{FileKind, Proto, UserOp};
use super::validate::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Priv {
    Unit {
        op: UnitOp,
        name: String,
    },
    Sysctl {
        key: String,
        value: String,
    },
    Sshd {
        key: String,
        value: String,
    },
    LogDenied {
        value: String,
    },
    Lockdown {
        mode: String,
    },
    Port {
        close: bool,
        port: u16,
        proto: Proto,
    },
    Kill {
        pid: u32,
        comm: String,
    },
    /// The GUI names the manager it showed the user, so the helper runs exactly that plan.
    Install {
        tool: String,
        manager: PkgManager,
    },
    FileWrite {
        kind: FileKind,
        name: String,
    },
    FileDelete {
        kind: FileKind,
        name: String,
    },
    UserAdd {
        name: String,
        admin: bool,
    },
    User {
        op: UserOp,
        name: String,
    },
    AppArmor {
        profile: String,
        enforce: bool,
    },
    PromiscOff {
        iface: String,
    },
    Firewall {
        on: bool,
    },
    SshKeyAdd {
        user: String,
    },
    SshKeyDel {
        user: String,
        key: String,
    },
    /// Exclude a path (and what is below it) from AIDE checks.
    AideIgnore {
        path: String,
    },
    /// Windows account lockout: wrong passwords before an account is locked (0 = never).
    Lockout {
        threshold: u32,
    },
    /// Accept the current state: new AIDE database, then a fresh check.
    AideRebase,
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

impl Priv {
    /// Helper command line for this request.
    pub fn args(&self) -> Vec<String> {
        match self {
            Priv::Unit { op, name } => s(&["unit", op.keyword(), name]),
            Priv::Sysctl { key, value } => s(&["sysctl", key, value]),
            Priv::Sshd { key, value } => s(&["sshd", key, value]),
            Priv::LogDenied { value } => s(&["log-denied", value]),
            Priv::Lockdown { mode } => s(&["lockdown", mode]),
            Priv::Port { close, port, proto } => {
                let spec = format!("{port}/{}", proto.keyword());
                s(&["port", if *close { "close" } else { "open" }, &spec])
            }
            Priv::Kill { pid, comm } => s(&["kill", &pid.to_string(), comm]),
            Priv::Install { tool, manager } => s(&["install", tool, manager.binary()]),
            Priv::FileWrite { kind, name } => s(&["file", "write", kind.keyword(), name]),
            Priv::FileDelete { kind, name } => s(&["file", "delete", kind.keyword(), name]),
            Priv::UserAdd { name, admin } => {
                s(&["user", "add", name, if *admin { "admin" } else { "standard" }])
            }
            Priv::User { op, name } => s(&["user", op.keyword(), name]),
            Priv::AppArmor { profile, enforce } => {
                s(&["apparmor", if *enforce { "enforce" } else { "complain" }, profile])
            }
            Priv::PromiscOff { iface } => s(&["promisc-off", iface]),
            Priv::Firewall { on } => s(&["firewall", if *on { "on" } else { "off" }]),
            Priv::SshKeyAdd { user } => s(&["sshkey", "add", user]),
            Priv::SshKeyDel { user, key } => s(&["sshkey", "del", user, key]),
            Priv::AideIgnore { path } => s(&["aide", "ignore", path]),
            Priv::Lockout { threshold } => s(&["lockout", &threshold.to_string()]),
            Priv::AideRebase => s(&["aide", "rebase"]),
        }
    }

    /// Whether the request carries content in an `--input` file.
    pub fn needs_input(&self) -> bool {
        match self {
            Priv::FileWrite { .. } | Priv::SshKeyAdd { .. } => true,
            Priv::User { op, .. } => op.needs_input(),
            _ => false,
        }
    }

    /// Decode and validate helper arguments.
    pub fn parse(a: &[String]) -> Result<Priv, String> {
        let v: Vec<&str> = a.iter().map(String::as_str).collect();
        let p = super::privileged_parse::decode(&v)?;
        p.check()?;
        Ok(p)
    }

    /// Re-validate every value (also used by the GUI before sending).
    pub fn check(&self) -> Result<(), String> {
        let bad = |what: &str, v: &str| Err(format!("geçersiz {what}: {v}"));
        match self {
            Priv::Unit { name, .. } if !valid_unit_name(name) => bad("birim adı", name),
            Priv::Sysctl { key, value } if !sysctl_choices(key).contains(&value.as_str()) => {
                bad("sysctl değeri", &format!("{key}={value}"))
            }
            Priv::Sshd { key, value } if !sshd_choices(key).contains(&value.as_str()) => {
                bad("sshd değeri", &format!("{key} {value}"))
            }
            Priv::LogDenied { value } if !LOG_DENIED.contains(&value.as_str()) => bad("kayıt değeri", value),
            Priv::Lockdown { mode } if !LOCKDOWN.contains(&mode.as_str()) => bad("kilit kipi", mode),
            Priv::Port { port: 0, .. } => bad("port", "0"),
            Priv::Kill { pid, comm } if *pid <= 1 || !valid_comm(comm) => bad("süreç", &pid.to_string()),
            Priv::Install { tool: t, manager }
                if tool(t).and_then(|x| x.packages_for(*manager)).is_none() =>
            {
                bad("araç", &format!("{t} ({})", manager.binary()))
            }
            Priv::FileWrite { kind, name } | Priv::FileDelete { kind, name } if !kind.valid_name(name) => {
                bad("dosya adı", name)
            }
            Priv::UserAdd { name, .. } | Priv::User { name, .. } if !valid_account_name(name) => {
                bad("kullanıcı adı", name)
            }
            Priv::User { name, op } if name == "root" && *op != UserOp::Password => bad("hedef", "root"),
            Priv::AppArmor { profile, .. } if !valid_profile(profile) => bad("profil", profile),
            Priv::PromiscOff { iface } if !valid_iface(iface) => bad("arayüz", iface),
            Priv::SshKeyAdd { user } if !valid_account_name(user) => bad("kullanıcı adı", user),
            Priv::SshKeyDel { user, key } if !valid_account_name(user) || !valid_key_body(key) => {
                bad("anahtar", user)
            }
            Priv::AideIgnore { path } if crate::parse::aide::ignore_rule(path).is_none() => bad("yol", path),
            Priv::Lockout { threshold } if !LOCKOUT.contains(threshold) => {
                bad("kilitleme değeri", &threshold.to_string())
            }
            _ => Ok(()),
        }
    }
}
