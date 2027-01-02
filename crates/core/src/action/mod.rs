/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/mod.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Management actions, strict argument validation and helper       */
/*            command-line encoding.                                          */
/*                                                                            */
/* ************************************************************************** */

//! Management actions, strict argument validation and helper command-line encoding.

pub mod catalog;
pub mod catalog_services;
pub mod choices;
pub mod install;
mod ops;
mod priv_types;
mod privileged;
mod privileged_parse;
mod validate;

pub use ops::{ContainerOp, UnitOp};
pub use priv_types::{FileKind, Proto, UserOp};
pub use privileged::Priv;
pub use privileged_parse::USAGE;
pub use validate::*;

use crate::model::{ContainerSpec, CronEntry, Scope, StartupItem};

/// A state-changing request coming from the GUI.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Unit {
        scope: Scope,
        op: UnitOp,
        name: String,
    },
    Startup {
        id: String,
        enable: bool,
    },
    /// Create (`original` empty) or replace a startup entry of the current user.
    StartupSave {
        item: StartupItem,
        original: String,
    },
    StartupDelete {
        id: String,
    },
    Container {
        op: ContainerOp,
        id: String,
    },
    ContainerRun {
        spec: ContainerSpec,
    },
    ImageRemove {
        id: String,
    },
    ImagePull {
        image: String,
    },
    /// Replace (`old` set) or add a line of the current user's crontab; `new` empty deletes.
    CronSave {
        old: Option<CronEntry>,
        new: Option<CronEntry>,
    },
    /// Add/remove a key in the current user's `authorized_keys`.
    OwnKey {
        add: bool,
        line: String,
    },
    /// Stop a process (as the user when possible, through the helper otherwise).
    Kill {
        pid: u32,
        comm: String,
    },
    Install {
        tool: String,
    },
    /// Anything else that needs administrator rights; `input` is sent through a private temp file.
    Admin {
        req: Priv,
        input: Option<String>,
        label: String,
    },
}

impl Action {
    pub fn admin(req: Priv, label: impl Into<String>) -> Action {
        Action::Admin { req, input: None, label: label.into() }
    }

    pub fn admin_with(req: Priv, input: String, label: impl Into<String>) -> Action {
        Action::Admin { req, input: Some(input), label: label.into() }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
#[path = "privileged_tests.rs"]
mod privileged_tests;
