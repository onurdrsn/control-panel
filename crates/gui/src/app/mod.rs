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
pub mod jobs;
mod layout;
pub mod loader;
pub mod nav;
mod shot;
mod sidebar;
pub mod state;

pub use detail::Detail;
pub use jobs::{Job, Jobs, Msg};
pub use nav::Page;

use crate::theme;
use crate::widgets::{Confirm, Toasts, confirm_dialog};
use cp_core::action::Action;
use cp_core::analysis::{self, Analysis, SecTab};
use cp_core::model::Report;
use cp_platform::live;
use eframe::egui;
use std::time::Instant;

pub struct App {
    pub page: Page,
    pub sec_tab: SecTab,
    pub report: Option<Report>,
    pub analysis: Analysis,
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
    shot: Option<shot::Shot>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, since: Option<String>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_style(&cc.egui_ctx);
        let ctx = cc.egui_ctx.clone();
        let mut app = App {
            page: Page::Overview,
            sec_tab: SecTab::Privileges,
            report: None,
            analysis: Analysis::default(),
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
            shot: shot::Shot::from_env(),
        };
        *app.filters.flag("sudo_repeat") = true;
        app.reload();
        app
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
        if jobs::needs_confirm(&a) {
            let danger = matches!(
                a,
                Action::ImageRemove { .. }
                    | Action::Container { op: cp_core::action::ContainerOp::Remove, .. }
            );
            self.confirm = Some(Confirm { title, body, danger, yes: yes.into(), action: a });
        } else {
            self.jobs.run(a);
        }
    }

    fn handle(&mut self, m: Msg) {
        match m {
            Msg::Report(res) => match *res {
                Ok(r) => {
                    self.analysis = analysis::analyze(&r);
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
            Msg::Done { ok, text, then } => {
                self.toasts.push(ok, text);
                if let Some(j) = then {
                    self.jobs.refresh(j);
                }
            }
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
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
        for m in self.jobs.drain() {
            self.handle(m);
        }
        if let Some(s) = self.shot.as_mut() {
            let ready = (self.report.is_some() || self.error.is_some()) && self.jobs.idle();
            if let Some((page, tab)) = s.step(ui.ctx(), ready) {
                self.go(page, tab);
            }
        }
        self.frame(ui);
        let ctx = ui.ctx().clone();
        self.dialogs(&ctx);
    }
}
