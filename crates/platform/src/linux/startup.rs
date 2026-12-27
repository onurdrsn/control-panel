/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/startup.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: XDG autostart (`/etc/xdg/autostart`, `~/.config/autostart`)     */
/*            listing and per-user toggling.                                  */
/*                                                                            */
/* ************************************************************************** */

//! XDG autostart (`/etc/xdg/autostart`, `~/.config/autostart`) listing and per-user toggling.

use crate::fsx;
use crate::paths::config_dir;
use cp_core::model::{Account, Scope, StartupItem};
use cp_core::parse::desktop;
use std::path::{Path, PathBuf};

const SYSTEM_DIR: &str = "/etc/xdg/autostart";

fn desktop_env() -> String {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
}

fn item(path: &Path, text: &str, scope: Scope, enabled: bool) -> StartupItem {
    StartupItem {
        id: fsx::name(path),
        name: desktop::get(text, "Name").to_string(),
        command: desktop::get(text, "Exec").to_string(),
        comment: desktop::get(text, "Comment").to_string(),
        scope,
        source: "XDG autostart".into(),
        file: path.to_string_lossy().into_owned(),
        enabled,
    }
}

fn desktop_files(dir: &Path) -> Vec<PathBuf> {
    fsx::entries(dir).into_iter().filter(|p| p.extension().is_some_and(|e| e == "desktop")).collect()
}

/// Effective autostart list of one user (user files override system files of the same name).
fn merged(user_dir: &Path, owner: &str) -> Vec<StartupItem> {
    let env = desktop_env();
    let mut res: Vec<StartupItem> = Vec::new();
    for p in desktop_files(Path::new(SYSTEM_DIR)) {
        let sys = fsx::read(&p);
        let ov = user_dir.join(fsx::name(&p));
        let text = if ov.is_file() { fsx::read(&ov) } else { sys.clone() };
        let mut it = item(&p, &sys, Scope::System, desktop::is_enabled(&text, &env));
        it.source = if ov.is_file() {
            format!("XDG autostart · {owner} geçersiz kıldı")
        } else {
            "XDG autostart".into()
        };
        res.push(it);
    }
    for p in desktop_files(user_dir) {
        let t = fsx::read(&p);
        if !Path::new(SYSTEM_DIR).join(fsx::name(&p)).is_file() {
            res.push(item(&p, &t, Scope::User, desktop::is_enabled(&t, &env)));
        }
    }
    res
}

pub fn items() -> Vec<StartupItem> {
    merged(&config_dir().join("autostart"), &crate::paths::user_name())
}

pub fn system_items(accounts: &[Account]) -> Vec<StartupItem> {
    let mut res = Vec::new();
    for a in accounts.iter().filter(|a| a.uid >= 1000 && a.can_login) {
        let mut v = merged(&Path::new(&a.home).join(".config/autostart"), &a.name);
        v.iter_mut().for_each(|i| i.source = format!("{} · {}", i.source, a.name));
        let fresh: Vec<StartupItem> = v
            .into_iter()
            .filter(|i| i.scope == Scope::User || !res.iter().any(|r: &StartupItem| r.id == i.id))
            .collect();
        res.extend(fresh);
    }
    res
}

/// Toggle: user files get `Hidden=`; system files get a per-user override (removed on re-enable).
pub fn toggle(id: &str, enable: bool) -> Result<(), String> {
    if id.contains('/') || id.contains("..") || !id.ends_with(".desktop") {
        return Err(format!("geçersiz kayıt: {id}"));
    }
    let user = config_dir().join("autostart").join(id);
    let system = Path::new(SYSTEM_DIR).join(id);
    let res = if user.is_file() {
        let t = fsx::read(&user);
        if enable && desktop::is_our_override(&t) && system.is_file() {
            std::fs::remove_file(&user)
        } else {
            fsx::write_atomic(&user, &desktop::with_hidden(&t, !enable))
        }
    } else if system.is_file() {
        if enable {
            Ok(())
        } else {
            fsx::write_atomic(&user, &desktop::hidden_override(desktop::get(&fsx::read(&system), "Name")))
        }
    } else {
        return Err(format!("bulunamadı: {id}"));
    };
    res.map_err(|e| format!("{id}: {e}"))
}
