/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/manage/admin.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: GUI side of administrator actions: validate, then ask the       */
/*            elevated helper to run them.                                    */
/*                                                                            */
/* ************************************************************************** */

//! GUI side of administrator actions: validate, then ask the elevated helper to run them.

use crate::elevate::{STORE, STORE_REFUSAL, run_helper_input};
use crate::paths::user_name;
use cp_core::action::Priv;

/// Run a privileged request; `input` travels in a private temp file, never on the command line.
pub fn run(p: &Priv, input: Option<&str>) -> Result<String, String> {
    p.check()?;
    if p.needs_input() && input.is_none() {
        return Err("Bu işlem içerik gerektiriyor".into());
    }
    let mut args = p.args();
    args.extend(["--caller".to_string(), user_name()]);
    run_helper_input(&args, input).map(|o| o.trim().to_string()).map_err(|e| e.to_string())
}

/// Install a catalog tool: Homebrew/winget run as the user, every other manager through the helper.
pub fn install(tool: &str) -> Result<String, String> {
    if STORE {
        return Err(STORE_REFUSAL.into());
    }
    match crate::admin::install::detect() {
        Some(m) if !m.needs_root() => crate::admin::install::run(tool, m),
        Some(manager) => run(&Priv::Install { tool: tool.to_string(), manager }, None),
        None => {
            Err("Desteklenen bir paket yöneticisi bulunamadı (apt, dnf, zypper, pacman, apk, brew, winget…)"
                .into())
        }
    }
}

/// Which package manager installs would use, for the button tooltip.
pub fn package_manager() -> Option<&'static str> {
    crate::admin::install::detect().map(|m| m.binary())
}

/// Stop a process: first as the user (own processes), then through the helper.
pub fn kill(pid: u32, comm: &str) -> Result<String, String> {
    let req = Priv::Kill { pid, comm: comm.to_string() };
    req.check()?;
    let own = if cfg!(windows) {
        crate::exec::run_user("taskkill", &["/PID", &pid.to_string(), "/F"])
    } else {
        crate::exec::run_user("kill", &["-TERM", &pid.to_string()])
    };
    if own.ok {
        return Ok(format!("{comm} (PID {pid}) durduruldu"));
    }
    run(&req, None)
}

/// Add a key line to, or remove a key (by its base64 body) from, the user's own `~/.ssh/authorized_keys`.
pub fn own_key(add: bool, line: &str) -> Result<String, String> {
    use cp_core::edit::files::{edit_keys, key_parts};
    if add {
        key_parts(line).ok_or("Bu bir SSH açık anahtarı gibi görünmüyor (ssh-ed25519 AAAA… biçimi)")?;
    }
    let path = crate::paths::home().join(".ssh").join("authorized_keys");
    let cur = crate::fsx::read(&path);
    let next = if add { edit_keys(&cur, Some(line), None) } else { edit_keys(&cur, None, Some(line)) };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    crate::fsx::write_mode(&path, &next, 0o600).map_err(|e| e.to_string())?;
    #[cfg(not(unix))]
    crate::fsx::write_atomic(&path, &next).map_err(|e| e.to_string())?;
    Ok(if add { "Anahtar eklendi".into() } else { "Anahtar kaldırıldı".into() })
}
