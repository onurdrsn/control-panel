/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/activity.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Who-did-what sources on Linux: journal auth/sudo, `last`,       */
/*            loginctl, package logs, etckeeper, AIDE.                        */
/*                                                                            */
/* ************************************************************************** */

//! Who-did-what sources on Linux: journal auth/sudo, `last`, loginctl, package logs, etckeeper, AIDE.

use super::journal;
use crate::exec::run;
use crate::fsx;
use cp_core::model::{AuthFail, EtcHistory, Integrity, IntegrityState, Login, Pkg, Session, SudoCmd};
use cp_core::parse::{authlog, history, logins, packages};
use cp_core::text::fmt_epoch;
use std::path::Path;

pub fn auth_failures(since: &str) -> Vec<AuthFail> {
    journal::entries(since, &["-g", authlog::FAIL_PATTERN])
        .iter()
        .map(|e| {
            let msg = journal::message(e);
            let mut svc = journal::field(e, "SYSLOG_IDENTIFIER");
            if svc.is_empty() {
                svc = journal::field(e, "_COMM");
            }
            let (user, rhost, tty) = authlog::failure_fields(&svc, &msg);
            let epoch = journal::epoch(e);
            AuthFail { time: fmt_epoch(epoch), epoch, service: svc, user, rhost, tty, message: msg }
        })
        .collect()
}

pub fn sudo_cmds(since: &str) -> Vec<SudoCmd> {
    journal::entries(since, &["_COMM=sudo"])
        .iter()
        .filter_map(|e| {
            let mut c = authlog::sudo_command(&journal::message(e))?;
            c.epoch = journal::epoch(e);
            c.time = fmt_epoch(c.epoch);
            Some(c)
        })
        .collect()
}

/// Login history. `-i` is deliberately not used: it does reverse DNS and can hang for a minute.
pub fn logins(since: &str) -> Vec<Login> {
    logins::parse_last(&run("last", &["-s", since, "--time-format", "iso", "-w"]))
}

pub fn sessions() -> Vec<Session> {
    let props =
        ["Id", "Name", "User", "Seat", "TTY", "Class", "Type", "Remote", "RemoteHost", "State", "Timestamp"];
    run("loginctl", &["list-sessions", "--no-legend"])
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .map(|id| {
            let mut args = vec!["show-session", id];
            props.iter().for_each(|p| args.extend(["-p", p]));
            logins::session(&run("loginctl", &args))
        })
        .collect()
}

/// zypper, apt or pacman history — whichever exists.
pub fn packages(since: &str) -> Vec<Pkg> {
    let mut v = packages::zypper(&fsx::read_lossy("/var/log/zypp/history"), since);
    v.extend(packages::apt(&fsx::read_lossy("/var/log/apt/history.log"), since));
    v.extend(packages::pacman(&fsx::read_lossy("/var/log/pacman.log"), since));
    v
}

pub fn etc_history(since: &str) -> EtcHistory {
    if !Path::new("/etc/.git").is_dir() {
        return EtcHistory::default();
    }
    let since_arg = format!("--since={since}");
    let log = run(
        "git",
        &[
            "-C",
            "/etc",
            "log",
            &since_arg,
            "--format=@@%ad|%s",
            "--date=format:%Y-%m-%d %H:%M:%S",
            "--name-status",
            "-n",
            "100",
        ],
    );
    let status = run("git", &["-C", "/etc", "status", "--porcelain"]);
    EtcHistory { available: true, commits: history::git_log(&log), uncommitted: history::git_status(&status) }
}

const AIDE_LOGS: &[&str] = &["/var/log/aide/son-kontrol.log", "/var/log/aide/aide.log", "/var/log/aide.log"];

pub fn aide() -> Integrity {
    match AIDE_LOGS.iter().find(|p| Path::new(p).is_file()) {
        Some(p) => history::aide(&fsx::read_lossy(p), fmt_epoch(fsx::mtime(p))),
        None => Integrity { state: IntegrityState::Missing, ..Default::default() },
    }
}
