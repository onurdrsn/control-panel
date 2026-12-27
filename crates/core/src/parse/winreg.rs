/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/winreg.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows `reg query` and CSV (`schtasks`, `tasklist`) output     */
/*            parsing.                                                        */
/*                                                                            */
/* ************************************************************************** */

//! Windows `reg query` and CSV (`schtasks`, `tasklist`) output parsing.

/// One registry value: (name, type, data).
pub type RegValue = (String, String, String);

/// Parse `reg query <key>` output into values (sub-key lines are skipped).
pub fn reg_values(text: &str) -> Vec<RegValue> {
    text.lines()
        .filter(|l| l.starts_with("    "))
        .filter_map(|l| {
            let t = l.trim();
            let at = t.find("    REG_")?;
            let (name, rest) = t.split_at(at);
            let rest = rest.trim_start();
            let (kind, data) = rest.split_once("    ").unwrap_or((rest, ""));
            Some((name.trim().to_string(), kind.to_string(), data.trim().to_string()))
        })
        .collect()
}

/// StartupApproved binary data: first byte even (02/06) = enabled, odd (03/07) = disabled.
pub fn approved_enabled(data: &str) -> bool {
    u8::from_str_radix(data.get(..2).unwrap_or("02"), 16).map(|b| b % 2 == 0).unwrap_or(true)
}

/// Minimal RFC-4180 CSV line splitter (quoted fields, doubled quotes).
pub fn csv_line(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut q) = (Vec::new(), String::new(), false);
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, q) {
            ('"', true) if chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            ('"', _) => q = !q,
            (',', false) => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// CSV with a header row → rows as (header → value) lookups.
pub fn csv_table(text: &str) -> Vec<Vec<(String, String)>> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let Some(h) = lines.next() else { return Vec::new() };
    let head = csv_line(h);
    lines
        .map(csv_line)
        .filter(|r| r.len() == head.len() && r != &head)
        .map(|r| head.iter().cloned().zip(r).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reg_query_output() {
        let t = concat!(
            "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n",
            "    OneDrive    REG_SZ    \"C:\\x\\OneDrive.exe\" /background\r\n",
            "    Empty    REG_SZ\r\n",
        );
        let v = reg_values(t);
        assert_eq!(v[0], ("OneDrive".into(), "REG_SZ".into(), "\"C:\\x\\OneDrive.exe\" /background".into()));
        assert_eq!(v[1].0, "Empty");
    }

    #[test]
    fn approved_flags() {
        assert!(approved_enabled("020000000000000000000000"));
        assert!(!approved_enabled("030000000000000000000000"));
        assert!(!approved_enabled("07000000"));
    }

    #[test]
    fn csv_parsing() {
        assert_eq!(csv_line(r#""a","b,c","d""e""#), ["a", "b,c", "d\"e"]);
        let t = "\"Image Name\",\"PID\"\n\"x.exe\",\"42\"\n";
        let rows = csv_table(t);
        assert_eq!(rows[0][1], ("PID".into(), "42".into()));
    }
}
