/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/macos/activity.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: macOS activity: `last`, unified-log sudo and authentication     */
/*            failures, installer history.                                    */
/*                                                                            */
/* ************************************************************************** */

//! macOS activity: `last`, unified-log sudo and authentication failures, installer history.

use crate::exec::run;
use cp_core::model::{AuthFail, Login, Pkg, SudoCmd};
use cp_core::parse::{authlog, launchd};
use cp_core::text::{fmt_epoch, parse_local};

fn year() -> i32 {
    chrono::Datelike::year(&chrono::Local::now())
}

pub fn logins(since: &str) -> Vec<Login> {
    let all = launchd::last_bsd(&run("last", &[]), year());
    all.into_iter().filter(|l| l.start.as_str() >= since).collect()
}

/// `log show` in syslog style: `YYYY-MM-DD HH:MM:SS.ffffff+zzzz host process[pid]: message`.
fn log_show(since: &str, predicate: &str) -> Vec<(i64, String, String)> {
    run("log", &["show", "--style", "syslog", "--start", since, "--predicate", predicate])
        .lines()
        .filter_map(|l| {
            let ts = parse_local(l.get(..19)?)?;
            let rest = l.get(19..)?.split_once(' ')?.1;
            let (proc_part, msg) = rest.split_once(": ")?;
            let process = proc_part.split_whitespace().last()?.split('[').next()?.to_string();
            Some((ts, process, msg.to_string()))
        })
        .collect()
}

pub fn sudo(since: &str) -> Vec<SudoCmd> {
    log_show(since, "process == \"sudo\"")
        .into_iter()
        .filter_map(|(t, _, m)| {
            let mut c = authlog::sudo_command(&m)?;
            (c.epoch, c.time) = (t, fmt_epoch(t));
            Some(c)
        })
        .collect()
}

pub fn auth_failures(since: &str) -> Vec<AuthFail> {
    let re = regex::Regex::new(authlog::FAIL_PATTERN).ok();
    let pred = "process == \"sshd\" OR process == \"sudo\" OR process == \"su\" OR process == \"loginwindow\" \
        OR process == \"authd\"";
    log_show(since, pred)
        .into_iter()
        .filter(|(_, _, m)| re.as_ref().is_some_and(|r| r.is_match(m)))
        .map(|(epoch, service, message)| {
            let (user, rhost, tty) = authlog::failure_fields(&service, &message);
            AuthFail { time: fmt_epoch(epoch), epoch, service, user, rhost, tty, message }
        })
        .collect()
}

/// `softwareupdate --history` rows: `Name  Version  MM/DD/YYYY, HH:MM:SS`.
pub fn packages(since: &str) -> Vec<Pkg> {
    run("softwareupdate", &["--history", "--all"])
        .lines()
        .skip(2)
        .filter_map(|l| {
            let cols: Vec<&str> = l.split("  ").map(str::trim).filter(|s| !s.is_empty()).collect();
            let (name, version, date) = (cols.first()?, cols.get(1)?, cols.get(2)?);
            let dt = chrono::NaiveDateTime::parse_from_str(date, "%m/%d/%Y, %H:%M:%S").ok()?;
            let time = dt.format("%Y-%m-%d %H:%M:%S").to_string();
            Some(Pkg {
                time,
                action: "install".into(),
                name: name.to_string(),
                version: version.to_string(),
                user: String::new(),
            })
        })
        .filter(|p| p.time.as_str() >= since)
        .collect()
}
