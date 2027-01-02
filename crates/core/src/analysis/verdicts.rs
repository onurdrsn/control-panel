/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/verdicts.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Attack verdict cards: brute force, SSH, DDoS, scanning,         */
/*            processes, denials, sniffing, kernel, remote.                   */
/*                                                                            */
/* ************************************************************************** */

//! Attack verdict cards: brute force, SSH, DDoS, scanning, processes, denials, sniffing, kernel, remote.

use super::findings_helpers::unexpected;
use super::{Ctx, Sev, Topic, Verdict};
use crate::model::{Feature, ServiceCategory};
use crate::parse::fwlog::tally;

fn v(title: &'static str, topic: Topic, sev: Sev, headline: String, detail: String) -> Verdict {
    Verdict { title, topic, sev, headline, detail }
}

pub(super) fn verdicts(ctx: &Ctx) -> Vec<Verdict> {
    vec![
        brute(ctx),
        ssh(ctx),
        ddos(ctx),
        scan(ctx),
        process(ctx),
        denial(ctx),
        sniff(ctx),
        kernel(ctx),
        remote(ctx),
    ]
}

fn brute(ctx: &Ctx) -> Verdict {
    if ctx.r.denied(Feature::AuthFailures) {
        let d = "Başarısız girişleri okumak için yönetici yetkisi gerekir";
        return v("Kaba kuvvet saldırısı", Topic::Brute, Sev::Info, "Bilinmiyor".into(), d.into());
    }
    let t = &ctx.r.threats;
    let remote: Vec<_> = t.brute.iter().filter(|b| b.remote).collect();
    let local_peak = t.brute.iter().filter(|b| !b.remote).map(|b| b.peak_10min).max().unwrap_or(0);
    let sev = if remote.iter().any(|b| b.peak_10min >= 5) {
        Sev::Crit
    } else if !remote.is_empty() || local_peak >= 5 {
        Sev::Warn
    } else {
        Sev::Ok
    };
    let head =
        if sev == Sev::Ok { "Tespit edilmedi".into() } else { format!("{} kaynak", remote.len().max(1)) };
    let n = ctx.r.activity.auth_failures.len();
    let d = format!("{n} başarısız deneme · uzak kaynak: {} · yerel 10 dk zirve: {local_peak}", remote.len());
    v("Kaba kuvvet saldırısı", Topic::Brute, sev, head, d)
}

fn ssh(ctx: &Ctx) -> Verdict {
    let fails = ctx.r.activity.auth_failures.iter().filter(|x| x.service.contains("sshd")).count();
    let sev = if fails >= 10 {
        Sev::Crit
    } else if fails > 0 {
        Sev::Warn
    } else {
        Sev::Ok
    };
    let open = ctx.exposure.iter().any(|e| e.port.port == 22 && e.allowed);
    let head = if fails == 0 { "Deneme yok".into() } else { format!("{fails} başarısız SSH girişi") };
    let d = if open { "SSH portu dışarıya AÇIK" } else { "SSH portu dışarıya kapalı" };
    v("SSH saldırısı", Topic::Ssh, sev, head, d.into())
}

fn ddos(ctx: &Ctx) -> Verdict {
    let t = &ctx.r.threats;
    let syn = t.kernel_events.iter().filter(|e| e.kind == "SYN seli").count();
    let (cookies, drops) = (t.counter("TcpExt.SyncookiesSent"), t.counter("TcpExt.ListenDrops"));
    let prot = ctx.r.security.kernel.iter().any(|k| k.key.ends_with("tcp_syncookies") && k.value == "1");
    let sev = if syn > 0 {
        Sev::Crit
    } else if cookies > 100 || drops > 1000 {
        Sev::Warn
    } else {
        Sev::Ok
    };
    let head = if syn > 0 { format!("{syn} uyarı") } else { "Belirti yok".into() };
    let d = format!(
        "SYN çerezi: {cookies} · düşen bağlantı: {drops} · SYN koruması: {}",
        if prot { "açık" } else { "kapalı" }
    );
    v("DDoS / SYN seli", Topic::Ddos, sev, head, d)
}

