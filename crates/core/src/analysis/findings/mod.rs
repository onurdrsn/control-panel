/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/findings/mod.rs                        */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Finding rules, grouped by domain; every rule appends to a       */
/*            shared list.                                                    */
/*                                                                            */
/* ************************************************************************** */

//! Finding rules, grouped by domain; every rule appends to a shared list.

mod changes;
mod network;
mod privilege;
mod sessions;
mod system;
mod threats;

pub(crate) use changes::critical_change_count;
pub(crate) use sessions::unexpected_users as unexpected;

use super::{Ctx, Finding};

/// Run every rule group.
pub(crate) fn collect(ctx: &Ctx) -> Vec<Finding> {
    let mut f = Vec::new();
    privilege::rules(ctx, &mut f);
    sessions::rules(ctx, &mut f);
    changes::rules(ctx, &mut f);
    network::rules(ctx, &mut f);
    system::rules(ctx, &mut f);
    threats::rules(ctx, &mut f);
    f
}
