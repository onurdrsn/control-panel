/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/brute.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Brute-force detection: group failed logins by source and find   */
/*            the 10-minute peak.                                             */
/*                                                                            */
/* ************************************************************************** */

//! Brute-force detection: group failed logins by source and find the 10-minute peak.

use crate::model::{AuthFail, BruteGroup};
use crate::parse::authlog::is_remote;
use std::collections::{BTreeMap, BTreeSet};

/// Sliding-window maximum number of events within `window` seconds (input sorted).
pub fn peak(epochs: &[i64], window: i64) -> usize {
    let (mut best, mut j) = (0, 0);
    for i in 0..epochs.len() {
        while epochs[i] - epochs[j] > window {
            j += 1;
        }
        best = best.max(i - j + 1);
    }
    best
}

/// Group failures by (remote source or "yerel", service), most aggressive first.
pub fn group(fails: &[AuthFail]) -> Vec<BruteGroup> {
    let mut g: BTreeMap<(String, String), Vec<&AuthFail>> = BTreeMap::new();
    for f in fails {
        let src = if is_remote(&f.rhost) { f.rhost.clone() } else { "yerel".into() };
        g.entry((src, f.service.trim_start_matches("audit:").to_string())).or_default().push(f);
    }
    let mut res: Vec<BruteGroup> =
        g.into_iter().map(|((source, service), v)| summarize(source, service, &v)).collect();
    res.sort_by(|a, b| b.peak_10min.cmp(&a.peak_10min).then(b.count.cmp(&a.count)));
    res
}

fn summarize(source: String, service: String, v: &[&AuthFail]) -> BruteGroup {
    let mut ep: Vec<i64> = v.iter().map(|f| f.epoch).collect();
    ep.sort_unstable();
    let users: BTreeSet<String> = v.iter().map(|f| f.user.clone()).filter(|u| !u.is_empty()).collect();
    BruteGroup {
        remote: source != "yerel",
        source,
        service,
        users: users.into_iter().collect(),
        count: v.len(),
        peak_10min: peak(&ep, 600),
        first: v.first().map(|f| f.time.clone()).unwrap_or_default(),
        last: v.last().map(|f| f.time.clone()).unwrap_or_default(),
    }
}
