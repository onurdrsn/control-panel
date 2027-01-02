/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/paths.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Well-known locations: privileged helper binary, user            */
/*            configuration and home directories.                             */
/*                                                                            */
/* ************************************************************************** */

//! Well-known locations: privileged helper binary, user configuration and home directories.

use std::path::PathBuf;

/// File name of the privileged helper executable.
pub const HELPER_NAME: &str = if cfg!(windows) { "control-panel-helper.exe" } else { "control-panel-helper" };

/// Root-owned install location of the helper on Linux (pkexec requires a fixed path):
/// `make install` / in-app setup put it under /usr/local, distribution packages under /usr.
pub const LINUX_HELPER: &str = "/usr/local/libexec/control-panel/control-panel-helper";
pub const LINUX_PACKAGED_HELPER: &str = "/usr/libexec/control-panel/control-panel-helper";

/// Where the GUI expects the helper: fixed path on Linux, next to the GUI elsewhere.
pub fn helper() -> PathBuf {
    if let Ok(p) = std::env::var("CP_HELPER") {
        return PathBuf::from(p);
    }
    if cfg!(target_os = "linux") {
        let local = PathBuf::from(LINUX_HELPER);
        let packaged = PathBuf::from(LINUX_PACKAGED_HELPER);
        return if !local.is_file() && packaged.is_file() { packaged } else { local };
    }
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join(HELPER_NAME)))
        .unwrap_or_else(|| HELPER_NAME.into())
}

/// Current user's home directory.
pub fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// `$XDG_DATA_HOME` or `~/.local/share`.
pub fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(".local/share"))
}

/// `$XDG_CONFIG_HOME` or `~/.config`.
pub fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(".config"))
}

/// This app's cache: `~/.cache/control-panel`, `%LOCALAPPDATA%\control-panel` on Windows.
pub fn cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    base.unwrap_or_else(|| {
        if cfg!(windows) {
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(home)
        } else {
            home().join(".cache")
        }
    })
    .join("control-panel")
}

/// Login name of the current user.
pub fn user_name() -> String {
    std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default()
}

/// Effective user is root / administrator?
#[cfg(unix)]
pub fn is_root() -> bool {
    std::fs::metadata("/proc/self")
        .map(|m| std::os::unix::fs::MetadataExt::uid(&m) == 0)
        .unwrap_or_else(|_| crate::exec::run_user("id", &["-u"]).stdout.trim() == "0")
}

#[cfg(windows)]
pub fn is_root() -> bool {
    crate::exec::run_user("net", &["session"]).ok
}
