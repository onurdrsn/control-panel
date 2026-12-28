/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/unit_detail.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: `systemctl show` properties of one unit, turned into labelled,  */
/*            human-readable rows.                                            */
/*                                                                            */
/* ************************************************************************** */

//! `systemctl show` properties of one unit, turned into labelled, human-readable rows.

use std::collections::HashMap;

/// Properties requested from `systemctl show -p …`.
pub const PROPS: &str = "Id,Description,LoadState,ActiveState,SubState,UnitFileState,UnitFilePreset,\
    FragmentPath,DropInPaths,MainPID,ActiveEnterTimestamp,InactiveEnterTimestamp,MemoryCurrent,CPUUsageNSec,\
    TasksCurrent,NRestarts,Result,Restart,Type,User,ExecStart,TriggeredBy,Triggers,Requires,Wants,After,WantedBy";

/// (property, Turkish label) in display order.
const LABELS: &[(&str, &str)] = &[
    ("Description", "Açıklama"),
    ("ActiveState", "Durum"),
    ("SubState", "Alt durum"),
    ("UnitFileState", "Açılışta"),
    ("UnitFilePreset", "Dağıtım varsayılanı"),
    ("TriggeredBy", "Tetikleyen"),
    ("Triggers", "Tetiklediği"),
    ("MainPID", "Ana süreç (PID)"),
    ("ActiveEnterTimestamp", "Son başlama"),
    ("InactiveEnterTimestamp", "Son durma"),
    ("MemoryCurrent", "Bellek"),
    ("CPUUsageNSec", "İşlemci süresi"),
    ("TasksCurrent", "Görev sayısı"),
    ("NRestarts", "Yeniden başlama"),
    ("Result", "Son sonuç"),
    ("Type", "Tür"),
    ("Restart", "Çökünce yeniden başlat"),
    ("User", "Çalıştığı kullanıcı"),
    ("ExecStart", "Komut"),
    ("FragmentPath", "Unit dosyası"),
    ("DropInPaths", "Ek dosyalar"),
    ("Requires", "Gerektirdikleri"),
    ("Wants", "İstedikleri"),
    ("After", "Sonra başlar"),
    ("WantedBy", "Hedef"),
    ("LoadState", "Yükleme"),
];

/// `key=value` lines to a map.
pub fn props(text: &str) -> HashMap<String, String> {
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn pretty(key: &str, v: &str) -> String {
    let num = || v.parse::<u64>().ok();
    match key {
        "MemoryCurrent" => num().map(|b| format!("{:.1} MB", b as f64 / 1_048_576.0)).unwrap_or_default(),
        "CPUUsageNSec" => num().map(|n| format!("{:.2} sn", n as f64 / 1e9)).unwrap_or_default(),
        "MainPID" | "TasksCurrent" => {
            if v == "0" {
                String::new()
            } else {
                v.to_string()
            }
        }
        "ExecStart" => {
            v.split("argv[]=").nth(1).and_then(|r| r.split(" ;").next()).unwrap_or(v).trim().to_string()
        }
        "After" | "Wants" | "Requires" | "WantedBy" => {
            v.split_whitespace().take(12).collect::<Vec<_>>().join(" ")
        }
        _ => v.to_string(),
    }
}

/// Labelled rows, skipping empty and "not set" values.
pub fn rows(text: &str) -> Vec<(String, String)> {
    let m = props(text);
    LABELS
        .iter()
        .filter_map(|(k, label)| {
            let raw = m.get(*k)?;
            let v = pretty(k, raw);
            let unset = v.is_empty() || v == "[not set]" || v.starts_with("n/a") || v == "infinity";
            (!unset).then(|| (label.to_string(), v))
        })
        .collect()
}

/// Plain-language reason for a systemd `Result=` value other than `success`.
pub fn failure_hint(result: &str) -> Option<&'static str> {
    Some(match result {
        "start-limit-hit" => {
            "Kısa sürede çok sık başlatıldığı için systemd geçici olarak engelledi (örneğin bir paket kurulumu \
             sırasında tetikleyicisi art arda çalıştı). Çoğunlukla zararsızdır: “Hatayı temizle” sayacı sıfırlar, \
             sonra servis yeniden başlatılabilir."
        }
        "exit-code" => "Program hata koduyla çıktı; nedeni Günlükler sekmesinde.",
        "signal" | "core-dump" => {
            "Program bir sinyalle sonlandırıldı ya da çöktü; Günlükler sekmesine bakın."
        }
        "timeout" => "Program zamanında başlayamadı ya da duramadı.",
        "oom-kill" => "Bellek yetmediği için çekirdek programı sonlandırdı.",
        "resources" => "Gerekli bir kaynak (dosya, dizin, izin) hazırlanamadı; Günlükler sekmesine bakın.",
        "watchdog" => "Program yanıt vermeyi bıraktığı için yeniden başlatıldı.",
        "exec-condition" | "condition" => "Başlama koşulu sağlanmadı (hata değil, atlandı).",
        "dependency" => "Bağlı olduğu başka bir birim başarısız oldu.",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_labelled_and_humanised() {
        let t = "Id=sshd.service\nDescription=OpenSSH Daemon\nActiveState=active\nMemoryCurrent=10485760\n\
                 CPUUsageNSec=31827000\nMainPID=1702\nTasksCurrent=0\nUser=\n\
                 ExecStart={ path=/usr/sbin/sshd ; argv[]=/usr/sbin/sshd -D $SSHD_OPTS ; ignore_errors=no }";
        let r = rows(t);
        let get = |k: &str| r.iter().find(|(l, _)| l == k).map(|(_, v)| v.as_str());
        assert_eq!(get("Açıklama"), Some("OpenSSH Daemon"));
        assert_eq!(get("Bellek"), Some("10.0 MB"));
        assert_eq!(get("İşlemci süresi"), Some("0.03 sn"));
        assert_eq!(get("Komut"), Some("/usr/sbin/sshd -D $SSHD_OPTS"));
        assert_eq!((get("Görev sayısı"), get("Çalıştığı kullanıcı")), (None, None));
        assert_eq!(r[0].0, "Açıklama");
    }
}
