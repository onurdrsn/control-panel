/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/jobs.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Background work: every slow or privileged call runs on a thread */
/*            and reports back by message.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Background work: every slow or privileged call runs on a thread and reports back by message.

use super::geo::TileKey;
use cp_core::action::Action;
use cp_core::model::{CronEntry, Geo, Report, Scope, StartupItem, Timer, Unit, UnitDetail};
use cp_platform::docker::{self, Snapshot};
use cp_platform::helper_setup::HelperState;
use cp_platform::manage::{schedule, startup, units};
use eframe::egui;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};

/// What a finished job produced.
pub enum Msg {
    Report(Box<Result<Report, String>>),
    Units(Scope, Result<Vec<Unit>, String>),
    Startup(Vec<StartupItem>),
    Docker(Box<Snapshot>),
    UserSchedule(Vec<CronEntry>, Vec<Timer>),
    Logs(String, Result<String, String>),
    UnitDetail(String, Result<UnitDetail, String>),
    Geo(HashMap<String, Geo>),
    Tile(TileKey, Option<Vec<u8>>),
    Done {
        ok: bool,
        text: String,
        then: Option<Job>,
    },
    /// Helper (re)installed: its new state and what happened.
    Helper(HelperState, Result<String, String>),
    #[cfg(not(feature = "store"))]
    Update(super::updates::Event),
}

/// Named jobs, so the UI can show which list is refreshing.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Job {
    Report,
    Units(Scope),
    Startup,
    Docker,
    Schedule,
    Logs,
    Action,
    Detail,
    Geo,
    Tile,
    Helper,
    #[cfg(not(feature = "store"))]
    Update,
}

pub struct Jobs {
    tx: Sender<(Job, Msg)>,
    rx: Receiver<(Job, Msg)>,
    ctx: egui::Context,
    running: HashMap<Job, usize>,
}

impl Jobs {
    pub fn new(ctx: egui::Context) -> Self {
        let (tx, rx) = channel();
        Jobs { tx, rx, ctx, running: HashMap::new() }
    }

    /// No job of any kind is running.
    pub fn idle(&self) -> bool {
        self.running.values().all(|n| *n == 0)
    }

    pub fn busy(&self, j: Job) -> bool {
        self.running.get(&j).is_some_and(|n| *n > 0)
    }

    pub fn spawn(&mut self, j: Job, f: impl FnOnce() -> Msg + Send + 'static) {
        *self.running.entry(j).or_default() += 1;
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send((j, f()));
            ctx.request_repaint();
        });
    }

    /// Finished messages since the last frame.
    pub fn drain(&mut self) -> Vec<Msg> {
        let mut out = Vec::new();
        while let Ok((j, m)) = self.rx.try_recv() {
            if let Some(n) = self.running.get_mut(&j) {
                *n = n.saturating_sub(1);
            }
            out.push(m);
        }
        out
    }

    pub fn refresh(&mut self, j: Job) {
        match j {
            Job::Units(s) => self.spawn(j, move || Msg::Units(s, units::list(s))),
            Job::Startup => self.spawn(j, || Msg::Startup(startup::items())),
            Job::Docker => self.spawn(j, || Msg::Docker(Box::new(docker::snapshot()))),
            Job::Schedule => {
                self.spawn(j, || Msg::UserSchedule(schedule::user_cron(), schedule::user_timers()))
            }
            Job::Report | Job::Logs | Job::Action | Job::Detail | Job::Geo | Job::Tile | Job::Helper => {}
            #[cfg(not(feature = "store"))]
            Job::Update => {}
        }
    }

    pub fn logs(&mut self, id: String) {
        self.spawn(Job::Logs, move || {
            let r = docker::logs(&id, 400);
            Msg::Logs(id, r)
        });
    }

    pub fn unit_detail(&mut self, scope: Scope, name: String) {
        self.spawn(Job::Detail, move || {
            let r = units::detail(scope, &name);
            Msg::UnitDetail(name, r)
        });
    }

    /// Execute a validated management action, then refresh the affected list.
    pub fn run(&mut self, a: Action) {
        self.spawn(Job::Action, move || {
            let (res, then) = super::exec::execute(a);
            match res {
                Ok(text) => Msg::Done { ok: true, text, then: Some(then) },
                Err(text) => Msg::Done { ok: false, text, then: Some(then) },
            }
        });
    }
}
