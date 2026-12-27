/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/linux/files.rs                        */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Administrator-owned files: sudoers drop-ins, cron.d tables,     */
/*            systemd units and drop-ins.                                     */
/*                                                                            */
/* ************************************************************************** */

//! Administrator-owned files: sudoers drop-ins, cron.d tables, systemd units and drop-ins.

use super::super::{Ctx, sh, unix};
use crate::fsx;
use cp_core::action::FileKind;
use cp_core::edit::cron::validate_table;
use std::path::{Path, PathBuf};

const UNIT_DIR: &str = "/etc/systemd/system";

fn dropin(unit: &str) -> PathBuf {
    Path::new(UNIT_DIR).join(format!("{unit}.d")).join("50-control-panel.conf")
}

fn reload() -> Result<(), String> {
    sh("systemctl", &["daemon-reload"]).map(|_| ())
}

fn has_section(text: &str) -> bool {
    text.lines().any(|l| l.trim().starts_with('[') && l.trim().ends_with(']'))
}

pub fn write(kind: FileKind, name: &str, ctx: &Ctx) -> Result<String, String> {
    let text = ctx.input()?;
    let err = |e: std::io::Error| e.to_string();
    match kind {
        FileKind::Sudoers => unix::sudoers_write(name, ctx),
        FileKind::CronD => {
            validate_table(text)?;
            let p = Path::new("/etc/cron.d").join(name);
            unix::backup(&p);
            fsx::write_mode(&p, text, 0o644).map_err(err)?;
            Ok(format!("{} kaydedildi", p.display()))
        }
        FileKind::Unit | FileKind::UnitDropin => {
            if !has_section(text) {
                return Err("Unit dosyası [Unit]/[Service] gibi en az bir bölüm içermeli".into());
            }
            let p = if kind == FileKind::Unit { Path::new(UNIT_DIR).join(name) } else { dropin(name) };
            unix::backup(&p);
            fsx::write_mode(&p, text, 0o644).map_err(err)?;
            reload()?;
            Ok(format!("{} kaydedildi ve systemd yeniden yüklendi", p.display()))
        }
    }
}

pub fn delete(kind: FileKind, name: &str) -> Result<String, String> {
    match kind {
        FileKind::Sudoers => unix::sudoers_delete(name),
        FileKind::CronD => remove(&Path::new("/etc/cron.d").join(name)),
        FileKind::Unit => {
            let p = Path::new(UNIT_DIR).join(name);
            let regular = std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_file());
            if !regular {
                return Err(format!(
                    "{} yönetici tarafından oluşturulmuş bir dosya değil; silinemez",
                    p.display()
                ));
            }
            let _ = sh("systemctl", &["disable", "--now", name]);
            let r = remove(&p);
            reload()?;
            r
        }
        FileKind::UnitDropin => {
            let p = dropin(name);
            let r = remove(&p);
            if let Some(d) = p.parent() {
                let _ = std::fs::remove_dir(d);
            }
            reload()?;
            r
        }
    }
}

fn remove(p: &Path) -> Result<String, String> {
    let saved = unix::backup(p).ok_or_else(|| format!("{} bulunamadı", p.display()))?;
    std::fs::remove_file(p).map_err(|e| e.to_string())?;
    Ok(format!("{} silindi (yedek: {})", p.display(), saved.display()))
}
