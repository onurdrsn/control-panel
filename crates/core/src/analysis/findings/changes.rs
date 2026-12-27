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

use crate::analysis::{Ctx, Finding, Sev, Target, finding, key_info};
use crate::model::{IntegrityState, Report};
use std::collections::BTreeSet;

pub(super) fn rules(ctx: &Ctx, f: &mut Vec<Finding>) {
    let a = &ctx.r.activity;
    for (k, ch) in a.changes.iter().filter(|(_, c)| c.count > 0) {
        let info = key_info(k);
        let human: BTreeSet<&str> =
            ch.items.iter().filter(|c| c.auid != "sistem").map(|c| c.comm.as_str()).collect();
        let t = format!("{} değişti", info.name);
        match info.sev {
            Sev::Crit => f.push(finding(
                Sev::Crit,
                "Değişiklik",
                t,
                format!("{} olay · {}", ch.count, info.what),
                Target::Changes,
            )),
            Sev::Warn if !human.is_empty() => {
                let progs: Vec<&str> = human.into_iter().take(4).collect();
                f.push(finding(
                    Sev::Warn,
                    "Değişiklik",
                    t,
                    format!("{} olay · {}", ch.count, progs.join(", ")),
                    Target::Changes,
                ))
            }
            _ => {}
        }
    }
    integrity(ctx, f);
}

fn integrity(ctx: &Ctx, f: &mut Vec<Finding>) {
    let a = &ctx.r.activity;
    let i = &a.integrity;
    match i.state {
        IntegrityState::Differences => f.push(finding(
            Sev::Crit,
            "Bütünlük",
            "AIDE sistem dosyalarında fark buldu".into(),
            format!("+{} −{} ~{}", i.added, i.removed, i.changed),
            Target::Changes,
        )),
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
        let t = format!("/etc içinde {} kaydedilmemiş değişiklik", a.etc.uncommitted.len());
        f.push(finding(Sev::Info, "Değişiklik", t, "etckeeper günlük kaydeder".into(), Target::Changes));
    }
}

/// Number of change events in critical keys plus warning keys touched by humans.
pub(crate) fn critical_change_count(r: &Report) -> usize {
    r.activity
        .changes
        .iter()
        .filter(|(k, c)| match key_info(k).sev {
            Sev::Crit => true,
            Sev::Warn => c.items.iter().any(|x| x.auid != "sistem"),
            _ => false,
        })
        .map(|(_, c)| c.count)
        .sum()
}
