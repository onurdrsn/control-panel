/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/macos/units.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: launchd job listing and control (`system` and `gui/<uid>`       */
/*            domains).                                                       */
/*                                                                            */
/* ************************************************************************** */

//! launchd job listing and control (`system` and `gui/<uid>` domains).

use crate::exec::{TIMEOUT, command, output, run_user};
use crate::fsx;
use cp_core::action::UnitOp;
use cp_core::model::{Scope, Unit, UnitDetail};
use cp_core::parse::launchd;

const SYSTEM_DIRS: &[&str] = &["/Library/LaunchDaemons", "/System/Library/LaunchDaemons"];
const USER_DIRS: &[&str] = &["Library/LaunchAgents", "/Library/LaunchAgents"];

fn uid() -> String {
    run_user("id", &["-u"]).stdout.trim().to_string()
}

fn domain(scope: Scope) -> String {
    if scope == Scope::System { "system".into() } else { format!("gui/{}", uid()) }
}

pub fn list(scope: Scope) -> Result<Vec<Unit>, String> {
    let running = launchd::list(&run_user("launchctl", &["list"]).stdout);
    let disabled = launchd::disabled(&run_user("launchctl", &["print-disabled", &domain(scope)]).stdout);
    let dirs: Vec<std::path::PathBuf> = match scope {
        Scope::System => SYSTEM_DIRS.iter().map(Into::into).collect(),
        Scope::User => USER_DIRS
            .iter()
            .map(|d| if d.starts_with('/') { d.into() } else { crate::paths::home().join(d) })
            .collect(),
    };
    let mut res = Vec::new();
    for f in dirs.iter().flat_map(fsx::entries).filter(|p| p.extension().is_some_and(|e| e == "plist")) {
        let xml = fsx::read(&f);
        let label = launchd::plist_string(&xml, "Label");
        let label =
            if label.is_empty() { fsx::name(&f).trim_end_matches(".plist").to_string() } else { label };
        let run_state = running.iter().find(|r| r.0 == label);
        res.push(Unit {
            description: launchd::plist_program(&xml),
            kind: "service".into(),
            load: if run_state.is_some() { "loaded".into() } else { "not-loaded".into() },
            active: if run_state.is_some_and(|r| r.1 != "-") { "active".into() } else { "inactive".into() },
            sub: run_state.map(|r| format!("çıkış {}", r.2)).unwrap_or_default(),
            file_state: if disabled.contains(&label) { "disabled".into() } else { "enabled".into() },
            name: label,
            scope,
            trigger: String::new(),
        });
    }
    Ok(res)
}

/// `launchctl print` of the job plus the recent unified log lines that mention it.
pub fn detail(scope: Scope, name: &str) -> Result<UnitDetail, String> {
    let target = format!("{}/{name}", domain(scope));
    let p = run_user("launchctl", &["print", &target]);
    if !p.ok {
        return Err(format!("{name}: {}", p.stderr.trim()));
    }
    let field = |k: &str| {
        p.stdout
            .lines()
            .find_map(|l| l.trim().strip_prefix(&format!("{k} = ")).map(str::to_string))
            .unwrap_or_default()
    };
    let props: Vec<(String, String)> =
        [("state", "Durum"), ("pid", "Süreç (PID)"), ("program", "Program"), ("path", "Dosya")]
            .iter()
            .map(|(k, l)| (l.to_string(), field(k)))
            .filter(|(_, v)| !v.is_empty())
            .collect();
    let pred = format!("process == \"{}\"", name.rsplit('.').next().unwrap_or(name));
    let logs = run_user("log", &["show", "--last", "1h", "--style", "compact", "--predicate", &pred]);
    Ok(UnitDetail {
        name: name.to_string(),
        path: field("path"),
        props,
        file: p.stdout,
        logs: logs
            .stdout
            .lines()
            .rev()
            .take(200)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n"),
        dropin: String::new(),
    })
}

/// launchctl invocations for one operation (on/off now-and-at-boot need two).
fn launchctl_args(op: UnitOp, target: &str) -> Vec<Vec<String>> {
    let one = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    match op {
        UnitOp::Start => vec![one(&["kickstart", target])],
        UnitOp::Restart => vec![one(&["kickstart", "-k", target])],
        UnitOp::Stop => vec![one(&["kill", "SIGTERM", target])],
        UnitOp::Enable => vec![one(&["enable", target])],
        UnitOp::Disable => vec![one(&["disable", target])],
        UnitOp::EnableNow => vec![one(&["enable", target]), one(&["kickstart", target])],
        UnitOp::DisableNow => vec![one(&["disable", target]), one(&["kill", "SIGTERM", target])],
        // launchd keeps no failed latch; printing the job is a harmless no-op.
        UnitOp::ResetFailed => vec![one(&["print", target])],
    }
}

fn run_all(calls: Vec<Vec<String>>, user: bool) -> crate::exec::Output {
    let mut last = crate::exec::Output::default();
    for a in calls {
        let refs: Vec<&str> = a.iter().map(String::as_str).collect();
        last = if user {
            run_user("launchctl", &refs)
        } else {
            output(command("launchctl", &refs, true), TIMEOUT)
        };
        if !last.ok {
            break;
        }
    }
    last
}

fn finish(o: crate::exec::Output, op: UnitOp, name: &str) -> Result<String, String> {
    if o.ok {
        Ok(format!("{name}: {} tamamlandı", op.label()))
    } else {
        Err(format!("{name}: {}", o.stderr.trim()))
    }
}

pub fn user_action(op: UnitOp, name: &str) -> Result<String, String> {
    finish(run_all(launchctl_args(op, &format!("{}/{name}", domain(Scope::User))), true), op, name)
}

pub fn root_action(op: UnitOp, name: &str) -> Result<String, String> {
    finish(run_all(launchctl_args(op, &format!("system/{name}")), false), op, name)
}
