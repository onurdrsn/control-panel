/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/text/tests.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for the text formatting helpers.                     */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for the text formatting helpers.

use super::time::rel_at;
use super::*;
use chrono::NaiveDate;

#[test]
fn num_groups_thousands() {
    assert_eq!(num(0), "0");
    assert_eq!(num(999), "999");
    assert_eq!(num(1000), "1.000");
    assert_eq!(num(1234567), "1.234.567");
}

#[test]
fn short_truncates_and_collapses() {
    assert_eq!(short("a   b\nc", 10), "a b c");
    assert_eq!(short("abcdefgh", 5), "abcd…");
    assert_eq!(short("çğıöşü", 3), "çğ…");
}

#[test]
fn base_handles_both_separators() {
    assert_eq!(base("/usr/bin/git"), "git");
    assert_eq!(base(r"C:\Windows\cmd.exe"), "cmd.exe");
    assert_eq!(base("plain"), "plain");
}

#[test]
fn cron_human_known_patterns() {
    assert_eq!(cron_human("@daily"), "her gün gece yarısı");
    assert_eq!(cron_human("30 4 * * *"), "her gün 04:30");
    assert_eq!(cron_human("*/15 * * * *"), "15 dakikada bir");
    assert_eq!(cron_human("1 2 3 4 5"), "");
}

#[test]
fn relative_time_buckets() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
    assert_eq!(rel_at("2026-12-27 14:02:03", today), "bugün 14:02:03");
    assert_eq!(rel_at("2026-12-26 09:10:00", today), "dün 09:10");
    assert_eq!(rel_at("2026-03-05 08:00:00", today), "5 Mar 08:00");
    assert_eq!(rel_at("2025-03-05 08:00:00", today), "5 Mar 2025");
    assert_eq!(rel_at("garbage", today), "garbage");
}

#[test]
fn local_time_roundtrip() {
    let e = parse_local("2026-12-27 10:00:00").unwrap();
    assert_eq!(fmt_epoch(e), "2026-12-27 10:00:00");
    assert_eq!(fmt_usec(0), "");
}
