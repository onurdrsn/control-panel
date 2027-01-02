/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/install.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Installing a verified package after the user agreed. Afterwards */
/*            the app has to close: the setup                                 */
/*                                                                            */
/* ************************************************************************** */

//! Installing a verified package after the user agreed. Afterwards the app has to close: the setup
//! program or the new version has been started.

use super::Prepared;
#[cfg(any(windows, target_os = "linux"))]
use super::kind::Kind;

/// Consumes the package: whatever happens, the downloaded file does not stay behind.
pub fn install(p: Prepared) -> Result<(), String> {
    platform(p)
}

/// Visible setup program through UAC. The file stays locked until Windows has started it.
#[cfg(windows)]
fn platform(mut p: Prepared) -> Result<(), String> {
    use crate::elevate::ps_quote;
    use crate::exec::{command, output};
    let locked = p.download.file.as_mut().filter(|_| p.kind == Kind::Setup);
    p.package.verify(locked.ok_or("Bu kurulum türü güncellenemiyor")?)?;
    let path = ps_quote(&p.download.path.to_string_lossy());
    let code = format!("$ErrorActionPreference='Stop'; Start-Process -FilePath {path} -Verb RunAs");
    let c = command("powershell", &["-NoProfile", "-NonInteractive", "-Command", &code], false);
    if output(c, std::time::Duration::from_secs(600)).ok {
        return Ok(());
    }
    Err("Kurulum başlatılmadı: yetki verilmedi".into())
}

#[cfg(target_os = "linux")]
fn platform(p: Prepared) -> Result<(), String> {
    match p.kind {
        Kind::AppImage => replace_appimage(p),
        Kind::Deb | Kind::Rpm => through_helper(&p),
        Kind::Setup => Err("Bu kurulum türü güncellenemiyor".into()),
    }
}

#[cfg(target_os = "linux")]
fn replace_appimage(mut p: Prepared) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let old = super::kind::appimage().ok_or("Çalışan AppImage dosyası bulunamadı")?;
    let fail = |e: std::io::Error| format!("AppImage değiştirilemedi: {e}");
    // Time has passed while the user decided: check the file once more.
    let mut f = super::download::open_locked(&p.download.path).map_err(fail)?;
    p.package.verify(&mut f)?;
    p.download.file = Some(f);
    let mode = std::fs::metadata(&old).map(|m| m.permissions().mode() & 0o777).unwrap_or(0o755);
    let perm = std::fs::Permissions::from_mode(mode | 0o500);
    std::fs::set_permissions(&p.download.path, perm).map_err(fail)?;
    std::fs::rename(&p.download.path, &old).map_err(fail)?;
    restart(&old)
}

/// The root helper copies the package, verifies signature and hash on its copy and installs that.
#[cfg(target_os = "linux")]
fn through_helper(p: &Prepared) -> Result<(), String> {
    let helper = std::path::Path::new(crate::paths::LINUX_PACKAGED_HELPER);
    let input = serde_json::to_string(&p.signed).map_err(|e| e.to_string())?;
    let args = ["update", "--package", &p.download.path.to_string_lossy()].map(String::from);
    crate::elevate::run_helper_input_at(helper, &args, Some(&input)).map_err(|e| e.to_string())?;
    restart(std::path::Path::new(super::kind::PACKAGED))
}

/// Start the new version, without the variables of the old AppImage.
#[cfg(target_os = "linux")]
fn restart(program: &std::path::Path) -> Result<(), String> {
    let mut c = std::process::Command::new(program);
    for v in ["APPDIR", "APPIMAGE", "ARGV0", "OWD"] {
        c.env_remove(v);
    }
    let started = c.spawn();
    started.map(|_| ()).map_err(|e| format!("Güncellendi, ama yeni sürüm başlatılamadı: {e}"))
}

#[cfg(not(any(windows, target_os = "linux")))]
fn platform(_: Prepared) -> Result<(), String> {
    Err("Bu kurulum türü güncellenemiyor".into())
}
