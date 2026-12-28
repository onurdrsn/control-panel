/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/history.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Integrity and configuration history: AIDE report and etckeeper  */
/*            (`git log`) output.                                             */
/*                                                                            */
/* ************************************************************************** */

//! Integrity and configuration history: AIDE report and etckeeper (`git log`) output.

use crate::model::{EtcCommit, EtcFile, Integrity, IntegrityState};
use regex::Regex;
use std::sync::LazyLock;

static COUNTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(Added|Removed|Changed) entries:\s+(\d+)").unwrap());
static FILES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^(?:changed|added|removed|[fdl][ +\-:.A-Za-z]*): (/\S+)").unwrap());

/// Parse an AIDE `--check` report.
pub fn aide(text: &str, time: String) -> Integrity {
    let mut a = Integrity { time, ..Default::default() };
    for c in COUNTS.captures_iter(text) {
        let n: u64 = c[2].parse().unwrap_or(0);
        match &c[1] {
            "Added" => a.added = n,
            "Removed" => a.removed = n,
            _ => a.changed = n,
        }
    }
    a.files = FILES.captures_iter(text).take(300).map(|c| c[1].to_string()).collect();
    a.entries = super::aide::entries(text, 2000);
    a.state = if text.contains("Looks okay") || text.contains("found NO differences") {
        IntegrityState::Clean
    } else if text.contains("found differences") || a.added + a.removed + a.changed > 0 {
        IntegrityState::Differences
    } else if text.contains("SIGINT") || text.contains("SIGTERM") {
        IntegrityState::Interrupted
    } else {
        IntegrityState::Unknown
    };
    a
}

/// Parse `git log --format=@@%ad|%s --name-status`.
pub fn git_log(text: &str) -> Vec<EtcCommit> {
    let mut commits = Vec::new();
    for chunk in text.split("@@").skip(1) {
        let mut lines = chunk.lines().filter(|l| !l.trim().is_empty());
        let Some(h) = lines.next() else { continue };
        let (time, subject) = h.split_once('|').unwrap_or((h, ""));
        let files = lines
            .map(|l| {
                let p: Vec<&str> = l.split('\t').collect();
                EtcFile {
                    status: p[0].chars().next().unwrap_or('?').to_string(),
                    path: p.last().unwrap_or(&"").to_string(),
                }
            })
            .collect();
        commits.push(EtcCommit { time: time.into(), subject: subject.into(), files });
    }
    commits
}

/// Parse `git status --porcelain`.
pub fn git_status(text: &str) -> Vec<EtcFile> {
    text.lines()
        .take(200)
        .map(|l| EtcFile {
            status: l.get(..2).unwrap_or("?").trim().into(),
            path: l.get(3..).unwrap_or("").into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aide_states() {
        assert_eq!(aide("AIDE found NO differences", String::new()).state, IntegrityState::Clean);
        let d = aide(
            "AIDE found differences\nAdded entries:  2\nChanged entries: 1\nf+++++++: /etc/x\n",
            String::new(),
        );
        assert_eq!((d.state, d.added, d.changed), (IntegrityState::Differences, 2, 1));
        assert_eq!(d.files, ["/etc/x"]);
        assert_eq!(aide("caught SIGINT", String::new()).state, IntegrityState::Interrupted);
    }

    #[test]
    fn etckeeper_log_and_status() {
        let log =
            "@@2026-12-27 10:00:00|daily autocommit\n\nM\tpasswd\nA\tsudoers.d/x\n@@2026-12-26 09:00:00|x\n";
        let c = git_log(log);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].files[1], EtcFile { status: "A".into(), path: "sudoers.d/x".into() });
        let s = git_status(" M hosts\n?? new.conf\n");
        assert_eq!((s[0].status.as_str(), s[1].path.as_str()), ("M", "new.conf"));
    }
}
