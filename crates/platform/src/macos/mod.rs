/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/macos/mod.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: macOS collector: unified log, launchd, Application Firewall/pf, */
/*            SIP, Gatekeeper, FileVault.                                     */
/*                                                                            */
/* ************************************************************************** */

//! macOS collector: unified log, launchd, Application Firewall/pf, SIP, Gatekeeper, FileVault.

mod activity;
mod security;
pub mod startup;
pub mod units;

use crate::report::keep_newest;
use cp_core::analysis::brute_groups;
use cp_core::model::{Conn, Feature, Report, SuspProc, Threats};
use cp_core::parse::net::{TcpState, netstat};

/// Sections that have no macOS equivalent.
const UNAVAILABLE: &[Feature] = &[
    Feature::EtcHistory,
    Feature::Audit,
    Feature::Terminal,
    Feature::Changes,
    Feature::Integrity,
    Feature::AccessControl,
    Feature::Kernel,
    Feature::Timers,
];

pub fn collect(since: &str, _since_epoch: i64) -> Report {
    let h_sec = std::thread::spawn(security::collect);
    let mut r = Report::default();
    r.activity.logins = activity::logins(since);
    r.activity.auth_failures = activity::auth_failures(since);
    r.activity.sudo = activity::sudo(since);
    keep_newest(&mut r.activity.sudo);
    r.activity.packages = activity::packages(since);
    r.activity.packages_total = r.activity.packages.len();
    r.security = h_sec.join().unwrap_or_default();
    r.threats = threats();
    r.threats.brute = brute_groups(&r.activity.auth_failures);
    r.meta.unavailable = UNAVAILABLE.to_vec();
    r
}

fn threats() -> Threats {
    let text = crate::exec::run("netstat", &["-an", "-p", "tcp"]);
    let connections = netstat(&text, true)
        .into_iter()
        .filter(|e| e.state != TcpState::Listen)
        .map(|e| Conn {
            proto: "tcp".into(),
            state: format!("{:?}", e.state),
            local: format!("{}:{}", e.local_ip, e.local_port),
            remote: format!("{}:{}", e.remote_ip, e.remote_port),
            remote_ip: e.remote_ip,
            process: String::new(),
        })
        .collect();
    Threats { connections, suspicious: suspicious(), ..Default::default() }
}

/// Processes whose executable lives in a temporary directory.
fn suspicious() -> Vec<SuspProc> {
    crate::exec::run("ps", &["-axo", "pid=,user=,comm="])
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let (pid, user) = (it.next()?.parse().ok()?, it.next()?.to_string());
            let exe = it.collect::<Vec<_>>().join(" ");
            let temp = ["/tmp/", "/private/tmp/", "/private/var/folders/"].iter().any(|d| exe.starts_with(d));
            temp.then(|| SuspProc {
                pid,
                user,
                cmdline: exe.clone(),
                exe,
                reason: "Geçici klasörden çalışıyor".into(),
            })
        })
        .collect()
}
