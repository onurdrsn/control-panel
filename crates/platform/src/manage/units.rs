/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/manage/units.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Service-manager units: listing and                              */
/*            start/stop/restart/enable/disable.                              */
/*                                                                            */
/* ************************************************************************** */

//! Service-manager units: listing and start/stop/restart/enable/disable.
//!
//! User-scope units are changed directly; system-scope changes go through the
//! elevated helper, which re-validates the request before touching anything.

use cp_core::action::{Priv, UnitOp, valid_unit_name};
use cp_core::model::{Scope, Unit, UnitDetail};

/// Units of the given scope known to the service manager.
pub fn list(scope: Scope) -> Result<Vec<Unit>, String> {
    imp::list(scope)
}

/// Everything the detail window shows about one unit.
pub fn detail(scope: Scope, name: &str) -> Result<UnitDetail, String> {
    if !valid_unit_name(name) {
        return Err(format!("geçersiz birim adı: {name}"));
    }
    imp::detail(scope, name)
}

/// Whether the platform has a separate per-user service manager.
pub fn has_user_scope() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos"))
}

/// Apply `op` to a unit. Returns a human readable success message.
pub fn act(scope: Scope, op: UnitOp, name: &str) -> Result<String, String> {
    if !valid_unit_name(name) {
        return Err(format!("geçersiz birim adı: {name}"));
    }
    match scope {
        Scope::User => imp::user_action(op, name),
        Scope::System => super::admin::run(&Priv::Unit { op, name: name.to_string() }, None),
    }
}

/// Executed inside the privileged helper (already validated by the caller).
pub fn root_action(op: UnitOp, name: &str) -> Result<String, String> {
    if !valid_unit_name(name) {
        return Err(format!("geçersiz birim adı: {name}"));
    }
    imp::root_action(op, name)
}

#[cfg(target_os = "linux")]
use crate::linux::units as imp;
#[cfg(target_os = "macos")]
use crate::macos::units as imp;
#[cfg(windows)]
use crate::windows::units as imp;

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod imp {
    use super::*;
    pub fn list(_: Scope) -> Result<Vec<Unit>, String> {
        Err("Bu platformda servis yönetimi desteklenmiyor".into())
    }
    pub fn user_action(_: UnitOp, _: &str) -> Result<String, String> {
        Err("desteklenmiyor".into())
    }
    pub fn root_action(_: UnitOp, _: &str) -> Result<String, String> {
        Err("desteklenmiyor".into())
    }
    pub fn detail(_: Scope, _: &str) -> Result<UnitDetail, String> {
        Err("desteklenmiyor".into())
    }
}
