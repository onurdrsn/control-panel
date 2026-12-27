/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/lib.rs                                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Control Panel core: report schema, text parsers, security       */
/*            analysis and action validation.                                 */
/*                                                                            */
/* ************************************************************************** */

//! Control Panel core: report schema, text parsers, security analysis and action validation.
//!
//! This crate has no I/O. Every function takes text or data and returns data,
//! which keeps it fully unit-testable on every operating system.

pub mod action;
pub mod analysis;
pub mod edit;
pub mod model;
pub mod parse;
pub mod text;
