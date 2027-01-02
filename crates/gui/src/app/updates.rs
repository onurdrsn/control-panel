/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/updates.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Updates in the GitHub edition: the daily check, the banner and  */
/*            the "Check now" button. The Store                               */
/*                                                                            */
/* ************************************************************************** */

//! Updates in the GitHub edition: the daily check, the banner and the "Check now" button. The Store
//! edition is built without this file.

use super::App;
use super::jobs::{Job, Msg};
use crate::theme::*;
use crate::widgets::*;
use cp_platform::update::{self, Prepare, Prepared, Version, check};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

/// Result of an update job.
pub enum Event {
    Checked { manual: bool, result: Result<check::Last, String> },
    Prepared(Version, Result<Prepare, String>),
    Installed(Result<(), String>),
}

#[derive(Default)]
pub struct Updates {
    /// Newer version to offer; `None` also after it was dismissed or skipped.
    offer: Option<Version>,
    /// Verified and waiting for the user's consent.
    ready: Option<Box<Prepared>>,
    /// Answer to "Check now".
    answer: Option<Result<String, String>>,
}

/// What was pressed in the banner.
enum Click {
    Notes,
    Update,
    Skip,
    Dismiss,
    Install,
    Cancel,
}

impl App {
    /// At startup: offer what is already known, and ask GitHub when a day has passed.
    pub(super) fn updates_start(&mut self) {
        if !self.prefs.check_updates {
            return;
        }
        let last = check::last();
        self.updates.offer = last.offer(Version::current(), &self.prefs.skip_version);
        // A test with a saved report stays off the network.
        let due = last.due() && std::env::var_os(super::loader::TEST_REPORT).is_none();
        self.jobs.spawn(Job::Update, move || {
            update::clean_leftovers();
            let result = if due { check::run() } else { Ok(last) };
            Msg::Update(Event::Checked { manual: false, result })
        });
    }

    fn check_now(&mut self) {
        self.updates.answer = None;
        self.jobs.spawn(Job::Update, || Msg::Update(Event::Checked { manual: true, result: check::run() }));
    }

    pub(super) fn update_event(&mut self, ctx: &egui::Context, e: Event) {
        match e {
            // Errors of the automatic check stay silent.
            Event::Checked { manual: false, result } => {
                let offer = result.ok().and_then(|l| l.offer(Version::current(), &self.prefs.skip_version));
                self.updates.offer = offer.or(self.updates.offer);
            }
            Event::Checked { manual: true, result } => self.updates.checked(result),
            Event::Prepared(_, Ok(Prepare::Ready(p))) => self.updates.ready = Some(p),
            Event::Prepared(v, Ok(Prepare::OpenPage)) => {
                open_page(ctx, v);
                self.toasts.push(true, "Bu kurulum kendini güncelleyemez; sürüm sayfası açıldı.");
            }
            Event::Prepared(_, Err(e)) | Event::Installed(Err(e)) => self.toasts.push(false, e),
            // The setup program or the new version is running: make room for it.
            Event::Installed(Ok(())) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    pub(super) fn update_banner(&mut self, ui: &mut Ui) {
        let Some(v) = self.updates.offer else { return };
        let ready = self.updates.ready.is_some();
        let busy = self.jobs.busy(Job::Update);
        let text = if ready {
            format!("Security Manager {v} indirildi ve doğrulandı. Şimdi kurulsun mu? Uygulama kapanacak.")
        } else {
            format!("Yeni sürüm var: Security Manager {v}")
        };
        let mut click = None;
        callout(ui, ACCENT(), |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(icon(ic::ARROW_CIRCLE_UP, 18.0, ACCENT()));
                ui.add(egui::Label::new(title(&text, 13.5)).wrap());
            });
            ui.horizontal(|ui| click = if ready { consent(ui, busy) } else { choices(ui, busy) });
        });
        ui.add_space(10.0);
        if let Some(c) = click {
            self.update_click(ui.ctx(), v, c);
        }
    }

    fn update_click(&mut self, ctx: &egui::Context, v: Version, c: Click) {
        match c {
            Click::Notes => open_page(ctx, v),
            Click::Update => {
                self.jobs.spawn(Job::Update, move || Msg::Update(Event::Prepared(v, update::prepare(v))));
            }
            Click::Skip => {
                self.updates.offer = None;
                let p = super::prefs::Prefs { skip_version: v.to_string(), ..self.prefs.clone() };
                self.set_prefs(ctx, p);
            }
            Click::Dismiss => self.updates.offer = None,
            Click::Cancel => self.updates.ready = None,
            Click::Install => {
                if let Some(p) = self.updates.ready.take() {
                    self.jobs.spawn(Job::Update, move || Msg::Update(Event::Installed(update::install(*p))));
                }
            }
        }
    }

    /// "Updates" part of the settings page.
    pub fn update_settings(&mut self, ui: &mut Ui) {
        section(ui, ic::ARROW_CIRCLE_UP, "Güncellemeler", "GitHub'daki sürümler");
        let mut auto = self.prefs.check_updates;
        toggle(ui, &mut auto, "Güncellemeleri otomatik denetle");
        if auto != self.prefs.check_updates {
            let p = super::prefs::Prefs { check_updates: auto, ..self.prefs.clone() };
            self.set_prefs(ui.ctx(), p);
        }
        note(
            ui,
            ic::INFO,
            ACCENT(),
            "GitHub'a günde en çok bir kez sorulur; bilgisayarınız hakkında bilgi gönderilmez.",
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let busy = self.jobs.busy(Job::Update);
            let b = egui::Button::new(tr(format!("{} Şimdi denetle", ic::ARROWS_CLOCKWISE)));
            if ui.add_enabled(!busy, b).clicked() {
                self.check_now();
            }
            match &self.updates.answer {
                _ if busy => drop(ui.spinner()),
                Some(Ok(t)) => note(ui, ic::CHECK_CIRCLE, GREEN(), t),
                Some(Err(e)) => note(ui, ic::WARNING, AMBER(), e),
                None => {}
            }
        });
    }
}

