/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/catalog.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Catalog of installable security tools and their package names   */
/*            per package manager.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Catalog of installable security tools and their package names per package manager.

use super::install::PkgManager::*;
use super::install::Tool;

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "fail2ban",
        title: "fail2ban",
        units: &["fail2ban.service"],
        packages: &[
            (Apt, &["fail2ban"]),
            (Dnf, &["fail2ban"]),
            (Yum, &["fail2ban"]),
            (Zypper, &["fail2ban"]),
            (Pacman, &["fail2ban"]),
            (Apk, &["fail2ban"]),
            (Brew, &["fail2ban"]),
        ],
    },
    Tool {
        id: "auditd",
        title: "auditd",
        units: &["auditd.service"],
        packages: &[
            (Apt, &["auditd"]),
            (Dnf, &["audit"]),
            (Yum, &["audit"]),
            (Zypper, &["audit"]),
            (Pacman, &["audit"]),
            (Apk, &["audit"]),
        ],
    },
    Tool {
        id: "firewalld",
        title: "firewalld",
        units: &["firewalld.service"],
        packages: &[
            (Apt, &["firewalld"]),
            (Dnf, &["firewalld"]),
            (Yum, &["firewalld"]),
            (Zypper, &["firewalld"]),
            (Pacman, &["firewalld"]),
        ],
    },
    Tool {
        id: "ufw",
        title: "UFW",
        units: &["ufw.service"],
        packages: &[(Apt, &["ufw"]), (Dnf, &["ufw"]), (Pacman, &["ufw"]), (Apk, &["ufw"])],
    },
    Tool {
        id: "apparmor",
        title: "AppArmor",
        units: &["apparmor.service"],
        packages: &[
            (Apt, &["apparmor", "apparmor-utils"]),
            (Zypper, &["apparmor-parser", "apparmor-utils", "apparmor-profiles"]),
            (Pacman, &["apparmor"]),
        ],
    },
    Tool {
        id: "aide",
        title: "AIDE",
        units: &["aide-kontrol.timer", "aidecheck.timer", "dailyaidecheck.timer"],
        packages: &[
            (Apt, &["aide"]),
            (Dnf, &["aide"]),
            (Yum, &["aide"]),
            (Zypper, &["aide"]),
            (Pacman, &["aide"]),
            (Apk, &["aide"]),
        ],
    },
    Tool {
        id: "etckeeper",
        title: "etckeeper",
        units: &["etckeeper.timer"],
        packages: &[
            (Apt, &["etckeeper"]),
            (Dnf, &["etckeeper"]),
            (Zypper, &["etckeeper"]),
            (Pacman, &["etckeeper"]),
        ],
    },
    Tool {
        id: "clamav",
        title: "ClamAV",
        units: &["clamd.service", "clamav-daemon.service"],
        packages: &[
            (Apt, &["clamav", "clamav-daemon"]),
            (Dnf, &["clamav", "clamd", "clamav-update"]),
            (Zypper, &["clamav"]),
            (Pacman, &["clamav"]),
            (Apk, &["clamav"]),
            (Brew, &["clamav"]),
        ],
    },
    Tool {
        id: "usbguard",
        title: "USBGuard",
        units: &["usbguard.service"],
        packages: &[
            (Apt, &["usbguard"]),
            (Dnf, &["usbguard"]),
            (Zypper, &["usbguard"]),
            (Pacman, &["usbguard"]),
        ],
    },
    Tool {
        id: "rkhunter",
        title: "rkhunter",
        units: &["rkhunter.timer"],
        packages: &[
            (Apt, &["rkhunter"]),
            (Dnf, &["rkhunter"]),
            (Yum, &["rkhunter"]),
            (Zypper, &["rkhunter"]),
        ],
    },
    Tool {
        id: "crowdsec",
        title: "CrowdSec",
        units: &["crowdsec.service"],
        packages: &[(Apt, &["crowdsec"])],
    },
    Tool {
        id: "openssh-server",
        title: "SSH sunucusu",
        units: &["sshd.service", "ssh.service"],
        packages: &[
            (Apt, &["openssh-server"]),
            (Dnf, &["openssh-server"]),
            (Yum, &["openssh-server"]),
            (Zypper, &["openssh-server"]),
            (Pacman, &["openssh"]),
            (Apk, &["openssh"]),
        ],
    },
    Tool {
        id: "docker",
        title: "Docker",
        units: &["docker.service"],
        packages: &[
            (Apt, &["docker.io"]),
            (Dnf, &["moby-engine"]),
            (Zypper, &["docker"]),
            (Pacman, &["docker"]),
            (Apk, &["docker"]),
            (Winget, &["Docker.DockerDesktop"]),
            (Choco, &["docker-desktop"]),
        ],
    },
];
