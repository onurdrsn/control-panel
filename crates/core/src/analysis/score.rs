/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/score.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Security score: 100 minus weighted penalties, with diminishing  */
/*            repeats per category.                                           */
/*                                                                            */
/* ************************************************************************** */

//! Security score: 100 minus weighted penalties, with diminishing repeats per category.

use super::{Finding, Sev};
use std::collections::BTreeMap;

fn weight(s: Sev) -> i32 {
    match s {
        Sev::Crit => 14,
        Sev::Warn => 5,
        Sev::Info => 1,
        Sev::Ok => 0,
    }
}

/// Score in 0..=100; the first finding of a (severity, category) pair costs full weight.
pub fn score(findings: &[Finding]) -> u32 {
    let mut seen: BTreeMap<(Sev, &str), u32> = BTreeMap::new();
    let mut score: i32 = 100;
    for f in findings {
        let n = seen.entry((f.sev, f.cat)).or_insert(0);
        *n += 1;
        let w = weight(f.sev);
        score -= if *n == 1 { w } else { (w / 3).max(if w > 0 { 1 } else { 0 }) };
    }
    score.clamp(0, 100) as u32
}
