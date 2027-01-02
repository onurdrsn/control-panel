/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/fwlog.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Firewall log lines (`IN=… SRC=… DPT=…` from netfilter LOG       */
/*            rules) in plain language.                                       */
/*                                                                            */
/* ************************************************************************** */

//! Firewall log lines (`IN=… SRC=… DPT=…` from netfilter LOG rules) in plain language.

use super::net::is_public;
use std::net::IpAddr;

/// One logged packet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Packet {
    /// Rule prefix, e.g. `filter_IN_public_REJECT` or `[UFW BLOCK]`.
    pub rule: String,
    pub iface_in: String,
    pub iface_out: String,
    pub src_mac: String,
    pub dst_mac: String,
    pub src: String,
    pub dst: String,
    pub proto: String,
    pub spt: Option<u16>,
    pub dpt: Option<u16>,
    pub ttl: Option<u8>,
    pub len: Option<u32>,
    pub syn: bool,
}

/// Parse a kernel firewall log message; `None` when it is not one.
pub fn parse(msg: &str) -> Option<Packet> {
    let at = msg.find("IN=")?;
    let mut p =
        Packet { rule: msg[..at].trim().trim_end_matches(':').trim().to_string(), ..Default::default() };
    for w in msg[at..].split_whitespace() {
        let (k, v) = w.split_once('=').unwrap_or((w, ""));
        match k {
            "IN" => p.iface_in = v.into(),
            "OUT" => p.iface_out = v.into(),
            "MAC" => (p.dst_mac, p.src_mac) = split_mac(v),
            "SRC" => p.src = v.into(),
            "DST" => p.dst = v.into(),
            "PROTO" => p.proto = v.into(),
            "SPT" => p.spt = v.parse().ok(),
            "DPT" => p.dpt = v.parse().ok(),
            "TTL" | "HOPLIMIT" => p.ttl = v.parse().ok(),
            "LEN" if p.len.is_none() => p.len = v.parse().ok(),
            "SYN" => p.syn = true,
            _ => {}
        }
    }
    (!p.src.is_empty()).then_some(p)
}

/// `MAC=dst(6):src(6):type(2)` → (dst, src).
fn split_mac(v: &str) -> (String, String) {
    let b: Vec<&str> = v.split(':').collect();
    if b.len() < 12 {
        return (String::new(), String::new());
    }
    (b[..6].join(":"), b[6..12].join(":"))
}

