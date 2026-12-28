/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/mod.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Administrator actions executed inside the privileged helper     */
/*            (already validated by `Priv::check`).                           */
/*                                                                            */
/* ************************************************************************** */

//! Administrator actions executed inside the privileged helper (already validated by `Priv::check`).
//!
//! Every function returns a short Turkish success message or an error that the GUI shows as a toast.

pub mod install;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use crate::exec::{Output, command, output_input};
use cp_core::action::Priv;
use std::time::Duration;

/// Execution context of one request.
pub struct Ctx {
    /// Content of the `--input` file, if any.
    pub input: Option<String>,
    /// Login name of the user who asked (never locked out or deleted by mistake).
    pub caller: String,
}

impl Ctx {
    pub fn input(&self) -> Result<&str, String> {
        self.input.as_deref().ok_or_else(|| "Bu işlem içerik bekliyor (--input)".to_string())
    }
}

/// Run one validated request.
pub fn run(p: &Priv, ctx: &Ctx) -> Result<String, String> {
    p.check()?;
    match p {
        Priv::Unit { op, name } => crate::manage::units::root_action(*op, name),
        Priv::Install { tool, manager } => install::run(tool, *manager),
        _ => imp::run(p, ctx),
    }
}

#[cfg(target_os = "linux")]
use linux as imp;
#[cfg(target_os = "macos")]
use macos as imp;
#[cfg(windows)]
use windows as imp;

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod imp {
    pub fn run(_: &cp_core::action::Priv, _: &super::Ctx) -> Result<String, String> {
        Err(super::UNSUPPORTED.into())
    }
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
pub(crate) const UNSUPPORTED: &str = "Bu işlem bu işletim sisteminde desteklenmiyor.";

/// Run a system command with a clean environment; Ok(stdout) or Err(stderr).
#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn sh(cmd: &str, args: &[&str]) -> Result<String, String> {
    sh_in(cmd, args, None, Duration::from_secs(60))
}

#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn sh_in(cmd: &str, args: &[&str], input: Option<&str>, t: Duration) -> Result<String, String> {
    let o: Output = output_input(command(cmd, args, true), input, t);
    if o.ok {
        Ok(o.stdout)
    } else {
        let msg = if o.stderr.trim().is_empty() { o.stdout } else { o.stderr };
        Err(format!("{cmd}: {}", msg.trim()))
    }
}
