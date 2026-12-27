/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/unix.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Administrator actions shared by Linux and macOS: sudoers files, */
/*            killing processes, SSH keys.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Administrator actions shared by Linux and macOS: sudoers files, killing processes, SSH keys.

use super::{Ctx, sh};
use crate::exec::which;
use crate::fsx;
use cp_core::edit::files::{edit_keys, key_parts};
use cp_core::edit::sudoers::new_problems;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

const BACKUP_DIR: &str = "/var/lib/control-panel/backup";

/// Copy `p` into the backup directory (timestamped); returns the copy, if the file existed.
pub fn backup(p: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(p).ok()?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dest = Path::new(BACKUP_DIR).join(format!("{}.{stamp}", fsx::name(p)));
    fsx::write_mode(&dest, &text, 0o400).ok().map(|_| dest)
}

fn visudo() -> String {
    which("visudo").unwrap_or_else(|| "/usr/sbin/visudo".into())
}

/// Output of `visudo -c` for the whole configuration (problems go to stderr, "parsed OK" to stdout).
fn visudo_all() -> String {
    let o = crate::exec::output(
        crate::exec::command(&visudo(), &["-c"], true),
        std::time::Duration::from_secs(60),
    );
    format!("{}\n{}", o.stdout, o.stderr)
}

/// Check the whole configuration against the state before the change: only new problems fail.
fn still_valid(before: &str) -> Result<(), String> {
    let new = new_problems(before, &visudo_all());
    if new.is_empty() { Ok(()) } else { Err(new.join("\n")) }
}

fn sudoers_path(name: &str) -> PathBuf {
    if name == "sudoers" { PathBuf::from("/etc/sudoers") } else { Path::new("/etc/sudoers.d").join(name) }
}

/// Replace a sudoers file. The new text is checked with `visudo -cf` first, the whole
/// configuration again afterwards; any failure restores the previous file.
pub fn sudoers_write(name: &str, ctx: &Ctx) -> Result<String, String> {
    let text = ctx.input()?;
    let path = sudoers_path(name);
    let probe = Path::new("/etc").join(format!(".cp-sudoers-check-{}", std::process::id()));
    fsx::write_mode(&probe, text, 0o440).map_err(|e| e.to_string())?;
    let check = sh(&visudo(), &["-cf", &probe.to_string_lossy()]);
    let _ = std::fs::remove_file(&probe);
    check.map_err(|e| format!("sudoers sözdizimi hatalı, kaydedilmedi:\n{e}"))?;
    let before = visudo_all();
    let saved = backup(&path);
    fsx::write_mode(&path, text, 0o440).map_err(|e| e.to_string())?;
    if let Err(e) = still_valid(&before) {
        restore(&path, saved.as_deref());
        return Err(format!("Toplam sudo yapılandırması bozulacaktı; geri alındı:\n{e}"));
    }
    Ok(format!("{} kaydedildi (visudo ile doğrulandı)", path.display()))
}

fn restore(path: &Path, saved: Option<&Path>) {
    match saved.and_then(|s| std::fs::read_to_string(s).ok()) {
        Some(old) => {
            let _ = fsx::write_mode(path, &old, 0o440);
        }
        None => {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Delete a drop-in (never the main `/etc/sudoers`).
pub fn sudoers_delete(name: &str) -> Result<String, String> {
    if name == "sudoers" {
        return Err("Ana /etc/sudoers dosyası silinemez; kuralları tek tek kaldırın.".into());
    }
    let path = sudoers_path(name);
    let before = visudo_all();
    let saved = backup(&path).ok_or_else(|| format!("{} bulunamadı", path.display()))?;
    std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    if let Err(e) = still_valid(&before) {
        restore(&path, Some(&saved));
        return Err(format!("Silme sudo yapılandırmasını bozacaktı; geri alındı:\n{e}"));
    }
    Ok(format!("{} silindi (yedek: {})", path.display(), saved.display()))
}

/// Terminate a process after checking it is still the one the user saw (PID reuse).
pub fn kill(pid: u32, comm: &str) -> Result<String, String> {
    let current = process_name(pid).ok_or_else(|| format!("PID {pid} artık çalışmıyor"))?;
    if !comm.starts_with(current.trim()) && !current.trim().starts_with(comm) {
        return Err(format!("PID {pid} artık başka bir program ({current}); durdurulmadı"));
    }
    let p = pid.to_string();
    sh("kill", &["-TERM", &p])?;
    for _ in 0..30 {
        if process_name(pid).is_none() {
            return Ok(format!("{comm} (PID {pid}) durduruldu"));
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    sh("kill", &["-KILL", &p])?;
    Ok(format!("{comm} (PID {pid}) zorla durduruldu"))
}

fn process_name(pid: u32) -> Option<String> {
    if cfg!(target_os = "linux") {
        std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()
    } else {
        sh("ps", &["-p", &pid.to_string(), "-o", "comm="]).ok().filter(|s| !s.trim().is_empty())
    }
    .map(|s| s.trim().rsplit('/').next().unwrap_or("").to_string())
}

/// Home directory of an account.
pub fn home_of(user: &str) -> Option<PathBuf> {
    let passwd = fsx::read("/etc/passwd");
    let from_passwd = passwd.lines().find_map(|l| {
        let f: Vec<&str> = l.split(':').collect();
        (f.first() == Some(&user)).then(|| f.get(5).map(PathBuf::from)).flatten()
    });
    from_passwd
        .or_else(|| cfg!(target_os = "macos").then(|| Path::new("/Users").join(user)))
        .filter(|p| p.is_dir())
}

/// Add (`add` = Some(line)) or remove (`body`) a key in a user's authorized_keys.
pub fn ssh_key(user: &str, add: Option<&str>, body: Option<&str>) -> Result<String, String> {
    if let Some(l) = add {
        key_parts(l).ok_or("Bu bir SSH açık anahtarı gibi görünmüyor (ssh-ed25519 AAAA… biçimi)")?;
    }
    let home = home_of(user).ok_or_else(|| format!("{user} kullanıcısının ev klasörü bulunamadı"))?;
    let dir = home.join(".ssh");
    let file = dir.join("authorized_keys");
    let meta = std::fs::metadata(&home).map_err(|e| e.to_string())?;
    let next = edit_keys(&fsx::read(&file), add, body);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fsx::write_mode(&file, &next, 0o600).map_err(|e| e.to_string())?;
    for p in [&dir, &file] {
        std::os::unix::fs::chown(p, Some(meta.uid()), Some(meta.gid())).map_err(|e| e.to_string())?;
    }
    let _ = sh("chmod", &["700", &dir.to_string_lossy()]);
    Ok(format!("{}: {} güncellendi", user, file.display()))
}
