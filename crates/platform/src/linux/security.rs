/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/security.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Assembles the Linux security snapshot from sudoers, accounts,   */
/*            SSH, sysctl, ports, schedules.                                  */
/*                                                                            */
/* ************************************************************************** */

//! Assembles the Linux security snapshot from sudoers, accounts, SSH, sysctl, ports, schedules.

use super::{access, firewall, services, system};
use crate::exec::{run, which};
use crate::fsx::read;
use crate::manage;
use cp_core::model::{Account, Security, Setting, SshKey};
use cp_core::parse::{accounts, net, sshd, sysctl, systemd};

pub fn collect() -> Security {
    let (sudoers, sudoers_files) = crate::unix::sudoers::collect();
    let (accounts, admins) = accounts::parse(&read("/etc/passwd"), &read("/etc/shadow"), &read("/etc/group"));
    let access = access::collect();
    let (ssh, ssh_keys) = ssh(&accounts);
    Security {
        system: system::collect(&access),
        kernel: sysctl::evaluate(|k| read(format!("/proc/sys/{k}"))),
        firewalls: firewall::collect(),
        services: services::collect(),
        ports: net::ss_listen(&run("ss", &["-tulpnH"])),
        cron: crate::unix::cron::collect(),
        timers: systemd::timers(&run("systemctl", &["list-timers", "--all", "-o", "json"]), false),
        startup: manage::startup::system_items(&accounts),
        audit_rules: run("auditctl", &["-l"]).lines().map(String::from).collect(),
        sudoers,
        sudoers_files,
        admins,
        access,
        accounts,
        ssh,
        ssh_keys,
        lockout: None,
    }
}

fn ssh(accounts: &[Account]) -> (Vec<Setting>, Vec<SshKey>) {
    let unit = ["sshd.service", "ssh.service"]
        .into_iter()
        .map(|u| run("systemctl", &["is-active", u]).trim().to_string())
        .find(|s| s == "active")
        .unwrap_or_else(|| "inactive".into());
    let t = which("sshd").map(|b| run(&b, &["-T"])).unwrap_or_default();
    let keys = accounts
        .iter()
        .flat_map(|a| {
            ["authorized_keys", "authorized_keys2"].into_iter().flat_map(move |f| {
                let p = format!("{}/.ssh/{f}", a.home);
                sshd::authorized_keys(&a.name, &p, &read(&p))
            })
        })
        .collect();
    (sshd::evaluate(&t, &unit), keys)
}
