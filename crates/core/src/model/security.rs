/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/security.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Security configuration snapshot: privileges, access control,    */
/*            firewall, services, accounts.                                   */
/*                                                                            */
/* ************************************************************************** */

//! Security configuration snapshot: privileges, access control, firewall, services, accounts.

use super::{PasswordState, Risk, RuleKind, ServiceCategory, StartupItem, Status};
use serde::{Deserialize, Serialize};

/// Security-relevant configuration of the machine.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Security {
    pub sudoers: Vec<SudoRule>,
    pub sudoers_files: Vec<FileInfo>,
    pub admins: Vec<String>,
    pub access: AccessControl,
    pub firewalls: Vec<Firewall>,
    pub services: Vec<Service>,
    pub ports: Vec<Port>,
    pub cron: Vec<CronEntry>,
    pub timers: Vec<Timer>,
    pub accounts: Vec<Account>,
    pub ssh: Vec<Setting>,
    pub ssh_keys: Vec<SshKey>,
    pub kernel: Vec<Setting>,
    pub system: Vec<Setting>,
    pub startup: Vec<StartupItem>,
    pub audit_rules: Vec<String>,
    /// Account lockout policy (Windows only).
    pub lockout: Option<Lockout>,
}

/// When accounts are locked after wrong passwords; a threshold of 0 never locks.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Lockout {
    pub threshold: u32,
    pub duration_min: u32,
    pub window_min: u32,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct FileInfo {
    pub path: String,
    pub mode: String,
    pub owner: String,
    pub modified: String,
    /// File text (filled for sudoers files so rules can be edited without re-reading as root).
    pub content: String,
}

/// One logical (continuation-joined) sudoers line with its risk evaluation.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SudoRule {
    pub file: String,
    pub line: usize,
    pub kind: RuleKind,
    pub principal: String,
    pub text: String,
    pub nopasswd: bool,
    pub all_cmds: bool,
    pub risk: Risk,
    pub note: String,
}

/// Mandatory access control state (AppArmor / SELinux / LSM stack).
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct AccessControl {
    pub lsm: String,
    pub lockdown: String,
    pub apparmor_enabled: bool,
    pub profiles: Vec<Profile>,
    pub processes: Vec<ConfinedProc>,
    pub selinux: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub mode: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct ConfinedProc {
    pub exe: String,
    pub pid: String,
    pub profile: String,
    pub mode: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Firewall {
    pub name: String,
    pub installed: bool,
    pub active: bool,
    pub summary: String,
    pub zones: Vec<Zone>,
    pub log_denied: String,
}

/// Firewall zone / profile with its raw key-value settings.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Zone {
    pub name: String,
    pub default: bool,
    pub fields: Vec<(String, String)>,
}

impl Zone {
    /// Value of `key`, empty when absent.
    pub fn get(&self, key: &str) -> &str {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or("")
    }
}

/// Curated security-relevant service with its live state.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Service {
    pub unit: String,
    pub title: String,
    pub category: ServiceCategory,
    pub description: String,
    pub installed: bool,
    pub active: String,
    pub enabled: String,
    /// Active socket/timer that starts it on demand (e.g. `libvirtd.socket`).
    pub trigger: String,
}

impl Service {
    pub fn is_running(&self) -> bool {
        self.active == "active"
    }
    /// Stopped, but an active socket/timer starts it on first use.
    pub fn is_on_demand(&self) -> bool {
        !self.is_running() && self.active != "failed" && !self.trigger.is_empty()
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Port {
    pub proto: String,
    pub addr: String,
    pub port: u16,
    pub process: String,
    pub pid: String,
    pub public: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct CronEntry {
    pub source: String,
    pub user: String,
    pub schedule: String,
    pub command: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Timer {
    pub unit: String,
    pub activates: String,
    pub next: String,
    pub last: String,
    pub user_scope: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Account {
    pub name: String,
    pub uid: u32,
    pub shell: String,
    pub home: String,
    pub groups: Vec<String>,
    pub admin: bool,
    pub uid0: bool,
    pub password: PasswordState,
    pub last_change: String,
    pub can_login: bool,
    /// Security identifier (Windows only).
    pub sid: String,
}

/// Configuration value compared with its recommended value.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Setting {
    pub key: String,
    pub title: String,
    pub value: String,
    pub recommended: String,
    pub status: Status,
    pub note: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SshKey {
    pub user: String,
    pub file: String,
    pub kind: String,
    pub comment: String,
    /// Base64 key body (identifies the key for removal).
    pub key: String,
}
