/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/helper/src/cli.rs                                        */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Argument parsing, input/output file handling and caller         */
/*            identification for the privileged helper.                       */
/*                                                                            */
/* ************************************************************************** */

//! Argument parsing, input/output file handling and caller identification for the privileged helper.

use cp_core::action::{Priv, USAGE as ADMIN_USAGE};
use std::path::{Path, PathBuf};

pub fn usage() -> String {
    format!(
        "kullanım:\n  control-panel-helper collect [--since \"YYYY-MM-DD HH:MM:SS\"] [--out DOSYA]\n  \
         control-panel-helper <yönetim komutu> [--input DOSYA] [--caller KULLANICI] [--out DOSYA]\n\n{ADMIN_USAGE}"
    )
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Collect {
        since: String,
    },
    Admin(Priv),
    /// Install a newer .deb/.rpm of this program (never in the Store edition).
    #[cfg(all(target_os = "linux", not(feature = "store")))]
    Update,
}

#[derive(Debug, PartialEq)]
pub struct Request {
    pub command: Command,
    pub out: Option<PathBuf>,
    pub input: Option<PathBuf>,
    pub package: Option<PathBuf>,
    pub caller: String,
}

/// Default window: since local midnight.
fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d 00:00:00").to_string()
}

/// Split off the options, then parse the command.
pub fn parse(args: &[String]) -> Result<Request, String> {
    let mut rest: Vec<String> = Vec::new();
    let (mut out, mut since, mut input, mut caller) = (None, None, None, String::new());
    let mut package = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("{a} değer ister"));
        match a.as_str() {
            "--out" => out = Some(validate_out(&value()?)?),
            "--since" => since = Some(value()?),
            "--input" => input = Some(PathBuf::from(value()?)),
            "--package" => package = Some(PathBuf::from(value()?)),
            "--caller" => caller = value()?,
            _ => rest.push(a.clone()),
        }
    }
    let command = match rest.first().map(String::as_str) {
        Some("collect") if rest.len() == 1 => Command::Collect { since: since.unwrap_or_else(today) },
        #[cfg(all(target_os = "linux", not(feature = "store")))]
        Some("update") if rest.len() == 1 => Command::Update,
        Some(_) => Command::Admin(Priv::parse(&rest)?),
        None => return Err("komut yok".into()),
    };
    Ok(Request { command, out, input, package, caller })
}

/// Output files must be fresh paths in the system temp directory (no overwriting as admin).
fn validate_out(p: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(p);
    let tmp = std::env::temp_dir();
    let parent_ok = path.parent().is_some_and(|d| same_dir(d, &tmp));
    let name_ok = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("control-panel-"));
    if !parent_ok || !name_ok || path.exists() {
        return Err(format!("izin verilmeyen çıktı yolu: {p}"));
    }
    Ok(path)
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// Input files: our own naming, a regular file (never a link), small, and owned by the caller.
pub fn read_input(p: &Path) -> Result<String, String> {
    let name_ok = p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("control-panel-in-"));
    let meta = std::fs::symlink_metadata(p).map_err(|e| format!("girdi okunamadı: {e}"))?;
    if !p.is_absolute() || !name_ok || !meta.file_type().is_file() || meta.len() > 512 * 1024 {
        return Err(format!("izin verilmeyen girdi dosyası: {}", p.display()));
    }
    owner_check(&meta)?;
    std::fs::read_to_string(p).map_err(|e| format!("girdi okunamadı: {e}"))
}

#[cfg(target_os = "linux")]
fn owner_check(meta: &std::fs::Metadata) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    match std::env::var("PKEXEC_UID").ok().and_then(|u| u.parse::<u32>().ok()) {
        Some(uid) if meta.uid() != uid => Err("girdi dosyası çağıran kullanıcıya ait değil".into()),
        _ => Ok(()),
    }
}

#[cfg(not(target_os = "linux"))]
fn owner_check(_: &std::fs::Metadata) -> Result<(), String> {
    Ok(())
}

/// Login name of the person who authorised the call (pkexec tells us; otherwise `--caller`).
pub fn caller(given: &str) -> String {
    let uid = std::env::var("PKEXEC_UID").ok();
    let from_uid = uid.and_then(|u| {
        std::fs::read_to_string("/etc/passwd").ok()?.lines().find_map(|l| {
            let f: Vec<&str> = l.split(':').collect();
            (f.get(2) == Some(&u.as_str())).then(|| f[0].to_string())
        })
    });
    from_uid.unwrap_or_else(|| given.to_string())
}

/// Create the file exclusively, so an attacker-planted link is never followed.
pub fn write_out(p: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(p)?;
    f.write_all(text.as_bytes())
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
