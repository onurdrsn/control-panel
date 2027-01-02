/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/schedule.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Scheduled jobs: system and user crontabs, Windows tasks / at    */
/*            jobs, and systemd timers.                                       */
/*                                                                            */
/* ************************************************************************** */

//! Scheduled jobs: system and user crontabs, Windows tasks / at jobs, and systemd timers.

use super::{View, count_line};
use crate::app::{App, Detail, Job, Page};
use crate::forms::Modal;
use crate::forms::tasks::{CronForm, CronTarget, delete_action};
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{CronEntry, Timer};
use cp_core::text::{cron_human, num, rel};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, v: Option<&View>, ui: &mut Ui) {
    let busy = app.jobs.busy(Job::Schedule);
    if !app.manage.schedule_loaded && !busy {
        app.manage.schedule_loaded = true;
        app.jobs.refresh(Job::Schedule);
    }
    page_header(
        ui,
        ic::CALENDAR_CHECK,
        "Zamanlanmış Görevler",
        "crontab, görev zamanlayıcı ve systemd zamanlayıcıları",
        |ui| {
            if ui
                .add_enabled(!busy, egui::Button::new(tr(format!("{} Yenile", ic::ARROWS_CLOCKWISE))))
                .clicked()
            {
                app.jobs.refresh(Job::Schedule);
            }
            new_buttons(app, ui);
        },
    );
    let mut cron: Vec<CronEntry> = app.manage.user_cron.clone();
    let mut timers: Vec<Timer> = app.manage.user_timers.clone();
    match v {
        Some(v) => {
            cron.extend(v.r.security.cron.iter().cloned());
            timers.extend(v.r.security.timers.iter().cloned());
        }
        None => notice(app, ui),
    }
    cron.sort_by(|a, b| (&a.source, &a.command).cmp(&(&b.source, &b.command)));
    cron.dedup();
    kpis(ui, &cron, &timers, app.manage.user_cron.len());
    search(ui, app.filters.text("sched"), "komut, kullanıcı, kaynak ara…");
    let q = app.filters.get("sched");
    section(ui, ic::CLOCK_COUNTDOWN, "Cron işleri", "");
    cron_table(
        app,
        ui,
        cron.iter().filter(|c| matches(&q, &[&c.command, &c.user, &c.source])).collect(),
        cron.len(),
    );
    ui.add_space(12.0);
    section(ui, ic::TIMER, "Zamanlayıcılar", "systemd timer");
    timer_table(
        app,
        ui,
        timers.iter().filter(|t| matches(&q, &[&t.unit, &t.activates])).collect(),
        timers.len(),
    );
}

fn kpis(ui: &mut Ui, cron: &[CronEntry], timers: &[Timer], user_cron: usize) {
    let user_timers = timers.iter().filter(|t| t.user_scope).count();
    let tiles = [
        Kpi::new(ic::CLOCK_COUNTDOWN, num(cron.len()), "cron / görev", ACCENT())
            .sub(format!("{user_cron} kullanıcı crontab'ı")),
        Kpi::new(ic::TIMER, num(timers.len()), "zamanlayıcı", VIOLET())
            .sub(format!("{user_timers} kullanıcı")),
    ];
    kpi_row(ui, &tiles);
    ui.add_space(10.0);
}

fn notice(app: &mut App, ui: &mut Ui) {
    callout(ui, AMBER(), |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(icon(ic::LOCK_KEY, 15.0, AMBER()));
            ui.label(dim("Sistem crontab'ları yönetici raporuyla gelir; şu an yalnızca sizin görevleriniz \
                gösteriliyor."));
            if ui.link(tr("Genel Bakış'a git")).clicked() {
                app.go(Page::Overview, None);
            }
        });
    });
    ui.add_space(6.0);
}

