/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/netaccounts.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Account lockout policy from `net accounts`. The labels are      */
/*            translated on a localised Windows, so                           */
/*                                                                            */
/* ************************************************************************** */

//! Account lockout policy from `net accounts`. The labels are translated on a localised Windows, so
//! the values are found by their fixed position, and a word instead of a number ("Never") is 0.

use crate::model::Lockout;

/// Rows before the lockout threshold: force logoff, minimum and maximum password age, minimum
/// length, history.
const THRESHOLD_ROW: usize = 5;
/// … threshold, duration, observation window, computer role.
const ROWS: usize = 9;

/// The value column of a `label:     value` row (two or more spaces in between).
fn value(line: &str) -> Option<&str> {
    let line = line.trim_end();
    let at = line.rfind("  ")?;
    (!line[..at].trim().is_empty()).then(|| line[at..].trim())
}

/// `None` when the output does not have the known shape.
pub fn lockout(text: &str) -> Option<Lockout> {
    let rows: Vec<&str> = text.lines().filter_map(value).collect();
    if rows.len() != ROWS {
        return None;
    }
    let n = |i: usize| rows[THRESHOLD_ROW + i].parse().unwrap_or(0);
    Some(Lockout { threshold: n(0), duration_min: n(1), window_min: n(2) })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: &str = "\
Force user logoff how long after time expires?:       Never\r
Minimum password age (days):                          0\r
Maximum password age (days):                          42\r
Minimum password length:                              0\r
Length of password history maintained:                None\r
Lockout threshold:                                    10\r
Lockout duration (minutes):                           15\r
Lockout observation window (minutes):                 20\r
Computer role:                                        WORKSTATION\r
The command completed successfully.\r
\r
";

    #[test]
    fn values_are_read_by_position() {
        let want = Lockout { threshold: 10, duration_min: 15, window_min: 20 };
        assert_eq!(lockout(ENGLISH), Some(want.clone()));
        // Every label replaced, as on a Windows in another language (even undecodable letters).
        let other: String = ENGLISH
            .lines()
            .map(|l| match value(l) {
                Some(v) => format!("\u{fffd}tiket ş ğ ({v}) :        {v}\n"),
                None => format!("{l}\n"),
            })
            .collect();
        assert_eq!(lockout(&other), Some(want));
    }

    #[test]
    fn never_means_off_and_unknown_shapes_are_refused() {
        let off = ENGLISH.replace("         10\r", "         Hiçbir zaman\r");
        assert_eq!(lockout(&off).map(|l| l.threshold), Some(0));
        assert_eq!(lockout("System error 5 has occurred.\r\n\r\nAccess is denied.\r\n"), None);
        assert_eq!(lockout(""), None);
    }
}
