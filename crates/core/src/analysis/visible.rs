/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/visible.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Which cards, tabs and findings make sense on the platform a     */
/*            report comes from.                                              */
/*                                                                            */
/* ************************************************************************** */

//! Which cards, tabs and findings make sense on the platform a report comes from.

use super::{SecTab, Target, Topic};
use crate::model::{Feature, Platform, Report};

/// SSH is optional on Windows: it is shown only when the OpenSSH server is installed.
fn ssh(r: &Report) -> bool {
    r.meta.platform != Platform::Windows || r.has_service("sshd")
}

/// Whether the topic's card or protection layer applies to the report's platform.
pub fn topic_visible(r: &Report, t: Topic) -> bool {
    match t {
        Topic::AccessControl | Topic::Denial => r.has(Feature::AccessControl),
        Topic::Audit => r.has(Feature::Audit),
        Topic::Integrity => r.has(Feature::Integrity),
        Topic::Sudo => r.has(Feature::Sudo),
        Topic::Syn | Topic::Ddos | Topic::Scan | Topic::Sniff | Topic::Kernel => r.has(Feature::Kernel),
        Topic::Fail2ban => r.meta.platform != Platform::Windows,
        Topic::Lockout => r.meta.platform == Platform::Windows && r.security.lockout.is_some(),
        Topic::Ssh => ssh(r),
        Topic::Firewall | Topic::SecureBoot | Topic::Disk | Topic::Brute | Topic::Process | Topic::Remote => {
            true
        }
    }
}

/// Whether a tab of the security page applies to the report's platform.
pub fn tab_visible(r: &Report, t: SecTab) -> bool {
    match t {
        SecTab::Privileges => r.has(Feature::Sudo),
        SecTab::Access => r.has(Feature::AccessControl),
        SecTab::Kernel => r.has(Feature::Kernel),
        SecTab::Ssh => ssh(r),
        SecTab::Firewall | SecTab::Services | SecTab::Ports | SecTab::Accounts | SecTab::System => true,
    }
}

/// Whether the place a finding points at exists.
pub fn target_visible(r: &Report, t: Target) -> bool {
    match t {
        Target::Sudo => r.has(Feature::Sudo),
        Target::Terminal => r.has(Feature::Terminal),
        Target::Changes => r.has(Feature::Changes),
        Target::Security(tab) => tab_visible(r, tab),
        _ => true,
    }
}

#[cfg(test)]
#[path = "visible_tests.rs"]
mod tests;
