/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/mod.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Updates of the GitHub edition: finding a new release, verifying */
/*            and installing it. The Microsoft                                */
/*                                                                            */
/* ************************************************************************** */

//! Updates of the GitHub edition: finding a new release, verifying and installing it. The Microsoft
//! Store edition is built without this module.
//!
//! Nothing that comes over the network is trusted: links are built from a strictly parsed version,
//! and a package is used only if its size and hash are in a manifest signed with [`PUBLIC_KEY`].

// macOS only looks for new versions and opens the release page.
#![cfg_attr(target_os = "macos", allow(dead_code))]

pub mod check;
mod download;
mod install;
mod kind;
mod manifest;
#[cfg(target_os = "linux")]
pub mod root;
mod version;

pub use download::{Prepare, Prepared, clean_leftovers, prepare};
pub use install::install;
pub use version::Version;

/// minisign public key of the releases (second line of `minisign.pub`, starts with `RW`); see
/// docs/RELEASING.md. Copies already installed trust only the key they were built with.
pub const PUBLIC_KEY: &str = "RWQC8cP4N6a84wQr7/VZpvxyNciZW4bI446cXqwyuhHky+sNenVYqSMq";

const REPO: &str = "https://github.com/onurdrsn/control-panel";

/// Page of a release, built only from the validated version.
pub fn release_page(v: Version) -> String {
    format!("{REPO}/releases/tag/{}", v.tag())
}

/// Address of one file of a release.
fn asset(v: Version, name: &str) -> String {
    format!("{REPO}/releases/download/{}/{name}", v.tag())
}
