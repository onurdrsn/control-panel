/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/threats.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Attack indicators on Linux: kernel log, TCP counters,           */
/*            connections, suspicious processes, sniffing.                    */
/*                                                                            */
/* ************************************************************************** */

//! Attack indicators on Linux: kernel log, TCP counters, connections, suspicious processes, sniffing.

use super::journal;
use crate::exec::run;
use crate::fsx::{self, read};
use crate::unix::{Users, owner_uid};
use cp_core::model::{Counter, KernelEvent, SuspProc, Threats};
use cp_core::parse::audit::AuditOut;
use cp_core::parse::net;
use cp_core::text::fmt_epoch;
use std::path::Path;

const KERNEL_PATTERN: &str = "SYN flooding|FINAL_REJECT|_DROP|_REJECT|DROP:|REJECT:|martian|promiscuous|segfault|\
Out of memory|general protection|audit: backlog|Lockdown:|module verification failed|tainting kernel";

const COUNTERS: &[(&str, &str)] = &[
    ("TcpExt.SyncookiesSent", "SYN çerezi gönderildi (SYN seli belirtisi)"),
    ("TcpExt.SyncookiesFailed", "Geçersiz SYN çerezi"),
    ("TcpExt.ListenOverflows", "Dinleme kuyruğu taştı"),
    ("TcpExt.ListenDrops", "Bağlantı isteği düşürüldü"),
    ("TcpExt.TCPReqQFullDrop", "İstek kuyruğu dolu, düşürüldü"),
    ("Tcp.AttemptFails", "Başarısız bağlantı denemesi"),
    ("Tcp.EstabResets", "Sıfırlanan bağlantı"),
    ("Tcp.InErrs", "Hatalı TCP paketi"),
    ("Tcp.OutRsts", "Gönderilen RST (kapalı porta istek)"),
    ("Udp.NoPorts", "Kapalı UDP portuna paket"),
    ("Icmp.InEchos", "Gelen ping"),
    ("Ip.InAddrErrors", "Geçersiz adresli paket"),
];

pub fn collect(users: &Users, au: &AuditOut, kernel_events: Vec<KernelEvent>) -> Threats {
    let c = net::counters(&[&read("/proc/net/netstat"), &read("/proc/net/snmp")]);
    Threats {
        kernel_events,
        counters: COUNTERS
            .iter()
            .map(|(k, t)| Counter {
                key: k.to_string(),
                title: t.to_string(),
                value: *c.get(*k).unwrap_or(&0),
            })
            .collect(),
        connections: net::ss_conns(&run("ss", &["-tanpH"])),
        suspicious: suspicious(users),
        denials: au.denials.clone(),
        denials_total: au.denials_total,
        promisc: promisc(),
        tainted: read("/proc/sys/kernel/tainted").trim().parse().unwrap_or(0),
        ld_preload: read("/etc/ld.so.preload").trim().to_string(),
        audit_anomalies: au.anomalies.clone(),
        brute: Vec::new(),
    }
}

/// Classify a kernel log line into a Turkish event kind.
pub fn kind(m: &str) -> &'static str {
    const KINDS: &[(&str, &str)] = &[
        ("SYN flooding", "SYN seli"),
        ("REJECT", "Engellenen paket"),
        ("DROP", "Engellenen paket"),
        ("martian", "Sahte kaynaklı paket"),
        ("promiscuous", "Ağ dinleme modu"),
        ("segfault", "Program çöktü"),
        ("general protection", "Program çöktü"),
        ("Out of memory", "Bellek tükendi"),
        ("Lockdown", "Çekirdek kilidi"),
        ("module verification", "İmzasız modül"),
        ("tainting", "İmzasız modül"),
    ];
    KINDS.iter().find(|(p, _)| m.contains(p)).map(|(_, k)| *k).unwrap_or("Diğer")
}

pub fn kernel_events(since: &str) -> Vec<KernelEvent> {
    let mut res: Vec<KernelEvent> = journal::entries(since, &["-k", "-g", KERNEL_PATTERN])
        .iter()
        .map(|e| {
            let m = journal::message(e);
            KernelEvent {
                time: fmt_epoch(journal::epoch(e)),
                kind: kind(&m).into(),
                message: m.chars().take(500).collect(),
            }
        })
        .collect();
    if res.len() > 1500 {
        res.drain(..res.len() - 1500);
    }
    res
}

fn suspicious(users: &Users) -> Vec<SuspProc> {
    fsx::entries("/proc")
        .into_iter()
        .filter_map(|p| {
            let pid: u32 = fsx::name(&p).parse().ok()?;
            let exe = std::fs::read_link(p.join("exe")).ok()?.to_string_lossy().into_owned();
            let uid = owner_uid(&p);
            let reason = suspicion(&exe, uid)?;
            let cmd = fsx::read_lossy(p.join("cmdline")).replace('\0', " ");
            Some(SuspProc {
                pid,
                user: users.name(&uid.to_string()),
                exe,
                cmdline: cmd.chars().take(300).collect(),
                reason: reason.into(),
            })
        })
        .collect()
}

fn suspicion(exe: &str, uid: u32) -> Option<&'static str> {
    if let Some(base) = exe.strip_suffix(" (deleted)") {
        return (!Path::new(base).exists()).then_some("Çalışan programın dosyası silinmiş");
    }
    let temp = ["/tmp/", "/dev/shm/", "/var/tmp/", "/run/user/"].iter().any(|d| exe.starts_with(d));
    if temp && !exe.starts_with("/tmp/.mount_") {
        return Some("Geçici klasörden çalışıyor");
    }
    (uid == 0 && exe.starts_with("/home/")).then_some("Root olarak kullanıcı klasöründen çalışıyor")
}

fn promisc() -> Vec<String> {
    fsx::entries("/sys/class/net")
        .into_iter()
        .filter_map(|p| {
            let n = fsx::name(&p);
            let flags =
                u64::from_str_radix(read(p.join("flags")).trim().trim_start_matches("0x"), 16).ok()?;
            let virt = ["veth", "docker", "br-", "virbr"].iter().any(|v| n.starts_with(v));
            (flags & 0x100 != 0 && !virt).then_some(n)
        })
        .collect()
}
