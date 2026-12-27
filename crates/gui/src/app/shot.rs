/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/shot.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Screenshot tour (`CP_SHOT=<dir>`): visits every page and saves  */
/*            a PNG of each, then exits.                                      */
/*                                                                            */
/* ************************************************************************** */

//! Screenshot tour (`CP_SHOT=<dir>`): visits every page and saves a PNG of each, then exits.

use super::nav::Page;
use cp_core::analysis::SecTab;
use eframe::egui::{self, ColorImage};
use std::sync::{Arc, Mutex};

type Slot = Arc<Mutex<Option<Arc<ColorImage>>>>;

const STEPS: &[(Page, Option<SecTab>, &str)] = &[
    (Page::Overview, None, "01-overview"),
    (Page::Threats, None, "02-threats"),
    (Page::Live, None, "03-live"),
    (Page::Sudo, None, "04-sudo"),
    (Page::Terminal, None, "05-terminal"),
    (Page::Sessions, None, "06-sessions"),
    (Page::Changes, None, "07-changes"),
    (Page::Packages, None, "08-packages"),
    (Page::Services, None, "09-services"),
    (Page::Startup, None, "10-startup"),
    (Page::Schedule, None, "11-schedule"),
    (Page::Docker, None, "12-docker"),
    (Page::Security, Some(SecTab::Privileges), "13-sec-privileges"),
    (Page::Security, Some(SecTab::Access), "14-sec-access"),
    (Page::Security, Some(SecTab::Firewall), "15-sec-firewall"),
    (Page::Security, Some(SecTab::Services), "16-sec-services"),
    (Page::Security, Some(SecTab::Ports), "17-sec-ports"),
    (Page::Security, Some(SecTab::Accounts), "18-sec-accounts"),
    (Page::Security, Some(SecTab::Ssh), "19-sec-ssh"),
    (Page::Security, Some(SecTab::Kernel), "20-sec-kernel"),
    (Page::Security, Some(SecTab::System), "21-sec-system"),
];

pub struct Shot {
    dir: String,
    slot: Slot,
    i: usize,
    wait: u32,
    pending: bool,
}

impl Shot {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var("CP_SHOT").ok()?;
        let only = std::env::var("CP_SHOT_FROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        Some(Shot { dir, slot: Slot::default(), i: only, wait: 0, pending: false })
    }

    /// Advance the tour; returns the page that must be shown this frame.
    pub fn step(&mut self, ctx: &egui::Context, ready: bool) -> Option<(Page, Option<SecTab>)> {
        ctx.request_repaint();
        if !ready || self.i >= STEPS.len() {
            return None;
        }
        let taken = self.slot.lock().ok().and_then(|mut s| s.take());
        if let Some(img) = taken {
            save(&format!("{}/{}.png", self.dir, STEPS[self.i].2), &img);
            (self.i, self.wait, self.pending) = (self.i + 1, 0, false);
            if self.i >= STEPS.len() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return None;
            }
        }
        if !self.pending {
            self.wait += 1;
            if self.wait > 40 {
                self.pending = true;
                let (slot, c) = (self.slot.clone(), ctx.clone());
                let cb = egui::ScreenshotCallback::new(move |img| {
                    if let Ok(mut s) = slot.lock() {
                        *s = Some(img);
                    }
                    c.request_repaint();
                });
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(cb));
            }
        }
        let (p, t, _) = STEPS[self.i];
        Some((p, t))
    }
}

fn save(path: &str, img: &ColorImage) {
    let Ok(f) = std::fs::File::create(path) else { return };
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), img.width() as u32, img.height() as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    if let Ok(mut w) = enc.write_header() {
        let _ = w.write_image_data(img.as_raw());
    }
}
