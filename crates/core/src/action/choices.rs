/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/choices.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Values a setting may be switched to from the GUI: sysctl keys   */
/*            and sshd options.                                               */
/*                                                                            */
/* ************************************************************************** */

//! Values a setting may be switched to from the GUI: sysctl keys and sshd options.
//!
//! The helper accepts a change only when the key and the value are listed here,
//! so the GUI can never be used to write arbitrary kernel or SSH configuration.

/// Wrong passwords before a Windows account is locked (0 = never), and for how many minutes.
pub const LOCKOUT: &[u32] = &[0, 5, 10];
pub const LOCKOUT_MINUTES: u32 = 15;

/// (dotted sysctl key, allowed values, value that cannot be undone until reboot)
const SYSCTL: &[(&str, &[&str], Option<&str>)] = &[
    ("kernel.randomize_va_space", &["2", "1", "0"], None),
    ("kernel.kptr_restrict", &["1", "2", "0"], None),
    ("kernel.dmesg_restrict", &["1", "0"], None),
    ("kernel.yama.ptrace_scope", &["1", "2", "0", "3"], Some("3")),
    ("kernel.unprivileged_bpf_disabled", &["2", "1", "0"], Some("1")),
    ("kernel.sysrq", &["0", "176", "1"], None),
    ("kernel.kexec_load_disabled", &["1"], Some("1")),
    ("fs.protected_symlinks", &["1", "0"], None),
    ("fs.protected_hardlinks", &["1", "0"], None),
    ("fs.protected_fifos", &["1", "2", "0"], None),
    ("fs.protected_regular", &["1", "2", "0"], None),
    ("fs.suid_dumpable", &["0", "1", "2"], None),
    ("net.ipv4.tcp_syncookies", &["1", "0"], None),
    ("net.ipv4.conf.all.rp_filter", &["1", "2", "0"], None),
    ("net.ipv4.conf.all.accept_redirects", &["0", "1"], None),
    ("net.ipv4.conf.all.send_redirects", &["0", "1"], None),
    ("net.ipv4.conf.all.accept_source_route", &["0", "1"], None),
    ("net.ipv4.conf.all.log_martians", &["1", "0"], None),
    ("net.ipv4.icmp_echo_ignore_broadcasts", &["1", "0"], None),
    ("net.ipv4.ip_forward", &["0", "1"], None),
];

/// (lowercase sshd -T key, canonical config keyword, allowed values; the first is the secure one)
const SSHD: &[(&str, &str, &[&str])] = &[
    ("permitrootlogin", "PermitRootLogin", &["no", "prohibit-password", "yes"]),
    ("passwordauthentication", "PasswordAuthentication", &["no", "yes"]),
    ("kbdinteractiveauthentication", "KbdInteractiveAuthentication", &["no", "yes"]),
    ("permitemptypasswords", "PermitEmptyPasswords", &["no", "yes"]),
    ("pubkeyauthentication", "PubkeyAuthentication", &["yes", "no"]),
    ("maxauthtries", "MaxAuthTries", &["3", "4", "6", "10"]),
    ("x11forwarding", "X11Forwarding", &["no", "yes"]),
    ("allowtcpforwarding", "AllowTcpForwarding", &["no", "local", "yes"]),
];

/// Values the kernel key may take; empty when the key is not editable.
pub fn sysctl_choices(key: &str) -> &'static [&'static str] {
    SYSCTL.iter().find(|(k, ..)| *k == key).map(|(_, v, _)| *v).unwrap_or(&[])
}

/// Whether writing `value` to `key` is a one-way change until the next reboot.
pub fn sysctl_irreversible(key: &str, value: &str) -> bool {
    SYSCTL.iter().any(|(k, _, one_way)| *k == key && *one_way == Some(value))
}

/// Allowed values of an sshd option (lowercase key as printed by `sshd -T`).
pub fn sshd_choices(key: &str) -> &'static [&'static str] {
    SSHD.iter().find(|(k, ..)| *k == key).map(|(_, _, v)| *v).unwrap_or(&[])
}

/// Config-file spelling of an sshd option.
pub fn sshd_keyword(key: &str) -> Option<&'static str> {
    SSHD.iter().find(|(k, ..)| *k == key).map(|(_, c, _)| *c)
}

/// Accepted kernel lockdown modes (writing one is irreversible until reboot).
pub const LOCKDOWN: &[&str] = &["integrity", "confidentiality"];

/// firewalld `--set-log-denied` values.
pub const LOG_DENIED: &[&str] = &["all", "unicast", "broadcast", "multicast", "off"];
