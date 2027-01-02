/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/fwlog_tests.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: crates/core/src/parse/fwlog_tests.rs for the Control Panel      */
/*            project                                                         */
/*                                                                            */
/* ************************************************************************** */

use super::fwlog::*;

const LINE: &str = "filter_IN_public_REJECT: IN=wlan0 OUT= MAC=ff:ff:ff:ff:ff:ff:98:06:3c:dc:e1:34:08:00 \
    SRC=192.168.1.6 DST=192.168.1.255 LEN=63 TOS=0x00 PREC=0x00 TTL=64 ID=38338 DF PROTO=UDP SPT=37492 DPT=15600 \
    LEN=43";

#[test]
fn firewalld_reject_is_explained() {
    let p = parse(LINE).unwrap();
    assert_eq!(
        (p.rule.as_str(), p.iface_in.as_str(), p.src.as_str()),
        ("filter_IN_public_REJECT", "wlan0", "192.168.1.6")
    );
    assert_eq!((p.dst_mac.as_str(), p.src_mac.as_str()), ("ff:ff:ff:ff:ff:ff", "98:06:3c:dc:e1:34"));
    assert_eq!((p.spt, p.dpt, p.ttl, p.len), (Some(37492), Some(15600), Some(64), Some(63)));
    assert_eq!(target(&p), Target::Broadcast);
    assert!(summary(&p).starts_with("Yerel ağdan tüm ağa yayın · udp/15600"));
    assert!(reason(&p.rule).contains("“public” bölgesinde"));
    assert!(assessment(&p).starts_with("Zararsız"));
    assert!(!random_mac(&p.src_mac));
    assert!(random_mac("da:a1:19:00:00:01"));
}

#[test]
fn other_lines_and_services() {
    assert_eq!(parse("segfault at 0 ip 0000"), None);
    let syn = parse("FINAL_REJECT: IN=eth0 OUT= SRC=203.0.113.7 DST=10.0.0.2 PROTO=TCP SPT=4444 DPT=22 SYN")
        .unwrap();
    assert!(syn.syn && assessment(&syn).starts_with("İnternetten bağlantı denemesi"));
    assert!(reason(&syn.rule).contains("son kuralda"));
    assert_eq!(service("udp", 5353), Some("mDNS/Bonjour (yerel ağda cihaz ve servis keşfi)"));
    assert_eq!(service("udp", 15600), None);
}

#[test]
fn tally_separates_noise_from_scans() {
    let mut lines = vec![LINE.to_string(), LINE.to_string()];
    for port in 20..30 {
        lines.push(format!(
            "FINAL_REJECT: IN=eth0 OUT= SRC=203.0.113.7 DST=10.0.0.2 PROTO=TCP SPT=4444 DPT={port} SYN"
        ));
    }
    lines.push("FINAL_REJECT: IN=eth0 OUT= SRC=198.51.100.1 DST=10.0.0.2 PROTO=TCP SPT=1 DPT=22 SYN".into());
    let t = tally(lines.iter().map(String::as_str));
    assert_eq!((t.broadcast, t.direct), (2, 11));
    assert_eq!(t.scanners, vec![("203.0.113.7".to_string(), 10)]);
}
