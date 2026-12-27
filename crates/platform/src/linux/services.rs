/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/services.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Curated list of security-relevant systemd units and their live  */
/*            state.                                                          */
/*                                                                            */
/* ************************************************************************** */

//! Curated list of security-relevant systemd units and their live state.

use crate::exec::run;
use cp_core::model::{Service, ServiceCategory as C};
use cp_core::parse::systemd::show_blocks;

/// (unit, title, category, description)
pub const CURATED: &[(&str, &str, C, &str)] = &[
    (
        "auditd.service",
        "auditd",
        C::Protection,
        "Sistem çağrılarını ve dosya erişimini kaydeder (kim ne yaptı)",
    ),
    ("firewalld.service", "firewalld", C::Protection, "Güvenlik duvarı"),
    ("ufw.service", "UFW", C::Protection, "Basit güvenlik duvarı"),
    ("apparmor.service", "AppArmor", C::Protection, "Programları profillerle kısıtlar"),
    ("aide-kontrol.timer", "AIDE (gece kontrolü)", C::Protection, "Sistem dosyası bütünlük kontrolü"),
    ("aidecheck.timer", "AIDE (gece kontrolü)", C::Protection, "Sistem dosyası bütünlük kontrolü"),
    ("etckeeper.timer", "etckeeper", C::Protection, "/etc değişiklik geçmişi"),
    ("fail2ban.service", "fail2ban", C::Protection, "Kaba kuvvet saldırısı yapan IP'leri engeller"),
    ("crowdsec.service", "CrowdSec", C::Protection, "Topluluk tabanlı saldırı engelleme"),
    ("clamd.service", "ClamAV", C::Protection, "Virüs tarayıcı"),
    ("usbguard.service", "USBGuard", C::Protection, "Yetkisiz USB aygıtlarını engeller"),
    ("rkhunter.timer", "rkhunter", C::Protection, "Rootkit taraması"),
    ("snapper-timeline.timer", "Snapper", C::Protection, "Btrfs anlık görüntüleri (geri dönüş)"),
    ("systemd-journald.service", "journald", C::System, "Sistem günlüğü"),
    ("polkit.service", "polkit", C::System, "Yetki yönetimi"),
    ("chronyd.service", "chrony", C::System, "Saat eşitleme"),
    ("sshd.service", "SSH sunucusu", C::Remote, "Ağdan uzaktan giriş"),
    ("ssh.service", "SSH sunucusu", C::Remote, "Ağdan uzaktan giriş"),
    ("anydesk.service", "AnyDesk", C::Remote, "Uzaktan masaüstü erişimi"),
    ("teamviewerd.service", "TeamViewer", C::Remote, "Uzaktan masaüstü erişimi"),
    ("rustdesk.service", "RustDesk", C::Remote, "Uzaktan masaüstü erişimi"),
    ("gnome-remote-desktop.service", "GNOME Uzak Masaüstü", C::Remote, "RDP/VNC ile ekran paylaşımı"),
    ("xrdp.service", "xrdp", C::Remote, "RDP sunucusu"),
    ("x11vnc.service", "x11vnc", C::Remote, "VNC sunucusu"),
    ("telnet.socket", "telnet", C::Remote, "Şifrelenmemiş uzaktan giriş (tehlikeli)"),
    ("vsftpd.service", "vsftpd", C::Network, "FTP sunucusu"),
    ("smb.service", "Samba", C::Network, "Windows dosya paylaşımı"),
    ("nfs-server.service", "NFS", C::Network, "Ağ dosya paylaşımı"),
    ("rpcbind.service", "rpcbind", C::Network, "RPC port eşleyici"),
    ("cups.service", "CUPS", C::Network, "Yazıcı servisi"),
    ("avahi-daemon.service", "Avahi", C::Network, "Yerel ağda cihaz keşfi (mDNS)"),
    ("bluetooth.service", "Bluetooth", C::Network, "Bluetooth"),
    ("docker.service", "Docker", C::Network, "Konteynerler (docker grubu = root yetkisi)"),
    ("libvirtd.service", "libvirt", C::Network, "Sanal makineler"),
    ("ollama.service", "Ollama", C::Network, "Yerel yapay zekâ sunucusu"),
    ("apache2.service", "Apache", C::Network, "Web sunucusu"),
    ("nginx.service", "nginx", C::Network, "Web sunucusu"),
];

/// State of every curated unit (one `systemctl show` call).
pub fn collect() -> Vec<Service> {
    let mut args =
        vec!["show", "-p", "Id", "-p", "LoadState", "-p", "ActiveState", "-p", "UnitFileState", "--"];
    args.extend(CURATED.iter().map(|s| s.0));
    let blocks = show_blocks(&run("systemctl", &args));
    let socks = run("systemctl", &["list-sockets", "-o", "json", "--no-pager"]);
    let tims = run("systemctl", &["list-timers", "-o", "json", "--no-pager"]);
    let triggers = cp_core::parse::systemd::triggers(&socks, &tims);
    let all: Vec<Service> = CURATED
        .iter()
        .map(|(unit, title, category, description)| {
            let g = |k: &str| blocks.get(*unit).and_then(|m| m.get(k)).cloned().unwrap_or_default();
            Service {
                unit: unit.to_string(),
                title: title.to_string(),
                category: *category,
                description: description.to_string(),
                installed: g("LoadState") == "loaded",
                active: g("ActiveState"),
                enabled: g("UnitFileState"),
                trigger: triggers.get(*unit).cloned().unwrap_or_default(),
            }
        })
        .collect();
    dedupe_aliases(all)
}

/// Units sharing a title are aliases (sshd/ssh): keep installed ones, else only the first.
fn dedupe_aliases(all: Vec<Service>) -> Vec<Service> {
    let mut out: Vec<Service> = Vec::new();
    for s in all.iter() {
        let sibling_installed = all.iter().any(|o| o.title == s.title && o.installed);
        let first = all.iter().find(|o| o.title == s.title).map(|o| o.unit == s.unit).unwrap_or(true);
        if s.installed || (!sibling_installed && first) {
            out.push(s.clone());
        }
    }
    out
}
