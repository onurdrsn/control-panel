/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/forms/tasks.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Scheduling dialogs: cron jobs (own crontab or /etc/cron.d) and  */
/*            login-time startup programs.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Scheduling dialogs: cron jobs (own crontab or /etc/cron.d) and login-time startup programs.

use super::Out;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, FileKind, Priv, valid_dropin_name};
use cp_core::edit::cron::{PRESETS, line, problems as cron_problems, save};
use cp_core::model::{CronEntry, StartupItem};
use cp_core::text::cron_human;
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

/// Where a cron job lives.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CronTarget {
    /// The current user's crontab (`crontab -l` / `crontab -`).
    Own,
    /// `/etc/cron.d/<name>` with its current content (system job, has a user field).
    System { name: String, content: String, new_file: bool },
}

impl CronTarget {
    fn own(e: &CronEntry, me: &str) -> bool {
        let spool = e.source.starts_with("/var/spool/cron") || e.source.starts_with("/usr/lib/cron");
        e.source == "crontab -l" || (spool && e.user == me)
    }

    /// Cheap check (no file access) used to enable the edit buttons.
    pub fn editable(e: &CronEntry, me: &str) -> bool {
        Self::own(e, me) || e.source.strip_prefix("/etc/cron.d/").is_some_and(valid_dropin_name)
    }

    /// Classify a listed job: own crontab, editable cron.d file, or read-only.
    pub fn of(e: &CronEntry, me: &str) -> Option<CronTarget> {
        if Self::own(e, me) {
            return Some(CronTarget::Own);
        }
        let name = e.source.strip_prefix("/etc/cron.d/")?;
        let content = std::fs::read_to_string(&e.source).ok()?;
        valid_dropin_name(name).then(|| CronTarget::System { name: name.into(), content, new_file: false })
    }
}

/// The action that deletes job `e` from `target`.
pub fn delete_action(target: &CronTarget, e: &CronEntry) -> Result<Action, String> {
    match target {
        CronTarget::Own => Ok(Action::CronSave { old: Some(e.clone()), new: None }),
        CronTarget::System { name, content, .. } => {
            let text = save(content, Some(e), None, true)?;
            let req = Priv::FileWrite { kind: FileKind::CronD, name: name.clone() };
            Ok(Action::admin_with(req, text, "zamanlanmış görev silindi"))
        }
    }
}

pub struct CronForm {
    pub target: CronTarget,
    pub old: Option<CronEntry>,
    pub entry: CronEntry,
}

impl CronForm {
    pub fn new(target: CronTarget, user: &str) -> Self {
        let entry = CronEntry { schedule: "0 3 * * *".into(), user: user.into(), ..Default::default() };
        CronForm { target, old: None, entry }
    }

    pub fn edit(target: CronTarget, e: &CronEntry) -> Self {
        CronForm { target, old: Some(e.clone()), entry: e.clone() }
    }

    fn system(&self) -> bool {
        matches!(self.target, CronTarget::System { .. })
    }

    fn schedule(&mut self, ui: &mut Ui) {
        label(ui, "Ne zaman", "hazır seçenek veya 5 alanlı cron ifadesi (dakika saat gün ay haftanın-günü)");
        ui.horizontal_wrapped(|ui| {
            for (name, expr) in PRESETS {
                if ui.selectable_label(self.entry.schedule == *expr, tr(*name)).clicked() {
                    self.entry.schedule = expr.to_string();
                }
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.entry.schedule)
                .font(egui::TextStyle::Monospace)
                .desired_width(260.0),
        );
        ui.label(dim(format!("→ {}", cron_human(&self.entry.schedule))).size(12.0));
    }

    fn submit(&self) -> Result<Action, String> {
        match &self.target {
            CronTarget::Own => Ok(Action::CronSave { old: self.old.clone(), new: Some(self.entry.clone()) }),
            CronTarget::System { name, content, new_file } => {
                // A "new" file that already exists is appended to, never overwritten.
                let existing =
                    new_file.then(|| std::fs::read_to_string(format!("/etc/cron.d/{name}")).ok()).flatten();
                let base = existing.as_deref().unwrap_or(content);
                let text = save(base, self.old.as_ref(), Some(&self.entry), true)?;
                let req = Priv::FileWrite { kind: FileKind::CronD, name: name.clone() };
                Ok(Action::admin_with(req, text, format!("/etc/cron.d/{name}")))
            }
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let head = if self.old.is_some() { "Görevi düzenle" } else { "Yeni zamanlanmış görev" };
        let sub = match &self.target {
            CronTarget::Own => "sizin crontab'ınız".to_string(),
            CronTarget::System { name, .. } => format!("/etc/cron.d/{name}"),
        };
        let mut out = Out::Keep;
        let r = dialog(ctx, (ic::CLOCK_COUNTDOWN, TEAL(), head, &sub), 600.0, |ui| {
            if let CronTarget::System { name, new_file: true, .. } = &mut self.target {
                field(ui, "Dosya adı", "/etc/cron.d/ altında", name, "ör. yedekleme");
            }
            self.schedule(ui);
            if self.system() {
                field(ui, "Kullanıcı", "görev bu hesapla çalışır", &mut self.entry.user, "root");
            }
            field(
                ui,
                "Komut",
                "tam yol kullanın; çıktı istemiyorsanız sonuna >/dev/null 2>&1",
                &mut self.entry.command,
                "/usr/local/bin/backup.sh",
            );
            let mut bad: Vec<String> =
                cron_problems(&self.entry, self.system()).iter().map(|s| s.to_string()).collect();
            if let CronTarget::System { name, .. } = &self.target
                && !valid_dropin_name(name)
            {
                bad.push("Dosya adı geçersiz".into());
            }
            let action = if bad.is_empty() { self.submit() } else { Err(String::new()) };
            if let Err(e) = &action {
                bad.extend((!e.is_empty()).then(|| e.clone()));
            }
            preview(ui, "Eklenecek satır", &line(&self.entry, self.system()));
            problems(ui, &bad);
            let r = footer(ui, "Kaydet", TEAL(), action.is_ok());
            if let (Reply::Submit, Ok(a)) = (r, action) {
                out = Out::Run(a);
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}

/// Add or edit a startup program of the current user.
pub struct StartupForm {
    pub original: String,
    pub item: StartupItem,
}

impl StartupForm {
    pub fn new() -> Self {
        StartupForm { original: String::new(), item: StartupItem { enabled: true, ..Default::default() } }
    }

    pub fn edit(it: &StartupItem) -> Self {
        StartupForm { original: it.id.clone(), item: it.clone() }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let head = if self.original.is_empty() {
            "Yeni başlangıç uygulaması"
        } else {
            "Başlangıç uygulamasını düzenle"
        };
        let mut out = Out::Keep;
        let r = dialog(
            ctx,
            (ic::ROCKET_LAUNCH, VIOLET(), head, "oturum açıldığında çalışır"),
            560.0,
            |ui| {
                let it = &mut self.item;
                field(ui, "Ad", "", &mut it.name, "ör. Senkronizasyon");
                field(
                    ui,
                    "Komut",
                    "çalıştırılacak program ve argümanları",
                    &mut it.command,
                    "/usr/bin/syncthing --no-browser",
                );
                field(ui, "Açıklama", "isteğe bağlı", &mut it.comment, "");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if switch(ui, it.enabled, true).clicked() {
                        it.enabled = !it.enabled;
                    }
                    ui.label(tr("Açık"));
                });
                let ok = !it.name.trim().is_empty() && !it.command.trim().is_empty();
                let r = footer(ui, "Kaydet", VIOLET(), ok);
                if r == Reply::Submit {
                    out = Out::Run(Action::StartupSave {
                        item: self.item.clone(),
                        original: self.original.clone(),
                    });
                }
                r
            },
        );
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}