impl Updates {
    /// The user asked: show a skipped version too, and say so when there is nothing new.
    fn checked(&mut self, result: Result<check::Last, String>) {
        self.answer = Some(result.map(|l| match l.offer(Version::current(), "") {
            Some(v) => {
                self.offer = Some(v);
                format!("Yeni sürüm var: Security Manager {v}")
            }
            None => "Güncel".into(),
        }));
    }
}

/// The address is built from the validated version, never taken from an answer of the server.
fn open_page(ctx: &egui::Context, v: Version) {
    ctx.open_url(egui::OpenUrl::new_tab(update::release_page(v)));
}

fn button(ui: &mut Ui, on: bool, label: String) -> bool {
    ui.add_enabled(on, egui::Button::new(tr(label))).clicked()
}

fn choices(ui: &mut Ui, busy: bool) -> Option<Click> {
    let mut c = None;
    if button(ui, !busy, format!("{} Güncelle", ic::DOWNLOAD_SIMPLE)) {
        c = Some(Click::Update);
    }
    if button(ui, true, format!("{} Sürüm notları", ic::ARROW_SQUARE_OUT)) {
        c = Some(Click::Notes);
    }
    if button(ui, !busy, "Bu sürümü atla".into()) {
        c = Some(Click::Skip);
    }
    if button(ui, !busy, "Kapat".into()) {
        c = Some(Click::Dismiss);
    }
    if busy {
        ui.spinner();
    }
    c
}

fn consent(ui: &mut Ui, busy: bool) -> Option<Click> {
    if button(ui, !busy, format!("{} Kur", ic::CHECK)) {
        return Some(Click::Install);
    }
    button(ui, !busy, "Vazgeç".into()).then_some(Click::Cancel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manual_check_always_answers() {
        let last = |v| check::Last { at: 1, latest: Version::parse(v) };
        let mut u = Updates::default();
        u.checked(Err("GitHub'a ulaşılamadı".into()));
        assert!(matches!(&u.answer, Some(Err(_))) && u.offer.is_none());
        u.checked(Ok(last("0.0.1")));
        assert!(matches!(&u.answer, Some(Ok(t)) if t == "Güncel") && u.offer.is_none());
        u.checked(Ok(last("999.0.0")));
        assert_eq!(u.offer, Version::parse("999.0.0"));
    }

    #[test]
    fn links_come_from_the_version_only() {
        let v = Version::from_tag("v1.0.10").unwrap();
        let page = "https://github.com/onurdrsn/control-panel/releases/tag/v1.0.10";
        assert_eq!(update::release_page(v), page);
    }
}
