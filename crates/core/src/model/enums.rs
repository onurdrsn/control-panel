/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/enums.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Shared enumerations of the report schema (platform, risk,       */
/*            status, categories).                                            */
/*                                                                            */
/* ************************************************************************** */

//! Shared enumerations of the report schema (platform, risk, status, categories).

use serde::{Deserialize, Serialize};

/// Operating system family a report was collected on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    #[default]
    Linux,
    Macos,
    Windows,
    Other,
}

impl Platform {
    /// Platform this binary was compiled for.
    pub fn current() -> Self {
        if cfg!(target_os = "linux") {
            Platform::Linux
        } else if cfg!(target_os = "macos") {
            Platform::Macos
        } else if cfg!(target_os = "windows") {
            Platform::Windows
        } else {
            Platform::Other
        }
    }

    /// Human readable name.
    pub fn label(self) -> &'static str {
        match self {
            Platform::Linux => "Linux",
            Platform::Macos => "macOS",
            Platform::Windows => "Windows",
            Platform::Other => "?",
        }
    }
}

/// Risk level of a privilege rule.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    Critical,
    Warning,
    #[default]
    Normal,
}

/// Evaluation of a configuration value against its recommendation.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Good,
    Warning,
    Bad,
    #[default]
    Info,
}

/// Grouping of curated security-relevant services.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ServiceCategory {
    Protection,
    Remote,
    Network,
    #[default]
    System,
}

/// State of an account password hash.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PasswordState {
    Set,
    Locked,
    Empty,
    #[default]
    Unknown,
}

/// Result of the last file-integrity (AIDE) run.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum IntegrityState {
    Clean,
    Differences,
    Interrupted,
    #[default]
    Missing,
    Unknown,
}

/// Kind of a sudoers line.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    #[default]
    Rule,
    Defaults,
    Alias,
    Include,
}

/// Report sections that may be missing on a platform or without a data source.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    Audit,
    Sudo,
    Terminal,
    Changes,
    Packages,
    Integrity,
    AccessControl,
    Firewall,
    Ssh,
    Kernel,
    Cron,
    Timers,
    Logins,
    AuthFailures,
    EtcHistory,
}
