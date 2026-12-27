/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/helper/src/main.rs                                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: control-panel-helper: the only code that runs with              */
/*            administrator rights.                                           */
/*                                                                            */
/* ************************************************************************** */

//! control-panel-helper: the only code that runs with administrator rights.
//!
//! It accepts exactly two commands and validates every argument with cp-core:
//!   collect [--since "YYYY-MM-DD HH:MM:SS"] [--out FILE]
//!   unit <start|stop|restart|enable|disable> <name> [--out FILE]

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cli;

use cli::{Command, Request};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let req = match cli::parse(&args) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("control-panel-helper: {e}\n{}", cli::USAGE);
            return ExitCode::from(2);
        }
    };
    let (ok, text) = execute(&req);
    match emit(&req, &text) {
        Ok(()) if ok => ExitCode::SUCCESS,
        Ok(()) => {
            eprintln!("{text}");
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("control-panel-helper: çıktı yazılamadı: {e}");
            ExitCode::from(3)
        }
    }
}

fn execute(req: &Request) -> (bool, String) {
    match &req.command {
        Command::Collect { since } => match cp_platform::collect(since) {
            Ok(r) => (true, serde_json::to_string(&r).unwrap_or_default()),
            Err(e) => (false, e),
        },
        Command::Unit { op, name } => match cp_platform::manage::units::root_action(*op, name) {
            Ok(m) => (true, m),
            Err(e) => (false, e),
        },
    }
}

/// Print to stdout, or write `--out` (used where elevation cannot pipe stdout back).
fn emit(req: &Request, text: &str) -> std::io::Result<()> {
    match &req.out {
        Some(p) => cli::write_out(p, text),
        None => {
            use std::io::Write;
            let mut o = std::io::stdout().lock();
            o.write_all(text.as_bytes())?;
            o.flush()
        }
    }
}
