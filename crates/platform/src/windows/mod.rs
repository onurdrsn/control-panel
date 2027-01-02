/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/mod.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows collector: Security event log, Defender, BitLocker,     */
/*            firewall profiles, services, tasks.                             */
/*                                                                            */
/* ************************************************************************** */

//! Windows collector: Security event log, Defender, BitLocker, firewall profiles, services, tasks.

mod activity;
pub mod history;
pub mod programs;
pub mod ps;
mod security;
pub mod snapshot;
pub mod startup;
pub mod units;

use crate::exec::run;
use crate::report::keep_newest;
use cp_core::analysis::brute_groups;
use cp_core::model::{Conn, Feature, Report, SuspProc, Threats};
use cp_core::parse::net::{TcpState, netstat};

/// Sections that have no Windows equivalent.
const UNAVAILABLE: &[Feature] = &[
    Feature::EtcHistory,
    Feature::Audit,
    Feature::Sudo,
    Feature::Integrity,
    Feature::AccessControl,
    Feature::Kernel,
    Feature::Timers,
];

pub fn collect(since: &str, _since_epoch: i64) -> Report {
    let s = since.to_string();
    let h_sec = std::thread::spawn(security::collect);
    let h_fail = std::thread::spawn({
        let s = s.clone();
        move || activity::auth_failures(&s)
    });
    let mut r = Report::default();
    r.activity.logins = activity::logins(since);
    r.activity.packages = activity::packages(since);
    r.activity.packages_total = r.activity.packages.len();
    keep_newest(&mut r.activity.packages);
    r.activity.auth_failures = h_fail.join().unwrap_or_default();
    r.security = h_sec.join().unwrap_or_default();
    r.threats = threats();
    r.threats.brute = brute_groups(&r.activity.auth_failures);
    r.meta.unavailable = UNAVAILABLE.to_vec();
    if !crate::paths::is_root() {
        // The Security event log is closed to ordinary users.
        r.meta.denied = vec![Feature::Logins, Feature::AuthFailures];
    }
    r
}

fn threats() -> Threats {
    let connections = netstat(&run("netstat", &["-an", "-p", "TCP"]), false)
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

/// Processes started from %TEMP% / Downloads.
fn suspicious() -> Vec<SuspProc> {
    ps::json("Get-Process | Where-Object { $_.Path } | Select-Object Id, Path")
        .iter()
        .filter_map(|p| {
            let exe = ps::s(p, "Path");
            let low = exe.to_lowercase();
            let temp = ["\\appdata\\local\\temp\\", "\\windows\\temp\\", "\\downloads\\"]
                .iter()
                .any(|d| low.contains(d));
            temp.then(|| SuspProc {
                pid: ps::s(p, "Id").parse().unwrap_or(0),
                user: String::new(),
                cmdline: exe.clone(),
                exe,
                reason: "Geçici/İndirilenler klasöründen çalışıyor".into(),
            })
        })
        .collect()
}
