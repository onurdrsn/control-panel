/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/findings/changes.rs                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Change rules: audited critical files, AIDE integrity results    */
/*            and uncommitted /etc edits.                                     */
/*                                                                            */
/* ************************************************************************** */

//! Change rules: audited critical files, AIDE integrity results and uncommitted /etc edits.

use crate::analysis::{CHANGE, Ctx, Finding, Sev, Target, finding, is_own, key_info};
use crate::model::{IntegrityState, KeyChanges};
use std::collections::BTreeSet;

/// Events of one audit key, as the rules see them.
struct Events<'a> {
    /// Not acknowledged and not made through this app (plus events beyond the kept sample).
    foreign: usize,
    /// Not acknowledged, made through this app's helper.
    own: usize,
    /// Programs behind the foreign events that a person ran.
    human: BTreeSet<&'a str>,
}

fn events<'a>(ctx: &Ctx, k: &str, ch: &'a KeyChanges) -> Events<'a> {
    let key = format!("{CHANGE}{k}");
    let fresh: Vec<_> = ch.items.iter().filter(|c| ctx.review.is_new(&key, c)).collect();
    let unseen =
        if ctx.review.acked.contains_key(&key) { 0 } else { ch.count.saturating_sub(ch.items.len()) };
    let (own, foreign): (Vec<_>, Vec<_>) = fresh.into_iter().partition(|c| is_own(c));
    let human = foreign.iter().filter(|c| c.auid != "sistem").map(|c| c.comm.as_str()).collect();
    Events { foreign: foreign.len() + unseen, own: own.len(), human }
}

pub(super) fn rules(ctx: &Ctx, f: &mut Vec<Finding>) {
    for (k, ch) in ctx.r.activity.changes.iter().filter(|(_, c)| c.count > 0) {
        let info = key_info(k);
        let e = events(ctx, k, ch);
        let t = format!("{} değişti", info.name);
        let key = format!("{CHANGE}{k}");
        let found = match info.sev {
            Sev::Crit if e.foreign > 0 => Some(finding(
                Sev::Crit,
                "Değişiklik",
                t,
                format!("{} olay · {}", e.foreign, info.what),
                Target::Changes,
            )),
            Sev::Warn if !e.human.is_empty() => {
                let progs: Vec<&str> = e.human.into_iter().take(4).collect();
                let d = format!("{} olay · {}", e.foreign, progs.join(", "));
                Some(finding(Sev::Warn, "Değişiklik", t, d, Target::Changes))
            }
            Sev::Crit | Sev::Warn if e.own > 0 => {
                let t = format!("{} Security Manager ile değiştirildi", info.name);
                let d = format!("{} olay · sizin onayınızla yapıldı", e.own);
                Some(finding(Sev::Info, "Değişiklik", t, d, Target::Changes))
            }
            _ => None,
        };
        f.extend(found.map(|x| x.keyed(key)));
    }
    integrity(ctx, f);
}

fn integrity(ctx: &Ctx, f: &mut Vec<Finding>) {
    let a = &ctx.r.activity;
    let i = &a.integrity;
    match i.state {
        IntegrityState::Differences => f.push(
            finding(
                Sev::Crit,
                "Bütünlük",
                "AIDE sistem dosyalarında fark buldu".into(),
                format!("+{} −{} ~{} · son kontrol {}", i.added, i.removed, i.changed, i.time),
                Target::Changes,
            )
            // A newer check gets a new key, so acknowledging one report never hides the next.
            .keyed(format!("aide:{}", i.time)),
        ),
        IntegrityState::Interrupted | IntegrityState::Unknown => f.push(finding(
            Sev::Info,
            "Bütünlük",
            "AIDE bütünlük kontrolü tamamlanmamış".into(),
            "Son kontrol yarıda kesilmiş ya da sonucu okunamadı".into(),
            Target::Changes,
        )),
        _ => {}
    }
    if !a.etc.uncommitted.is_empty() {
        let n = a.etc.uncommitted.len();
        let t = format!("/etc içinde {n} kaydedilmemiş değişiklik");
        let d = "etckeeper günlük kaydeder".into();
        f.push(finding(Sev::Info, "Değişiklik", t, d, Target::Changes).keyed(format!("etc-uncommitted:{n}")));
    }
}

/// Unacknowledged foreign change events in critical keys plus warning keys touched by people.
pub(crate) fn critical_change_count(ctx: &Ctx) -> usize {
    let mut n = 0;
    for (k, ch) in &ctx.r.activity.changes {
        let e = events(ctx, k, ch);
        n += match key_info(k).sev {
            Sev::Crit => e.foreign,
            Sev::Warn if !e.human.is_empty() => e.foreign,
            _ => 0,
        };
    }
    n
}
