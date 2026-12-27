/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/docker.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Docker: containers (start/stop/restart/pause/remove, logs,      */
/*            inspect), live stats and images.                                */
/*                                                                            */
/* ************************************************************************** */

//! Docker: containers (start/stop/restart/pause/remove, logs, inspect), live stats and images.

use super::count_line;
use crate::app::{App, Detail, Job};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, ContainerOp};
use cp_core::model::{Container, ContainerStats, Image};
use cp_core::text::num;
use cp_platform::docker::{Snapshot, short_id};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, ui: &mut Ui) {
    let busy = app.jobs.busy(Job::Docker);
    if app.manage.docker.is_none() && !busy {
        app.jobs.refresh(Job::Docker);
    }
    let snap = app.manage.docker.clone().unwrap_or_default();
    let sub =
        if snap.available { format!("Docker Engine {}", snap.version) } else { "konteyner yönetimi".into() };
    page_header(ui, ic::CUBE, "Docker", &sub, |ui| {
        if ui.add_enabled(!busy, egui::Button::new(format!("{} Yenile", ic::ARROWS_CLOCKWISE))).clicked() {
            app.jobs.refresh(Job::Docker);
        }
        if busy {
            ui.spinner();
        }
    });
    if app.manage.docker.is_some() && !snap.available {
        return hero(ui, ic::CUBE, FAINT, "Docker kullanılamıyor", &snap.error);
    }
    kpis(ui, &snap);
    ui.add_space(10.0);
    logs_panel(app, ui);
    section(ui, ic::CUBE, "Konteynerler", "");
    search(ui, app.filters.text("docker"), "ad, imaj, port ara…");
    let q = app.filters.get("docker");
    let rows: Vec<&Container> =
        snap.containers.iter().filter(|c| matches(&q, &[&c.name, &c.image, &c.ports, &c.id])).collect();
    count_line(ui, rows.len(), snap.containers.len());
    if let Some((a, label)) = containers(app, ui, &snap, rows) {
        confirm(app, a, label);
    }
    ui.add_space(12.0);
    section(ui, ic::STACK, "İmajlar", &format!("{} imaj", snap.images.len()));
    if let Some(img) = images(app, ui, &snap.images) {
        let body = format!(
            "{}:{} imajı silinecek. Kullanan konteyner varsa işlem başarısız olur.",
            img.repository, img.tag
        );
        app.request(Action::ImageRemove { id: img.id.clone() }, "İmajı sil".into(), body, "Sil");
    }
}

fn kpis(ui: &mut Ui, s: &Snapshot) {
    let n = |f: &dyn Fn(&Container) -> bool| s.containers.iter().filter(|c| f(c)).count();
    let tiles = [
        Kpi::new(ic::PLAY_CIRCLE, num(n(&|c| c.is_running())), "çalışan", GREEN)
            .sub(format!("{} toplam", s.containers.len())),
        Kpi::new(ic::PAUSE_CIRCLE, num(n(&|c| c.is_paused())), "duraklatılmış", AMBER),
        Kpi::new(ic::STOP_CIRCLE, num(n(&|c| !c.is_running() && !c.is_paused())), "durmuş", FAINT),
        Kpi::new(ic::STACK, num(s.images.len()), "imaj", VIOLET),
    ];
    kpi_row(ui, &tiles);
}

type Req = Option<(Action, String)>;

fn op_buttons(ui: &mut Ui, c: &Container, req: &mut Req) {
    let mut act = |op: ContainerOp| *req = Some((Action::Container { op, id: c.id.clone() }, c.name.clone()));
    let (run, paused) = (c.is_running(), c.is_paused());
    if icon_button(ui, ic::PLAY, "Başlat", GREEN, !run && !paused).clicked() {
        act(ContainerOp::Start);
    }
    if icon_button(ui, ic::STOP, "Durdur", RED, run || paused).clicked() {
        act(ContainerOp::Stop);
    }
    if icon_button(ui, ic::ARROW_CLOCKWISE, "Yeniden başlat", AMBER, run).clicked() {
        act(ContainerOp::Restart);
    }
    let (glyph, tip, op) = if paused {
        (ic::PLAY_PAUSE, "Sürdür", ContainerOp::Unpause)
    } else {
        (ic::PAUSE, "Duraklat", ContainerOp::Pause)
    };
    if icon_button(ui, glyph, tip, AMBER, run || paused).clicked() {
        act(op);
    }
    if icon_button(ui, ic::TRASH, "Sil", RED, !run).clicked() {
        act(ContainerOp::Remove);
    }
}

fn stat_of<'a>(s: &'a Snapshot, c: &Container) -> Option<&'a ContainerStats> {
    s.stats.iter().find(|x| c.id.starts_with(&x.id) || x.name == c.name)
}

fn key_ct(c: &Container, col: usize) -> String {
    match col {
        0 => c.name.clone(),
        1 => c.state.clone(),
        2 => c.image.clone(),
        _ => c.ports.clone(),
    }
}

