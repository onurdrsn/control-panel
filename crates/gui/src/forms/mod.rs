/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/forms/mod.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Editor dialogs (add / edit / delete forms, service detail,      */
/*            location map) shown over the page.                              */
/*                                                                            */
/* ************************************************************************** */

//! Editor dialogs (add / edit / delete forms, service detail, location map) shown over the page.

pub mod create;
pub mod files;
pub mod map;
pub mod people;
pub mod tasks;
pub mod unit_view;

use crate::app::App;
use crate::widgets::Reply;
use cp_core::action::Action;
use eframe::egui;

/// The dialog currently open.
pub enum Modal {
    Sudo(files::SudoForm),
    File(files::FileEditor),
    User(people::UserForm),
    Password(people::PasswordForm),
    Key(people::KeyForm),
    Cron(tasks::CronForm),
    Startup(tasks::StartupForm),
    Service(create::ServiceForm),
    Run(create::RunForm),
    Pull(create::PullForm),
    Unit(unit_view::UnitView),
    Map(map::MapView),
}

/// Result of one frame of a dialog.
pub enum Out {
    Keep,
    Close,
    /// Run the action and close.
    Run(Action),
    /// Close this dialog and open another (e.g. "edit" from the service detail).
    Open(Box<Modal>),
}

impl From<Reply> for Out {
    fn from(r: Reply) -> Self {
        match r {
            Reply::Close => Out::Close,
            _ => Out::Keep,
        }
    }
}

/// Draw the open dialog and apply its outcome.
pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut m) = app.modal.take() else { return };
    let out = match &mut m {
        Modal::Sudo(f) => f.show(ctx),
        Modal::File(f) => f.show(ctx),
        Modal::User(f) => f.show(ctx),
        Modal::Password(f) => f.show(ctx),
        Modal::Key(f) => f.show(ctx),
        Modal::Cron(f) => f.show(ctx),
        Modal::Startup(f) => f.show(ctx),
        Modal::Service(f) => f.show(ctx),
        Modal::Run(f) => f.show(ctx),
        Modal::Pull(f) => f.show(ctx),
        Modal::Unit(v) => v.show(ctx, app),
        Modal::Map(v) => v.show(ctx, app),
    };
    match out {
        Out::Keep => app.modal = Some(m),
        Out::Close => {}
        Out::Run(a) => app.jobs.run(a),
        Out::Open(next) => app.modal = Some(*next),
    }
}
