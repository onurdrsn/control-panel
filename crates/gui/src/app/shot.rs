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
use cp_core::analysis::{SecTab, tab_visible};
use cp_core::model::{Platform, Report};
use eframe::egui::{self, ColorImage};
use std::sync::{Arc, Mutex};

type Slot = Arc<Mutex<Option<Arc<ColorImage>>>>;

/// Dialog opened over the page for a tour step (to capture the editors too).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Demo {
    None,
    Sudo,
    Unit,
    Map,
    Cron,
    Run,
    User,
    Packet,
}

const STEPS: &[(Page, Option<SecTab>, &str, Demo)] = &[
    (Page::Overview, None, "01-overview", Demo::None),
    (Page::Threats, None, "02-threats", Demo::None),
    (Page::Live, None, "03-live", Demo::None),
    (Page::Sudo, None, "04-sudo", Demo::None),
    (Page::Terminal, None, "05-terminal", Demo::None),
    (Page::Sessions, None, "06-sessions", Demo::None),
    (Page::Changes, None, "07-changes", Demo::None),
    (Page::Packages, None, "08-packages", Demo::None),
    (Page::Services, None, "09-services", Demo::None),
    (Page::Startup, None, "10-startup", Demo::None),
    (Page::Schedule, None, "11-schedule", Demo::None),
    (Page::Docker, None, "12-docker", Demo::None),
    (Page::Security, Some(SecTab::Privileges), "13-sec-privileges", Demo::None),
    (Page::Security, Some(SecTab::Access), "14-sec-access", Demo::None),
    (Page::Security, Some(SecTab::Firewall), "15-sec-firewall", Demo::None),
    (Page::Security, Some(SecTab::Services), "16-sec-services", Demo::None),
    (Page::Security, Some(SecTab::Ports), "17-sec-ports", Demo::None),
    (Page::Security, Some(SecTab::Accounts), "18-sec-accounts", Demo::None),
    (Page::Security, Some(SecTab::Ssh), "19-sec-ssh", Demo::None),
    (Page::Security, Some(SecTab::Kernel), "20-sec-kernel", Demo::None),
    (Page::Security, Some(SecTab::System), "21-sec-system", Demo::None),
    (Page::Security, Some(SecTab::Privileges), "22-dlg-sudo", Demo::Sudo),
    (Page::Services, None, "23-dlg-service", Demo::Unit),
    (Page::Live, None, "24-dlg-map", Demo::Map),
    (Page::Schedule, None, "25-dlg-cron", Demo::Cron),
    (Page::Docker, None, "26-dlg-run", Demo::Run),
    (Page::Security, Some(SecTab::Accounts), "27-dlg-user", Demo::User),
    (Page::Threats, None, "28-detail-packet", Demo::Packet),
    (Page::Settings, None, "29-settings", Demo::None),
];

/// Whether the tour may open the page (and tab) for this report.
pub fn visible(r: Option<&Report>, page: Page, tab: Option<SecTab>) -> bool {
    let p = r.map_or_else(Platform::current, |r| r.meta.platform);
    page.exists_on(p) && tab.is_none_or(|t| r.is_none_or(|r| tab_visible(r, t)))
}

