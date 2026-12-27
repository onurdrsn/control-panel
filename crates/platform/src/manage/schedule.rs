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

use crate::exec::{TIMEOUT, command, output_input, run_user};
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

/// Add, replace or delete one line of the current user's crontab (`crontab -l` / `crontab -`).
pub fn save_cron(old: Option<&CronEntry>, new: Option<&CronEntry>) -> Result<String, String> {
    if cfg!(windows) {
        return Err("Windows'ta crontab yoktur; Görev Zamanlayıcı kullanılır.".into());
    }
    if let Some(n) = new {
        let p = cp_core::edit::cron::problems(n, false);
        if !p.is_empty() {
            return Err(p.join("\n"));
        }
    }
    let cur = run_user("crontab", &["-l"]);
    let text = if cur.ok { cur.stdout } else { String::new() };
    let next = cp_core::edit::cron::save(&text, old, new, false)?;
    let o = output_input(command("crontab", &["-"], false), Some(&next), TIMEOUT);
    if !o.ok {
        return Err(format!("crontab yazılamadı: {}", o.stderr.trim()));
    }
    Ok(match (old, new) {
        (_, None) => "Zamanlanmış görev silindi".into(),
        (None, Some(_)) => "Zamanlanmış görev eklendi".into(),
        (Some(_), Some(_)) => "Zamanlanmış görev güncellendi".into(),
    })
}
