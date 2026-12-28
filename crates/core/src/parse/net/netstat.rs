/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/net/netstat.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: `netstat -an` parsing for Windows and macOS (BSD address        */
/*            notation).                                                      */
/*                                                                            */
/* ************************************************************************** */

//! `netstat -an` parsing for Windows and macOS (BSD address notation).

use super::{TcpEntry, TcpState, listens_externally, split_host_port};
use crate::model::Port;

/// TCP sockets from `netstat -an` / `netstat -ano`. `bsd` selects macOS `addr.port` notation.
pub fn netstat(text: &str, bsd: bool) -> Vec<TcpEntry> {
    text.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            let proto = p.first()?.to_ascii_lowercase();
            if !proto.starts_with("tcp") {
                return None;
            }
            let (local, remote, st) =
                if bsd { (p.get(3)?, p.get(4)?, p.get(5)?) } else { (p.get(1)?, p.get(2)?, p.get(3)?) };
            let (local_ip, local_port) = split_host_port(local, bsd)?;
            let (remote_ip, remote_port) = split_host_port(remote, bsd).unwrap_or_default();
            // `netstat -ano` (Windows) ends with the PID.
            let pid = if bsd { None } else { p.get(4).and_then(|x| x.parse().ok()) };
            let state = TcpState::from_name(st);
            Some(TcpEntry { state, local_ip, local_port, remote_ip, remote_port, uid: None, inode: 0, pid })
        })
        .collect()
}

/// Listening TCP ports from `netstat -ano` (Windows: last column is the PID).
pub fn netstat_listen(text: &str, bsd: bool) -> Vec<Port> {
    let mut res: Vec<Port> = Vec::new();
    for l in text.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        let Some(e) = netstat(l, bsd).into_iter().next() else { continue };
        if e.state != TcpState::Listen || res.iter().any(|x| x.port == e.local_port && x.addr == e.local_ip) {
            continue;
        }
        let ip = if e.local_ip == "*" { "0.0.0.0".to_string() } else { e.local_ip };
        let pid = if bsd { String::new() } else { p.last().copied().unwrap_or("").to_string() };
        res.push(Port {
            proto: "tcp".into(),
            public: listens_externally(&ip),
            addr: ip,
            port: e.local_port,
            process: String::new(),
            pid,
        });
    }
    res.sort_by_key(|p| (!p.public, p.port));
    res
}
