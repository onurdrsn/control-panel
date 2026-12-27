/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/systemd.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: systemd output parsing: `systemctl show` blocks and             */
/*            `list-units` / `list-unit-files` JSON.                          */
/*                                                                            */
/* ************************************************************************** */

//! systemd output parsing: `systemctl show` blocks and `list-units` / `list-unit-files` JSON.

use crate::model::{Scope, Timer, Unit};
use crate::text::fmt_usec;
use serde_json::Value;
use std::collections::HashMap;

/// `systemctl show -p … a b c` → map of `Id` → properties.
pub fn show_blocks(text: &str) -> HashMap<String, HashMap<String, String>> {
    let mut res = HashMap::new();
    for b in text.split("\n\n") {
        let m: HashMap<String, String> =
            b.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect();
        if let Some(id) = m.get("Id").cloned() {
            res.insert(id, m);
        }
    }
    res
}

/// Merge `list-units -o json` (runtime state) with `list-unit-files -o json` (enablement).
pub fn units(list_units: &str, unit_files: &str, scope: Scope) -> Vec<Unit> {
    let files: HashMap<String, String> = json_rows(unit_files)
        .iter()
        .filter_map(|r| {
            Some((r["unit_file"].as_str()?.to_string(), r["state"].as_str().unwrap_or("").to_string()))
        })
        .collect();
    let mut seen = std::collections::HashSet::new();
    let mut res: Vec<Unit> = json_rows(list_units)
        .iter()
        .filter_map(|r| {
            let name = r["unit"].as_str()?.to_string();
            seen.insert(name.clone());
            if r["load"] == "not-found" && r["active"] == "inactive" {
                return None;
            }
            let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
            Some(Unit {
                file_state: files.get(&name).cloned().unwrap_or_default(),
                kind: kind_of(&name),
                description: s("description"),
                load: s("load"),
                active: s("active"),
                sub: s("sub"),
                name,
                scope,
            })
        })
        .collect();
    for (name, state) in files.into_iter().filter(|(n, _)| !seen.contains(n) && !n.contains("@.")) {
        res.push(Unit {
            kind: kind_of(&name),
            name,
            file_state: state,
            active: "inactive".into(),
            scope,
            ..Default::default()
        });
    }
    res.sort_by_cached_key(|u| u.name.to_lowercase());
    res
}

fn json_rows(text: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(text).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

fn kind_of(name: &str) -> String {
    name.rsplit('.').next().unwrap_or("").to_string()
}

/// `systemctl list-timers --all -o json`.
pub fn timers(text: &str, user_scope: bool) -> Vec<Timer> {
    json_rows(text)
        .iter()
        .map(|t| Timer {
            unit: t["unit"].as_str().unwrap_or("").into(),
            activates: t["activates"].as_str().unwrap_or("").into(),
            next: fmt_usec(t["next"].as_i64().unwrap_or(0)),
            last: fmt_usec(t["last"].as_i64().unwrap_or(0)),
            user_scope,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_output_blocks() {
        let m = show_blocks("Id=a.service\nActiveState=active\n\nId=b.timer\nActiveState=inactive\n");
        assert_eq!(m["a.service"]["ActiveState"], "active");
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn units_merge_runtime_and_files() {
        let lu = r#"[{"unit":"sshd.service","load":"loaded","active":"active","sub":"running",
            "description":"OpenSSH"}]"#;
        let uf = r#"[{"unit_file":"sshd.service","state":"enabled"},
            {"unit_file":"cups.service","state":"disabled"},
            {"unit_file":"getty@.service","state":"static"}]"#;
        let v = units(lu, uf, Scope::System);
        assert_eq!(v.len(), 2);
        let ssh = v.iter().find(|u| u.name == "sshd.service").unwrap();
        assert!(ssh.is_running() && ssh.is_enabled());
        let cups = v.iter().find(|u| u.name == "cups.service").unwrap();
        assert!(!cups.is_running() && !cups.is_enabled());
        assert_eq!(cups.kind, "service");
    }

    #[test]
    fn timers_json() {
        let t = timers(r#"[{"unit":"x.timer","activates":"x.service","next":0,"last":null}]"#, true);
        assert_eq!((t[0].unit.as_str(), t[0].next.as_str(), t[0].user_scope), ("x.timer", "", true));
        assert!(timers("not json", false).is_empty());
    }
}
