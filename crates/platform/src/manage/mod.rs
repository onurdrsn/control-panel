/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/manage/mod.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: System management: services/units, startup programs and         */
/*            schedules (per-OS dispatch).                                    */
/*                                                                            */
/* ************************************************************************** */

//! System management: services/units, startup programs and schedules (per-OS dispatch).

pub mod admin;
pub mod schedule;
pub mod startup;
pub mod units;
