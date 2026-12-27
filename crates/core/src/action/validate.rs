/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/validate.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Allow-list validation for identifiers that reach the service    */
/*            manager, docker or the helper.                                  */
/*                                                                            */
/* ************************************************************************** */

//! Allow-list validation for identifiers that reach the service manager, docker or the helper.
//!
//! Commands are always spawned without a shell; these checks are a second
//! line of defence so that no option-like or path-like value is ever forwarded.

fn charset(s: &str, max: usize, ok: impl Fn(char) -> bool) -> bool {
    !s.is_empty() && s.len() <= max && !s.starts_with('-') && !s.contains("..") && s.chars().all(ok)
}

/// Unit / service names: `[A-Za-z0-9@._:-]`, no leading `-` or `.`, max 255 bytes.
/// Windows service names and macOS launchd labels satisfy the same alphabet.
pub fn valid_unit_name(s: &str) -> bool {
    let ok_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | ':' | '-');
    charset(s, 255, ok_char) && !s.starts_with('.')
}

/// Docker container/image reference: id, name or `repo/name:tag@sha256:…`.
pub fn valid_container_ref(s: &str) -> bool {
    let ok_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '/' | ':' | '@');
    charset(s, 256, ok_char) && s.starts_with(|c: char| c.is_ascii_alphanumeric())
}

/// Local account name (POSIX portable set, also valid on Windows and macOS).
pub fn valid_account_name(s: &str) -> bool {
    let ok_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-');
    charset(s, 32, ok_char) && s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
}

/// File name inside a drop-in directory (`sudoers.d`, `cron.d`). sudo skips names with dots.
pub fn valid_dropin_name(s: &str) -> bool {
    charset(s, 64, |c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

/// Network interface name (Linux limit is 15 bytes).
pub fn valid_iface(s: &str) -> bool {
    charset(s, 15, |c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '@' | '-'))
}

/// AppArmor profile name or the program path it confines.
pub fn valid_profile(s: &str) -> bool {
    charset(s, 256, |c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '@' | '+' | ':' | '-'))
}

/// Process name as shown by the kernel (`comm`): printable, no path separator.
pub fn valid_comm(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| !c.is_control() && c != '/' && c != '\\')
}

/// Base64 body of an SSH public key.
pub fn valid_key_body(s: &str) -> bool {
    (16..=16384).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || "+/=".contains(c))
}

/// Short identifier made of lowercase letters, digits and dashes (zones, tools, services).
pub fn valid_word(s: &str) -> bool {
    charset(s, 64, |c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
}
