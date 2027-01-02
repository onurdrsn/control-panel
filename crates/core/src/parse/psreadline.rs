/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/psreadline.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: PowerShell command history: the PSReadLine file and             */
/*            script-block events. Every command is                           */
/*                                                                            */
/* ************************************************************************** */

//! PowerShell command history: the PSReadLine file and script-block events. Every command is
//! masked here, before it reaches the report.

use super::mask::mask;
use crate::model::TermCmd;
use crate::text::fmt_epoch;
use std::collections::BTreeMap;

/// Shown in the terminal column, so the two sources can be told apart.
pub const HISTORY: &str = "PSReadLine";
pub const EVENT: &str = "PowerShell 4104";

fn command(user: &str, source: &str, text: &str) -> TermCmd {
    TermCmd {
        auid: user.into(),
        tty: source.into(),
        command: mask(text.trim()),
        success: true,
        ..Default::default()
    }
}

/// Commands of a `*_history.txt`, oldest first. The file has no times, so none are given; a line
/// that ends with a backtick continues on the next one.
pub fn history(text: &str, user: &str) -> Vec<TermCmd> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for l in text.trim_start_matches('\u{feff}').lines() {
        match l.strip_suffix('`') {
            Some(part) => cur += &format!("{part}\n"),
            None => {
                cur += l;
                if !cur.trim().is_empty() {
                    out.push(command(user, HISTORY, &cur));
                }
                cur.clear();
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(command(user, HISTORY, &cur));
    }
    out
}

/// One 4104 event; a long script is split over several of them.
#[derive(Clone, Debug, Default)]
pub struct Block {
    pub epoch: i64,
    pub id: String,
    pub part: u32,
    pub text: String,
    pub path: String,
}

/// Script blocks with their times, oldest first. The parts are joined before masking, because a
/// secret may be cut in two. `own` recognises the scripts of this app.
pub fn events(blocks: Vec<Block>, user: &str, own: impl Fn(&str) -> bool) -> Vec<TermCmd> {
    let mut by_id: BTreeMap<String, Vec<Block>> = BTreeMap::new();
    for b in blocks {
        by_id.entry(b.id.clone()).or_default().push(b);
    }
    let mut out: Vec<TermCmd> = by_id
        .into_values()
        .filter_map(|mut parts| {
            parts.sort_by_key(|b| b.part);
            let text: String = parts.iter().map(|b| b.text.as_str()).collect();
            // PowerShell logs its own prompt function after every command.
            if text.trim().is_empty() || text.trim() == "prompt" || own(&text) {
                return None;
            }
            let (epoch, exe) = (parts[0].epoch, parts[0].path.clone());
            Some(TermCmd { epoch, time: fmt_epoch(epoch), exe, ..command(user, EVENT, &text) })
        })
        .collect();
    out.sort_by_key(|c| c.epoch);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_keeps_order_and_has_no_times() {
        let t = "\u{feff}cd C:\\x\r\nGet-Item `\r\n  a.txt\r\n\r\n$token = 'abc'\r\n";
        let h = history(t, "ayse");
        let cmds: Vec<&str> = h.iter().map(|c| c.command.as_str()).collect();
        assert_eq!(cmds, ["cd C:\\x", "Get-Item \n  a.txt", "$token = ••••"]);
        assert!(h.iter().all(|c| c.epoch == 0 && c.time.is_empty() && c.auid == "ayse"));
        assert!(history("", "ayse").is_empty());
    }

    #[test]
    fn script_blocks_are_joined_then_masked() {
        let b = |id: &str, part, epoch, text: &str| Block {
            id: id.into(),
            part,
            epoch,
            text: text.into(),
            path: String::new(),
        };
        let v = vec![
            b("2", 2, 50, "ret' ; dir"),
            b("2", 1, 50, "$password = 'sec"),
            b("1", 1, 90, "whoami"),
            b("3", 1, 95, "prompt"),
            b("4", 1, 96, "#own Get-Service"),
        ];
        let e = events(v, "ayse", |t| t.starts_with("#own"));
        let got: Vec<(i64, &str)> = e.iter().map(|c| (c.epoch, c.command.as_str())).collect();
        assert_eq!(got, [(50, "$password = •••• ; dir"), (90, "whoami")]);
        assert!(!e[0].time.is_empty());
    }
}
