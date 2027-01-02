/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/activity.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Who-did-what records: logins, sessions, sudo, terminal          */
/*            commands, file changes, packages.                               */
/*                                                                            */
/* ************************************************************************** */

//! Who-did-what records: logins, sessions, sudo, terminal commands, file changes, packages.

use super::{IntegrityState, SystemChanges};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Everything users and programs did in the selected time window.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Activity {
    pub logins: Vec<Login>,
    pub sessions: Vec<Session>,
    pub auth_failures: Vec<AuthFail>,
    pub sudo: Vec<SudoCmd>,
    pub terminal: Vec<TermCmd>,
    pub terminal_total: usize,
    pub changes: BTreeMap<String, KeyChanges>,
    pub packages: Vec<Pkg>,
    pub packages_total: usize,
    pub etc: EtcHistory,
    pub integrity: Integrity,
    /// Windows: differences between system snapshots.
    pub system: SystemChanges,
    /// Windows: installed programs.
    pub programs: Vec<Program>,
}

/// Who an installed program is registered for.
#[derive(Serialize, Deserialize, Default, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ProgramScope {
    #[default]
    Machine,
    Machine32,
    User,
}

/// One entry of the Windows list of installed programs; `installed` is empty when unknown.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Program {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub installed: String,
    pub scope: ProgramScope,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Login {
    pub user: String,
    pub tty: String,
    pub host: String,
    pub start: String,
    pub end: String,
    pub reboot: bool,
    /// Security identifier of the account (Windows only).
    pub sid: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Session {
    pub id: String,
    pub user: String,
    pub uid: u32,
    pub seat: String,
    pub tty: String,
    pub class: String,
    pub kind: String,
    pub remote: bool,
    pub remote_host: String,
    pub state: String,
    pub since: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AuthFail {
    pub time: String,
    pub epoch: i64,
    pub service: String,
    pub user: String,
    pub rhost: String,
    pub tty: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SudoCmd {
    pub time: String,
    pub epoch: i64,
    pub user: String,
    pub tty: String,
    pub cwd: String,
    pub run_as: String,
    pub command: String,
    pub denied: bool,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TermCmd {
    pub time: String,
    pub epoch: i64,
    pub auid: String,
    pub uid: String,
    pub tty: String,
    pub cwd: String,
    pub exe: String,
    pub command: String,
    pub success: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct KeyChanges {
    pub count: usize,
    pub items: Vec<Change>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Change {
    pub time: String,
    pub epoch: i64,
    pub auid: String,
    pub uid: String,
    pub comm: String,
    pub exe: String,
    pub paths: Vec<String>,
    /// Number and name, e.g. `258 · mkdirat`.
    pub syscall: String,
    /// What the call did in words ("klasör oluşturma").
    pub action: String,
    /// Command line of the process (audit PROCTITLE).
    pub command: String,
    pub cwd: String,
}

/// One package-manager event; `action` is "command", "install" or "remove".
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Pkg {
    pub time: String,
    pub action: String,
    pub name: String,
    pub version: String,
    pub user: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct EtcHistory {
    pub available: bool,
    pub commits: Vec<EtcCommit>,
    pub uncommitted: Vec<EtcFile>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct EtcCommit {
    pub time: String,
    pub subject: String,
    pub files: Vec<EtcFile>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct EtcFile {
    pub status: String,
    pub path: String,
}

/// Outcome of the latest file-integrity check.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Integrity {
    pub state: IntegrityState,
    pub time: String,
    pub added: u64,
    pub removed: u64,
    pub changed: u64,
    pub files: Vec<String>,
    /// Per-file entries with AIDE's detail lines (newer reports).
    pub entries: Vec<IntegrityEntry>,
}

/// One file in an AIDE report; `kind` is "added", "removed" or "changed".
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct IntegrityEntry {
    pub kind: String,
    pub path: String,
    pub detail: Vec<String>,
}
