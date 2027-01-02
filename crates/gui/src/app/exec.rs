/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/exec.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Runs one management action on a worker thread and names the     */
/*            list to refresh afterwards.                                     */
/*                                                                            */
/* ************************************************************************** */

//! Runs one management action on a worker thread and names the list to refresh afterwards.

use super::Job;
use cp_core::action::{Action, ContainerOp, Priv, UnitOp, UserOp};
use cp_core::model::Scope;
use cp_platform::docker;
use cp_platform::manage::{admin, schedule, startup, units};

/// Whether administrator actions and installs exist at all. The Store edition shows no button for
/// them; what the signed-in user may do alone (Docker, own SSH keys) stays.
pub const ADMIN: bool = !cp_platform::elevate::STORE;

/// Perform the action; the job tells which data to reload when it is done.
pub fn execute(a: Action) -> (Result<String, String>, Job) {
    match a {
        Action::Unit { scope, op, name } => (units::act(scope, op, &name), Job::Units(scope)),
        Action::Startup { id, enable } => {
            let r = startup::toggle(&id, enable)
                .map(|_| format!("{id}: {}", if enable { "açıldı" } else { "kapatıldı" }));
            (r, Job::Startup)
        }
        Action::StartupSave { item, original } => (startup::save(&item, &original), Job::Startup),
        Action::StartupDelete { id } => (startup::delete(&id), Job::Startup),
        Action::Container { op, id } => (docker::act(op, &id), Job::Docker),
        Action::ContainerRun { spec } => (docker::run(&spec), Job::Docker),
        Action::ImageRemove { id } => (docker::remove_image(&id), Job::Docker),
        Action::ImagePull { image } => (docker::pull(&image), Job::Docker),
        Action::CronSave { old, new } => (schedule::save_cron(old.as_ref(), new.as_ref()), Job::Schedule),
        Action::OwnKey { add, line } => (admin::own_key(add, &line), Job::Report),
        Action::Kill { pid, comm } => (admin::kill(pid, &comm), Job::Report),
        Action::Install { tool } => (admin::install(&tool), Job::Report),
        Action::Admin { req, input, label } => {
            let then = match &req {
                Priv::Unit { .. } => Job::Units(Scope::System),
                Priv::FileWrite { kind, .. } | Priv::FileDelete { kind, .. } if kind.is_unit() => {
                    Job::Units(Scope::System)
                }
                _ => Job::Report,
            };
            let r = admin::run(&req, input.as_deref()).map(|m| if m.is_empty() { label } else { m });
            (r, then)
        }
    }
}

/// Whether an action needs a confirmation dialog first.
pub fn needs_confirm(a: &Action) -> bool {
    match a {
        Action::Unit { op, .. } => op.is_disruptive(),
        Action::Container { op, .. } => {
            matches!(op, ContainerOp::Stop | ContainerOp::Restart | ContainerOp::Remove)
        }
        Action::ImageRemove { .. }
        | Action::StartupDelete { .. }
        | Action::Kill { .. }
        | Action::Install { .. } => true,
        Action::CronSave { new: None, .. } | Action::OwnKey { add: false, .. } => true,
        Action::Admin { req, .. } => match req {
            Priv::Unit { op, .. } => op.is_disruptive(),
            Priv::Port { close, .. } => *close,
            Priv::Firewall { on } => !on,
            Priv::User { op, .. } => !matches!(op, UserOp::Unlock | UserOp::Password),
            Priv::Sysctl { key, value } => cp_core::action::choices::sysctl_irreversible(key, value),
            Priv::Lockout { .. }
            | Priv::Lockdown { .. }
            | Priv::FileDelete { .. }
            | Priv::Kill { .. }
            | Priv::SshKeyDel { .. } => true,
            Priv::Sshd { .. } | Priv::Install { .. } | Priv::AideIgnore { .. } | Priv::AideRebase => true,
            _ => false,
        },
        _ => false,
    }
}

/// Destructive confirmations are drawn red instead of amber.
pub fn is_danger(a: &Action) -> bool {
    match a {
        Action::ImageRemove { .. } | Action::Kill { .. } => true,
        Action::Container { op: ContainerOp::Remove, .. } => true,
        Action::Admin { req, .. } => matches!(
            req,
            Priv::FileDelete { .. }
                | Priv::Kill { .. }
                | Priv::User { op: UserOp::Delete | UserOp::DeleteWithHome, .. }
                | Priv::Firewall { on: false }
                | Priv::Lockout { threshold: 0 }
                | Priv::Unit { op: UnitOp::Stop | UnitOp::DisableNow, .. }
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disruptive_actions_are_confirmed() {
        let u = |op| Action::Unit { scope: Scope::System, op, name: "x.service".into() };
        assert!(needs_confirm(&u(UnitOp::Stop)) && needs_confirm(&u(UnitOp::Disable)));
        assert!(!needs_confirm(&u(UnitOp::Start)));
        assert!(!needs_confirm(&Action::Startup { id: "a.desktop".into(), enable: false }));
        assert!(needs_confirm(&Action::ImageRemove { id: "abc".into() }));
        assert!(!needs_confirm(&Action::Container { op: ContainerOp::Unpause, id: "web".into() }));
        let close =
            Action::admin(Priv::Port { close: true, port: 22, proto: cp_core::action::Proto::Tcp }, "");
        assert!(needs_confirm(&close));
        let pw = Action::admin(Priv::User { op: UserOp::Password, name: "a".into() }, "");
        assert!(!needs_confirm(&pw));
        let del = Action::admin(Priv::User { op: UserOp::Delete, name: "a".into() }, "");
        assert!(needs_confirm(&del) && is_danger(&del));
    }
}
