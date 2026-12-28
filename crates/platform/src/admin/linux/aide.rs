/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/linux/aide.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: AIDE: ignore a path, or accept the current state as the new     */
/*            baseline and check again.                                       */
/*                                                                            */
/* ************************************************************************** */

//! AIDE: ignore a path, or accept the current state as the new baseline and check again.

use super::super::{sh_in, unix::backup};
use crate::exec::which;
use crate::fsx;
use cp_core::parse::aide::{add_ignore, databases, ignore_rule};
use std::path::Path;
use std::time::Duration;

const CONF: &str = "/etc/aide.conf";
/// The report the collector reads (also written by the nightly check service).
const LOG: &str = "/var/log/aide/son-kontrol.log";
/// A full scan of a desktop system can take many minutes.
const SCAN: Duration = Duration::from_secs(1100);

fn aide() -> String {
    which("aide").unwrap_or_else(|| "/usr/bin/aide".into())
}

/// Add `!<path>` to aide.conf; the configuration is checked and restored if AIDE rejects it.
pub fn ignore(path: &str) -> Result<String, String> {
    let rule = ignore_rule(path).ok_or_else(|| format!("{path} yoksayılamaz (çok geniş ya da geçersiz)"))?;
    let conf = Path::new(CONF);
    let old = std::fs::read_to_string(conf).map_err(|e| format!("{CONF} okunamadı: {e}"))?;
    let Some(new) = add_ignore(&old, &rule) else {
        return Ok(format!("{path} zaten yoksayılıyor"));
    };
    let saved = backup(conf);
    fsx::write_mode(conf, &new, 0o600).map_err(|e| e.to_string())?;
    if let Err(e) = sh_in(&aide(), &["--config-check", "-c", CONF], None, Duration::from_secs(60)) {
        let _ = fsx::write_mode(conf, &old, 0o600);
        return Err(format!("AIDE yapılandırmayı kabul etmedi; geri alındı:\n{e}"));
    }
    let kept = saved.map(|p| format!(" (yedek: {})", p.display())).unwrap_or_default();
    Ok(format!("{path} artık AIDE kontrolünde yoksayılıyor{kept}. Değişikliği görmek için temeli yenileyin."))
}

/// New database from the current files (the old one is kept as `.bak`), then a real check
/// whose report replaces the last one, so the app shows the true state afterwards.
pub fn rebase() -> Result<String, String> {
    let (db_in, db_out) = databases(&fsx::read_lossy(CONF));
    run_aide("--init")?;
    if !Path::new(&db_out).is_file() {
        return Err(format!("AIDE yeni veritabanını yazmadı ({db_out})"));
    }
    if Path::new(&db_in).is_file() {
        std::fs::copy(&db_in, format!("{db_in}.bak")).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&db_out, &db_in).map_err(|e| format!("{db_out} → {db_in}: {e}"))?;
    let report = run_aide("--check")?;
    std::fs::create_dir_all("/var/log/aide").map_err(|e| e.to_string())?;
    fsx::write_mode(Path::new(LOG), &report, 0o600).map_err(|e| e.to_string())?;
    let clean = report.contains("found NO differences") || report.contains("Looks okay");
    Ok(if clean {
        "AIDE temeli yenilendi; yeni kontrol fark bulmadı".into()
    } else {
        "AIDE temeli yenilendi; kontrol sırasında değişen dosyalar var (rapor güncellendi)".into()
    })
}

/// Run AIDE; exit codes 1–7 only mean "differences found", 14 and above are errors.
fn run_aide(mode: &str) -> Result<String, String> {
    let c = crate::exec::command(&aide(), &[mode, "-c", CONF], true);
    let o = crate::exec::output(c, SCAN);
    let code = o.code.unwrap_or(-1);
    if (0..14).contains(&code) {
        Ok(format!("{}{}", o.stdout, o.stderr))
    } else {
        let tail: Vec<&str> = o.stderr.lines().chain(o.stdout.lines()).rev().take(6).collect();
        Err(format!(
            "aide {mode} başarısız ({code}):\n{}",
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        ))
    }
}
