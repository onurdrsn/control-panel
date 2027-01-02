/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/fetch.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Downloads with the system's `curl`: HTTPS only (redirects too), */
/*            a deadline, a size limit and a                                  */
/*                                                                            */
/* ************************************************************************** */

//! Downloads with the system's `curl`: HTTPS only (redirects too), a deadline, a size limit and a
//! generic User-Agent. There is no HTTP library in the app.

use crate::exec::{command, output};
use std::path::Path;
use std::time::Duration;

const UA: &str = "control-panel/1.0 (desktop security monitor)";

/// Answers that are kept in memory are small; anything larger is not what was asked for.
const TEXT_LIMIT: u64 = 4 * 1024 * 1024;

fn args<'a>(url: &'a str, secs: &'a str, limit: &'a str, to: Option<&'a str>) -> Vec<&'a str> {
    let mut a = vec!["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--max-time", secs];
    a.extend(["--max-filesize", limit, "-A", UA]);
    if let Some(path) = to {
        a.extend(["-o", path]);
    }
    a.extend(["--", url]);
    a
}

fn curl(url: &str, timeout: Duration, limit: u64, to: Option<&str>) -> Option<String> {
    let (secs, limit) = (timeout.as_secs().to_string(), limit.to_string());
    let a = args(url, &secs, &limit, to);
    let o = output(command("curl", &a, false), timeout + Duration::from_secs(3));
    o.ok.then_some(o.stdout)
}

/// Body of a small text answer.
pub fn text(url: &str, timeout: Duration) -> Option<String> {
    curl(url, timeout, TEXT_LIMIT, None)
}

/// Download to a file (binary-safe); true when it arrived completely.
pub fn file(url: &str, timeout: Duration, limit: u64, to: &Path) -> bool {
    curl(url, timeout, limit, Some(&to.to_string_lossy())).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_even_after_a_redirect() {
        let a = args("https://example.org/x", "5", "10", Some("f")).join(" ");
        assert!(a.contains("--proto =https") && a.contains("--proto-redir =https"));
        assert!(a.ends_with("-o f -- https://example.org/x"));
    }
}
