/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/packages.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Package-manager history parsers: zypper, apt and pacman.        */
/*                                                                            */
/* ************************************************************************** */

//! Package-manager history parsers: zypper, apt and pacman.

use crate::model::Pkg;

fn pkg(time: &str, action: &str, name: &str, version: &str, user: &str) -> Pkg {
    Pkg {
        time: time.into(),
        action: action.into(),
        name: name.into(),
        version: version.into(),
        user: user.into(),
    }
}

/// `/var/log/zypp/history` (pipe separated) — entries at or after `since`.
pub fn zypper(text: &str, since: &str) -> Vec<Pkg> {
    let mut res = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let p: Vec<&str> = line.split('|').collect();
        if p.len() < 3 || p[0] < since {
            continue;
        }
        let at = |i: usize| p.get(i).copied().unwrap_or("");
        match p[1].trim() {
            "command" => res.push(pkg(p[0], "command", &at(3).replace('\'', ""), "", p[2])),
            "install" => res.push(pkg(p[0], "install", p[2], at(3), at(5))),
            "remove" => res.push(pkg(p[0], "remove", p[2], at(3), at(5))),
            _ => {}
        }
    }
    res
}

/// `/var/log/apt/history.log` blocks (Start-Date / Commandline / Install / Remove).
pub fn apt(text: &str, since: &str) -> Vec<Pkg> {
    let mut res = Vec::new();
    let mut time = String::new();
    let mut user = String::new();
    for line in text.lines() {
        let Some((k, v)) = line.split_once(": ") else { continue };
        match k {
            "Start-Date" => time = v.replace("  ", " "),
            "Requested-By" => user = v.split_whitespace().next().unwrap_or("").to_string(),
            "Commandline" if time.as_str() >= since => res.push(pkg(&time, "command", v, "", &user)),
            "Install" | "Upgrade" | "Remove" | "Purge" if time.as_str() >= since => {
                let act = if k == "Remove" || k == "Purge" { "remove" } else { "install" };
                res.extend(apt_list(v).map(|(n, ver)| pkg(&time, act, n, ver, &user)));
            }
            _ => {}
        }
    }
    res
}

/// `name:arch (1.0, 1.1), other (2.0)` → (name, version).
fn apt_list(v: &str) -> impl Iterator<Item = (&str, &str)> {
    v.split("), ").filter_map(|e| {
        let (n, ver) = e.split_once(" (")?;
        let ver = ver.trim_end_matches(')');
        Some((n.split(':').next().unwrap_or(n), ver.rsplit(", ").next().unwrap_or(ver)))
    })
}

/// `/var/log/pacman.log` lines like `[2026-12-27T10:00:00+0300] [ALPM] installed foo (1.0)`.
pub fn pacman(text: &str, since: &str) -> Vec<Pkg> {
    let mut res = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix('[') else { continue };
        let Some((ts, rest)) = rest.split_once("] ") else { continue };
        let time = ts.get(..19).unwrap_or(ts).replace('T', " ");
        if time.as_str() < since {
            continue;
        }
        if let Some(cmd) = rest.strip_prefix("[PACMAN] Running '") {
            res.push(pkg(&time, "command", cmd.trim_end_matches('\''), "", ""));
            continue;
        }
        let Some(ev) = rest.strip_prefix("[ALPM] ") else { continue };
        let mut w = ev.splitn(3, ' ');
        let (act, name, ver) = (w.next().unwrap_or(""), w.next().unwrap_or(""), w.next().unwrap_or(""));
        let act = match act {
            "installed" | "upgraded" | "downgraded" | "reinstalled" => "install",
            "removed" => "remove",
            _ => continue,
        };
        res.push(pkg(&time, act, name, ver.trim_matches(['(', ')']), ""));
    }
    res
}

/// Time of the most recent full-system update command found in zypper history.
pub fn zypper_last_update(text: &str) -> Option<String> {
    text.lines()
        .rev()
        .find(|l| {
            l.contains("|command|") && ["'dup'", "'up'", "'update'", "'patch'"].iter().any(|k| l.contains(k))
        })
        .map(|l| l.split('|').next().unwrap_or("").to_string())
}

#[cfg(test)]
#[path = "packages_tests.rs"]
mod tests;
