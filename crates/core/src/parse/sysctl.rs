/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/sysctl.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Kernel hardening (sysctl) evaluation against recommended        */
/*            values.                                                         */
/*                                                                            */
/* ************************************************************************** */

//! Kernel hardening (sysctl) evaluation against recommended values.

use crate::model::{Setting, Status};

/// (path under /proc/sys, title, recommended, note)
pub const CHECKS: &[(&str, &str, &str, &str)] = &[
    (
        "kernel/randomize_va_space",
        "Bellek adres rastgeleleştirme (ASLR)",
        "2",
        "Bellek açıklarının sömürülmesini zorlaştırır",
    ),
    ("kernel/kptr_restrict", "Çekirdek adreslerini gizle", "1", "≥1 önerilir"),
    ("kernel/dmesg_restrict", "dmesg yalnızca root", "1", "Çekirdek mesajlarından bilgi sızmasını önler"),
    (
        "kernel/yama/ptrace_scope",
        "ptrace kısıtlaması",
        "1",
        "Süreçlerin birbirinin belleğini okumasını kısıtlar",
    ),
    ("kernel/unprivileged_bpf_disabled", "Yetkisiz BPF kapalı", "1", "≥1 önerilir"),
    ("kernel/sysrq", "SysRq tuşları", "0", "Fiziksel erişimle kötüye kullanılabilir (176 kabul edilebilir)"),
    ("kernel/kexec_load_disabled", "kexec kapalı", "1", "Çalışan çekirdeğin değiştirilmesini engeller"),
    ("fs/protected_symlinks", "Sembolik bağ koruması", "1", ""),
    ("fs/protected_hardlinks", "Sabit bağ koruması", "1", ""),
    ("fs/protected_fifos", "FIFO koruması", "1", "≥1"),
    ("fs/protected_regular", "Dosya koruması", "1", "≥1"),
    ("fs/suid_dumpable", "SUID çekirdek dökümü", "0", ""),
    (
        "net/ipv4/tcp_syncookies",
        "SYN çerezleri (SYN flood koruması)",
        "1",
        "DDoS / SYN seli saldırısına karşı",
    ),
    ("net/ipv4/conf/all/rp_filter", "Sahte IP filtresi (rp_filter)", "1", "1 veya 2"),
    ("net/ipv4/conf/all/accept_redirects", "ICMP yönlendirmelerini kabul et", "0", "Ortadaki adam saldırısı"),
    ("net/ipv4/conf/all/send_redirects", "ICMP yönlendirmesi gönder", "0", ""),
    ("net/ipv4/conf/all/accept_source_route", "Kaynak yönlendirme", "0", ""),
    ("net/ipv4/conf/all/log_martians", "Geçersiz paketleri kaydet", "1", ""),
    ("net/ipv4/icmp_echo_ignore_broadcasts", "Yayın ping'ini yok say (smurf)", "1", ""),
    ("net/ipv4/ip_forward", "IP yönlendirme", "0", "Docker/sanal makine için 1 olabilir"),
];

/// Keys where any value ≥ the recommendation is acceptable.
const AT_LEAST: &[&str] = &[
    "kptr_restrict",
    "unprivileged_bpf_disabled",
    "protected_fifos",
    "protected_regular",
    "rp_filter",
    "ptrace_scope",
];

/// Rate one value.
pub fn rate(key: &str, value: &str, rec: &str) -> Status {
    let (Ok(v), Ok(r)) = (value.parse::<i64>(), rec.parse::<i64>()) else { return Status::Info };
    let at_least = AT_LEAST.iter().any(|x| key.ends_with(x));
    if v == r || (at_least && v >= r) || (key.ends_with("sysrq") && v == 176) {
        Status::Good
    } else if key.ends_with("ip_forward") || key.ends_with("sysrq") {
        Status::Info
    } else {
        Status::Warning
    }
}

/// Evaluate every check; `read` returns the raw value for a /proc/sys path ("" if absent).
pub fn evaluate(read: impl Fn(&str) -> String) -> Vec<Setting> {
    CHECKS
        .iter()
        .map(|(k, title, rec, note)| {
            let v = read(k).trim().to_string();
            Setting {
                key: k.replace('/', "."),
                title: title.to_string(),
                status: rate(k, &v, rec),
                value: if v.is_empty() { "yok".into() } else { v },
                recommended: rec.to_string(),
                note: note.to_string(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratings() {
        assert_eq!(rate("kernel/kptr_restrict", "2", "1"), Status::Good);
        assert_eq!(rate("kernel/kexec_load_disabled", "0", "1"), Status::Warning);
        assert_eq!(rate("kernel/sysrq", "176", "0"), Status::Good);
        assert_eq!(rate("kernel/sysrq", "1", "0"), Status::Info);
        assert_eq!(rate("x", "", "1"), Status::Info);
    }

    #[test]
    fn evaluate_uses_reader() {
        let v = evaluate(|k| if k.ends_with("tcp_syncookies") { "1\n".into() } else { String::new() });
        let syn = v.iter().find(|s| s.key.ends_with("tcp_syncookies")).unwrap();
        assert_eq!((syn.value.as_str(), syn.status), ("1", Status::Good));
        assert_eq!(v.len(), CHECKS.len());
    }
}
