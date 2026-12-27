/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/helper/src/cli.rs                                        */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Argument parsing and output-file handling for the privileged    */
/*            helper.                                                         */
/*                                                                            */
/* ************************************************************************** */

//! Argument parsing and output-file handling for the privileged helper.

use cp_core::action::{UnitOp, parse_helper_args};
use std::path::{Path, PathBuf};

pub const USAGE: &str = "kullanım:\n  control-panel-helper collect [--since \"YYYY-MM-DD HH:MM:SS\"] [--out \
    DOSYA]\n  control-panel-helper unit <start|stop|restart|enable|disable> <birim> [--out DOSYA]";

#[derive(Debug, PartialEq)]
pub enum Command {
    Collect { since: String },
    Unit { op: UnitOp, name: String },
}

#[derive(Debug, PartialEq)]
pub struct Request {
    pub command: Command,
    pub out: Option<PathBuf>,
}

/// Default window: since local midnight.
fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d 00:00:00").to_string()
}

/// Split off `--out FILE`, then parse the command.
pub fn parse(args: &[String]) -> Result<Request, String> {
    let mut rest: Vec<String> = Vec::new();
    let mut out = None;
    let mut since = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => out = Some(validate_out(it.next().ok_or("--out değer ister")?)?),
            "--since" => since = Some(it.next().ok_or("--since değer ister")?.clone()),
            _ => rest.push(a.clone()),
        }
    }
    let command = match rest.first().map(String::as_str) {
        Some("collect") if rest.len() == 1 => Command::Collect { since: since.unwrap_or_else(today) },
        Some("unit") => {
            let (op, name) = parse_helper_args(&rest)?;
            Command::Unit { op, name }
        }
        _ => return Err("bilinmeyen komut".into()),
    };
    Ok(Request { command, out })
}

/// Output files must be fresh paths in the system temp directory (no overwriting as admin).
fn validate_out(p: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(p);
    let tmp = std::env::temp_dir();
    let parent_ok = path.parent().is_some_and(|d| same_dir(d, &tmp));
    let name_ok = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("control-panel-"));
    if !parent_ok || !name_ok || path.exists() {
        return Err(format!("izin verilmeyen çıktı yolu: {p}"));
    }
    Ok(path)
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// Create the file exclusively, so an attacker-planted link is never followed.
pub fn write_out(p: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(p)?;
    f.write_all(text.as_bytes())
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
