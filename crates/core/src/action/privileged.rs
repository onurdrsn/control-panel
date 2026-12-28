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

use super::choices::{LOCKDOWN, LOG_DENIED, sshd_choices, sysctl_choices};
use super::install::{PkgManager, tool};
use super::ops::UnitOp;
use super::validate::*;

/// Transport protocol of a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Proto {
    Tcp,
    Udp,
}

/// Administrator-owned files the helper may replace or delete.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    /// `/etc/sudoers.d/<name>`, or `/etc/sudoers` for the name `sudoers`.
    Sudoers,
    /// `/etc/cron.d/<name>`.
    CronD,
    /// `/etc/systemd/system/<unit>`.
    Unit,
    /// `/etc/systemd/system/<unit>.d/50-control-panel.conf`.
    UnitDropin,
}

/// Account operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UserOp {
    Lock,
    Unlock,
    GrantAdmin,
    RevokeAdmin,
    Delete,
    DeleteWithHome,
    /// New password read from `--input`.
    Password,
}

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
    /// Accept the current state: new AIDE database, then a fresh check.
    AideRebase,
}

const USER_OPS: &[(UserOp, &str)] = &[
    (UserOp::Lock, "lock"),
    (UserOp::Unlock, "unlock"),
    (UserOp::GrantAdmin, "grant-admin"),
    (UserOp::RevokeAdmin, "revoke-admin"),
    (UserOp::Delete, "delete"),
    (UserOp::DeleteWithHome, "purge"),
    (UserOp::Password, "password"),
];

const FILE_KINDS: &[(FileKind, &str)] = &[
    (FileKind::Sudoers, "sudoers"),
    (FileKind::CronD, "cron"),
    (FileKind::Unit, "unit"),
    (FileKind::UnitDropin, "dropin"),
];

fn kw<T: PartialEq + Copy>(table: &[(T, &'static str)], v: T) -> &'static str {
    table.iter().find(|(t, _)| *t == v).map(|(_, k)| *k).unwrap_or("")
}

fn from_kw<T: Copy>(table: &[(T, &'static str)], s: &str) -> Result<T, String> {
    table.iter().find(|(_, k)| *k == s).map(|(t, _)| *t).ok_or_else(|| format!("bilinmeyen değer: {s}"))
}

impl Proto {
    pub fn keyword(self) -> &'static str {
        if self == Proto::Tcp { "tcp" } else { "udp" }
    }
}

impl FileKind {
    /// Whether `name` is acceptable for this kind of file.
    /// systemd unit files (writing them changes the service list).
    pub fn is_unit(self) -> bool {
        matches!(self, FileKind::Unit | FileKind::UnitDropin)
    }

    pub fn valid_name(self, name: &str) -> bool {
        let unit_ok = |n: &str| {
            valid_unit_name(n)
                && [".service", ".timer", ".socket", ".path", ".target"].iter().any(|s| n.ends_with(s))
        };
        match self {
            FileKind::Sudoers | FileKind::CronD => valid_dropin_name(name),
            FileKind::Unit | FileKind::UnitDropin => unit_ok(name),
        }
    }

    pub fn keyword(self) -> &'static str {
        kw(FILE_KINDS, self)
    }
}

impl UserOp {
    pub fn keyword(self) -> &'static str {
        kw(USER_OPS, self)
    }

    /// Operations the helper refuses to run on the invoking (logged-in) user.
    pub fn refused_on_self(self) -> bool {
        !matches!(self, UserOp::Unlock | UserOp::GrantAdmin | UserOp::Password)
    }

    pub fn needs_input(self) -> bool {
        self == UserOp::Password
    }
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
            _ => Ok(()),
        }
    }
}

pub(super) fn user_op(s: &str) -> Result<UserOp, String> {
    from_kw(USER_OPS, s)
}

pub(super) fn file_kind(s: &str) -> Result<FileKind, String> {
    from_kw(FILE_KINDS, s)
}
