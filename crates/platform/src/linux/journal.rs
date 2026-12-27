/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/journal.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: systemd journal access via `journalctl -o json`.                */
/*                                                                            */
/* ************************************************************************** */

//! systemd journal access via `journalctl -o json`.

use crate::exec::run;
use serde_json::Value;

/// Journal entries since `since` matching extra journalctl arguments.
pub fn entries(since: &str, extra: &[&str]) -> Vec<Value> {
    let mut args = vec!["--since", since, "-q", "--no-pager", "-o", "json"];
    args.extend_from_slice(extra);
    run("journalctl", &args).lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// MESSAGE field (journald may store it as a byte array).
pub fn message(e: &Value) -> String {
    match &e["MESSAGE"] {
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            String::from_utf8_lossy(&a.iter().filter_map(|x| x.as_u64().map(|v| v as u8)).collect::<Vec<_>>())
                .into_owned()
        }
        _ => String::new(),
    }
}

/// Entry timestamp in unix seconds.
pub fn epoch(e: &Value) -> i64 {
    e["__REALTIME_TIMESTAMP"].as_str().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0) / 1_000_000
}

/// String field or "".
pub fn field(e: &Value, k: &str) -> String {
    e[k].as_str().unwrap_or("").to_string()
}
