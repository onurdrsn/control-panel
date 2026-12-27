/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/manage.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Records used by the management pages: units, startup items,     */
/*            containers, images.                                             */
/*                                                                            */
/* ************************************************************************** */

//! Records used by the management pages: units, startup items, containers, images.

use serde::{Deserialize, Serialize};

/// Whether a unit/startup item belongs to the whole system or the current user.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    #[default]
    System,
    User,
}

/// Service, timer or socket known to the service manager.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Unit {
    pub name: String,
    pub description: String,
    pub kind: String,
    pub load: String,
    pub active: String,
    pub sub: String,
    pub file_state: String,
    pub scope: Scope,
    /// Active socket/timer that starts this unit on demand (systemd), e.g. `libvirtd.socket`.
    pub trigger: String,
}

impl Unit {
    pub fn is_running(&self) -> bool {
        self.active == "active" || self.active == "running"
    }
    pub fn is_enabled(&self) -> bool {
        matches!(self.file_state.as_str(), "enabled" | "enabled-runtime" | "alias" | "auto" | "automatic")
    }
    pub fn is_failed(&self) -> bool {
        self.active == "failed"
    }
    /// Inactive, but an active socket/timer will start it on demand.
    pub fn is_on_demand(&self) -> bool {
        !self.is_running() && !self.is_failed() && !self.trigger.is_empty()
    }
}

/// Everything the service detail window shows about one unit.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct UnitDetail {
    pub name: String,
    /// Selected properties in display order (key, value).
    pub props: Vec<(String, String)>,
    /// Unit file(s) as printed by the service manager.
    pub file: String,
    pub logs: String,
    /// Where the unit file lives (`/etc/...` units can be edited or deleted).
    pub path: String,
    pub dropin: String,
}

/// `docker run` request built by the "new container" form.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct ContainerSpec {
    pub image: String,
    pub name: String,
    pub ports: Vec<String>,
    pub env: Vec<String>,
    pub volumes: Vec<String>,
    pub restart: String,
}

/// Program launched automatically when a user session starts.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub command: String,
    pub comment: String,
    pub scope: Scope,
    pub source: String,
    pub file: String,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub ports: String,
    pub created: String,
    pub command: String,
}

impl Container {
    pub fn is_running(&self) -> bool {
        self.state == "running"
    }
    pub fn is_paused(&self) -> bool {
        self.state == "paused"
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Image {
    pub id: String,
    pub repository: String,
    pub tag: String,
    pub size: String,
    pub created: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ContainerStats {
    pub id: String,
    pub name: String,
    pub cpu: String,
    pub mem_usage: String,
    pub mem_perc: String,
    pub net_io: String,
    pub block_io: String,
    pub pids: String,
}
