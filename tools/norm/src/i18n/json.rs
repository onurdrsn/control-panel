/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/i18n/json.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Reading and writing the grouped catalog files (`{ "section": {  */
/*            "source": "translation" } }`).                                  */
/*                                                                            */
/* ************************************************************************** */

//! Reading and writing the grouped catalog files (`{ "section": { "camelCaseId": "text" } }`).

use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// `(id, text)` in file order, sections merged (ids are unique across the file).
pub fn read(p: &Path) -> Result<Vec<(String, String)>, String> {
    let text = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("invalid JSON: {e}"))?;
    let mut out = Vec::new();
    for (_, group) in v.as_object().into_iter().flatten() {
        for (k, t) in group.as_object().into_iter().flatten() {
            out.push((k.clone(), t.as_str().unwrap_or_default().to_string()));
        }
    }
    Ok(out)
}

/// `id → text`.
pub fn map(p: &Path) -> HashMap<String, String> {
    read(p).unwrap_or_default().into_iter().collect()
}

fn quote(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

/// Sections sorted by name, entries in source order, two-space indentation.
pub fn write(groups: &BTreeMap<&str, Vec<(&str, &str)>>) -> String {
    let mut s = String::from("{\n");
    for (gi, (sec, entries)) in groups.iter().enumerate() {
        s += &format!("  {}: {{\n", quote(sec));
        for (i, (k, t)) in entries.iter().enumerate() {
            let comma = if i + 1 < entries.len() { "," } else { "" };
            s += &format!("    {}: {}{comma}\n", quote(k), quote(t));
        }
        s += if gi + 1 < groups.len() { "  },\n" } else { "  }\n" };
    }
    s + "}\n"
}
