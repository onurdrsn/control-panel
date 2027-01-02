/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/audit/assemble.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Groups audit records into events and turns them into terminal   */
/*            commands and changes.                                           */
/*                                                                            */
/* ************************************************************************** */

//! Groups audit records into events and turns them into terminal commands and changes.

use super::files;
use super::{fields, record, unhex};
use crate::model::{AuthFail, Change, Denial, KernelEvent, KeyChanges, TermCmd};
use crate::text::fmt_epoch;
use std::collections::{BTreeMap, HashMap};

/// Audit rule keys the collector reports as change categories.
pub const KEYS: &[&str] = &[
    "hesap",
    "yetki",
    "ssh",
    "servis",
    "zamanlama",
    "kancalama",
    "kabuk",
    "otobaslat",
    "ag",
    "modul",
    "saat",
    "denetim",
    "paket",
    "docker",
];

#[derive(Default)]
struct Event {
    epoch: i64,
    syscall: Option<HashMap<String, String>>,
    cmd: Option<String>,
    title: String,
    cwd: String,
    /// (name, nametype) of every PATH record.
    items: Vec<(String, String)>,
}

/// Everything extracted from the audit trail.
#[derive(Default, Debug)]
pub struct AuditOut {
    pub terminal: Vec<TermCmd>,
    pub changes: BTreeMap<String, KeyChanges>,
    pub denials: Vec<Denial>,
    pub denials_total: usize,
    pub auth: Vec<AuthFail>,
    pub anomalies: Vec<KernelEvent>,
}

/// Streaming assembler: feed lines with [`Assembler::line`], then call [`Assembler::finish`].
pub struct Assembler<F: Fn(&str) -> String> {
    since: i64,
    user_name: F,
    events: HashMap<String, Event>,
    order: Vec<String>,
    denials: HashMap<(String, String, String, String), Denial>,
    out: AuditOut,
}

impl<F: Fn(&str) -> String> Assembler<F> {
    /// `user_name` maps a numeric uid/auid string to a login name.
    pub fn new(since: i64, user_name: F) -> Self {
        Assembler {
            since,
            user_name,
            events: HashMap::new(),
            order: Vec::new(),
            denials: HashMap::new(),
            out: AuditOut::default(),
        }
    }

    /// Consume one raw audit.log line.
    pub fn line(&mut self, line: &str) {
        let Some(r) = record(line) else { return };
        if r.epoch < self.since {
            return;
        }
        match r.kind {
            "SYSCALL" | "EXECVE" | "PATH" | "CWD" | "PROCTITLE" => self.part(r.kind, r.id, r.epoch, r.body),
            "AVC" if r.body.contains("apparmor=\"DENIED\"") => self.denial(r.epoch, r.body),
            "USER_AUTH" | "USER_LOGIN" | "USER_ACCT" if r.body.contains("res=failed") => {
                self.auth_fail(r.kind, r.epoch, r.body)
            }
            k if k.starts_with("ANOM_") && self.out.anomalies.len() < 300 => {
                self.out.anomalies.push(KernelEvent {
                    time: fmt_epoch(r.epoch),
                    kind: k.to_string(),
                    message: r.body.chars().take(400).collect(),
                })
            }
            _ => {}
        }
    }

    fn part(&mut self, kind: &str, id: &str, epoch: i64, body: &str) {
        let ev = self.events.entry(id.to_string()).or_insert_with(|| {
            self.order.push(id.to_string());
            Event { epoch, ..Default::default() }
        });
        let m = fields(body);
        match kind {
            "SYSCALL" => ev.syscall = Some(m),
            "EXECVE" => {
                let n: usize = m.get("argc").and_then(|v| v.parse().ok()).unwrap_or(0);
                let args: Vec<String> = (0..n.min(96))
                    .map(|i| m.get(&format!("a{i}")).map(|v| unhex(v)).unwrap_or_default())
                    .collect();
                ev.cmd = Some(args.join(" "));
            }
            "CWD" => ev.cwd = m.get("cwd").map(|v| unhex(v)).unwrap_or_default(),
            "PROCTITLE" => {
                ev.title = m.get("proctitle").map(|v| unhex(v).trim().to_string()).unwrap_or_default()
            }
            _ => {
                if let Some(n) = m.get("name") {
                    ev.items.push((unhex(n), m.get("nametype").cloned().unwrap_or_default()));
                }
            }
        }
    }

