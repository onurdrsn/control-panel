/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/keys.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Labels and severities of the audit watch keys.                  */
/*                                                                            */
/* ************************************************************************** */

//! Labels and severities of the audit watch keys.

use super::Sev;

/// Human description of an audit key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyInfo {
    pub name: &'static str,
    pub what: &'static str,
    pub sev: Sev,
}

pub fn key_info(k: &str) -> KeyInfo {
    let (name, what, sev) = match k {
        "hesap" => ("Kullanıcı hesapları", "/etc/passwd, shadow, group", Sev::Crit),
        "yetki" => ("Yetki ayarları", "sudoers, PAM, polkit, security", Sev::Crit),
        "ssh" => ("SSH yapılandırması", "/etc/ssh, ~/.ssh, /root/.ssh", Sev::Crit),
        "kancalama" => ("Kütüphane kancalama", "/etc/ld.so.preload", Sev::Crit),
        "zamanlama" => ("Zamanlanmış görevler", "cron", Sev::Crit),
        "denetim" => ("Denetim sistemi", "auditd ayarları ve kayıtları", Sev::Crit),
        "kabuk" => ("Kabuk başlangıç dosyaları", "~/.zshrc, /etc/profile.d", Sev::Warn),
        "otobaslat" => ("Otomatik başlatma", "~/.config/autostart", Sev::Warn),
        "servis" => ("Sistem servisleri", "/etc/systemd", Sev::Warn),
        "ag" => ("Ağ ayarları", "NetworkManager, firewalld, hosts", Sev::Warn),
        "saat" => ("Sistem saati", "saat / saat dilimi", Sev::Warn),
        "modul" => ("Çekirdek modülleri", "modül yükleme / kaldırma", Sev::Info),
        "paket" => ("Paket yöneticisi", "zypper, rpm, flatpak, snap", Sev::Info),
        "docker" => ("Docker", "okumalar dahil — yüksek hacimli", Sev::Ok),
        _ => ("?", "", Sev::Info),
    };
    KeyInfo { name, what, sev }
}
