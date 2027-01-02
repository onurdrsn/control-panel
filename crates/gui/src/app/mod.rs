/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/mod.rs                                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Application root: owns all state, routes messages and lays out  */
/*            the window.                                                     */
/*                                                                            */
/* ************************************************************************** */

//! Application root: owns all state, routes messages and lays out the window.

pub mod detail;
pub mod exec;
mod geo;
mod helper;
pub mod jobs;
mod layout;
pub mod loader;
pub mod nav;
pub mod prefs;
mod review;
mod shot;
mod sidebar;
pub mod state;
#[cfg(not(feature = "store"))]
mod updates;

pub use detail::Detail;
pub use geo::Tile;
pub use jobs::{Job, Jobs, Msg};
pub use nav::Page;

use crate::forms::{self, Modal};
use crate::widgets::{Confirm, Toasts, confirm_dialog};
use cp_core::action::Action;
use cp_core::analysis::{self, Analysis, SecTab};
use cp_core::model::{Geo, Platform, Report};
use cp_platform::live;
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

pub struct App {
    pub page: Page,
    pub sec_tab: SecTab,
    pub report: Option<Report>,
    pub analysis: Analysis,
    pub review: cp_core::analysis::Review,
    review_dirty: bool,
    pub helper: cp_platform::helper_setup::HelperState,
    pub error: Option<String>,
    pub load_started: Instant,
    pub ranges: Vec<(String, String)>,
    pub range: usize,
    pub live: live::Shared,
    pub filters: state::Filters,
    pub manage: state::Manage,
    pub detail: Option<Detail>,
    pub jobs: Jobs,
    pub toasts: Toasts,
    pub confirm: Option<Confirm<Action>>,
    pub modal: Option<Modal>,
    pub geo: HashMap<String, Geo>,
    geo_asked: HashSet<String>,
    tiles: HashMap<geo::TileKey, Tile>,
    shot: Option<shot::Shot>,
    pub prefs: prefs::Prefs,
    #[cfg(not(feature = "store"))]
    updates: updates::Updates,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, since: Option<String>) -> Self {
        let mut prefs = prefs::Prefs::load();
        if let Ok(l) = std::env::var("CP_LANG") {
            prefs.language = l;
        }
        if let Ok(t) = std::env::var("CP_THEME") {
            prefs.theme = t;
        }
        prefs.apply(&cc.egui_ctx);
        let ctx = cc.egui_ctx.clone();
        let mut app = App {
            prefs,
            page: Page::Overview,
            sec_tab: SecTab::Privileges,
            report: None,
            analysis: Analysis::default(),
            review: review::load(),
            review_dirty: false,
            helper: cp_platform::helper_setup::state(),
            error: None,
            load_started: Instant::now(),
            ranges: loader::ranges(since),
            range: 0,
            live: live::spawn(move || ctx.request_repaint()),
            filters: state::Filters::default(),
            manage: state::Manage::default(),
            detail: None,
            jobs: Jobs::new(cc.egui_ctx.clone()),
            toasts: Toasts::default(),
            confirm: None,
            modal: None,
            geo: cp_platform::geo::cached(),
            geo_asked: HashSet::new(),
            tiles: HashMap::new(),
            shot: shot::Shot::from_env(),
            #[cfg(not(feature = "store"))]
            updates: updates::Updates::default(),
        };
        // Looking for winget starts a program: do it before a page needs the answer.
        if exec::ADMIN {
            std::thread::spawn(crate::pages::install::manager);
        }
        *app.filters.flag("sudo_repeat") = true;
        app.reload();
        #[cfg(not(feature = "store"))]
        app.updates_start();
        app
    }

    /// Apply and store changed settings.
    pub fn set_prefs(&mut self, ctx: &eframe::egui::Context, p: prefs::Prefs) {
        p.apply(ctx);
        if let Err(e) = p.save() {
            self.toasts.push(false, format!("Ayarlar kaydedilemedi: {e}"));
        }
        self.prefs = p;
    }

    /// The platform the shown report comes from (this computer until one is loaded).
    pub fn platform(&self) -> Platform {
        self.report.as_ref().map_or_else(Platform::current, |r| r.meta.platform)
    }

    pub fn loading(&self) -> bool {
        self.jobs.busy(Job::Report)
    }

    pub fn reload(&mut self) {
        if self.loading() {
            return;
        }
        self.error = None;
        self.load_started = Instant::now();
        loader::start(&mut self.jobs, self.ranges[self.range].1.clone());
    }

    pub fn go(&mut self, p: Page, tab: Option<SecTab>) {
        self.page = p;
        if let Some(t) = tab {
            self.sec_tab = t;
        }
        self.detail = None;
    }

    pub fn open(&mut self, d: Detail) {
        self.detail = Some(d);
    }

    /// Ask for confirmation when needed, otherwise run right away.
    pub fn request(&mut self, a: Action, title: String, body: String, yes: &str) {
        if exec::needs_confirm(&a) {
            let danger = exec::is_danger(&a);
            self.confirm = Some(Confirm { title, body, danger, yes: yes.into(), action: a });
        } else {
            self.jobs.run(a);
        }
    }

    /// Open an editor dialog.
    pub fn dialog(&mut self, m: Modal) {
        self.modal = Some(m);
    }

    fn handle(&mut self, ctx: &egui::Context, m: Msg) {
        match m {
            Msg::Report(res) => match *res {
                Ok(r) => {
                    self.analysis = analysis::analyze_with(&r, &self.review);
                    self.report = Some(r);
                }
                Err(e) => self.error = Some(e),
            },
            Msg::Units(s, Ok(v)) => {
                self.manage.unit_errors.remove(&s);
                self.manage.units.insert(s, v);
            }
            Msg::Units(s, Err(e)) => {
                self.manage.unit_errors.insert(s, e);
            }
            Msg::Startup(v) => self.manage.startup = Some(v),
            Msg::Docker(s) => self.manage.docker = Some(*s),
            Msg::UserSchedule(c, t) => (self.manage.user_cron, self.manage.user_timers) = (c, t),
            Msg::Logs(id, r) => self.manage.logs = Some((id, r)),
            Msg::UnitDetail(n, r) => self.manage.unit_detail = Some((n, r)),
            Msg::Geo(found) => self.geo.extend(found),
            Msg::Helper(state, r) => self.helper_done(state, r),
            Msg::Tile(key, bytes) => self.tile_arrived(ctx, key, bytes),
            #[cfg(not(feature = "store"))]
            Msg::Update(e) => self.update_event(ctx, e),
            Msg::Done { ok, text, then } => {
                // Output of an installer: too long for a notification that disappears.
                if let Some((first, out)) = text.split_once('\n').filter(|(_, r)| r.lines().count() > 2) {
                    let c = if ok { crate::theme::GREEN() } else { crate::theme::RED() };
                    self.open(
                        Detail::new(first, egui_phosphor::regular::TERMINAL_WINDOW, c).body(out.trim()),
                    );
                }
                self.toasts.push(ok, text.lines().next().unwrap_or_default());
                match then {
                    Some(Job::Report) => self.reload(),
                    Some(j) => self.jobs.refresh(j),
                    None => {}
                }
            }
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        forms::show(self, ctx);
        let answer = self.confirm.as_ref().and_then(|c| confirm_dialog(ctx, c));
        match answer {
            Some(true) => {
                if let Some(c) = self.confirm.take() {
                    self.jobs.run(c.action);
                }
            }
            Some(false) => self.confirm = None,
            None => {}
        }
        self.toasts.show(ctx);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        for m in self.jobs.drain() {
            self.handle(&ctx, m);
        }
        let report = self.report.as_ref();
        if let Some(s) = self.shot.as_mut() {
            let ready = (self.report.is_some() || self.error.is_some()) && self.jobs.idle();
            if let Some((page, tab, demo)) = s.step(ui.ctx(), ready, |p, t| shot::visible(report, p, t)) {
                if page != self.page || tab.is_some_and(|t| t != self.sec_tab) {
                    self.go(page, tab);
                }
                self.demo(demo);
            }
        }
        self.frame(ui);
        self.dialogs(&ctx);
        self.reanalyze();
    }
}
