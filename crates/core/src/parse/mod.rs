/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/mod.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Pure text parsers for every data source the collectors read.    */
/*                                                                            */
/* ************************************************************************** */

//! Pure text parsers for every data source the collectors read.

pub mod accounts;
pub mod aide;
pub mod audit;
pub mod authlog;
pub mod cron;
pub mod desktop;
pub mod docker;
pub mod fwlog;
pub mod geo;
pub mod history;
pub mod launchd;
pub mod logins;
pub mod mask;
pub mod net;
pub mod netaccounts;
pub mod packages;
pub mod programs;
pub mod psreadline;
pub mod sshd;
pub mod sudoers;
pub mod sysctl;
pub mod systemd;
pub mod unit_detail;
pub mod winget;
pub mod winreg;

/// Split `key=value` lines (systemd, loginctl, os-release style) into pairs.
pub fn key_values(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches('"').to_string()))
        .collect()
}

/// Value of `key` in a list produced by [`key_values`].
pub fn kv_get<'a>(kv: &'a [(String, String)], key: &str) -> &'a str {
    kv.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or("")
}

#[cfg(test)]
#[path = "aide_tests.rs"]
mod aide_tests;

#[cfg(test)]
#[path = "fwlog_tests.rs"]
mod fwlog_tests;
