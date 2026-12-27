/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/findings/sessions.rs                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Session and authentication rules: unexpected users, remote      */
/*            logins, brute force, sudo denials.                              */
/*                                                                            */
/* ************************************************************************** */

//! Session and authentication rules: unexpected users, remote logins, brute force, sudo denials.

use crate::analysis::{Ctx, Finding, Sev, Target, finding};
use std::collections::BTreeSet;

pub(super) fn rules(ctx: &Ctx, f: &mut Vec<Finding>) {
    logins(ctx, f);
    brute(ctx, f);
    let a = &ctx.r.activity;
    let attack = ctx.r.threats.brute.iter().any(|b| b.remote || b.peak_10min >= 5);
    if !a.auth_failures.is_empty() && !attack {
        let t = format!("{} başarısız şifre denemesi", a.auth_failures.len());
        f.push(finding(
            Sev::Info,
            "Kimlik",
            t,
            "Yerel; muhtemelen yanlış yazılmış şifre".into(),
            Target::Sessions,
        ));
    }
    let denied = a.sudo.iter().filter(|x| x.denied).count();
    if denied > 0 {
        f.push(finding(
            Sev::Warn,
            "Yetki",
            format!("{denied} reddedilen sudo isteği"),
            String::new(),
            Target::Sudo,
        ));
    }
}

/// Users that logged in but have no local human account.
pub(crate) fn unexpected_users(ctx: &Ctx) -> Vec<String> {
    let known: BTreeSet<&str> =
        ctx.r.security.accounts.iter().filter(|a| a.uid >= 1000).map(|a| a.name.as_str()).collect();
    if known.is_empty() {
        return Vec::new();
    }
    let v: BTreeSet<String> = ctx
        .r
        .activity
        .logins
        .iter()
        .filter(|l| !l.reboot && !known.contains(l.user.as_str()))
        .map(|l| l.user.clone())
        .collect();
    v.into_iter().collect()
}

fn logins(ctx: &Ctx, f: &mut Vec<Finding>) {
    let others = unexpected_users(ctx);
    if !others.is_empty() {
        f.push(finding(
            Sev::Crit,
            "Oturum",
            "Beklenmeyen kullanıcı oturum açtı".into(),
            others.join(", "),
            Target::Sessions,
        ));
    }
    let remote: Vec<String> = ctx
        .r
        .activity
        .logins
        .iter()
        .filter(|l| !l.host.is_empty())
        .map(|l| format!("{}@{}", l.user, l.host))
        .collect();
    if !remote.is_empty() {
        f.push(finding(
            Sev::Warn,
            "Oturum",
            format!("{} uzaktan oturum açma", remote.len()),
            remote.join(", "),
            Target::Sessions,
        ));
    }
}

fn brute(ctx: &Ctx, f: &mut Vec<Finding>) {
    for b in &ctx.r.threats.brute {
        let detail =
            format!("{} servisi · {} deneme · 10 dakikada en çok {}", b.service, b.count, b.peak_10min);
        if b.remote && b.peak_10min >= 5 {
            f.push(finding(
                Sev::Crit,
                "Saldırı",
                format!("Kaba kuvvet saldırısı: {}", b.source),
                detail,
                Target::Threats,
            ));
        } else if b.remote {
            f.push(finding(
                Sev::Warn,
                "Saldırı",
                format!("Uzaktan başarısız giriş: {}", b.source),
                detail,
                Target::Threats,
            ));
        } else if b.peak_10min >= 5 {
            let t = format!("Kısa sürede çok sayıda yanlış şifre ({})", b.service);
            f.push(finding(Sev::Warn, "Kimlik", t, detail, Target::Threats));
        }
    }
}
