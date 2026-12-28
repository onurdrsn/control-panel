/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/live/tcp.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Per-OS TCP socket source for the live sampler.                  */
/*                                                                            */
/* ************************************************************************** */

//! Per-OS TCP socket source for the live sampler.

use cp_core::parse::net::TcpEntry;
use std::collections::HashMap;

#[cfg(target_os = "linux")]
pub fn entries() -> Vec<TcpEntry> {
    use crate::fsx::read;
    let mut v = cp_core::parse::net::proc_tcp(&read("/proc/net/tcp"), false);
    v.extend(cp_core::parse::net::proc_tcp(&read("/proc/net/tcp6"), true));
    v
}

#[cfg(target_os = "macos")]
pub fn entries() -> Vec<TcpEntry> {
    cp_core::parse::net::netstat(&crate::exec::run_user("netstat", &["-an", "-p", "tcp"]).stdout, true)
}

#[cfg(windows)]
pub fn entries() -> Vec<TcpEntry> {
    cp_core::parse::net::netstat(&crate::exec::run_user("netstat", &["-ano", "-p", "TCP"]).stdout, false)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn entries() -> Vec<TcpEntry> {
    Vec::new()
}

/// Kernel TCP counters (Linux procfs only).
pub fn counters() -> HashMap<String, u64> {
    if cfg!(target_os = "linux") {
        let r = |p: &str| crate::fsx::read(p);
        cp_core::parse::net::counters(&[&r("/proc/net/netstat"), &r("/proc/net/snmp")])
    } else {
        HashMap::new()
    }
}
