/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/loader.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Loads the full report through the elevated helper (or a JSON    */
/*            file in test mode).                                             */
/*                                                                            */
/* ************************************************************************** */

//! Loads the full report through the elevated helper (or a JSON file in test mode).

use super::jobs::{Job, Jobs, Msg};
use cp_core::model::Report;

/// Environment variable pointing to a saved report (screenshots, development).
pub const TEST_REPORT: &str = "CP_TEST_REPORT";

pub fn start(jobs: &mut Jobs, since: String) {
    jobs.spawn(Job::Report, move || Msg::Report(Box::new(load(&since))));
}

fn load(since: &str) -> Result<Report, String> {
    let parse = |json: &str| serde_json::from_str(json).map_err(|e| format!("Veri okunamadı: {e}"));
    if let Ok(p) = std::env::var(TEST_REPORT) {
        return parse(&std::fs::read_to_string(&p).map_err(|e| format!("{p}: {e}"))?);
    }
    let args = ["collect", "--since", since].map(String::from);
    let mut r = parse(&cp_platform::elevate::run_helper(&args).map_err(|e| e.to_string())?)?;
    cp_platform::own::collect(&mut r, since);
    Ok(r)
}

/// Selectable time windows: optional "since last notification" then fixed spans.
pub fn ranges(since: Option<String>) -> Vec<(String, String)> {
    use chrono::{Duration, Local};
    let now = Local::now();
    let f = |d: chrono::DateTime<Local>| d.format("%Y-%m-%d %H:%M:%S").to_string();
    let mut v = Vec::new();
    if let Some(s) = since {
        v.push((format!("Son bildirimden beri ({})", cp_core::text::rel(&s)), s));
    }
    v.push(("Bugün".into(), now.format("%Y-%m-%d 00:00:00").to_string()));
    for (label, h) in [("Son 24 saat", 24), ("Son 3 gün", 72), ("Son 7 gün", 168), ("Son 30 gün", 720)] {
        v.push((label.into(), f(now - Duration::hours(h))));
    }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn ranges_start_with_notification_window() {
        let r = super::ranges(Some("2026-12-27 08:00:00".into()));
        assert!(r[0].0.starts_with("Son bildirimden beri"));
        assert_eq!(r.len(), 6);
        assert!(r.iter().all(|(_, s)| cp_core::text::parse_local(s).is_some()));
        assert_eq!(super::ranges(None).len(), 5);
    }
}
