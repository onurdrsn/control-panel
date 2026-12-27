/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/authlog.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Parsing of authentication-failure log messages and sudo journal */
/*            entries.                                                        */
/*                                                                            */
/* ************************************************************************** */

//! Parsing of authentication-failure log messages and sudo journal entries.

use crate::model::SudoCmd;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// journalctl -g pattern selecting failed authentications.
pub const FAIL_PATTERN: &str = "authentication failure|incorrect password attempt|Failed password|FAILED LOGIN|\
FAILED SU|Invalid user|password check failed|maximum authentication attempts|\
Connection closed by authenticating user|Disconnected from invalid user";

static RHOST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"rhost=(\S+)").unwrap());
static FROM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"from (\S+) port").unwrap());
static USER_EQ: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\buser=(\S+)").unwrap());
static FOR_USER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"for (?:invalid user )?(\S+) from").unwrap());
static INVALID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Invalid user (\S+) from (\S+)").unwrap());
static SUDO_FIELDS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(TTY|PWD|USER|COMMAND)=(.*?)(?: ; |$)").unwrap());

/// Extracted (user, remote host, tty) of a failure message.
pub fn failure_fields(service: &str, msg: &str) -> (String, String, String) {
    let cap = |r: &Regex| r.captures(msg).map(|c| c[1].to_string()).unwrap_or_default();
    let (mut user, mut rhost) = (cap(&USER_EQ), cap(&RHOST));
    if let Some(c) = INVALID.captures(msg) {
        (user, rhost) = (c[1].to_string(), c[2].to_string());
    }
    if user.is_empty() {
        user = cap(&FOR_USER);
    }
    if rhost.is_empty() {
        rhost = cap(&FROM);
    }
    if user.is_empty() && service == "sudo" {
        user = msg.split(':').next().unwrap_or("").trim().to_string();
    }
    let tty = msg.split("tty=").nth(1).and_then(|s| s.split_whitespace().next()).unwrap_or("").to_string();
    (user, rhost, tty)
}

/// Parse `alice : TTY=pts/0 ; PWD=/x ; USER=root ; COMMAND=/usr/bin/ls` (None if not a command).
pub fn sudo_command(msg: &str) -> Option<SudoCmd> {
    if !msg.contains("COMMAND=") {
        return None;
    }
    let (user, rest) = msg.split_once(" : ").unwrap_or(("", msg));
    let f: HashMap<&str, String> =
        SUDO_FIELDS.captures_iter(rest).map(|c| (c.get(1).unwrap().as_str(), c[2].to_string())).collect();
    let pre = rest.split("TTY=").next().unwrap_or("").split("PWD=").next().unwrap_or("");
    let pre = pre.trim().trim_end_matches(';').trim();
    let denied = ["not in sudoers", "incorrect password", "not allowed", "a password is required"]
        .iter()
        .any(|p| pre.contains(p));
    let g = |k: &str| f.get(k).cloned().unwrap_or_default();
    Some(SudoCmd {
        user: user.trim().to_string(),
        tty: g("TTY"),
        cwd: g("PWD"),
        run_as: g("USER"),
        command: g("COMMAND").replace("#012", "\n"),
        denied,
        reason: if denied { pre.to_string() } else { String::new() },
        ..Default::default()
    })
}

/// True for hosts that are not local (empty, loopback or a tty path count as local).
pub fn is_remote(h: &str) -> bool {
    !(h.is_empty()
        || h == "?"
        || h.starts_with("127.")
        || h == "::1"
        || h == "localhost"
        || h.starts_with("/dev"))
}

#[cfg(test)]
#[path = "authlog_tests.rs"]
mod tests;
