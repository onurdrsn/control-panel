/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/own.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: The part of the report that belongs to the signed-in user. It   */
/*            is read by the app itself, not by                               */
/*                                                                            */
/* ************************************************************************** */

//! The part of the report that belongs to the signed-in user. It is read by the app itself, not by
//! the elevated helper: after the UAC prompt the helper may run as a different administrator, and
//! would then read that person's files and registry hive.

use cp_core::model::Report;

/// Add the user's own data to a report made by the helper.
#[cfg(windows)]
pub fn collect(r: &mut Report, since: &str) {
    let own = crate::windows::history::collect(since);
    r.activity.terminal_total = own.len();
    r.activity.terminal = own;
    let programs = std::thread::spawn(crate::windows::programs::collect);
    r.activity.system = crate::windows::snapshot::collect(since);
    r.activity.programs = programs.join().unwrap_or_default();
    crate::report::keep_newest(&mut r.activity.terminal);
}

#[cfg(not(windows))]
pub fn collect(_: &mut Report, _: &str) {}
