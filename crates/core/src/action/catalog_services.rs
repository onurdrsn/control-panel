/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/catalog_services.rs                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Catalog part two: everyday network and remote-access services   */
/*            shown on the security pages.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Catalog part two: everyday network and remote-access services shown on the security pages.
//! Tools without a package in the distribution's repositories carry a download page instead.

use super::install::PkgManager::*;
use super::install::Tool;

pub const SERVICES: &[Tool] = &[
    Tool {
        id: "snapper",
        title: "Snapper",
        units: &["snapper-timeline.timer"],
        site: "",
        packages: &[(Apt, &["snapper"]), (Dnf, &["snapper"]), (Zypper, &["snapper"]), (Pacman, &["snapper"])],
    },
    Tool {
        id: "chrony",
        title: "chrony",
        units: &["chronyd.service", "chrony.service"],
        site: "",
        packages: &[
            (Apt, &["chrony"]),
            (Dnf, &["chrony"]),
            (Yum, &["chrony"]),
            (Zypper, &["chrony"]),
            (Pacman, &["chrony"]),
            (Apk, &["chrony"]),
        ],
    },
    Tool {
        id: "xrdp",
        title: "xrdp",
        units: &["xrdp.service"],
        site: "",
        packages: &[(Apt, &["xrdp"]), (Dnf, &["xrdp"]), (Zypper, &["xrdp"])],
    },
    Tool {
        id: "x11vnc",
        title: "x11vnc",
        units: &["x11vnc.service"],
        site: "",
        packages: &[(Apt, &["x11vnc"]), (Dnf, &["x11vnc"]), (Zypper, &["x11vnc"]), (Pacman, &["x11vnc"])],
    },
    Tool {
        id: "vsftpd",
        title: "vsftpd",
        units: &["vsftpd.service"],
        site: "",
        packages: &[
            (Apt, &["vsftpd"]),
            (Dnf, &["vsftpd"]),
            (Yum, &["vsftpd"]),
            (Zypper, &["vsftpd"]),
            (Pacman, &["vsftpd"]),
            (Apk, &["vsftpd"]),
        ],
    },
    Tool {
        id: "samba",
        title: "Samba",
        units: &["smb.service", "smbd.service"],
        site: "",
        packages: &[
            (Apt, &["samba"]),
            (Dnf, &["samba"]),
            (Yum, &["samba"]),
            (Zypper, &["samba"]),
            (Pacman, &["samba"]),
            (Apk, &["samba"]),
        ],
    },
    Tool {
        id: "nfs",
        title: "NFS sunucusu",
        units: &["nfs-server.service"],
        site: "",
        packages: &[
            (Apt, &["nfs-kernel-server"]),
            (Dnf, &["nfs-utils"]),
            (Yum, &["nfs-utils"]),
            (Zypper, &["nfs-kernel-server"]),
            (Pacman, &["nfs-utils"]),
        ],
    },
    Tool {
        id: "cups",
        title: "CUPS",
        units: &["cups.service"],
        site: "",
        packages: &[
            (Apt, &["cups"]),
            (Dnf, &["cups"]),
            (Yum, &["cups"]),
            (Zypper, &["cups"]),
            (Pacman, &["cups"]),
            (Apk, &["cups"]),
        ],
    },
    Tool {
        id: "avahi",
        title: "Avahi",
        units: &["avahi-daemon.service"],
        site: "",
        packages: &[
            (Apt, &["avahi-daemon"]),
            (Dnf, &["avahi"]),
            (Zypper, &["avahi"]),
            (Pacman, &["avahi"]),
            (Apk, &["avahi"]),
        ],
    },
    Tool {
        id: "bluez",
        title: "Bluetooth (BlueZ)",
        units: &["bluetooth.service"],
        site: "",
        packages: &[
            (Apt, &["bluez"]),
            (Dnf, &["bluez"]),
            (Zypper, &["bluez"]),
            (Pacman, &["bluez"]),
            (Apk, &["bluez"]),
        ],
    },
    Tool {
        id: "libvirt",
        title: "libvirt",
        units: &["libvirtd.service"],
        site: "",
        packages: &[
            (Apt, &["libvirt-daemon-system"]),
            (Dnf, &["libvirt-daemon"]),
            (Zypper, &["libvirt-daemon"]),
            (Pacman, &["libvirt"]),
        ],
    },
    Tool {
        id: "nginx",
        title: "nginx",
        units: &["nginx.service"],
        site: "",
        packages: &[
            (Apt, &["nginx"]),
            (Dnf, &["nginx"]),
            (Yum, &["nginx"]),
            (Zypper, &["nginx"]),
            (Pacman, &["nginx"]),
            (Apk, &["nginx"]),
            (Brew, &["nginx"]),
        ],
    },
    Tool {
        id: "apache2",
        title: "Apache",
        units: &["apache2.service"],
        site: "",
        packages: &[(Apt, &["apache2"]), (Zypper, &["apache2"])],
    },
    Tool {
        id: "ollama",
        title: "Ollama",
        units: &["ollama.service"],
        site: "https://ollama.com/download",
        packages: &[
            (Zypper, &["ollama"]),
            (Pacman, &["ollama"]),
            (Brew, &["ollama"]),
            (Winget, &["Ollama.Ollama"]),
        ],
    },
    Tool {
        id: "anydesk",
        title: "AnyDesk",
        units: &["anydesk.service", "AnyDesk"],
        site: "https://anydesk.com/download",
        packages: &[(Winget, &["AnyDesk.AnyDesk"])],
    },
    Tool {
        id: "teamviewer",
        title: "TeamViewer",
        units: &["teamviewerd.service", "TeamViewer"],
        site: "https://www.teamviewer.com/download/",
        packages: &[(Winget, &["TeamViewer.TeamViewer"])],
    },
    Tool {
        id: "rustdesk",
        title: "RustDesk",
        units: &["rustdesk.service"],
        site: "https://rustdesk.com/",
        packages: &[],
    },
];
