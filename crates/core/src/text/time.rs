/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/text/time.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Local-time formatting and Turkish relative timestamps ("bugün   */
/*            14:02", "dün 09:10").                                           */
/*                                                                            */
/* ************************************************************************** */

//! Local-time formatting and Turkish relative timestamps ("bugün 14:02", "dün 09:10").

use chrono::{Datelike, Local, NaiveDateTime, TimeZone};

const MONTHS: [&str; 12] =
    ["Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara"];

/// Unix seconds → `YYYY-MM-DD HH:MM:SS` in local time (empty when invalid).
pub fn fmt_epoch(e: i64) -> String {
    Local.timestamp_opt(e, 0).single().map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string()).unwrap_or_default()
}

/// Microseconds since epoch → local timestamp; non-positive values give "".
pub fn fmt_usec(u: i64) -> String {
    if u <= 0 { String::new() } else { fmt_epoch(u / 1_000_000) }
}

/// Parse `YYYY-MM-DD HH:MM:SS` as local time into unix seconds.
pub fn parse_local(s: &str) -> Option<i64> {
    let nd = NaiveDateTime::parse_from_str(s.get(..19)?, "%Y-%m-%d %H:%M:%S").ok()?;
    Local.from_local_datetime(&nd).earliest().map(|t| t.timestamp())
}

/// Relative Turkish rendering against `today` (local date).
pub fn rel_at(t: &str, today: chrono::NaiveDate) -> String {
    let Some(dt) = t.get(..19).and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok())
    else {
        return t.to_string();
    };
    match (today - dt.date()).num_days() {
        0 => format!("bugün {}", dt.format("%H:%M:%S")),
        1 => format!("dün {}", dt.format("%H:%M")),
        _ if dt.year() == today.year() => {
            format!("{} {} {}", dt.day(), MONTHS[dt.month0() as usize], dt.format("%H:%M"))
        }
        _ => format!("{} {} {}", dt.day(), MONTHS[dt.month0() as usize], dt.year()),
    }
}

/// Relative Turkish rendering against the current day.
pub fn rel(t: &str) -> String {
    rel_at(t, Local::now().date_naive())
}
