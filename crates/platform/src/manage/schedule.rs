/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/manage/schedule.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Per-user schedules the GUI reads without privileges: `crontab   */
/*            -l` and user timers.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Per-user schedules the GUI reads without privileges: `crontab -l` and user timers.

use crate::exec::run_user;
use cp_core::model::{CronEntry, Timer};
use cp_core::parse::{cron, systemd};

/// Current user's crontab entries.
pub fn user_cron() -> Vec<CronEntry> {
    let o = run_user("crontab", &["-l"]);
    if !o.ok {
        return Vec::new();
    }
    cron::parse("crontab -l", &o.stdout, false, &crate::paths::user_name())
}

/// systemd user timers (Linux only; empty elsewhere).
pub fn user_timers() -> Vec<Timer> {
    if !cfg!(target_os = "linux") {
        return Vec::new();
    }
    systemd::timers(&run_user("systemctl", &["--user", "list-timers", "--all", "-o", "json"]).stdout, true)
}
