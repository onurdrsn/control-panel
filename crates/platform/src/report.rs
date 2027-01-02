/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/report.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Collector entry point: dispatches to the OS collector and fills */
/*            the report metadata.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Collector entry point: dispatches to the OS collector and fills the report metadata.

use cp_core::model::{Feature, Meta, Platform, Report};
use cp_core::text::{fmt_epoch, parse_local};
use std::time::Instant;

/// Hard cap of list sizes shipped to the GUI (newest entries are kept).
pub const LIMIT: usize = 3000;

/// Collect a full report for everything since `since` (`YYYY-MM-DD HH:MM:SS`, local time).
pub fn collect(since: &str) -> Result<Report, String> {
    let since_epoch =
        parse_local(since).ok_or_else(|| format!("geçersiz tarih: '{since}' (YYYY-MM-DD HH:MM:SS)"))?;
    let t0 = Instant::now();
    let mut r = os_collect(since, since_epoch);
    fill_meta(&mut r.meta, since, since_epoch);
    r.meta.collect_ms = t0.elapsed().as_millis() as u64;
    Ok(r)
}

#[cfg(target_os = "linux")]
fn os_collect(since: &str, since_epoch: i64) -> Report {
    crate::linux::collect(since, since_epoch)
}

#[cfg(target_os = "macos")]
fn os_collect(since: &str, since_epoch: i64) -> Report {
    crate::macos::collect(since, since_epoch)
}

#[cfg(windows)]
fn os_collect(since: &str, since_epoch: i64) -> Report {
    crate::windows::collect(since, since_epoch)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn os_collect(_: &str, _: i64) -> Report {
    let mut r = Report::default();
    r.meta.unavailable = ALL_FEATURES.to_vec();
    r
}

/// Every optional section (used to mark unsupported platforms).
pub const ALL_FEATURES: &[Feature] = &[
    Feature::Audit,
    Feature::Sudo,
    Feature::Terminal,
    Feature::Changes,
    Feature::Packages,
    Feature::Integrity,
    Feature::AccessControl,
    Feature::Firewall,
    Feature::Ssh,
    Feature::Kernel,
    Feature::Cron,
    Feature::Timers,
    Feature::Logins,
    Feature::AuthFailures,
    Feature::EtcHistory,
];

fn fill_meta(m: &mut Meta, since: &str, since_epoch: i64) {
    use sysinfo::System;
    let now = chrono::Local::now();
    m.platform = Platform::current();
    m.host = System::host_name().unwrap_or_default();
    m.os = System::long_os_version().unwrap_or_else(|_| m.platform.label().into());
    m.kernel = System::kernel_version().unwrap_or_default();
    m.uptime_s = System::uptime().unwrap_or(0);
    m.since = since.into();
    m.since_epoch = since_epoch;
    m.generated = fmt_epoch(now.timestamp());
    m.generated_epoch = now.timestamp();
}

/// Keep only the newest `LIMIT` items of a chronologically sorted list.
pub fn keep_newest<T>(v: &mut Vec<T>) {
    if v.len() > LIMIT {
        v.drain(..v.len() - LIMIT);
    }
}
