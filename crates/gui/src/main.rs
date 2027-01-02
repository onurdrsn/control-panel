/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/main.rs                                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: control-panel: desktop entry point — argument parsing, safety   */
/*            checks and window setup.                                        */
/*                                                                            */
/* ************************************************************************** */

//! control-panel: desktop entry point — argument parsing, safety checks and window setup.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// Desktop identity: matches the installed `io.github.onurdrsn.SecurityManager.desktop` and its icon,
/// so docks and task bars show the right name and icon.
pub const APP_ID: &str = "io.github.onurdrsn.SecurityManager";

mod app;
mod forms;
mod i18n;
mod pages;
mod theme;
mod widgets;

use eframe::egui;

const USAGE: &str = "control-panel [--since \"YYYY-MM-DD HH:MM:SS\"] [--version] [--help]";

fn main() -> eframe::Result<()> {
    let since = match parse_args() {
        Ok(s) => s,
        Err(code) => std::process::exit(code),
    };
    #[cfg(unix)]
    if cp_platform::paths::is_root() && std::env::var_os("CP_ALLOW_ROOT").is_none() {
        eprintln!("control-panel: arayüzü root olarak çalıştırmayın; yetki gerektiğinde şifre sorulur.");
        std::process::exit(1);
    }
    let viewport = egui::ViewportBuilder::default()
        .with_title("Security Manager")
        .with_app_id(APP_ID)
        .with_inner_size([1480.0, 920.0])
        .with_min_inner_size([1100.0, 680.0])
        .with_icon(theme::window_icon());
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Security Manager",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, since)))),
    )
}

/// `Ok(since)` to start, `Err(exit code)` when the process should end right away.
fn parse_args() -> Result<Option<String>, i32> {
    let mut since = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--since" => match it.next() {
                Some(s) if cp_core::text::parse_local(&s).is_some() => since = Some(s),
                _ => {
                    eprintln!("--since \"YYYY-MM-DD HH:MM:SS\" bekleniyor\n{USAGE}");
                    return Err(2);
                }
            },
            "--version" | "-V" => {
                println!("control-panel {}", env!("CARGO_PKG_VERSION"));
                return Err(0);
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Err(0);
            }
            other => {
                eprintln!("bilinmeyen argüman: {other}\n{USAGE}");
                return Err(2);
            }
        }
    }
    Ok(since)
}
