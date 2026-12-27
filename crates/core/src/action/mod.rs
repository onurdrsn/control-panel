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

mod validate;

pub use validate::{valid_container_ref, valid_unit_name};

use crate::model::Scope;

/// Service-manager operation on a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitOp {
    Start,
    Stop,
    Restart,
    Enable,
    Disable,
}

/// Docker container operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContainerOp {
    Start,
    Stop,
    Restart,
    Pause,
    Unpause,
    Remove,
}

/// A state-changing request coming from the GUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Unit { scope: Scope, op: UnitOp, name: String },
    Startup { id: String, enable: bool },
    Container { op: ContainerOp, id: String },
    ImageRemove { id: String },
}

impl UnitOp {
    pub const ALL: [UnitOp; 5] =
        [UnitOp::Start, UnitOp::Stop, UnitOp::Restart, UnitOp::Enable, UnitOp::Disable];

    /// Keyword used on the helper command line.
    pub fn keyword(self) -> &'static str {
        match self {
            UnitOp::Start => "start",
            UnitOp::Stop => "stop",
            UnitOp::Restart => "restart",
            UnitOp::Enable => "enable",
            UnitOp::Disable => "disable",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.keyword() == s)
    }

    /// Turkish verb for confirmations and toasts.
    pub fn label(self) -> &'static str {
        match self {
            UnitOp::Start => "Başlat",
            UnitOp::Stop => "Durdur",
            UnitOp::Restart => "Yeniden başlat",
            UnitOp::Enable => "Açılışta başlat",
            UnitOp::Disable => "Açılışta başlatma",
        }
    }

    /// Operations that may break something and need confirmation.
    pub fn is_disruptive(self) -> bool {
        matches!(self, UnitOp::Stop | UnitOp::Disable | UnitOp::Restart)
    }
}

impl ContainerOp {
    pub fn keyword(self) -> &'static str {
        match self {
            ContainerOp::Start => "start",
            ContainerOp::Stop => "stop",
            ContainerOp::Restart => "restart",
            ContainerOp::Pause => "pause",
            ContainerOp::Unpause => "unpause",
            ContainerOp::Remove => "rm",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ContainerOp::Start => "Başlat",
            ContainerOp::Stop => "Durdur",
            ContainerOp::Restart => "Yeniden başlat",
            ContainerOp::Pause => "Duraklat",
            ContainerOp::Unpause => "Devam ettir",
            ContainerOp::Remove => "Sil",
        }
    }
}

/// Encode a system-scope unit action as helper arguments: `unit <op> <name>`.
pub fn helper_args(op: UnitOp, name: &str) -> Option<Vec<String>> {
    valid_unit_name(name).then(|| vec!["unit".into(), op.keyword().into(), name.into()])
}

/// Decode helper arguments back into a validated system-scope unit action.
pub fn parse_helper_args(args: &[String]) -> Result<(UnitOp, String), String> {
    match args {
        [cmd, op, name] if cmd == "unit" => {
            let op = UnitOp::parse(op).ok_or_else(|| format!("bilinmeyen işlem: {op}"))?;
            if !valid_unit_name(name) {
                return Err(format!("geçersiz birim adı: {name}"));
            }
            Ok((op, name.clone()))
        }
        _ => Err("kullanım: unit <start|stop|restart|enable|disable> <ad>".into()),
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
