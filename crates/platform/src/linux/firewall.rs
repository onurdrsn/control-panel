/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/firewall.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Firewall state on Linux: firewalld zones, ufw rules and the     */
/*            nftables ruleset.                                               */
/*                                                                            */
/* ************************************************************************** */

//! Firewall state on Linux: firewalld zones, ufw rules and the nftables ruleset.

use crate::exec::{run, which};
use cp_core::model::{Firewall, Zone};

pub fn collect() -> Vec<Firewall> {
    vec![firewalld(), ufw(), nftables()]
}

fn firewalld() -> Firewall {
    let mut fw = Firewall { name: "firewalld".into(), ..Default::default() };
    let Some(fc) = which("firewall-cmd") else {
        fw.summary = "Kurulu değil".into();
        return fw;
    };
    fw.installed = true;
    fw.active = run(&fc, &["--state"]).trim() == "running";
    if !fw.active {
        fw.summary = "Kurulu ama çalışmıyor".into();
        return fw;
    }
    let def = run(&fc, &["--get-default-zone"]).trim().to_string();
    fw.log_denied = run(&fc, &["--get-log-denied"]).trim().to_string();
    let names: Vec<String> = run(&fc, &["--get-active-zones"])
        .lines()
        .filter(|l| !l.starts_with(' ') && !l.trim().is_empty())
        .filter_map(|l| l.split_whitespace().next().map(String::from))
        .collect();
    for z in &names {
        let out = run(&fc, &[&format!("--zone={z}"), "--list-all"]);
        let fields = out
            .lines()
            .skip(1)
            .filter_map(|l| l.trim().split_once(':'))
            .map(|(k, v)| (k.trim().into(), v.trim().into()))
            .collect();
        fw.zones.push(Zone { name: z.clone(), default: *z == def, fields });
    }
    fw.summary = format!("{} etkin bölge · varsayılan: {def}", names.len());
    fw
}

fn ufw() -> Firewall {
    let mut u = Firewall { name: "ufw".into(), summary: "Kurulu değil".into(), ..Default::default() };
    let Some(bin) = which("ufw") else { return u };
    let out = run(&bin, &["status", "verbose"]);
    u.installed = true;
    u.active = out.contains("Status: active");
    u.summary = out.lines().next().unwrap_or("").to_string();
    let rules = out
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| (String::new(), l.to_string()))
        .collect();
    u.zones.push(Zone { name: "kurallar".into(), default: true, fields: rules });
    u
}

fn nftables() -> Firewall {
    let mut n =
        Firewall {
            name: "nftables".into(), summary: "nft aracı kurulu değil".into(), ..Default::default()
        };
    let Some(nft) = which("nft") else { return n };
    let tables: Vec<String> = run(&nft, &["list", "tables"])
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    n.installed = true;
    n.active = !tables.is_empty();
    n.summary = format!("{} tablo", tables.len());
    n.zones.push(Zone {
        name: "tablolar".into(),
        default: true,
        fields: tables.into_iter().map(|t| (String::new(), t)).collect(),
    });
    n
}
