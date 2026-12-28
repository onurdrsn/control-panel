/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/live/owners.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Which process owns each TCP socket: name, executable path and   */
/*            user.                                                           */
/*                                                                            */
/* ************************************************************************** */

//! Which process owns each TCP socket: name, executable path and user.
//!
//! Linux maps socket inodes to processes through `/proc/<pid>/fd` (only the user's own processes
//! are readable without privileges; others keep their owner's uid). Windows `netstat -ano` names
//! the PID directly. Names and paths come from sysinfo.

use cp_core::parse::net::TcpEntry;
use std::collections::{HashMap, HashSet};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Owner of a connection; `pid` is `None` when the process cannot be seen (another user's).
#[derive(Clone, Default, Debug, PartialEq)]
pub struct PeerProc {
    pub pid: Option<u32>,
    pub name: String,
    pub exe: String,
    pub user: String,
}

#[derive(Default)]
pub struct Owners {
    by_inode: HashMap<u64, u32>,
    /// Inodes not found in any readable process at the last scan.
    hidden: HashSet<u64>,
    users: HashMap<u32, String>,
}

impl Owners {
    /// Owner of every entry (same order).
    pub fn resolve(&mut self, entries: &[TcpEntry], sys: Option<&mut System>) -> Vec<Option<PeerProc>> {
        let pids = self.pids(entries);
        let wanted: Vec<Pid> = pids.iter().flatten().map(|p| Pid::from_u32(*p)).collect();
        let sys = sys.map(|s| {
            let kind = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);
            s.refresh_processes_specifics(ProcessesToUpdate::Some(&wanted), true, kind);
            &*s
        });
        entries.iter().zip(pids).map(|(e, pid)| self.describe(e, pid, sys)).collect()
    }

    fn describe(&mut self, e: &TcpEntry, pid: Option<u32>, sys: Option<&System>) -> Option<PeerProc> {
        let user = e.uid.map(|u| self.user(u)).unwrap_or_default();
        let Some(pid) = pid else {
            return (!user.is_empty()).then(|| PeerProc { user, ..Default::default() });
        };
        let p = sys.and_then(|s| s.process(Pid::from_u32(pid)));
        let name = p.map(|p| p.name().to_string_lossy().into_owned()).unwrap_or_default();
        let exe = p.and_then(|p| p.exe()).map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
        Some(PeerProc { pid: Some(pid), name, exe, user })
    }

    fn pids(&mut self, entries: &[TcpEntry]) -> Vec<Option<u32>> {
        if cfg!(target_os = "linux") {
            let unknown = |e: &TcpEntry| e.inode != 0 && !self.by_inode.contains_key(&e.inode);
            if entries.iter().any(|e| unknown(e) && !self.hidden.contains(&e.inode)) {
                self.by_inode = socket_owners();
                self.hidden =
                    entries.iter().map(|e| e.inode).filter(|i| !self.by_inode.contains_key(i)).collect();
            }
            return entries.iter().map(|e| self.by_inode.get(&e.inode).copied()).collect();
        }
        entries.iter().map(|e| e.pid.filter(|p| *p > 4)).collect()
    }

    fn user(&mut self, uid: u32) -> String {
        if self.users.is_empty() {
            self.users = passwd(&crate::fsx::read("/etc/passwd"));
        }
        self.users.get(&uid).cloned().unwrap_or_else(|| format!("uid {uid}"))
    }
}

fn passwd(text: &str) -> HashMap<u32, String> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(':').collect();
            Some((f.get(2)?.parse().ok()?, f.first()?.to_string()))
        })
        .collect()
}

/// socket inode → pid for every process whose file descriptors we may read.
fn socket_owners() -> HashMap<u64, u32> {
    let mut m = HashMap::new();
    let Ok(procs) = std::fs::read_dir("/proc") else { return m };
    for p in procs.flatten() {
        let Some(pid) = p.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let Ok(fds) = std::fs::read_dir(p.path().join("fd")) else { continue };
        for fd in fds.flatten() {
            let Ok(link) = std::fs::read_link(fd.path()) else { continue };
            let l = link.to_string_lossy();
            if let Some(n) = l.strip_prefix("socket:[").and_then(|r| r.strip_suffix(']'))
                && let Ok(inode) = n.parse()
            {
                m.entry(inode).or_insert(pid);
            }
        }
    }
    m
}
