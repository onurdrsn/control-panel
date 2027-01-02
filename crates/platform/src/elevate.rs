/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/elevate.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Runs the privileged helper with the platform's native consent   */
/*            prompt.                                                         */
/*                                                                            */
/* ************************************************************************** */

//! Runs the privileged helper with the platform's native consent prompt.
//!
//! * Linux   — `pkexec` (polkit dialog, helper must be root-owned at a fixed path)
//! * macOS   — `osascript … with administrator privileges`
//! * Windows — `Start-Process -Verb RunAs` (UAC prompt)
//!
//! The Microsoft Store edition (`store` feature) never elevates: it collects what the current user
//! can read and refuses every administrator action.

use crate::exec::{command, output};
use crate::paths;
use std::time::Duration;

/// Built as the Microsoft Store edition?
pub const STORE: bool = cfg!(feature = "store");

/// Shown instead of running anything the Store edition must not do.
pub const STORE_REFUSAL: &str = "Bu işlem Microsoft Store sürümünde yok; GitHub'daki tam sürümü gerektirir.";

/// Why an elevated call did not produce output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElevError {
    /// The user closed or denied the password / consent prompt.
    Cancelled,
    /// The helper is not installed where the GUI expects it.
    Missing(String),
    /// The helper ran but failed.
    Failed(String),
    /// Administrator actions are left out of the Store edition.
    StoreEdition,
}

impl std::fmt::Display for ElevError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ElevError::Cancelled => write!(f, "Yetki verilmedi — şifre penceresi kapatıldı veya reddedildi."),
            ElevError::Missing(p) => write!(f, "Yetkili yardımcı bulunamadı: {p}\nKurulum: make install"),
            ElevError::Failed(e) => write!(f, "Yardımcı hata verdi:\n{e}"),
            ElevError::StoreEdition => write!(f, "{STORE_REFUSAL}"),
        }
    }
}

/// Long deadline: the user may take a while to type a password, and installs take time.
const ELEVATED_TIMEOUT: Duration = Duration::from_secs(2400);

/// Run `helper <args…>` elevated and return its stdout.
pub fn run_helper(args: &[String]) -> Result<String, ElevError> {
    run_helper_at(&paths::helper(), args)
}

/// Run the helper with private content: it is written to a fresh 0600 temp file passed as `--input`
/// and removed afterwards, so it never appears on a command line.
pub fn run_helper_input(args: &[String], input: Option<&str>) -> Result<String, ElevError> {
    run_helper_input_at(&paths::helper(), args, input)
}

/// Same as [`run_helper_input`] with an explicit helper path.
pub fn run_helper_input_at(
    helper: &std::path::Path,
    args: &[String],
    input: Option<&str>,
) -> Result<String, ElevError> {
    let Some(text) = input else { return run_helper_at(helper, args) };
    let path = std::env::temp_dir().join(format!("control-panel-in-{}-{}", std::process::id(), stamp()));
    write_private(&path, text).map_err(|e| ElevError::Failed(format!("geçici dosya yazılamadı: {e}")))?;
    let mut full = args.to_vec();
    full.extend(["--input".to_string(), path.to_string_lossy().into_owned()]);
    let r = run_helper_at(helper, &full);
    let _ = std::fs::remove_file(&path);
    r
}

fn stamp() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

fn write_private(p: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(p)?.write_all(text.as_bytes())
}

/// Same as [`run_helper`] with an explicit helper path.
pub fn run_helper_at(helper: &std::path::Path, args: &[String]) -> Result<String, ElevError> {
    if !helper.is_file() {
        return Err(ElevError::Missing(helper.display().to_string()));
    }
    let helper = helper.to_string_lossy();
    if STORE { plain_run(&helper, args) } else { platform_run(&helper, args) }
}

