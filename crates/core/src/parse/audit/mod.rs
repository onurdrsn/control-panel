/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/audit/mod.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Linux audit.log record parsing: record header, key=value        */
/*            fields, hex decoding.                                           */
/*                                                                            */
/* ************************************************************************** */

//! Linux audit.log record parsing: record header, key=value fields, hex decoding.

mod assemble;
pub mod files;

pub use assemble::{Assembler, AuditOut, KEYS};

use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

static REC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^type=(\w+) msg=audit\(((\d+)\.\d+:\d+)\): (.*)$"#).unwrap());
static KV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(\w+)=("[^"]*"|'[^']*'|\S+)"#).unwrap());

/// One audit record line.
#[derive(Debug, PartialEq)]
pub struct Record<'a> {
    pub kind: &'a str,
    pub id: &'a str,
    pub epoch: i64,
    pub body: &'a str,
}

/// Parse `type=X msg=audit(1700000000.123:42): …`; enriched fields after 0x1D are dropped.
pub fn record(line: &str) -> Option<Record<'_>> {
    let line = line.split('\u{1d}').next().unwrap_or(line);
    let c = REC.captures(line)?;
    Some(Record {
        kind: c.get(1)?.as_str(),
        id: c.get(2)?.as_str(),
        epoch: c[3].parse().ok()?,
        body: c.get(4)?.as_str(),
    })
}

/// Raw `key → value` fields of a record body (values still quoted / hex).
pub fn fields(body: &str) -> HashMap<String, String> {
    KV.captures_iter(body).map(|k| (k[1].to_string(), k[2].to_string())).collect()
}

/// Decode an audit value: strips quotes, or decodes hex (NUL bytes become spaces).
pub fn unhex(v: &str) -> String {
    let v = v.trim();
    let quoted = |q: char| v.len() >= 2 && v.starts_with(q) && v.ends_with(q);
    if quoted('"') || quoted('\'') {
        return v[1..v.len() - 1].to_string();
    }
    if v.is_empty() || !v.len().is_multiple_of(2) || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return v.to_string();
    }
    let bytes: Vec<u8> = (0..v.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&v[i..i + 2], 16).ok())
        .map(|b| if b == 0 { b' ' } else { b })
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
