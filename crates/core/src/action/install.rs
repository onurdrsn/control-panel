/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/install.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: One-click installation: package managers, the tool catalog and  */
/*            non-interactive, cache-free commands.                           */
/*                                                                            */
/* ************************************************************************** */

//! One-click installation: package managers, the tool catalog and non-interactive, cache-free commands.

/// Package managers the installer knows how to drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PkgManager {
    Apt,
    Dnf,
    Yum,
    Zypper,
    Pacman,
    Apk,
    Brew,
    Winget,
    Choco,
}

impl PkgManager {
    /// Detection order: the first binary found wins.
    pub const ALL: [PkgManager; 9] = [
        PkgManager::Apt,
        PkgManager::Dnf,
        PkgManager::Yum,
        PkgManager::Zypper,
        PkgManager::Pacman,
        PkgManager::Apk,
        PkgManager::Brew,
        PkgManager::Winget,
        PkgManager::Choco,
    ];

    pub fn binary(self) -> &'static str {
        match self {
            PkgManager::Apt => "apt-get",
            PkgManager::Dnf => "dnf",
            PkgManager::Yum => "yum",
            PkgManager::Zypper => "zypper",
            PkgManager::Pacman => "pacman",
            PkgManager::Apk => "apk",
            PkgManager::Brew => "brew",
            PkgManager::Winget => "winget",
            PkgManager::Choco => "choco",
        }
    }

    /// brew and winget refuse to run as root/elevated; everything else needs it.
    pub fn needs_root(self) -> bool {
        !matches!(self, PkgManager::Brew | PkgManager::Winget)
    }
}

/// An installable security tool and the units it provides.
pub struct Tool {
    pub id: &'static str,
    pub title: &'static str,
    pub units: &'static [&'static str],
    /// (manager, packages) — managers missing here cannot install the tool.
    pub packages: &'static [(PkgManager, &'static [&'static str])],
}

pub use super::catalog::TOOLS;
use PkgManager::*;

pub fn tool(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.id == id)
}

/// Tool that provides a unit (used for "not installed" services).
pub fn tool_for_unit(unit: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.units.contains(&unit))
}

impl Tool {
    pub fn packages_for(&self, m: PkgManager) -> Option<&'static [&'static str]> {
        self.packages.iter().find(|(pm, _)| *pm == m).map(|(_, p)| *p)
    }
}

/// One command of an installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub program: &'static str,
    pub args: Vec<String>,
    pub env: Vec<(&'static str, &'static str)>,
}

fn step(program: &'static str, args: &[&str], pkgs: &[&str]) -> Step {
    let args = args.iter().chain(pkgs).map(|s| s.to_string()).collect();
    Step { program, args, env: Vec::new() }
}

/// Non-interactive (`-y` style) install steps that keep no package cache.
/// `cache_dir` is a throw-away directory for managers that cannot disable caching.
pub fn install_steps(m: PkgManager, pkgs: &[&str], cache_dir: &str) -> Vec<Step> {
    let cache = format!("--cache-location={cache_dir}");
    let mut v = match m {
        Apt => vec![
            step("apt-get", &["update", "-q"], &[]),
            step("apt-get", &["install", "-y", "-q", "--no-install-recommends"], pkgs),
            step("apt-get", &["clean"], &[]),
        ],
        Dnf => vec![step(
            "dnf",
            &["install", "-y", "-q", "--setopt=keepcache=0", "--setopt=install_weak_deps=False"],
            pkgs,
        )],
        Yum => vec![step("yum", &["install", "-y", "-q", "--setopt=keepcache=0"], pkgs)],
        Zypper => vec![
            step(
                "zypper",
                &["--non-interactive", "install", "--auto-agree-with-licenses", "--no-recommends"],
                pkgs,
            ),
            step("zypper", &["--non-interactive", "clean"], &[]),
        ],
        Pacman => vec![step("pacman", &["-S", "--noconfirm", "--needed", "--cachedir", cache_dir], pkgs)],
        Apk => vec![step("apk", &["add", "--no-cache"], pkgs)],
        Brew => vec![step("brew", &["install", "--quiet"], pkgs), step("brew", &["cleanup"], pkgs)],
        Winget => pkgs
            .iter()
            .map(|p| {
                let a = ["install", "--exact", "--id", p, "--silent", "--disable-interactivity"];
                step(
                    "winget",
                    &[&a[..], &["--accept-package-agreements", "--accept-source-agreements"]].concat(),
                    &[],
                )
            })
            .collect(),
        Choco => vec![step("choco", &["install", "-y", "--no-progress", &cache], pkgs)],
    };
    for s in v.iter_mut() {
        match m {
            Apt => s.env.push(("DEBIAN_FRONTEND", "noninteractive")),
            Brew => s.env.push(("HOMEBREW_NO_AUTO_UPDATE", "1")),
            _ => {}
        }
    }
    v
}

/// Human readable command line (shown before installing).
pub fn render(steps: &[Step]) -> String {
    let line = |s: &Step| {
        let env: Vec<String> = s.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
        [env, vec![s.program.to_string()], s.args.clone()].concat().join(" ")
    };
    steps.iter().map(line).collect::<Vec<_>>().join(" && ")
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
