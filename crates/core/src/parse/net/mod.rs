/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/net/mod.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Network parsers: `ss`, `/proc/net/tcp`, `netstat -an`           */
/*            (Windows/macOS), counters, interfaces.                          */
/*                                                                            */
/* ************************************************************************** */

//! Network parsers: `ss`, `/proc/net/tcp`, `netstat -an` (Windows/macOS), counters, interfaces.

mod netstat;
mod procfs;

pub use netstat::{netstat, netstat_listen};
pub use procfs::{counters, netdev, proc_tcp};

use crate::model::{Conn, Port};
use regex::Regex;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::LazyLock;

static SS_USERS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\("([^"]+)",pid=(\d+)"#).unwrap());

/// Normalised TCP connection state shared by every platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TcpState {
    Established,
    SynSent,
    SynRecv,
    TimeWait,
    Listen,
    Other,
}

/// One TCP socket from any source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TcpEntry {
    pub state: TcpState,
    pub local_ip: String,
    pub local_port: u16,
    pub remote_ip: String,
    pub remote_port: u16,
    /// Owner uid (Linux procfs).
    pub uid: Option<u32>,
    /// Socket inode (Linux procfs), used to find the owning process.
    pub inode: u64,
    /// Owning process when the source names it (Windows `netstat -ano`).
    pub pid: Option<u32>,
}

impl TcpState {
    /// Parse textual state names used by `ss` and `netstat`.
    pub fn from_name(s: &str) -> Self {
        match s.to_ascii_uppercase().as_str() {
            "ESTAB" | "ESTABLISHED" => TcpState::Established,
            "SYN-SENT" | "SYN_SENT" => TcpState::SynSent,
            "SYN-RECV" | "SYN_RECV" | "SYN_RECEIVED" | "SYN_RCVD" => TcpState::SynRecv,
            "TIME-WAIT" | "TIME_WAIT" => TcpState::TimeWait,
            "LISTEN" | "LISTENING" => TcpState::Listen,
            _ => TcpState::Other,
        }
    }
}

/// Split `addr:port`, `[v6]:port`, `*:port` or BSD-style `addr.port`.
pub fn split_host_port(s: &str, bsd: bool) -> Option<(String, u16)> {
    let (h, p) = if bsd { s.rsplit_once('.')? } else { s.rsplit_once(':')? };
    let h = h.split('%').next().unwrap_or("").trim_matches(['[', ']']);
    let h = h.strip_prefix("::ffff:").unwrap_or(h);
    Some((h.to_string(), p.parse().unwrap_or(0)))
}

/// Routable (internet) address? Private, loopback, link-local and CGNAT are not.
pub fn is_public(ip: &str) -> bool {
    if let Ok(a) = ip.parse::<Ipv4Addr>() {
        let o = a.octets();
        let cgnat = o[0] == 100 && (64..128).contains(&o[1]);
        return !(a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified() || cgnat);
    }
    if let Ok(a) = ip.parse::<Ipv6Addr>() {
        let s = a.segments()[0];
        return !(a.is_loopback() || a.is_unspecified() || (s & 0xfe00) == 0xfc00 || (s & 0xffc0) == 0xfe80);
    }
    false
}

/// Listening address reachable from other machines?
pub fn listens_externally(addr: &str) -> bool {
    !(addr.starts_with("127.") || addr == "::1" || addr == "localhost" || addr.starts_with("fe80"))
}

/// `ss -tulpnH` → listening ports (deduplicated per proto/port/process/exposure).
pub fn ss_listen(text: &str) -> Vec<Port> {
    let mut res: Vec<Port> = Vec::new();
    for l in text.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        let Some((addr, port)) = p.get(4).and_then(|s| split_host_port(s, false)) else { continue };
        let procs: Vec<(String, String)> =
            SS_USERS.captures_iter(l).map(|c| (c[1].into(), c[2].into())).collect();
        let (process, pid) = procs.into_iter().next().unwrap_or_default();
        let x = Port { proto: p[0].into(), public: listens_externally(&addr), addr, port, process, pid };
        if !res
            .iter()
            .any(|o| o.proto == x.proto && o.port == x.port && o.public == x.public && o.process == x.process)
        {
            res.push(x);
        }
    }
    res.sort_by_key(|p| (!p.public, p.port));
    res
}

/// `ss -tanpH` → non-listening TCP connections.
pub fn ss_conns(text: &str) -> Vec<Conn> {
    text.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 5 || p[0] == "LISTEN" {
                return None;
            }
            Some(Conn {
                proto: "tcp".into(),
                state: p[0].into(),
                local: p[3].into(),
                remote: p[4].into(),
                remote_ip: split_host_port(p[4], false).map(|x| x.0).unwrap_or_default(),
                process: SS_USERS.captures(l).map(|c| c[1].to_string()).unwrap_or_default(),
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