/// Draw one cell; operation requests go to `req`, a log request returns the id.
fn draw_ct(ui: &mut Ui, col: usize, c: &Container, s: &Snapshot, req: &mut Req) -> Option<String> {
    match col {
        0 => {
            dot(
                ui,
                if c.is_running() {
                    GREEN
                } else if c.is_paused() {
                    AMBER
                } else {
                    FAINT
                },
            );
            mono(ui, &c.name);
        }
        1 => {
            state_chip(ui, &c.state).on_hover_text(&c.status);
        }
        2 => mono(ui, &c.image),
        3 => {
            cell_dim(ui, &stat_of(s, c).map(|x| format!("{} · {}", x.cpu, x.mem_perc)).unwrap_or("—".into()))
        }
        4 => {
            op_buttons(ui, c, req);
            if icon_button(ui, ic::SCROLL, "Günlükler", ACCENT, true).clicked() {
                return Some(c.id.clone());
            }
        }
        _ => mono(ui, &c.ports),
    }
    None
}

fn containers(app: &mut App, ui: &mut Ui, s: &Snapshot, rows: Vec<&Container>) -> Req {
    if rows.is_empty() {
        empty(ui, "Konteyner yok.");
        return None;
    }
    let cols: &[Col] = &[
        ("Ad", 180.0),
        ("Durum", 120.0),
        ("İmaj", 190.0),
        ("CPU / Bellek", 140.0),
        ("İşlemler", 270.0),
        ("Portlar", 0.0),
    ];
    let spec = TableSpec { row_h: 32.0, ..TableSpec::new("containers", cols, 360.0) };
    let (mut req, mut logs) = (None, None);
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key_ct, |ui, col, c| {
        if let Some(id) = draw_ct(ui, col, c, s, &mut req) {
            logs = Some(id);
        }
    });
    if let Some(id) = logs {
        app.manage.logs = None;
        app.jobs.logs(id);
    }
    if let Some(c) = clicked {
        app.open(container_detail(c, stat_of(s, c)));
    }
    req
}

fn container_detail(c: &Container, st: Option<&ContainerStats>) -> Detail {
    let mut d = Detail::new(&c.name, ic::CUBE, if c.is_running() { GREEN } else { DIM })
        .field("Kimlik", short_id(&c.id))
        .field("İmaj", &c.image)
        .field("Durum", format!("{} · {}", c.state, c.status))
        .field("Portlar", &c.ports)
        .field("Oluşturulma", &c.created);
    if let Some(s) = st {
        d = d
            .field("CPU", &s.cpu)
            .field("Bellek", format!("{} ({})", s.mem_usage, s.mem_perc))
            .field("Ağ G/Ç", &s.net_io)
            .field("Disk G/Ç", &s.block_io)
            .field("Süreç", &s.pids);
    }
    d.body(cp_platform::docker::inspect(&c.id).unwrap_or_else(|e| e))
}

fn confirm(app: &mut App, a: Action, name: String) {
    let op = match &a {
        Action::Container { op, .. } => *op,
        _ => return,
    };
    let body = match op {
        ContainerOp::Remove => {
            format!("{name} konteyneri kalıcı olarak silinecek. İçindeki kaydedilmemiş veriler kaybolur.")
        }
        _ => format!("{name} konteyneri için \"{}\" işlemi uygulanacak.", op.label()),
    };
    let title = format!("{} — {name}", op.label());
    let yes = op.label();
    app.request(a, title, body, yes);
}

fn images(app: &mut App, ui: &mut Ui, imgs: &[Image]) -> Option<Image> {
    if imgs.is_empty() {
        empty(ui, "İmaj yok.");
        return None;
    }
    let cols: &[Col] =
        &[("Depo", 300.0), ("Etiket", 140.0), ("Boyut", 100.0), ("Oluşturulma", 200.0), ("", 0.0)];
    let spec = TableSpec::new("images", cols, 300.0);
    let mut del = None;
    table(
        ui,
        &spec,
        &mut app.filters.sort,
        imgs.iter().collect(),
        |i, c| match c {
            0 => i.repository.clone(),
            1 => i.tag.clone(),
            2 => i.size.clone(),
            _ => i.created.clone(),
        },
        |ui, c, i| match c {
            0 => mono(ui, &i.repository),
            1 => cell(ui, &i.tag),
            2 => cell_dim(ui, &i.size),
            3 => cell_dim(ui, &i.created),
            _ => {
                if icon_button(ui, ic::TRASH, "İmajı sil", RED, true).clicked() {
                    del = Some(i.clone());
                }
            }
        },
    );
    del
}

fn logs_panel(app: &mut App, ui: &mut Ui) {
    let busy = app.jobs.busy(Job::Logs);
    if busy {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(dim("günlükler okunuyor…"));
        });
    }
    let Some((id, res)) = app.manage.logs.clone() else { return };
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(icon(ic::SCROLL, 16.0, ACCENT));
            ui.label(title(format!("Günlükler · {}", short_id(&id)), 14.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(ic::X).clicked() {
                    app.manage.logs = None;
                }
                if ui.button(format!("{} Yenile", ic::ARROWS_CLOCKWISE)).clicked() {
                    app.jobs.logs(id.clone());
                }
            });
        });
        let text = match &res {
            Ok(t) if t.trim().is_empty() => "(günlük boş)".to_string(),
            Ok(t) => t.clone(),
            Err(e) => e.clone(),
        };
        egui::ScrollArea::vertical().id_salt("logs").max_height(280.0).stick_to_bottom(true).show(ui, |ui| {
            ui.add(
                egui::Label::new(egui::RichText::new(text).monospace().size(11.5)).wrap().selectable(true),
            );
        });
    });
    ui.add_space(10.0);
}