/// Well-known ports seen in blocked LAN/Internet traffic.
pub fn service(proto: &str, port: u16) -> Option<&'static str> {
    let udp = proto.eq_ignore_ascii_case("udp");
    Some(match (port, udp) {
        (53, _) => "DNS (alan adı sorgusu)",
        (67 | 68, true) => "DHCP (IP adresi dağıtımı)",
        (123, true) => "NTP (saat eşitleme)",
        (137 | 138, true) | (139, false) => "NetBIOS (eski Windows ağ komşuluğu)",
        (161 | 162, true) => "SNMP (ağ cihazı yönetimi)",
        (445, false) => "SMB (Windows dosya paylaşımı)",
        (1716, _) => "KDE Connect (telefon–bilgisayar eşleme)",
        (1900, true) => "SSDP/UPnP (akıllı TV, modem, yazıcı keşfi)",
        (3702, true) => "WS-Discovery (Windows/yazıcı cihaz keşfi)",
        (5353, true) => "mDNS/Bonjour (yerel ağda cihaz ve servis keşfi)",
        (5355, true) => "LLMNR (Windows yerel ad çözümleme)",
        (8009, false) => "Chromecast / Google Cast",
        (10001, true) => "Ubiquiti cihaz keşfi",
        (21027, true) => "Syncthing yerel keşif",
        (22, false) => "SSH (uzaktan giriş)",
        (23, false) => "Telnet (şifresiz uzaktan giriş)",
        (80 | 8080, false) => "HTTP (web)",
        (443, _) => "HTTPS (web)",
        (3389, _) => "RDP (Windows uzak masaüstü)",
        (5900, false) => "VNC (uzak masaüstü)",
        (27036, _) => "Steam yerel oyun/yayın keşfi",
        (57621, true) => "Spotify Connect yerel keşif",
        (6666 | 6667, true) => "Tuya akıllı ev cihazı yayını",
        (32412 | 32414, true) => "Plex yerel sunucu keşfi",
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Broadcast,
    Multicast,
    Host,
}

pub fn target(p: &Packet) -> Target {
    match p.dst.parse::<IpAddr>() {
        _ if p.dst_mac == "ff:ff:ff:ff:ff:ff" || p.dst.ends_with(".255") => Target::Broadcast,
        Ok(ip) if ip.is_multicast() => Target::Multicast,
        _ => Target::Host,
    }
}

/// Second bit of the first MAC byte: a locally administered (often randomised, private) address.
pub fn random_mac(mac: &str) -> bool {
    mac.get(..2).and_then(|b| u8::from_str_radix(b, 16).ok()).is_some_and(|b| b & 0x02 != 0)
}

/// Why the firewall stopped it, from the rule prefix.
pub fn reason(rule: &str) -> String {
    let zone = rule.split('_').nth(2).filter(|_| rule.starts_with("filter_IN_"));
    match (zone, rule) {
        (Some(z), r) if r.ends_with("_REJECT") || r.ends_with("_DROP") => format!(
            "firewalld “{z}” bölgesinde bu porta izin veren bir kural yok; bölgenin varsayılan kuralı paketi {}.",
            if r.ends_with("_DROP") {
                "sessizce düşürdü"
            } else {
                "reddetti (gönderene “kapalı” yanıtı döner)"
            }
        ),
        (_, r) if r.contains("FINAL_REJECT") => {
            "Hiçbir güvenlik duvarı bölgesine uymadığı için son kuralda reddedildi.".into()
        }
        (_, r) if r.contains("UFW BLOCK") => "UFW'nin varsayılan “gelenleri engelle” kuralı.".into(),
        (_, r) => format!("“{r}” kuralı tarafından engellendi."),
    }
}

/// Short verdict for the table and the first line of the details: whole sentences joined by ` · `,
/// so the interface can translate each piece.
pub fn summary(p: &Packet) -> String {
    let what = match (is_public(&p.src), target(p)) {
        (true, Target::Broadcast) => "İnternetten tüm ağa yayın",
        (true, Target::Multicast) => "İnternetten çok noktaya yayın",
        (true, Target::Host) => "İnternetten bu bilgisayara istek",
        (false, Target::Broadcast) => "Yerel ağdan tüm ağa yayın",
        (false, Target::Multicast) => "Yerel ağdan çok noktaya yayın",
        (false, Target::Host) => "Yerel ağdan bu bilgisayara istek",
    };
    let port = p.dpt.map(|d| format!(" · {}/{d}", p.proto.to_lowercase())).unwrap_or_default();
    let svc = p.dpt.and_then(|d| service(&p.proto, d)).map(|s| format!(" · {s}")).unwrap_or_default();
    format!("{what}{port}{svc}")
}

/// Plain-language risk assessment.
pub fn assessment(p: &Packet) -> &'static str {
    match (is_public(&p.src), target(p), p.syn) {
        (false, Target::Broadcast | Target::Multicast, _) => {
            "Zararsız görünüyor: ağdaki bir cihaz kendini duyuruyor ya da başka cihazları arıyor; bu bilgisayarı \
             özel olarak hedeflemiyor. Engellenmesi doğru, bu servisi kullanmıyorsanız bir şey yapmanız gerekmez."
        }
        (false, Target::Host, _) => {
            "Yerel ağdaki bir cihaz bu bilgisayara doğrudan bağlanmak istedi. Tanıdığınız bir cihaz ve kullandığınız \
             bir servisse (ör. dosya paylaşımı) izin verebilirsiniz; değilse engel kalsın."
        }
        (true, _, true) => {
            "İnternetten bağlantı denemesi (SYN). Açık port taraması olabilir; engel doğru çalışıyor. Aynı kaynaktan \
             çok sayıda deneme görürseniz fail2ban gibi bir araç kalıcı olarak engelleyebilir."
        }
        (true, _, false) => {
            "İnternetten gelen istenmemiş paket. Engel doğru çalışıyor; tekrar ediyorsa kaynağı inceleyin."
        }
    }
}

/// Typical initial TTL hints at the sender's operating system (rough guess).
pub fn os_hint(ttl: u8) -> Option<&'static str> {
    match ttl {
        33..=64 => Some("Linux, Android, macOS/iOS ya da gömülü cihaz (başlangıç TTL 64)"),
        65..=128 => Some("Windows (başlangıç TTL 128)"),
        129..=255 => Some("ağ cihazı / yönlendirici (başlangıç TTL 255)"),
        _ => None,
    }
}

/// Distinct destination ports from one source above which the traffic looks like a port scan.
pub const SCAN_PORTS: usize = 8;

/// Blocked packets grouped by meaning.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tally {
    /// Broadcast / multicast announcements (device discovery; noise).
    pub broadcast: usize,
    /// Packets addressed to this computer.
    pub direct: usize,
    /// Sources that tried at least `SCAN_PORTS` different ports: (address, port count).
    pub scanners: Vec<(String, usize)>,
}

pub fn tally<'a>(messages: impl Iterator<Item = &'a str>) -> Tally {
    use std::collections::{BTreeMap, BTreeSet};
    let mut t = Tally::default();
    let mut ports: BTreeMap<String, BTreeSet<u16>> = BTreeMap::new();
    for p in messages.filter_map(parse) {
        if target(&p) != Target::Host {
            t.broadcast += 1;
            continue;
        }
        t.direct += 1;
        if let Some(d) = p.dpt {
            ports.entry(p.src).or_default().insert(d);
        }
    }
    t.scanners = ports.into_iter().map(|(s, p)| (s, p.len())).filter(|(_, n)| *n >= SCAN_PORTS).collect();
    t.scanners.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    t
}
