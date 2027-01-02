/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/version.rs                           */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Release versions: strictly `X.Y.Z`, compared as numbers.        */
/*                                                                            */
/* ************************************************************************** */

//! Release versions: strictly `X.Y.Z`, compared as numbers.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(try_from = "String", into = "String")]
pub struct Version(u32, u32, u32);

fn number(s: &str) -> Option<u32> {
    let plain = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let padded = s.len() > 1 && s.starts_with('0');
    (plain && !padded).then(|| s.parse().ok()).flatten()
}

impl Version {
    /// `1.0.10`; no prefix, suffix, spaces or leading zeros.
    pub fn parse(s: &str) -> Option<Version> {
        let mut p = s.split('.').map(number);
        let v = Version(p.next()??, p.next()??, p.next()??);
        p.next().is_none().then_some(v)
    }

    /// A release tag, `v1.0.10`.
    pub fn from_tag(s: &str) -> Option<Version> {
        Version::parse(s.strip_prefix('v')?)
    }

    pub fn tag(self) -> String {
        format!("v{self}")
    }

    /// Version of the running program.
    pub fn current() -> Version {
        // An unreadable own version must never look older than a release.
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version(u32::MAX, 0, 0))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

impl TryFrom<String> for Version {
    type Error = String;
    fn try_from(s: String) -> Result<Version, String> {
        Version::parse(&s).ok_or_else(|| format!("geçersiz sürüm: {s}"))
    }
}

impl From<Version> for String {
    fn from(v: Version) -> String {
        v.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        let v = |s| Version::from_tag(s).unwrap();
        assert!(v("v1.0.10") > v("v1.0.9") && v("v1.10.0") > v("v1.9.9") && v("v2.0.0") > v("v1.99.99"));
        assert_eq!(v("v1.2.3").tag(), "v1.2.3");
        assert!(Version::current() < Version(u32::MAX, 0, 0));
    }

    #[test]
    fn anything_else_is_not_a_tag() {
        let bad =
            "1.0.0 v1.0 v1.0.0.0 v1.0.0-beta v01.0.0 v1..0 v+1.0.0 V1.0.0 v1.0.99999999999 v v1.0.0/../x";
        for t in bad.split(' ').chain(["", " v1.0.0", "v1.0.0\n", "v１.0.0"]) {
            assert_eq!(Version::from_tag(t), None, "{t:?}");
        }
    }
}
