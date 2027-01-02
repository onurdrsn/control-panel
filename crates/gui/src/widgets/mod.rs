/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/mod.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Reusable visual components shared by every page.                */
/*                                                                            */
/* ************************************************************************** */

//! Reusable visual components shared by every page.

mod card;
mod chart;
mod chip;
mod confirm;
mod form;
mod input;
mod kpi;
mod ring;
mod table;
mod text;
mod toast;

pub use crate::i18n::tr;
pub use card::*;
pub use chart::*;
pub use chip::*;
pub use confirm::*;
pub use form::*;
pub use input::*;
pub use kpi::*;
pub use ring::*;
pub use table::*;
pub use text::*;
pub use toast::*;
