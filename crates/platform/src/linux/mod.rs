/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/mod.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Linux collector: audit trail, journal, systemd,                 */
/*            AppArmor/SELinux, firewalld/ufw/nft, procfs.                    */
/*                                                                            */
/* ************************************************************************** */

//! Linux collector: audit trail, journal, systemd, AppArmor/SELinux, firewalld/ufw/nft, procfs.

mod access;
mod activity;
mod audit;
pub mod firewall;
mod journal;
mod security;
mod services;
pub mod startup;
mod system;
mod threats;
pub mod units;

use crate::report::keep_newest;
use crate::unix::Users;
use cp_core::analysis::brute_groups;
use cp_core::model::{Activity, Report};

/// Build a complete report; independent sources run on worker threads.
pub fn collect(since: &str, since_epoch: i64) -> Report {
    let users = Users::load(&crate::fsx::read("/etc/passwd"));
    let s = since.to_string();
    let h_fail = std::thread::spawn({
        let s = s.clone();
        move || activity::auth_failures(&s)
    });
    let h_sudo = std::thread::spawn({
        let s = s.clone();
        move || activity::sudo_cmds(&s)
    });
    let h_kern = std::thread::spawn({
        let s = s.clone();
        move || threats::kernel_events(&s)
    });
    let h_sec = std::thread::spawn(security::collect);
    let au = audit::collect(since_epoch, &users);
    let mut fails = h_fail.join().unwrap_or_default();
    merge_audit_failures(&mut fails, au.auth.clone());
    let mut r = Report { security: h_sec.join().unwrap_or_default(), ..Default::default() };
    r.activity = activity(since, &au, fails, h_sudo.join().unwrap_or_default());
    r.threats = threats::collect(&users, &au, h_kern.join().unwrap_or_default());
    r.threats.brute = brute_groups(&r.activity.auth_failures);
    r.meta.unavailable = unavailable(&r);
    r
}

fn activity(
    since: &str,
    au: &cp_core::parse::audit::AuditOut,
    fails: Vec<cp_core::model::AuthFail>,
    mut sudo: Vec<cp_core::model::SudoCmd>,
) -> Activity {
    let mut terminal = au.terminal.clone();
    let terminal_total = terminal.len();
    keep_newest(&mut terminal);
    keep_newest(&mut sudo);
    let mut packages = activity::packages(since);
    let packages_total = packages.len();
    keep_newest(&mut packages);
    Activity {
        system: Default::default(),
        programs: Vec::new(),
        logins: activity::logins(since),
        sessions: activity::sessions(),
        auth_failures: fails,
        sudo,
        terminal,
        terminal_total,
        changes: au.changes.clone(),
        packages,
        packages_total,
        etc: activity::etc_history(since),
        integrity: activity::aide(),
    }
}

/// Audit failures are added only when the journal has no matching entry (±3 s, same user).
fn merge_audit_failures(fails: &mut Vec<cp_core::model::AuthFail>, audit: Vec<cp_core::model::AuthFail>) {
    for a in audit {
        let dup = fails.iter().any(|f| {
            (f.epoch - a.epoch).abs() <= 3 && (f.user == a.user || f.user.is_empty() || a.user.is_empty())
        });
        if !dup {
            fails.push(a);
        }
    }
    fails.sort_by_key(|f| f.epoch);
}

fn unavailable(r: &Report) -> Vec<cp_core::model::Feature> {
    use cp_core::model::Feature::*;
    let mut v = Vec::new();
    if !std::path::Path::new("/var/log/audit").is_dir() {
        v.extend([Audit, Terminal, Changes]);
    }
    if r.security.firewalls.iter().all(|f| !f.installed) {
        v.push(Firewall);
    }
    if r.security.ssh.len() <= 1 {
        v.push(Ssh);
    }
    v
}
