/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/linux/config.rs                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Kernel (sysctl, lockdown), SSH server and AppArmor              */
/*            configuration changes.                                          */
/*                                                                            */
/* ************************************************************************** */

//! Kernel (sysctl, lockdown), SSH server and AppArmor configuration changes.

use super::super::{sh, unix::backup};
use crate::exec::which;
use crate::fsx;
use cp_core::action::choices::{sshd_keyword, sysctl_irreversible};
use cp_core::edit::conf::{Style, set};
use std::path::Path;

const SYSCTL_FILE: &str = "/etc/sysctl.d/90-control-panel.conf";
/// sshd keeps the first value it reads, and drop-ins are read in name order: `00-` wins.
const SSHD_FILE: &str = "/etc/ssh/sshd_config.d/00-control-panel.conf";

/// Apply now with `sysctl -w` and persist in a drop-in; the file is restored if applying fails.
pub fn sysctl(key: &str, value: &str) -> Result<String, String> {
    let path = Path::new(SYSCTL_FILE);
    let old = fsx::read(path);
    fsx::write_mode(path, &set(&old, Style::Sysctl, key, value), 0o644).map_err(|e| e.to_string())?;
    if let Err(e) = sh("sysctl", &["-w", &format!("{key}={value}")]) {
        let _ = if old.is_empty() { std::fs::remove_file(path) } else { fsx::write_mode(path, &old, 0o644) };
        return Err(e);
    }
    let note =
        if sysctl_irreversible(key, value) { " — yeniden başlatana kadar geri alınamaz" } else { "" };
    Ok(format!("{key} = {value} uygulandı ve kalıcı yapıldı{note}"))
}

fn sshd_bin() -> String {
    which("sshd").unwrap_or_else(|| "/usr/sbin/sshd".into())
}

/// Write the option to our drop-in, validate with `sshd -t`, reload the running server.
pub fn sshd(key: &str, value: &str) -> Result<String, String> {
    let kw = sshd_keyword(key).ok_or_else(|| format!("bilinmeyen SSH ayarı: {key}"))?;
    let path = Path::new(SSHD_FILE);
    let old = fsx::read(path);
    let saved = backup(path);
    fsx::write_mode(path, &set(&old, Style::Sshd, kw, value), 0o600).map_err(|e| e.to_string())?;
    if let Err(e) = sh(&sshd_bin(), &["-t"]) {
        let _ = match saved {
            Some(_) => fsx::write_mode(path, &old, 0o600),
            None => std::fs::remove_file(path),
        };
        return Err(format!("SSH yapılandırması geçersiz olacaktı; geri alındı:\n{e}"));
    }
    for unit in ["sshd.service", "ssh.service"] {
        if sh("systemctl", &["is-active", "--quiet", unit]).is_ok() {
            sh("systemctl", &["reload", unit])?;
        }
    }
    let effective = sh(&sshd_bin(), &["-T"]).unwrap_or_default();
    let applied = effective.lines().any(|l| l.eq_ignore_ascii_case(&format!("{key} {value}")));
    let warn = if applied {
        ""
    } else {
        " — UYARI: ana sshd_config bu klasörü okumuyor olabilir (Include /etc/ssh/sshd_config.d/*.conf)"
    };
    Ok(format!("SSH: {kw} {value} kaydedildi{warn}"))
}

/// Raise the kernel lockdown level (one-way until reboot).
pub fn lockdown(mode: &str) -> Result<String, String> {
    std::fs::write("/sys/kernel/security/lockdown", mode)
        .map_err(|e| format!("çekirdek kilidi ayarlanamadı: {e}"))?;
    Ok(format!("Çekirdek kilidi: {mode} (yeniden başlatınca eski haline döner)"))
}

/// Profile file that defines `name` (profile names and program paths both work).
fn profile_file(name: &str) -> Option<String> {
    let dir = Path::new("/etc/apparmor.d");
    let by_path = dir.join(name.trim_start_matches('/').replace('/', "."));
    if by_path.is_file() {
        return Some(by_path.to_string_lossy().into());
    }
    fsx::entries(dir).into_iter().filter(|p| p.is_file()).find_map(|p| {
        let text = fsx::read(&p);
        let defines = text.lines().map(str::trim).any(|l| {
            let l = l.strip_prefix("profile ").unwrap_or(l);
            l.strip_prefix(name).is_some_and(|r| r.starts_with([' ', '{']))
        });
        defines.then(|| p.to_string_lossy().into_owned())
    })
}

/// Switch a profile between enforce and complain mode.
pub fn apparmor(profile: &str, enforce: bool) -> Result<String, String> {
    let tool = if enforce { "aa-enforce" } else { "aa-complain" };
    let bin = which(tool).ok_or_else(|| format!("{tool} bulunamadı (apparmor-utils paketini kurun)"))?;
    let target = profile_file(profile).unwrap_or_else(|| profile.to_string());
    sh(&bin, &[&target])?;
    let mode = if enforce { "zorunlu (enforce)" } else { "şikâyet (complain)" };
    Ok(format!("AppArmor: {profile} → {mode}"))
}
