/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/threats.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Attack indicators: brute force groups, kernel events, counters, */
/*            suspicious processes.                                           */
/*                                                                            */
/* ************************************************************************** */

//! Attack indicators: brute force groups, kernel events, counters, suspicious processes.

use serde::{Deserialize, Serialize};

/// Signals that may indicate an ongoing or past attack.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Threats {
    pub brute: Vec<BruteGroup>,
    pub kernel_events: Vec<KernelEvent>,
    pub counters: Vec<Counter>,
    pub connections: Vec<Conn>,
    pub suspicious: Vec<SuspProc>,
    pub denials: Vec<Denial>,
    pub denials_total: usize,
    pub promisc: Vec<String>,
    pub tainted: u64,
    pub ld_preload: String,
    pub audit_anomalies: Vec<KernelEvent>,
}

impl Threats {
    /// Value of a network counter such as `TcpExt.SyncookiesSent`.
    pub fn counter(&self, key: &str) -> u64 {
        self.counters.iter().find(|c| c.key == key).map(|c| c.value).unwrap_or(0)
    }
}

/// Failed authentications grouped by (source, service).
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct BruteGroup {
    pub source: String,
    pub service: String,
    pub users: Vec<String>,
    pub count: usize,
    pub peak_10min: usize,
    pub first: String,
    pub last: String,
    pub remote: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct KernelEvent {
    pub time: String,
    pub kind: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Counter {
    pub key: String,
    pub title: String,
    pub value: u64,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Conn {
    pub proto: String,
    pub state: String,
    pub local: String,
    pub remote: String,
    pub remote_ip: String,
    pub process: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct SuspProc {
    pub pid: u32,
    pub user: String,
    pub exe: String,
    pub cmdline: String,
    pub reason: String,
}

/// Grouped access-control denial (AppArmor / SELinux AVC).
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Denial {
    pub time: String,
    pub profile: String,
    pub operation: String,
    pub name: String,
    pub comm: String,
    pub count: usize,
}
