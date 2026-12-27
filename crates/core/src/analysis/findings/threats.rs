/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/findings/threats.rs                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Threat rules: suspicious processes, preload hooks, sniffing,    */
/*            SYN floods, drops, denials.                                     */
/*                                                                            */
/* ************************************************************************** */

//! Threat rules: suspicious processes, preload hooks, sniffing, SYN floods, drops, denials.

use crate::analysis::{Ctx, Finding, Sev, Target, finding};
use crate::text::base;

pub(super) fn rules(ctx: &Ctx, f: &mut Vec<Finding>) {
    let t = &ctx.r.threats;
    for p in &t.suspicious {
        let title = format!("Şüpheli süreç: {} (pid {})", base(&p.exe), p.pid);
        f.push(finding(Sev::Warn, "Süreç", title, format!("{} · {}", p.reason, p.exe), Target::Threats));
    }
    if !t.ld_preload.is_empty() {
        let d = format!("Her programa yüklenen kütüphane: {}", t.ld_preload);
        f.push(finding(Sev::Crit, "Çekirdek", "/etc/ld.so.preload dolu".into(), d, Target::Threats));
    }
    for i in &t.promisc {
        let title = format!("{i} ağ dinleme (promiscuous) modunda");
        f.push(finding(Sev::Warn, "Ağ", title, "Ağ trafiği dinleniyor olabilir".into(), Target::Threats));
    }
    if t.tainted & 8192 != 0 {
        f.push(finding(
            Sev::Warn,
            "Çekirdek",
            "İmzasız çekirdek modülü yüklü".into(),
            format!("tainted={}", t.tainted),
            Target::Threats,
        ));
    }
    network_floods(ctx, f);
}

fn network_floods(ctx: &Ctx, f: &mut Vec<Finding>) {
    let t = &ctx.r.threats;
    let syn = t.kernel_events.iter().filter(|e| e.kind == "SYN seli").count();
    let cookies = t.counter("TcpExt.SyncookiesSent");
    if syn > 0 {
        f.push(finding(
            Sev::Crit,
            "Saldırı",
            "SYN seli (DDoS) belirtisi".into(),
            format!("Çekirdek {syn} kez uyardı"),
            Target::Threats,
        ));
    } else if cookies > 100 {
        f.push(finding(
            Sev::Warn,
            "Saldırı",
            "SYN çerezi kullanıldı".into(),
            format!("{cookies} kez (açılıştan beri)"),
            Target::Threats,
        ));
    }
    let drops = t.kernel_events.iter().filter(|e| e.kind == "Engellenen paket").count();
    if drops > 200 {
        f.push(finding(
            Sev::Warn,
            "Saldırı",
            format!("{drops} engellenen paket"),
            "Tarama veya saldırı olabilir".into(),
            Target::Threats,
        ));
    }
    if t.denials_total > 0 {
        let who: Vec<&str> = t.denials.iter().take(3).map(|d| d.profile.as_str()).collect();
        let title = format!("Erişim denetimi {} isteği engelledi", t.denials_total);
        f.push(finding(Sev::Info, "Erişim denetimi", title, who.join(", "), Target::Threats));
    }
}