fn scan(ctx: &Ctx) -> Verdict {
    let ev = ctx.r.threats.kernel_events.iter().filter(|e| e.kind == "Engellenen paket");
    let t = tally(ev.map(|e| e.message.as_str()));
    let fw = ctx.r.security.firewalls.iter().find(|f| f.name == "firewalld" && f.active);
    let logging = fw.map(|f| f.log_denied.as_str()).filter(|l| !l.is_empty());
    let (sev, head) = match (t.scanners.first(), logging) {
        (Some((src, n)), _) => (Sev::Warn, format!("Olası tarama: {src} ({n} port)")),
        (None, Some("off")) => (Sev::Info, "Kayıt kapalı".into()),
        _ if t.direct > 200 => (Sev::Warn, format!("{} doğrudan istek engellendi", t.direct)),
        _ if t.direct + t.broadcast > 0 => (Sev::Ok, "Tarama yok".into()),
        _ => (Sev::Ok, "Yok".into()),
    };
    let detail = match logging {
        Some("off") => "Engellenen bağlantıların kaydı kapalı: açın ki taramalar görünsün".into(),
        Some(l) => format!(
            "Kayıt açık ({l}) · {} yerel yayın (zararsız keşif) · {} doğrudan istek engellendi",
            t.broadcast, t.direct
        ),
        None => format!("{} yayın · {} doğrudan istek engellendi", t.broadcast, t.direct),
    };
    v("Port tarama / engellenen", Topic::Scan, sev, head, detail)
}

fn process(ctx: &Ctx) -> Verdict {
    let n = ctx.r.threats.suspicious.len();
    let head = if n == 0 { "Bulunmadı".into() } else { format!("{n} süreç") };
    let sev = if n == 0 { Sev::Ok } else { Sev::Warn };
    v(
        "Şüpheli süreç",
        Topic::Process,
        sev,
        head,
        "Silinmiş dosyadan / geçici klasörden çalışan programlar".into(),
    )
}

fn denial(ctx: &Ctx) -> Verdict {
    let n = ctx.r.threats.denials_total;
    let sev = if n > 500 {
        Sev::Warn
    } else if n > 0 {
        Sev::Info
    } else {
        Sev::Ok
    };
    let d = "Programlar izin verilmeyen bir şeye erişmeye çalıştı ve engellendi";
    v("Erişim ihlali", Topic::Denial, sev, format!("{n} engelleme"), d.into())
}

fn sniff(ctx: &Ctx) -> Verdict {
    let p = &ctx.r.threats.promisc;
    let sev = if p.is_empty() { Sev::Ok } else { Sev::Warn };
    let head = if p.is_empty() { "Yok".into() } else { p.join(", ") };
    v("Ağ dinleme", Topic::Sniff, sev, head, "Promiscuous moddaki ağ kartları (sanal köprüler hariç)".into())
}

fn kernel(ctx: &Ctx) -> Verdict {
    let t = &ctx.r.threats;
    let unsigned = t.tainted & 8192 != 0;
    let sev = if !t.ld_preload.is_empty() {
        Sev::Crit
    } else if unsigned {
        Sev::Warn
    } else {
        Sev::Ok
    };
    let head = if sev == Sev::Ok { "Sağlam" } else { "Dikkat" };
    let oot =
        if t.tainted & 4096 != 0 { " (ağaç dışı sürücü modülü — ör. Wi-Fi/NVIDIA)" } else { "" };
    let pre = if t.ld_preload.is_empty() { "boş" } else { "DOLU" };
    v(
        "Çekirdek bütünlüğü",
        Topic::Kernel,
        sev,
        head.into(),
        format!("ld.so.preload: {pre} · tainted: {}{oot}", t.tainted),
    )
}

fn remote(ctx: &Ctx) -> Verdict {
    let r = ctx.r;
    let others = unexpected(ctx);
    let remote_logins = r.activity.logins.iter().filter(|l| !l.host.is_empty()).count();
    let remote_now = r.activity.sessions.iter().any(|x| x.remote);
    let sev = if !others.is_empty() {
        Sev::Crit
    } else if remote_logins > 0 || remote_now {
        Sev::Warn
    } else {
        Sev::Ok
    };
    let head = if remote_logins == 0 && !remote_now {
        "Uzak oturum yok".into()
    } else {
        format!("{remote_logins} uzak oturum")
    };
    let running: Vec<&str> = r
        .security
        .services
        .iter()
        .filter(|x| x.category == ServiceCategory::Remote && x.active == "active")
        .map(|x| x.title.as_str())
        .collect();
    let d = format!(
        "Çalışan uzaktan erişim servisleri: {}",
        if running.is_empty() { "yok".into() } else { running.join(", ") }
    );
    v("Uzaktan erişim", Topic::Remote, sev, head, d)
}
