/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/report.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Top-level report document and its metadata block.               */
/*                                                                            */
/* ************************************************************************** */

//! Top-level report document and its metadata block.

use super::{Activity, Feature, Platform, Security, Threats};
use serde::{Deserialize, Serialize};

/// Complete snapshot produced by one collector run.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Report {
    pub meta: Meta,
    pub activity: Activity,
    pub security: Security,
    pub threats: Threats,
}

/// Where and when the report was collected.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Meta {
    pub platform: Platform,
    pub host: String,
    pub os: String,
    pub kernel: String,
    pub since: String,
    pub since_epoch: i64,
    pub generated: String,
    pub generated_epoch: i64,
    pub collect_ms: u64,
    pub uptime_s: u64,
    pub unavailable: Vec<Feature>,
    /// Sections that exist but need administrator rights, which the collector did not have.
    pub denied: Vec<Feature>,
    pub warnings: Vec<String>,
}

impl Report {
    /// True when the collector could not provide `f` on this machine.
    pub fn lacks(&self, f: Feature) -> bool {
        self.meta.unavailable.contains(&f) || self.meta.denied.contains(&f)
    }
}
