/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/edit/mod.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Pure text transformations behind every "add / edit / delete" in */
/*            the GUI (no I/O, fully tested).                                 */
/*                                                                            */
/* ************************************************************************** */

//! Pure text transformations behind every "add / edit / delete" in the GUI (no I/O, fully tested).

pub mod conf;
pub mod cron;
pub mod docker;
pub mod files;
pub mod sudoers;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
