/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/types.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Value types produced by the analysis engine.                    */
/*                                                                            */
/* ************************************************************************** */

//! Value types produced by the analysis engine.

use crate::model::Port;

/// Severity, ordered from most to least urgent.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Sev {
    Crit,
    Warn,
    Info,
    Ok,
}

/// Tabs of the security settings page.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum SecTab {
    Privileges,
    Access,
    Firewall,
    Services,
    Ports,
    Accounts,
    Ssh,
    Kernel,
    System,
}

/// Where the GUI should navigate when a finding is clicked.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Target {
    Overview,
    Threats,
    Sessions,
    Sudo,
    Terminal,
    Changes,
    Packages,
    Security(SecTab),
    Services,
    Startup,
    Schedule,
    Docker,
}

/// Visual topic of a layer/verdict (the GUI maps it to an icon).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Topic {
    Firewall,
    AccessControl,
    Audit,
    Integrity,
    Sudo,
    SecureBoot,
    Disk,
    Syn,
    Fail2ban,
    Brute,
    Ssh,
    Ddos,
    Scan,
    Process,
    Denial,
    Sniff,
    Kernel,
    Remote,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub sev: Sev,
    pub cat: &'static str,
    pub title: String,
    pub detail: String,
    pub target: Target,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub name: &'static str,
    pub topic: Topic,
    pub sev: Sev,
    pub value: String,
    pub target: Target,
}

#[derive(Clone, Debug)]
pub struct Verdict {
    pub title: &'static str,
    pub topic: Topic,
    pub sev: Sev,
    pub headline: String,
    pub detail: String,
}

/// Listening port with the firewall's decision.
#[derive(Clone, Debug, PartialEq)]
pub struct Exposure {
    pub port: Port,
    pub allowed: bool,
    pub via: String,
}

#[derive(Clone, Debug, Default)]
pub struct Analysis {
    pub findings: Vec<Finding>,
    pub score: u32,
    pub layers: Vec<Layer>,
    pub verdicts: Vec<Verdict>,
    pub exposure: Vec<Exposure>,
    pub crit_changes: usize,
    pub level: Option<Sev>,
}

impl Analysis {
    pub fn count(&self, sev: Sev) -> usize {
        self.findings.iter().filter(|f| f.sev == sev).count()
    }
}

pub(crate) fn finding(sev: Sev, cat: &'static str, title: String, detail: String, target: Target) -> Finding {
    Finding { sev, cat, title, detail, target }
}
