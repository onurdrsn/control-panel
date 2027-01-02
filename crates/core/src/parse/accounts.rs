/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/accounts.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: `/etc/passwd`, `/etc/shadow` and `/etc/group` parsing into      */
/*            login-capable accounts.                                         */
/*                                                                            */
/* ************************************************************************** */

//! `/etc/passwd`, `/etc/shadow` and `/etc/group` parsing into login-capable accounts.

use crate::model::{Account, PasswordState};
use crate::text::fmt_epoch;
use std::collections::HashMap;

/// Groups that effectively grant administrator (root-equivalent) rights.
pub const ADMIN_GROUPS: &[&str] = &["wheel", "sudo", "admin", "docker", "libvirt", "root", "disk", "shadow"];

struct Groups {
    members: HashMap<String, Vec<String>>,
    names: HashMap<String, String>,
}

fn groups(text: &str) -> Groups {
    let mut g = Groups { members: HashMap::new(), names: HashMap::new() };
    for p in text.lines().map(|l| l.split(':').collect::<Vec<_>>()).filter(|p| p.len() >= 4) {
        g.names.insert(p[2].into(), p[0].into());
        for m in p[3].split(',').filter(|s| !s.is_empty()) {
            g.members.entry(m.into()).or_default().push(p[0].into());
        }
    }
    g
}

fn password_state(hash: Option<&str>) -> PasswordState {
    match hash {
        None => PasswordState::Unknown,
        Some("") => PasswordState::Empty,
        Some(h) if h.starts_with('!') || h.starts_with('*') => PasswordState::Locked,
        Some(_) => PasswordState::Set,
    }
}

/// Human accounts (uid 0, 1000–59999, or any login-capable account with a password).
/// Returns the accounts and the names of non-root administrators.
pub fn parse(passwd: &str, shadow: &str, group: &str) -> (Vec<Account>, Vec<String>) {
    let shadow: HashMap<&str, (&str, &str)> = shadow
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split(':').collect();
            (p.len() > 2).then(|| (p[0], (p[1], p[2])))
        })
        .collect();
    let g = groups(group);
    let (mut res, mut admins) = (Vec::new(), Vec::new());
    for p in passwd.lines().map(|l| l.split(':').collect::<Vec<_>>()).filter(|p| p.len() >= 7) {
        let a = account(&p, shadow.get(p[0]).copied(), &g);
        if a.admin && a.uid >= 1000 {
            admins.push(a.name.clone());
        }
        let human = a.uid == 0 || (1000..60000).contains(&a.uid);
        if human || (a.can_login && a.password == PasswordState::Set) {
            res.push(a);
        }
    }
    (res, admins)
}

fn account(p: &[&str], sh: Option<(&str, &str)>, g: &Groups) -> Account {
    let uid: u32 = p[2].parse().unwrap_or(u32::MAX);
    let shell = p[6].to_string();
    let can_login = !["nologin", "false", "sync", "shutdown", "halt"].iter().any(|s| shell.ends_with(s))
        && !shell.is_empty();
    let mut groups = g.members.get(p[0]).cloned().unwrap_or_default();
    if let Some(primary) = g.names.get(p[3]).filter(|n| !groups.contains(n)) {
        groups.insert(0, primary.clone());
    }
    let last_change = sh
        .and_then(|(_, d)| d.parse::<i64>().ok())
        .filter(|d| *d > 0)
        .map(|d| fmt_epoch(d * 86400).chars().take(10).collect())
        .unwrap_or_default();
    Account {
        sid: String::new(),
        name: p[0].into(),
        uid,
        admin: groups.iter().any(|x| ADMIN_GROUPS.contains(&x.as_str())),
        uid0: uid == 0 && p[0] != "root",
        password: password_state(sh.map(|s| s.0)),
        home: p[5].into(),
        shell,
        groups,
        last_change,
        can_login,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PW: &str = "root:x:0:0:root:/root:/bin/bash\nbin:x:1:1:bin:/bin:/usr/sbin/nologin\n\
alice:x:1000:1000::/home/alice:/usr/bin/zsh\ntoor:x:0:0::/root:/bin/sh\nsvc:x:500:500::/:/bin/sh\n";
    const SH: &str = "root:$6$x:19000::\nalice:$y$z:20000::\ntoor::0::\nsvc:!:0::\n";
    const GR: &str = "root:x:0:\nalice:x:1000:\nwheel:x:10:alice\ndocker:x:470:alice\n";

    #[test]
    fn humans_admins_and_dangerous_accounts() {
        let (acc, admins) = parse(PW, SH, GR);
        let names: Vec<&str> = acc.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["root", "alice", "toor"]);
        assert_eq!(admins, ["alice"]);
        let alice = &acc[1];
        assert_eq!(alice.groups, ["alice", "wheel", "docker"]);
        assert_eq!(alice.password, PasswordState::Set);
        let toor = &acc[2];
        assert!(toor.uid0);
        assert_eq!(toor.password, PasswordState::Empty);
    }
}
