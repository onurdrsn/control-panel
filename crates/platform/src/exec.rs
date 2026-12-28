/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/exec.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Process execution with timeouts, a sanitised environment and no */
/*            console flashing on Windows.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Process execution with timeouts, a sanitised environment and no console flashing on Windows.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Captured result of a finished (or killed) command.
#[derive(Debug, Default, Clone)]
pub struct Output {
    pub ok: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Default deadline for any external command.
pub const TIMEOUT: Duration = Duration::from_secs(30);

/// Build a command; `clean` drops the inherited environment (used by the root helper).
pub fn command(cmd: &str, args: &[&str], clean: bool) -> Command {
    let mut c = Command::new(cmd);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if clean && cfg!(unix) {
        c.env_clear().env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin");
    }
    c.env("LC_ALL", "C");
    hide_console(&mut c);
    c
}

#[cfg(windows)]
fn hide_console(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_: &mut Command) {}

/// Spawn and wait up to `timeout`; the child is killed when the deadline passes.
pub fn output(c: Command, timeout: Duration) -> Output {
    output_input(c, None, timeout)
}

/// Like [`output`], writing `input` to the child's stdin first (crontab -, chpasswd …).
pub fn output_input(mut c: Command, input: Option<&str>, timeout: Duration) -> Output {
    if input.is_some() {
        c.stdin(Stdio::piped());
    }
    let Ok(mut child) = c.spawn() else { return Output::default() };
    if let (Some(text), Some(mut w)) = (input.map(str::to_string), child.stdin.take()) {
        std::thread::spawn(move || {
            use std::io::Write;
            let _ = w.write_all(text.as_bytes());
        });
    }
    let take = |r: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut s = Vec::new();
            if let Some(mut r) = r {
                let _ = r.read_to_end(&mut s);
            }
            String::from_utf8_lossy(&s).into_owned()
        })
    };
    let out = take(child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>));
    let err = take(child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>));
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() < timeout => std::thread::sleep(Duration::from_millis(15)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let (stdout, stderr) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    Output {
        ok: status.map(|s| s.success()).unwrap_or(false),
        code: status.and_then(|s| s.code()),
        stdout,
        stderr,
    }
}

/// stdout of a command run with a clean environment (privileged collectors).
pub fn run(cmd: &str, args: &[&str]) -> String {
    output(command(cmd, args, true), TIMEOUT).stdout
}

/// Full result of a command that keeps the user's environment (session bus, DOCKER_HOST …).
pub fn run_user(cmd: &str, args: &[&str]) -> Output {
    output(command(cmd, args, false), TIMEOUT)
}

/// Absolute path of an executable found in the standard system directories or PATH.
pub fn which(name: &str) -> Option<String> {
    let mut dirs: Vec<String> =
        ["/usr/sbin", "/usr/bin", "/sbin", "/bin", "/usr/local/bin", "/opt/homebrew/bin"]
            .iter()
            .map(|s| s.to_string())
            .collect();
    if let Some(p) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&p).map(|p| p.to_string_lossy().into_owned()));
    }
    let exts: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ""] } else { &[""] };
    dirs.iter()
        .flat_map(|d| exts.iter().map(move |e| std::path::Path::new(d).join(format!("{name}{e}"))))
        .find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
}

/// Show a folder in the desktop's file manager (detached; reaped on a helper thread).
pub fn open_folder(dir: &str) -> Result<(), String> {
    let prog = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(prog).arg(dir).spawn().map_err(|e| format!("{prog}: {e}"))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn captures_output_and_status() {
        let o = output(command("sh", &["-c", "echo hi; echo err >&2; exit 3"], false), TIMEOUT);
        assert_eq!((o.stdout.trim(), o.stderr.trim(), o.code, o.ok), ("hi", "err", Some(3), false));
    }

    #[cfg(unix)]
    #[test]
    fn kills_on_timeout() {
        let t = Instant::now();
        let o = output(command("sleep", &["5"], false), Duration::from_millis(200));
        assert!(!o.ok && t.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn missing_binary_is_not_an_error() {
        assert!(!run_user("definitely-not-a-real-binary-xyz", &[]).ok);
    }
}