/// Store edition: run the collector with the user's own rights, refuse everything else.
fn plain_run(helper: &str, args: &[String]) -> Result<String, ElevError> {
    if args.first().map(String::as_str) != Some("collect") {
        return Err(ElevError::StoreEdition);
    }
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let o = output(command(helper, &a, false), ELEVATED_TIMEOUT);
    if o.ok { Ok(o.stdout) } else { Err(ElevError::Failed(o.stderr)) }
}

#[cfg(target_os = "linux")]
fn platform_run(helper: &str, args: &[String]) -> Result<String, ElevError> {
    let mut a: Vec<&str> = vec![helper];
    a.extend(args.iter().map(String::as_str));
    let o = output(command("pkexec", &a, false), ELEVATED_TIMEOUT);
    match o.code {
        Some(0) => Ok(o.stdout),
        Some(126) | Some(127) => Err(ElevError::Cancelled),
        _ => Err(ElevError::Failed(o.stderr)),
    }
}

#[cfg(not(target_os = "linux"))]
fn platform_run(helper: &str, args: &[String]) -> Result<String, ElevError> {
    let out = std::env::temp_dir().join(format!("control-panel-{}-{}.json", std::process::id(), nonce()));
    let mut full: Vec<String> = args.to_vec();
    full.extend(["--out".to_string(), out.to_string_lossy().into_owned()]);
    let o = output(launcher(helper, &full), ELEVATED_TIMEOUT);
    let text = std::fs::read_to_string(&out);
    let _ = std::fs::remove_file(&out);
    match text {
        Ok(t) if o.ok => Ok(t),
        _ if cancelled(&o.stderr) => Err(ElevError::Cancelled),
        Ok(t) => Err(ElevError::Failed(if o.stderr.is_empty() { t } else { o.stderr })),
        Err(_) => Err(ElevError::Failed(o.stderr)),
    }
}

#[cfg(not(target_os = "linux"))]
fn nonce() -> u128 {
    stamp()
}

#[cfg(not(target_os = "linux"))]
fn cancelled(stderr: &str) -> bool {
    let s = stderr.to_lowercase();
    s.contains("-128")
        || s.contains("user canceled")
        || s.contains("canceled by the user")
        || s.contains("iptal")
}

/// Single-quote for POSIX shells.
pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// Single-quote for PowerShell.
pub fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

#[cfg(target_os = "macos")]
fn launcher(helper: &str, args: &[String]) -> std::process::Command {
    let line: Vec<String> =
        std::iter::once(helper.to_string()).chain(args.iter().cloned()).map(|a| sh_quote(&a)).collect();
    let script = line.join(" ").replace('\\', "\\\\").replace('"', "\\\"");
    let apple = format!("do shell script \"{script}\" with administrator privileges");
    command("osascript", &["-e", &apple], false)
}

#[cfg(windows)]
fn launcher(helper: &str, args: &[String]) -> std::process::Command {
    let list: Vec<String> = args.iter().map(|a| ps_quote(&format!("\"{a}\""))).collect();
    let ps = format!(
        "$p = Start-Process -FilePath {} -ArgumentList @({}) -Verb RunAs -WindowStyle Hidden -Wait -PassThru; \
            exit $p.ExitCode",
        ps_quote(helper),
        list.join(",")
    );
    command("powershell", &["-NoProfile", "-NonInteractive", "-Command", &ps], false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_is_injection_safe() {
        assert_eq!(sh_quote("a'b"), r"'a'\''b'");
        assert_eq!(ps_quote("C:\\it's"), "'C:\\it''s'");
    }

    #[test]
    fn store_edition_only_collects() {
        let r = plain_run("/nonexistent/cp-helper", &["admin".to_string()]);
        assert_eq!(r, Err(ElevError::StoreEdition));
        let r = plain_run("/nonexistent/cp-helper", &["collect".to_string()]);
        assert!(matches!(r, Err(ElevError::Failed(_))));
    }

    #[test]
    fn missing_helper_is_reported() {
        let r = run_helper_at(std::path::Path::new("/nonexistent/cp-helper"), &[]);
        assert!(matches!(r, Err(ElevError::Missing(_))));
    }
}
