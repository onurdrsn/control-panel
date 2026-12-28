/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/helper_setup.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Is the privileged helper installed and current? If not, install */
/*            the copy shipped with the app.                                  */
/*                                                                            */
/* ************************************************************************** */

//! Is the privileged helper installed and current? If not, install the copy shipped with the app.

use crate::exec::{command, output};
use crate::paths;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum HelperState {
    Ready,
    Missing,
    /// Installed, but speaks an older request vocabulary (the text is what it reported).
    Outdated(String),
}

/// Ask the installed helper for its version (runs unprivileged; nothing is changed).
pub fn state() -> HelperState {
    let p = paths::helper();
    if !p.is_file() {
        return HelperState::Missing;
    }
    let o = output(command(&p.to_string_lossy(), &["--version"], true), Duration::from_secs(10));
    let line = o.stdout.lines().next().unwrap_or("").trim().to_string();
    match cp_core::protocol_of(&line) {
        Some(n) if n == cp_core::PROTOCOL => HelperState::Ready,
        _ if line.is_empty() => HelperState::Outdated("eski kurulum, sürüm bildirmiyor".into()),
        _ => HelperState::Outdated(line),
    }
}

/// Helper and polkit policy shipped next to the app: the AppImage, or what `install.sh` staged
/// in `~/.local/share/control-panel` when it could not ask for the sudo password.
pub fn bundled() -> Option<(PathBuf, PathBuf)> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::var_os("APPDIR") {
        dirs.push(PathBuf::from(d).join("usr/libexec/control-panel"));
    }
    dirs.push(paths::data_dir().join("control-panel"));
    dirs.into_iter().find_map(|d| {
        let (h, p) = (d.join(paths::HELPER_NAME), d.join(POLICY));
        (h.is_file() && p.is_file()).then_some((h, p))
    })
}

const POLICY: &str = "io.github.onurdrsn.control-panel.policy";

/// Copy the bundled helper and policy into place as root (one graphical password prompt).
/// They are first copied out of the AppImage: root cannot read another user's FUSE mount.
#[cfg(target_os = "linux")]
pub fn install(helper: &Path, policy: &Path) -> Result<String, String> {
    let dir = std::env::temp_dir().join(format!("control-panel-setup-{}", std::process::id()));
    let staged = std::fs::create_dir_all(&dir).and_then(|_| {
        std::fs::copy(helper, dir.join(paths::HELPER_NAME))?;
        std::fs::copy(policy, dir.join(POLICY))
    });
    let r = match staged {
        Ok(_) => install_as_root(&dir.join(paths::HELPER_NAME), &dir.join(POLICY)),
        Err(e) => Err(format!("Yardımcı hazırlanamadı: {e}")),
    };
    let _ = std::fs::remove_dir_all(&dir);
    r
}

#[cfg(target_os = "linux")]
fn install_as_root(helper: &Path, policy: &Path) -> Result<String, String> {
    let script = "install -D -o root -g root -m 0755 \"$1\" \"$3\" && \
                  install -D -o root -g root -m 0644 \"$2\" /usr/share/polkit-1/actions/\"$4\"";
    let (h, p) = (helper.to_string_lossy(), policy.to_string_lossy());
    let args = ["/bin/sh", "-c", script, "sh", &h, &p, paths::LINUX_HELPER, POLICY];
    let o = output(command("pkexec", &args, true), Duration::from_secs(300));
    match (o.ok, o.code) {
        (true, _) => Ok(format!("Yardımcı kuruldu: {}", paths::LINUX_HELPER)),
        (false, Some(126)) => Err("Yetki verilmedi".into()),
        _ => Err(format!("Yardımcı kurulamadı: {}{}", o.stderr.trim(), o.stdout.trim())),
    }
}

#[cfg(not(target_os = "linux"))]
pub fn install(_: &Path, _: &Path) -> Result<String, String> {
    Err("Bu sistemde yardımcı uygulama paketiyle birlikte gelir; paketi yeniden kurun.".into())
}
