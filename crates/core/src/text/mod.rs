/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/text/mod.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Human-friendly formatting: thousands separators, truncation,    */
/*            Turkish relative time.                                          */
/*                                                                            */
/* ************************************************************************** */

//! Human-friendly formatting: thousands separators, truncation, Turkish relative time.

mod time;

pub use time::{fmt_epoch, fmt_usec, parse_local, rel};

/// `1234567` → `1.234.567` (Turkish thousands separator).
pub fn num(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Collapse whitespace and cut to `n` characters, appending an ellipsis when cut.
pub fn short(s: &str, n: usize) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= n || n == 0 {
        return s;
    }
    s.chars().take(n - 1).collect::<String>() + "…"
}

/// Last path component (`/usr/bin/git` → `git`).
pub fn base(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Turkish description of cron shortcuts and the most common schedules.
pub fn cron_human(s: &str) -> String {
    let fixed = match s {
        "@hourly" | "0 * * * *" => "saatte bir",
        "@daily" | "@midnight" | "0 0 * * *" => "her gün gece yarısı",
        "@weekly" | "0 0 * * 0" => "haftada bir",
        "@monthly" | "0 0 1 * *" => "ayda bir",
        "@yearly" | "@annually" => "yılda bir",
        "@reboot" => "her açılışta",
        "* * * * *" => "her dakika",
        _ => "",
    };
    if !fixed.is_empty() {
        return fixed.into();
    }
    let p: Vec<&str> = s.split_whitespace().collect();
    match p.as_slice() {
        [m, h, "*", "*", "*"] if is_num(m) && is_num(h) => format!("her gün {h:0>2}:{m:0>2}"),
        [m, "*", "*", "*", "*"] if m.starts_with("*/") => format!("{} dakikada bir", &m[2..]),
        _ => String::new(),
    }
}

fn is_num(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