    fn denial(&mut self, epoch: i64, body: &str) {
        self.out.denials_total += 1;
        let m: HashMap<String, String> = fields(body).into_iter().map(|(k, v)| (k, unhex(&v))).collect();
        let g = |k: &str| m.get(k).cloned().unwrap_or_default();
        let name = if m.contains_key("name") { g("name") } else { g("capname") };
        let key = (g("profile"), g("operation"), name.clone(), g("comm"));
        let d = self.denials.entry(key).or_insert_with(|| Denial {
            profile: g("profile"),
            operation: g("operation"),
            name,
            comm: g("comm"),
            ..Default::default()
        });
        d.count += 1;
        d.time = fmt_epoch(epoch);
    }

    fn auth_fail(&mut self, kind: &str, epoch: i64, body: &str) {
        let inner = body.split("msg='").nth(1).unwrap_or(body).trim_end_matches('\'');
        let m: HashMap<String, String> = fields(inner).into_iter().map(|(k, v)| (k, unhex(&v))).collect();
        let g = |k: &str| m.get(k).cloned().unwrap_or_default();
        let exe = g("exe");
        let addr = g("addr");
        self.out.auth.push(AuthFail {
            time: fmt_epoch(epoch),
            epoch,
            service: format!("audit:{}", crate::text::base(&exe)),
            user: g("acct"),
            rhost: if addr == "?" { String::new() } else { addr },
            tty: g("terminal"),
            message: format!("{kind} {}", g("op")),
        });
    }

    /// Resolve buffered events into the final output.
    pub fn finish(mut self) -> AuditOut {
        let mut changes: BTreeMap<String, Vec<Change>> =
            KEYS.iter().map(|k| (k.to_string(), Vec::new())).collect();
        for id in std::mem::take(&mut self.order) {
            let Some(ev) = self.events.remove(&id) else { continue };
            self.resolve(ev, &mut changes);
        }
        self.out.terminal.sort_by_key(|t| t.epoch);
        self.out.changes = changes.into_iter().map(|(k, v)| cap_changes(k, v)).collect();
        let mut den: Vec<Denial> = self.denials.into_values().collect();
        den.sort_by_key(|d| std::cmp::Reverse(d.count));
        den.truncate(300);
        self.out.denials = den;
        self.out
    }

    fn resolve(&mut self, ev: Event, changes: &mut BTreeMap<String, Vec<Change>>) {
        let Some(s) = &ev.syscall else { return };
        let raw = |k: &str| s.get(k).cloned().unwrap_or_default();
        let dec = |k: &str| s.get(k).map(|v| unhex(v)).unwrap_or_default();
        let key = s.get("key").filter(|v| *v != "(null)").map(|v| unhex(v)).unwrap_or_default();
        for k in key.split('\u{1}') {
            if k == "komut" {
                let tty = raw("tty");
                if tty == "(none)" || tty.is_empty() {
                    continue;
                }
                self.out.terminal.push(TermCmd {
                    time: fmt_epoch(ev.epoch),
                    epoch: ev.epoch,
                    auid: (self.user_name)(&raw("auid")),
                    uid: (self.user_name)(&raw("uid")),
                    tty,
                    cwd: ev.cwd.clone(),
                    exe: dec("exe"),
                    command: ev.cmd.clone().unwrap_or_else(|| dec("exe")),
                    success: raw("success") != "no",
                });
            } else if let Some(v) = changes.get_mut(k).filter(|_| dec("comm") != "auditctl") {
                let call = files::syscall(&raw("arch"), &raw("syscall"));
                v.push(Change {
                    time: fmt_epoch(ev.epoch),
                    epoch: ev.epoch,
                    auid: (self.user_name)(&raw("auid")),
                    uid: (self.user_name)(&raw("uid")),
                    comm: dec("comm"),
                    exe: dec("exe"),
                    paths: interesting_paths(&files::full_paths(&ev.items, &ev.cwd)),
                    syscall: call
                        .map_or_else(|| raw("syscall"), |(n, _)| format!("{} · {n}", raw("syscall"))),
                    action: call.map(|(_, m)| m.to_string()).unwrap_or_default(),
                    command: ev.cmd.clone().unwrap_or_else(|| ev.title.clone()),
                    cwd: ev.cwd.clone(),
                });
            }
        }
    }
}

fn interesting_paths(paths: &[String]) -> Vec<String> {
    let noise = |p: &String| p.starts_with("/lib") || p.starts_with("/usr/lib") || p.starts_with("/proc/");
    paths.iter().filter(|p| !noise(p)).take(6).cloned().collect()
}

/// Keep the newest entries per key (docker is very chatty, so it gets a smaller cap).
fn cap_changes(key: String, mut v: Vec<Change>) -> (String, KeyChanges) {
    v.sort_by_key(|c| c.epoch);
    let count = v.len();
    let cap = if key == "docker" { 60 } else { 400 };
    let items = v.into_iter().skip(count.saturating_sub(cap)).collect();
    (key, KeyChanges { count, items })
}
