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
                trigger: String::new(),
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

/// Map each service to the active socket/timer that starts it on demand.
/// Inputs: `list-sockets -o json` and `list-timers -o json` (both without `--all`: active ones only).
pub fn triggers(sockets: &str, timers: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for r in json_rows(sockets).iter().chain(json_rows(timers).iter()) {
        let (Some(unit), Some(act)) = (r["unit"].as_str(), r["activates"].as_str()) else { continue };
        for a in act.split_whitespace() {
            // Prefer the socket named after the service (libvirtd.socket over libvirtd-admin.socket).
            let own = a
                .rsplit_once('.')
                .is_some_and(|(base, _)| unit.rsplit_once('.').is_some_and(|(u, _)| u == base));
            if own {
                m.insert(a.to_string(), unit.to_string());
            } else {
                m.entry(a.to_string()).or_insert_with(|| unit.to_string());
            }
        }
    }
    m
}

/// Fill [`Unit::trigger`] from [`triggers`].
pub fn apply_triggers(units: &mut [Unit], map: &HashMap<String, String>) {
    for u in units.iter_mut() {
        if let Some(t) = map.get(&u.name) {
            u.trigger = t.clone();
        }
    }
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
    fn socket_activated_services_get_their_trigger() {
        let socks = r#"[{"listen":"/run/libvirt/libvirt-sock","unit":"libvirtd.socket","#.to_string()
            + r#""activates":"libvirtd.service"}]"#;
        let tims = r#"[{"unit":"logrotate.timer","activates":"logrotate.service"}]"#;
        let mut v = vec![
            Unit { name: "libvirtd.service".into(), active: "inactive".into(), ..Default::default() },
            Unit { name: "logrotate.service".into(), active: "inactive".into(), ..Default::default() },
            Unit { name: "sshd.service".into(), active: "active".into(), ..Default::default() },
        ];
        apply_triggers(&mut v, &triggers(&socks, tims));
        assert_eq!(v[0].trigger, "libvirtd.socket");
        assert!(v[0].is_on_demand() && v[1].is_on_demand());
        assert!(!v[2].is_on_demand());
    }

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
