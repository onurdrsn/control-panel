/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/validate.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Allow-list validation for identifiers that reach the service    */
/*            manager or docker.                                              */
/*                                                                            */
/* ************************************************************************** */

//! Allow-list validation for identifiers that reach the service manager or docker.
//!
//! Commands are always spawned without a shell; these checks are a second
//! line of defence so that no option-like or path-like value is ever forwarded.

/// Unit / service names: `[A-Za-z0-9@._:-]`, no leading `-` or `.`, max 255 bytes.
/// Windows service names and macOS launchd labels satisfy the same alphabet.
pub fn valid_unit_name(s: &str) -> bool {
    let ok_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | ':' | '-');
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with(['-', '.'])
        && !s.contains("..")
        && s.chars().all(ok_char)
}

/// Docker container/image reference: id, name or `repo/name:tag@sha256:…`.
pub fn valid_container_ref(s: &str) -> bool {
    let ok_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '/' | ':' | '@');
    !s.is_empty()
        && s.len() <= 256
        && s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && !s.contains("..")
        && s.chars().all(ok_char)
}
