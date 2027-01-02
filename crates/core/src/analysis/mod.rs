/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/mod.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Security analysis engine: findings, score, protection layers    */
/*            and attack verdicts.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Security analysis engine: findings, score, protection layers and attack verdicts.

mod brute;
mod exposure;
mod findings;
mod keys;
mod layers;
mod review;
mod score;
mod types;
mod verdicts;
mod visible;

/// Helpers shared between rule modules.
mod findings_helpers {
    pub(crate) use super::findings::unexpected;
}

pub use brute::group as brute_groups;
pub use exposure::{FwChange, close_plan, exposure, port_allowed};
pub use keys::{KeyInfo, key_info};
pub use review::{CHANGE, Review, TRUSTED_EXE, is_own};
pub use types::*;
pub use visible::{tab_visible, target_visible, topic_visible};

use crate::model::Report;

/// Run every rule over a report (nothing acknowledged).
pub fn analyze(r: &Report) -> Analysis {
    analyze_with(r, &Review::default())
}

/// Run every rule; acknowledged findings are listed apart and do not lower the score.
pub fn analyze_with(r: &Report, review: &Review) -> Analysis {
    let exposure = exposure(&r.security);
    let ctx = Ctx { r, exposure: &exposure, review };
    let all = findings::collect(&ctx).into_iter().filter(|f| target_visible(r, f.target)).collect();
    let (mut findings, reviewed) = review.split(all);
    findings.sort_by_key(|f| f.sev);
    let score = score::score(&findings);
    let layers = layers::layers(&ctx).into_iter().filter(|l| topic_visible(r, l.topic)).collect();
    let verdicts = verdicts::verdicts(&ctx).into_iter().filter(|x| topic_visible(r, x.topic)).collect();
    let crit_changes = findings::critical_change_count(&ctx);
    let level = findings.first().map(|f| f.sev);
    Analysis { findings, reviewed, score, layers, verdicts, exposure, crit_changes, level }
}

/// Shared inputs of every rule module.
pub(crate) struct Ctx<'a> {
    pub r: &'a Report,
    pub exposure: &'a [Exposure],
    pub review: &'a Review,
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
#[path = "review_tests.rs"]
mod review_tests;
