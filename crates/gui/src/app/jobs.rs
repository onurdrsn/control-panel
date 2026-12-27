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

use cp_core::action::{Action, ContainerOp};
use cp_core::model::{CronEntry, Report, Scope, StartupItem, Timer, Unit};
use cp_platform::docker::{self, Snapshot};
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
    Done { ok: bool, text: String, then: Option<Job> },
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
            Job::Report | Job::Logs | Job::Action => {}
        }
    }

    pub fn logs(&mut self, id: String) {
        self.spawn(Job::Logs, move || {
            let r = docker::logs(&id, 400);
            Msg::Logs(id, r)
        });
    }

    /// Execute a validated management action, then refresh the affected list.
    pub fn run(&mut self, a: Action) {
        self.spawn(Job::Action, move || {
            let (res, then) = execute(a);
            match res {
                Ok(text) => Msg::Done { ok: true, text, then: Some(then) },
                Err(text) => Msg::Done { ok: false, text, then: Some(then) },
            }
        });
    }
}

fn execute(a: Action) -> (Result<String, String>, Job) {
    match a {
        Action::Unit { scope, op, name } => (units::act(scope, op, &name), Job::Units(scope)),
        Action::Startup { id, enable } => {
            let r = startup::toggle(&id, enable)
                .map(|_| format!("{id}: {}", if enable { "açıldı" } else { "kapatıldı" }));
            (r, Job::Startup)
        }
        Action::Container { op, id } => (docker::act(op, &id), Job::Docker),
        Action::ImageRemove { id } => (docker::remove_image(&id), Job::Docker),
    }
}

/// Whether an action needs a confirmation dialog first.
pub fn needs_confirm(a: &Action) -> bool {
    match a {
        Action::Unit { op, .. } => op.is_disruptive(),
        Action::Startup { .. } => false,
        Action::Container { op, .. } => {
            matches!(op, ContainerOp::Stop | ContainerOp::Restart | ContainerOp::Remove)
        }
        Action::ImageRemove { .. } => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cp_core::action::UnitOp;

    #[test]
    fn disruptive_actions_are_confirmed() {
        let u = |op| Action::Unit { scope: Scope::System, op, name: "x.service".into() };
        assert!(needs_confirm(&u(UnitOp::Stop)) && needs_confirm(&u(UnitOp::Disable)));
        assert!(!needs_confirm(&u(UnitOp::Start)));
        assert!(!needs_confirm(&Action::Startup { id: "a.desktop".into(), enable: false }));
        assert!(needs_confirm(&Action::ImageRemove { id: "abc".into() }));
        assert!(!needs_confirm(&Action::Container { op: ContainerOp::Unpause, id: "web".into() }));
    }
}
