/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/launchd.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: macOS launchd helpers: tiny plist reader, `launchctl list`,     */
/*            `print-disabled`, `lsof` and BSD `last`.                        */
/*                                                                            */
/* ************************************************************************** */

//! macOS launchd helpers: tiny plist reader, `launchctl list`, `print-disabled`, `lsof` and BSD `last`.

use crate::model::{Login, Port};
use crate::parse::net::listens_externally;

/// `<string>` value following `<key>name</key>` in an XML plist.
pub fn plist_string(xml: &str, key: &str) -> String {
    let tag = format!("<key>{key}</key>");
    xml.split_once(&tag)
        .and_then(|(_, rest)| rest.split_once("<string>"))
        .and_then(|(_, rest)| rest.split_once("</string>"))
        .map(|(v, _)| v.trim().to_string())
        .unwrap_or_default()
}

/// All `<string>` items of the `ProgramArguments` array joined by spaces.
pub fn plist_program(xml: &str) -> String {
    let Some((_, rest)) = xml.split_once("<key>ProgramArguments</key>") else {
        return plist_string(xml, "Program");
    };
    let arr = rest.split_once("</array>").map(|(a, _)| a).unwrap_or(rest);
    arr.split("<string>")
        .skip(1)
        .filter_map(|s| s.split_once("</string>").map(|(v, _)| v))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `launchctl list` → (label, pid or "-", last exit status).
pub fn list(text: &str) -> Vec<(String, String, String)> {
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (p.len() == 3).then(|| (p[2].to_string(), p[0].to_string(), p[1].to_string()))
        })
        .collect()
}

/// `launchctl print-disabled <domain>` → labels marked disabled.
pub fn disabled(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let (label, state) = l.trim().split_once("=>")?;
            let st = state.trim();
            (st == "disabled" || st == "true").then(|| label.trim().trim_matches('"').to_string())
        })
        .collect()
}

/// `lsof -nP -iTCP -sTCP:LISTEN` → listening ports.
pub fn lsof_listen(text: &str) -> Vec<Port> {
    let mut res: Vec<Port> = Vec::new();
    for l in text.lines().skip(1) {
        let p: Vec<&str> = l.split_whitespace().collect();
        let Some(name) = p.iter().rev().find(|t| t.contains(':')) else { continue };
        let Some((addr, port)) = name.rsplit_once(':') else { continue };
        let addr = if addr == "*" { "0.0.0.0" } else { addr.trim_matches(['[', ']']) };
        let port: u16 = port.parse().unwrap_or(0);
        if res.iter().any(|x| x.port == port && x.addr == addr) {
            continue;
        }
        let x = Port {
            proto: "tcp".into(),
            public: listens_externally(addr),
            addr: addr.into(),
            port,
            process: p[0].into(),
            pid: p.get(1).unwrap_or(&"").to_string(),
        };
        res.push(x);
    }
    res.sort_by_key(|p| (!p.public, p.port));
    res
}

/// BSD `last` lines: `user tty [host] Day Mon DD HH:MM [- HH:MM (dur)| still logged in]`.
pub fn last_bsd(text: &str, year: i32) -> Vec<Login> {
    const MON: [&str; 12] =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    text.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            let mi = p.iter().position(|t| MON.contains(t))?;
            let (mon, day, hm) = (MON.iter().position(|m| *m == p[mi])? + 1, p.get(mi + 1)?, p.get(mi + 2)?);
            let user = p.first()?.to_string();
            let reboot = user == "reboot" || user == "shutdown";
            let host = if mi >= 4 { p[2].to_string() } else { String::new() };
            Some(Login {
                sid: String::new(),
                tty: if reboot { String::new() } else { p.get(1).unwrap_or(&"").to_string() },
                start: format!("{year}-{mon:02}-{:0>2} {hm}:00", day),
                end: p
                    .get(mi + 3..)
                    .map(|r| r.join(" ").trim_start_matches("- ").to_string())
                    .unwrap_or_default(),
                host: if reboot { String::new() } else { host },
                user,
                reboot,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "launchd_tests.rs"]
mod tests;
