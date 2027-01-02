/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/check.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Asking GitHub for the newest release, at most once a day unless */
/*            the user asks.                                                  */
/*                                                                            */
/* ************************************************************************** */

//! Asking GitHub for the newest release, at most once a day unless the user asks.

use super::Version;
use crate::{fetch, fsx, paths};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/onurdrsn/control-panel/releases/latest";
const DAY: i64 = 24 * 3600;

/// Result of the last check, kept in the cache folder.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Last {
    /// When GitHub was last asked, whether or not it answered.
    pub at: i64,
    pub latest: Option<Version>,
}

fn file() -> PathBuf {
    paths::cache_dir().join("update-check.json")
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// The previous result (a damaged file counts as "never checked").
pub fn last() -> Last {
    serde_json::from_str(&fsx::read(file())).unwrap_or_default()
}

impl Last {
    /// Has a day passed? A time in the future means the clock was changed: check again.
    fn due_at(&self, now: i64) -> bool {
        self.at > now || now - self.at >= DAY
    }

    pub fn due(&self) -> bool {
        self.due_at(now())
    }

    /// The version to offer: newer than `current` and not the one the user skipped.
    pub fn offer(&self, current: Version, skipped: &str) -> Option<Version> {
        self.latest.filter(|v| *v > current && v.to_string() != skipped)
    }
}

/// Version in GitHub's answer; nothing else in it is used.
fn parse(json: &str) -> Result<Version, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| "GitHub'ın yanıtı okunamadı")?;
    let tag = v["tag_name"].as_str().unwrap_or_default();
    Version::from_tag(tag).ok_or_else(|| "GitHub'daki son sürümün numarası geçersiz".into())
}

/// Ask now. The time is remembered even when it fails, so an offline computer does not retry at
/// every start.
pub fn run() -> Result<Last, String> {
    let mut l = Last { at: now(), ..last() };
    let answer = fetch::text(LATEST, Duration::from_secs(10)).ok_or("GitHub'a ulaşılamadı".to_string());
    let found = answer.and_then(|t| parse(&t));
    if let Ok(v) = found {
        l.latest = Some(v);
    }
    if let Ok(t) = serde_json::to_string(&l) {
        let _ = fsx::write_atomic(&file(), &t);
    }
    found.map(|_| l)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn only_the_tag_is_read_from_the_answer() {
        assert_eq!(parse(r#"{"tag_name":"v1.0.10","html_url":"https://evil.example"}"#), Ok(v("1.0.10")));
        for bad in ["", "{", "[]", "{}", r#"{"tag_name":7}"#, r#"{"tag_name":"v1.0"}"#, "<html>"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn automatic_checks_are_a_day_apart() {
        let l = Last { at: 1_000_000, latest: None };
        assert!(!l.due_at(1_000_000) && !l.due_at(1_000_000 + DAY - 1));
        assert!(l.due_at(1_000_000 + DAY) && l.due_at(999_999));
        assert!(Last::default().due());
    }

    #[test]
    fn skipped_and_older_versions_are_not_offered() {
        let l = Last { at: 0, latest: Some(v("1.0.10")) };
        assert_eq!(l.offer(v("1.0.9"), ""), Some(v("1.0.10")));
        assert_eq!(l.offer(v("1.0.9"), "1.0.10"), None);
        assert_eq!(l.offer(v("1.0.8"), "1.0.9"), Some(v("1.0.10")));
        assert_eq!((l.offer(v("1.0.10"), ""), l.offer(v("1.1.0"), "")), (None, None));
    }

    #[test]
    fn a_damaged_cache_means_never_checked() {
        for bad in ["", "{\"at\":", r#"{"at":1,"latest":"x"}"#] {
            assert_eq!(serde_json::from_str::<Last>(bad).unwrap_or_default(), Last::default());
        }
        let l = Last { at: 5, latest: Some(v("2.0.0")) };
        assert_eq!(serde_json::from_str::<Last>(&serde_json::to_string(&l).unwrap()).unwrap(), l);
    }
}
