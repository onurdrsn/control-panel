/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/lib.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Control Panel platform layer: per-OS collectors, management     */
/*            actions and live sampling.                                      */
/*                                                                            */
/* ************************************************************************** */

//! Control Panel platform layer: per-OS collectors, management actions and live sampling.
//!
//! Everything that touches the operating system lives here; parsing is
//! delegated to `cp-core` so it stays testable without the real OS.

pub mod admin;
pub mod docker;
pub mod elevate;
pub mod exec;
pub mod fetch;
pub mod fsx;
pub mod geo;
pub mod helper_setup;
pub mod live;
pub mod manage;
pub mod own;
pub mod paths;
pub mod report;
#[cfg(not(feature = "store"))]
pub mod update;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use report::collect;
