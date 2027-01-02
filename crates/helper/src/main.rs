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
//! It collects the security report, or runs one administrator action from the fixed
//! vocabulary of `cp_core::action::Priv`, after validating every argument again.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cli;

use cli::{Command, Request};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--version"] {
        println!("{}", cp_core::helper_version_line());
        return ExitCode::SUCCESS;
    }
    let req = match cli::parse(&args) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("control-panel-helper: {e}\n{}", cli::usage());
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
        #[cfg(all(target_os = "linux", not(feature = "store")))]
        Command::Update => match update(req) {
            Ok(m) => (true, m),
            Err(e) => (false, e),
        },
        Command::Admin(p) => {
            let input = match req.input.as_deref().map(cli::read_input).transpose() {
                Ok(i) => i,
                Err(e) => return (false, e),
            };
            let ctx = cp_platform::admin::Ctx { input, caller: cli::caller(&req.caller) };
            match cp_platform::admin::run(p, &ctx) {
                Ok(m) => (true, m),
                Err(e) => (false, e),
            }
        }
    }
}

#[cfg(all(target_os = "linux", not(feature = "store")))]
fn update(req: &Request) -> Result<String, String> {
    let (Some(package), Some(input)) = (&req.package, &req.input) else {
        return Err("update: --package ve --input gerekli".into());
    };
    cp_platform::update::root::install(package, &cli::read_input(input)?)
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
