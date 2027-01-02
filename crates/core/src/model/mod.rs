/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/mod.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Report schema exchanged as JSON between the privileged helper   */
/*            and the GUI.                                                    */
/*                                                                            */
/* ************************************************************************** */

//! Report schema exchanged as JSON between the privileged helper and the GUI.

mod activity;
mod enums;
mod geo;
mod known;
mod manage;
mod report;
mod security;
mod support;
mod system;
mod threats;

pub use activity::*;
pub use enums::*;
pub use geo::*;
pub use known::*;
pub use manage::*;
pub use report::*;
pub use security::*;
pub use system::*;
pub use threats::*;
