/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/review.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Acknowledged findings: stored per user in                       */
/*            `~/.config/control-panel/review.json`.                          */
/*                                                                            */
/* ************************************************************************** */

//! Acknowledged findings: stored per user in `~/.config/control-panel/review.json`.

use super::App;
use cp_core::analysis::{self, Finding, Review};
use std::path::PathBuf;

fn path() -> PathBuf {
    cp_platform::paths::config_dir().join("control-panel").join("review.json")
}

/// Load the user's acknowledgements (empty when missing or unreadable).
pub fn load() -> Review {
    std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save(r: &Review) -> Result<(), String> {
    let p = path();
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(r).map_err(|e| e.to_string())?;
    cp_platform::fsx::write_atomic(&p, &text).map_err(|e| e.to_string())
}

impl App {
    /// Mark a finding as seen; change findings are acknowledged up to this moment.
    pub fn ack(&mut self, f: &Finding) {
        self.review.ack(&f.key, chrono::Local::now().timestamp());
        self.store_review(format!("Onaylandı: {}", f.title));
    }

    /// Put an acknowledged finding back into the open list.
    pub fn unack(&mut self, f: &Finding) {
        self.review.unack(&f.key);
        self.store_review(format!("Geri alındı: {}", f.title));
    }

    fn store_review(&mut self, msg: String) {
        match save(&self.review) {
            Ok(()) => self.toasts.push(true, msg),
            Err(e) => self.toasts.push(false, format!("Onay kaydedilemedi: {e}")),
        }
        // Pages borrow the report while they draw: analyse again once the frame is done.
        self.review_dirty = true;
    }

    /// Re-run the analysis after an acknowledgement (called between frames).
    pub(super) fn reanalyze(&mut self) {
        if let (true, Some(r)) = (self.review_dirty, &self.report) {
            self.analysis = analysis::analyze_with(r, &self.review);
            self.review_dirty = false;
        }
    }
}
