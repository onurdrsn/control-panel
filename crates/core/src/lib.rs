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

/// Version of the GUI ↔ helper request vocabulary. Raise it whenever `action::Priv` or the
/// helper's command line changes, so the GUI can tell that an installed helper is outdated.
pub const PROTOCOL: u32 = 4;

/// What `control-panel-helper --version` prints.
pub fn helper_version_line() -> String {
    format!("control-panel-helper {} protocol {PROTOCOL}", env!("CARGO_PKG_VERSION"))
}

/// Protocol number from a `--version` line (`None` for helpers that predate it).
pub fn protocol_of(version_line: &str) -> Option<u32> {
    let mut words = version_line.split_whitespace();
    words.find(|w| *w == "protocol")?;
    words.next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_line_round_trips() {
        assert_eq!(super::protocol_of(&super::helper_version_line()), Some(super::PROTOCOL));
        assert_eq!(super::protocol_of("kullanım: …"), None);
    }
}
