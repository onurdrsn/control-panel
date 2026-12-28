/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/net/procfs.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Linux procfs network files: `/proc/net/tcp{,6}`,                */
/*            `/proc/net/{netstat,snmp}`, `/proc/net/dev`.                    */
/*                                                                            */
/* ************************************************************************** */

//! Linux procfs network files: `/proc/net/tcp{,6}`, `/proc/net/{netstat,snmp}`, `/proc/net/dev`.

use super::{TcpEntry, TcpState};
use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr};

fn v4(h: &str) -> String {
    Ipv4Addr::from(u32::from_str_radix(h, 16).unwrap_or(0).to_le_bytes()).to_string()
}

fn v6(h: &str) -> String {
    let mut b = [0u8; 16];
    for i in 0..4 {
        let w = h.get(i * 8..i * 8 + 8).and_then(|s| u32::from_str_radix(s, 16).ok()).unwrap_or(0);
        b[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
    }
    let a = Ipv6Addr::from(b);
    a.to_ipv4_mapped().map(|x| x.to_string()).unwrap_or_else(|| a.to_string())
}

fn state(code: &str) -> TcpState {
    match code {
        "01" => TcpState::Established,
        "02" => TcpState::SynSent,
        "03" => TcpState::SynRecv,
        "06" => TcpState::TimeWait,
        "0A" => TcpState::Listen,
        _ => TcpState::Other,
    }
}

/// Parse a `/proc/net/tcp` (or tcp6 when `ipv6`) table.
pub fn proc_tcp(text: &str, ipv6: bool) -> Vec<TcpEntry> {
    let addr = |s: &str| -> Option<(String, u16)> {
        let (ip, port) = s.split_once(':')?;
        Some((if ipv6 { v6(ip) } else { v4(ip) }, u16::from_str_radix(port, 16).ok()?))
    };
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            let (local_ip, local_port) = addr(p.get(1)?)?;
            let (remote_ip, remote_port) = addr(p.get(2)?)?;
            let uid = p.get(7).and_then(|u| u.parse().ok());
            let inode = p.get(9).and_then(|i| i.parse().ok()).unwrap_or(0);
            let state = state(p.get(3)?);
            Some(TcpEntry { state, local_ip, local_port, remote_ip, remote_port, uid, inode, pid: None })
        })
        .collect()
}

/// Merge `/proc/net/netstat` and `/proc/net/snmp` header/value line pairs into `Prefix.Key → value`.
pub fn counters(texts: &[&str]) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    for txt in texts {
        let lines: Vec<&str> = txt.lines().collect();
        for pair in lines.chunks(2).filter(|p| p.len() == 2) {
            let prefix = pair[0].split(':').next().unwrap_or("");
            for (k, v) in pair[0].split_whitespace().skip(1).zip(pair[1].split_whitespace().skip(1)) {
                map.insert(format!("{prefix}.{k}"), v.parse().unwrap_or(0));
            }
        }
    }
    map
}

/// `/proc/net/dev` → interface → (rx bytes, tx bytes).
pub fn netdev(text: &str) -> HashMap<String, (u64, u64)> {
    text.lines()
        .skip(2)
        .filter_map(|l| {
            let (n, rest) = l.split_once(':')?;
            let v: Vec<u64> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            Some((n.trim().to_string(), (*v.first()?, *v.get(8)?)))
        })
        .collect()
}