/// First step from `i` on that is visible.
fn next_visible(i: usize, shown: &impl Fn(Page, Option<SecTab>) -> bool) -> usize {
    (i..STEPS.len()).find(|n| shown(STEPS[*n].0, STEPS[*n].1)).unwrap_or(STEPS.len())
}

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

    /// Advance the tour; returns the page (and dialog) that must be shown this frame.
    /// Steps whose page or tab is hidden on this platform are skipped.
    pub fn step(
        &mut self,
        ctx: &egui::Context,
        ready: bool,
        shown: impl Fn(Page, Option<SecTab>) -> bool,
    ) -> Option<(Page, Option<SecTab>, Demo)> {
        ctx.request_repaint();
        if !ready {
            return None;
        }
        let next = next_visible(self.i, &shown);
        if next != self.i {
            (self.i, self.wait, self.pending) = (next, 0, false);
        }
        if self.i >= STEPS.len() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return None;
        }
        let taken = self.slot.lock().ok().and_then(|mut s| s.take());
        if let Some(img) = taken {
            save(&format!("{}/{}.png", self.dir, STEPS[self.i].2), &img);
            (self.i, self.wait, self.pending) = (self.i + 1, 0, false);
            return None;
        }
        if !self.pending {
            self.wait += 1;
            // Dialogs load data (service details, map tiles) in the background: give them time.
            let frames = if STEPS[self.i].3 == Demo::None { 40 } else { 240 };
            if self.wait > frames {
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
        let (p, t, _, d) = STEPS[self.i];
        Some((p, t, if self.wait == 1 { d } else { Demo::None }))
    }
}

impl super::App {
    /// Open the sample dialog of a tour step (realistic data from this machine where possible).
    pub(super) fn demo(&mut self, d: Demo) {
        use crate::forms::{Modal, create, files, map, people, tasks, unit_view};
        let me = cp_platform::paths::user_name();
        let m = match d {
            Demo::None => return,
            Demo::Packet => return self.demo_packet(),
            Demo::Sudo => {
                let mut f = files::SudoForm::add("50-local", "", true);
                (f.draft.who, f.draft.commands) = (me, "/usr/bin/systemctl restart nginx".into());
                Modal::Sudo(f)
            }
            Demo::Unit => {
                let units = self.manage.units.get(&cp_core::model::Scope::System);
                let pick = |n: &str| units.and_then(|v| v.iter().find(|u| u.name == n)).cloned();
                let u = pick("libvirtd.service").or_else(|| pick("sshd.service")).unwrap_or_default();
                Modal::Unit(unit_view::UnitView::new(u))
            }
            Demo::Map => Modal::Map(map::MapView::new(sample_geo())),
            Demo::Cron => Modal::Cron(tasks::CronForm::new(tasks::CronTarget::Own, &me)),
            Demo::Run => Modal::Run(create::RunForm::new("nginx:alpine")),
            Demo::User => Modal::User(people::UserForm::default()),
        };
        self.modal = Some(m);
    }

    fn demo_packet(&mut self) {
        self.modal = None;
        let Some(r) = self.report.as_ref() else { return };
        let ev = &r.threats.kernel_events;
        if let Some(e) = ev.iter().find(|e| e.message.contains("IN=")) {
            self.detail = Some(crate::pages::fwdetail::detail(e, ev, &self.geo));
        }
    }
}

/// A public resolver's documented location (no network needed to open the map).
fn sample_geo() -> cp_core::model::Geo {
    cp_core::model::Geo {
        ip: "1.1.1.1".into(),
        country: "Australia".into(),
        country_code: "AU".into(),
        region: "Queensland".into(),
        city: "Brisbane".into(),
        lat: -27.4679,
        lon: 153.0281,
        org: "Cloudflare, Inc.".into(),
        asn: "AS13335".into(),
        kind: "hosting".into(),
        source: "örnek".into(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tour_skips_hidden_pages() {
        let mut r = Report::default();
        r.meta.platform = Platform::Windows;
        let shown = |p, t| visible(Some(&r), p, t);
        let mut steps = Vec::new();
        let mut i = next_visible(0, &shown);
        while i < STEPS.len() {
            steps.push(STEPS[i].2);
            i = next_visible(i + 1, &shown);
        }
        for hidden in
            ["04-sudo", "13-sec-privileges", "14-sec-access", "19-sec-ssh", "20-sec-kernel", "22-dlg-sudo"]
        {
            assert!(!steps.contains(&hidden), "{hidden}");
        }
        assert!(steps.contains(&"01-overview") && steps.contains(&"29-settings"));
    }
}
