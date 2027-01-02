/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/priv_types.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Value types of administrator requests (protocols, file kinds,   */
/*            account operations) and their keywords.                         */
/*                                                                            */
/* ************************************************************************** */

//! Value types of administrator requests (protocols, file kinds, account operations) and their keywords.

use super::validate::{valid_dropin_name, valid_unit_name};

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

pub(super) fn user_op(s: &str) -> Result<UserOp, String> {
    from_kw(USER_OPS, s)
}

pub(super) fn file_kind(s: &str) -> Result<FileKind, String> {
    from_kw(FILE_KINDS, s)
}