fn cron_table(app: &mut App, ui: &mut Ui, rows: Vec<&CronEntry>, total: usize) {
    count_line(ui, rows.len(), total);
    if rows.is_empty() {
        return empty(ui, "Zamanlanmış cron işi yok.");
    }
    let cols: &[Col] =
        &[("Zaman", 200.0), ("Kullanıcı", 100.0), ("Kaynak", 200.0), ("İşlem", 76.0), ("Komut", 0.0)];
    let spec = TableSpec::new("cron", cols, 320.0);
    let me = cp_platform::paths::user_name();
    let mut req: Option<(CronEntry, bool)> = None;
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key_cron, |ui, col, c| match col {
        0 => {
            ui.label(egui::RichText::new(tr(cron_human(&c.schedule))).family(medium()).size(12.5))
                .on_hover_text(tr(&c.schedule));
        }
        1 => cell(ui, &c.user),
        2 => mono(ui, &c.source),
        3 => {
            if let Some(delete) = edit_delete(ui, CronTarget::editable(c, &me)) {
                req = Some((c.clone(), delete));
            }
        }
        _ => mono(ui, &c.command),
    });
    if let Some((e, delete)) = req {
        return cron_action(app, &e, delete, &me);
    }
    if let Some(c) = clicked {
        let d = Detail::new(cron_human(&c.schedule), ic::CLOCK_COUNTDOWN, ACCENT())
            .field("İfade", &c.schedule)
            .field("Kullanıcı", &c.user)
            .field("Kaynak", &c.source)
            .body(&c.command);
        app.open(d);
    }
}

fn key_cron(c: &CronEntry, col: usize) -> String {
    match col {
        0 => c.schedule.clone(),
        1 => c.user.clone(),
        2 => c.source.clone(),
        3 => String::new(),
        _ => c.command.clone(),
    }
}

fn timer_table(app: &mut App, ui: &mut Ui, rows: Vec<&Timer>, total: usize) {
    count_line(ui, rows.len(), total);
    if rows.is_empty() {
        return empty(ui, "Zamanlayıcı yok.");
    }
    let cols: &[Col] =
        &[("Zamanlayıcı", 260.0), ("Kapsam", 90.0), ("Sonraki", 150.0), ("Son", 150.0), ("Çalıştırır", 0.0)];
    let spec = TableSpec::new("timers", cols, 320.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows,
        |t, c| match c {
            0 => t.unit.clone(),
            1 => t.user_scope.to_string(),
            2 => t.next.clone(),
            3 => t.last.clone(),
            _ => t.activates.clone(),
        },
        |ui, c, t| match c {
            0 => mono(ui, &t.unit),
            1 => {
                chip(
                    ui,
                    if t.user_scope { "KULLANICI" } else { "SİSTEM" },
                    if t.user_scope { VIOLET() } else { ACCENT() },
                );
            }
            2 => cell(ui, &if t.next.is_empty() { "—".into() } else { rel(&t.next) }),
            3 => cell_dim(ui, &if t.last.is_empty() { "hiç".into() } else { rel(&t.last) }),
            _ => mono(ui, &t.activates),
        },
    );
    if let Some(t) = clicked {
        app.open(
            Detail::new(&t.unit, ic::TIMER, VIOLET())
                .field("Çalıştırır", &t.activates)
                .field("Sonraki", &t.next)
                .field("Son", &t.last),
        );
    }
}

fn new_buttons(app: &mut App, ui: &mut egui::Ui) {
    if cfg!(windows) {
        return;
    }
    let me = cp_platform::paths::user_name();
    if action_button(ui, ic::PLUS, "Yeni görev", TEAL())
        .on_hover_text(tr("Sizin crontab'ınıza ekler"))
        .clicked()
    {
        app.dialog(Modal::Cron(CronForm::new(CronTarget::Own, &me)));
    }
    if cfg!(target_os = "linux")
        && ui
            .button(tr(format!("{} Sistem görevi", ic::PLUS)))
            .on_hover_text(tr("/etc/cron.d altında, yönetici yetkisiyle"))
            .clicked()
    {
        let t = CronTarget::System { name: "control-panel".into(), content: String::new(), new_file: true };
        app.dialog(Modal::Cron(CronForm::new(t, "root")));
    }
}

fn cron_action(app: &mut App, e: &CronEntry, delete: bool, me: &str) {
    let Some(target) = CronTarget::of(e, me) else {
        return app.toasts.push(false, format!("{} okunamadı", e.source));
    };
    if !delete {
        return app.dialog(Modal::Cron(CronForm::edit(target, e)));
    }
    match delete_action(&target, e) {
        Ok(a) => {
            let body =
                format!("{} · {}\n{}\nbu görev silinecek.", cron_human(&e.schedule), e.source, e.command);
            app.request(a, "Zamanlanmış görevi sil".into(), body, "Sil");
        }
        Err(err) => app.toasts.push(false, err),
    }
}
