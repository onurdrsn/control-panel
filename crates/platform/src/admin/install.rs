/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/install.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Package installation through the system package manager         */
/*            (non-interactive, no cache kept).                               */
/*                                                                            */
/* ************************************************************************** */

//! Package installation through the system package manager (non-interactive, no cache kept).

use crate::exec::{command, output, which};
use cp_core::action::install::{PkgManager, Step, install_steps, render, tool};
use std::time::Duration;

/// Packages may take a while to download and configure.
const INSTALL_TIMEOUT: Duration = Duration::from_secs(1800);

/// The distribution's own package manager (from os-release), else the first one present.
pub fn detect() -> Option<PkgManager> {
    let release =
        ["/etc/os-release", "/usr/lib/os-release"].iter().find_map(|p| std::fs::read_to_string(p).ok());
    let native = release.map(|r| PkgManager::native(&r)).unwrap_or_default();
    let present = |m: &PkgManager| which(m.binary()).is_some();
    native.into_iter().find(present).or_else(|| PkgManager::ALL.into_iter().find(present))
}

/// Install a catalog tool with the manager the user was shown; runs as the current user for
/// brew/winget and as root otherwise.
pub fn run(id: &str, m: PkgManager) -> Result<String, String> {
    let t = tool(id).ok_or_else(|| format!("bilinmeyen araç: {id}"))?;
    if which(m.binary()).is_none() {
        return Err(format!("{} bu sistemde kurulu değil", m.binary()));
    }
    let pkgs = t.packages_for(m).ok_or_else(|| {
        format!("{} bu sistemin paket yöneticisinde ({}) tanımlı değil", t.title, m.binary())
    })?;
    let cache = std::env::temp_dir().join(format!("control-panel-pkg-{}", std::process::id()));
    let steps = install_steps(m, pkgs, &cache.to_string_lossy());
    let res = steps.iter().try_for_each(|s| exec(s, m.needs_root()));
    let _ = std::fs::remove_dir_all(&cache);
    res.map(|_| format!("{} kuruldu ({})", t.title, render(&steps)))
}

fn exec(s: &Step, clean: bool) -> Result<(), String> {
    let bin = which(s.program).unwrap_or_else(|| s.program.to_string());
    let args: Vec<&str> = s.args.iter().map(String::as_str).collect();
    let mut c = command(&bin, &args, clean);
    for (k, v) in &s.env {
        c.env(k, v);
    }
    let o = output(c, INSTALL_TIMEOUT);
    if o.ok {
        Ok(())
    } else {
        let tail: Vec<&str> = o.stderr.lines().chain(o.stdout.lines()).rev().take(8).collect();
        let msg = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
        Err(format!("{} başarısız:\n{}", s.program, if msg.is_empty() { "zaman aşımı" } else { &msg }))
    }
}
