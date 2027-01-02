/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/ps.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: PowerShell bridge: runs a script and decodes its                */
/*            `ConvertTo-Json` output.                                        */
/*                                                                            */
/* ************************************************************************** */

//! PowerShell bridge: runs a script and decodes its `ConvertTo-Json` output.

use crate::exec::{TIMEOUT, command, output, output_input};
use serde_json::Value;

/// How every script of this app starts (used to leave them out of the command history).
pub const PRELUDE: &str = "$ProgressPreference='SilentlyContinue';";

/// Run a PowerShell script and return stdout.
pub fn script(code: &str) -> crate::exec::Output {
    let full = format!("{PRELUDE} [Console]::OutputEncoding=[Text.Encoding]::UTF8; {code}");
    output(
        command(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &full],
            false,
        ),
        TIMEOUT,
    )
}

/// Run a script with `input` on stdin (read with `[Console]::In.ReadToEnd()`), e.g. a password.
pub fn script_input(code: &str, input: Option<&str>) -> crate::exec::Output {
    let full = format!("{PRELUDE} $ErrorActionPreference='Stop'; {code}");
    let args = ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &full];
    output_input(command("powershell", &args, false), input, TIMEOUT)
}

/// Run a script ending in `ConvertTo-Json` and always return an array.
pub fn json(code: &str) -> Vec<Value> {
    let o = script(&format!("{code} | ConvertTo-Json -Depth 4 -Compress"));
    match serde_json::from_str::<Value>(o.stdout.trim()) {
        Ok(Value::Array(a)) => a,
        Ok(Value::Null) | Err(_) => Vec::new(),
        Ok(v) => vec![v],
    }
}

/// String field (numbers and booleans rendered as text).
pub fn s(v: &Value, k: &str) -> String {
    match &v[k] {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        x => x.to_string(),
    }
}

/// `/Date(1700000000000)/` (PowerShell 5) or ISO-8601 (PowerShell 7) → unix seconds.
pub fn date(v: &Value, k: &str) -> i64 {
    let t = s(v, k);
    if let Some(rest) = t.strip_prefix("/Date(") {
        return rest
            .split([')', '+', '-'])
            .next()
            .and_then(|n| n.parse::<i64>().ok())
            .map(|ms| ms / 1000)
            .unwrap_or(0);
    }
    chrono::DateTime::parse_from_rfc3339(&t).map(|d| d.timestamp()).unwrap_or(0)
}

/// PowerShell `Get-Date` literal for a local timestamp.
pub fn since_literal(since: &str) -> String {
    format!("[datetime]::ParseExact('{since}','yyyy-MM-dd HH:mm:ss',$null)")
}
