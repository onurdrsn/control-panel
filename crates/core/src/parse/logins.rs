/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/logins.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Parsing of `last --time-format iso -w` output and loginctl      */
/*            property blocks.                                                */
/*                                                                            */
/* ************************************************************************** */

//! Parsing of `last --time-format iso -w` output and loginctl property blocks.

use crate::model::{Login, Session};
use regex::Regex;
use std::sync::LazyLock;

static LAST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\S+)\s+(.*?)\s*(\d{4}-\d\d-\d\dT[\d:]+)[+-]\d{2}:?\d{2}\s+-\s+(.*?)\s*$").unwrap()
});

/// Parse login history lines; host is detected as the token containing `.` or `:`.
pub fn parse_last(text: &str) -> Vec<Login> {
    text.lines().filter_map(line).collect()
}

fn line(l: &str) -> Option<Login> {
    let c = LAST.captures(l)?;
    let user = c[1].to_string();
    let reboot = user == "reboot";
    let mid: Vec<&str> = c[2].split_whitespace().collect();
    let is_host = |t: &str| t.contains('.') || t.contains(':');
    let host = mid.iter().copied().filter(|t| is_host(t)).collect::<Vec<_>>().join(" ");
    let tty = mid.iter().copied().filter(|t| !is_host(t)).collect::<Vec<_>>().join(" ");
    Some(Login {
        sid: String::new(),
        user,
        tty: if reboot { String::new() } else { tty },
        host: if reboot || host == "0.0.0.0" { String::new() } else { host },
        start: c[3].replace('T', " "),
        end: c[4].to_string(),
        reboot,
    })
}

/// Build a session from `loginctl show-session` key=value output.
pub fn session(text: &str) -> Session {
    let kv = super::key_values(text);
    let g = |k: &str| super::kv_get(&kv, k).to_string();
    Session {
        id: g("Id"),
        user: g("Name"),
        uid: g("User").parse().unwrap_or(0),
        seat: g("Seat"),
        tty: g("TTY"),
        class: g("Class"),
        kind: g("Type"),
        remote: g("Remote") == "yes",
        remote_host: g("RemoteHost"),
        state: g("State"),
        since: g("Timestamp"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_remote_and_reboot_lines() {
        let t = "alice    tty2         2026-12-27T14:08:00+03:00 - still logged in\n\
bob      pts/1        203.0.113.4  2026-12-27T10:00:00+0300 - 2026-12-27T11:00:00+0300  (01:00)\n\
reboot   system boot  7.3.10-1-default 2026-12-27T14:07:14+03:00 - still running\n\nwtmp begins x\n";
        let v = parse_last(t);
        assert_eq!(v.len(), 3);
        assert_eq!((v[0].tty.as_str(), v[0].host.as_str()), ("tty2", ""));
        assert_eq!(v[1].host, "203.0.113.4");
        assert_eq!(v[1].start, "2026-12-27 10:00:00");
        assert!(v[2].reboot && v[2].host.is_empty());
    }

    #[test]
    fn loginctl_block() {
        let s = session("Id=2\nName=alice\nUser=1000\nRemote=yes\nRemoteHost=10.0.0.5\nType=wayland\n");
        assert_eq!((s.id.as_str(), s.uid, s.remote), ("2", 1000, true));
        assert_eq!(s.remote_host, "10.0.0.5");
    }
}
