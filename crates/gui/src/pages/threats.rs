/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/threats.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Attack analysis: verdict cards, brute-force sources, TCP        */
/*            counters, processes, kernel and MAC events.                     */
/*                                                                            */
/* ************************************************************************** */

//! Attack analysis: verdict cards, brute-force sources, TCP counters, processes, kernel and MAC events.

use super::{View, controls, geo, topic_icon};
use crate::app::exec::ADMIN;
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::Sev;
use cp_core::model::{BruteGroup, Feature, KernelEvent};
use cp_core::text::{num, rel};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let bad = v.a.verdicts.iter().filter(|x| x.sev <= Sev::Warn).count();
    let sub = if bad == 0 {
        "Saldırı belirtisi yok".to_string()
    } else {
        format!("{bad} gösterge dikkat istiyor")
    };
    page_header(ui, ic::SIREN, "Tehdit Analizi", &sub, |_| {});
    verdicts(app, v, ui);
    ui.add_space(14.0);
    section(ui, ic::KEY, "Kaba kuvvet kaynakları", "başarısız girişler kaynağa göre gruplanmış");
    brute(app, v, ui);
    ui.add_space(12.0);
    section(ui, ic::BUG, "Şüpheli süreçler", "silinmiş dosyadan / geçici klasörden çalışan programlar");
    suspicious(app, v, ui);
    if v.r.has(Feature::Kernel) {
        kernel_sections(app, v, ui);
    }
}

/// Counters, kernel log and denials: Linux only.
fn kernel_sections(app: &mut App, v: &View, ui: &mut Ui) {
    ui.add_space(12.0);
    section(ui, ic::CHART_LINE_UP, "Ağ sayaçları", "açılıştan beri çekirdek TCP/IP istatistikleri");
    counters(v, ui);
    ui.add_space(12.0);
    section(ui, ic::CPU, "Çekirdek olayları", &format!("{} kayıt", v.r.threats.kernel_events.len()));
    kernel(app, v, ui);
    ui.add_space(12.0);
    section(
        ui,
        ic::HAND_PALM,
        "Erişim engellemeleri",
        &format!("{} engelleme (AppArmor/SELinux)", num(v.r.threats.denials_total)),
    );
    denials(app, v, ui);
}

fn verdicts(app: &mut App, v: &View, ui: &mut Ui) {
    let w = kpi_width(ui, 3);
    for row in v.a.verdicts.chunks(3) {
        ui.horizontal(|ui| {
            for x in row {
                let c = sev_color(x.sev);
                callout(ui, c, |ui| {
                    ui.set_width(w - 34.0);
                    ui.set_min_height(92.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(tr(topic_icon(x.topic))).family(fill()).size(20.0).color(c),
                        );
                        ui.label(title(x.title, 14.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            sev_chip(ui, x.sev)
                        });
                    });
                    ui.label(egui::RichText::new(tr(&x.headline)).family(semibold()).color(c));
                    ui.add(egui::Label::new(dim(&x.detail).size(12.0)).wrap());
                    if controls::has_control(x.topic) {
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| controls::control(app, v, ui, x.topic));
                    }
                });
            }
        });
        ui.add_space(4.0);
    }
}

fn brute(app: &mut App, v: &View, ui: &mut Ui) {
    let t = &v.r.threats;
    if t.brute.is_empty() {
        return empty(ui, "Başarısız giriş kaynağı yok.");
    }
    app.locate(t.brute.iter().filter(|b| b.remote).map(|b| b.source.as_str()));
    let cols: &[Col] = &[
        ("Kaynak", 170.0),
        ("Konum", 230.0),
        ("Servis", 120.0),
        ("Deneme", 80.0),
        ("Kullanıcılar", 220.0),
        ("İlk", 130.0),
        ("Son", 0.0),
    ];
    let spec = TableSpec::new("brute", cols, 260.0);
    let mut map = None;
    let geos = &app.geo;
    let clicked =
        table(ui, &spec, &mut app.filters.sort, t.brute.iter().collect(), key_brute, |ui, c, b| match c {
            1 if b.remote => map = map.take().or(geo::cell(ui, geos, &b.source)),
            1 => cell_dim(ui, "yerel"),
            0 => draw_brute(ui, 0, b),
            _ => draw_brute(ui, c - 1, b),
        });
    if let Some(g) = map {
        return geo::show_map(app, g);
    }
    if let Some(b) = clicked {
        let d = Detail::new(format!("Kaynak: {}", b.source), ic::KEY, AMBER())
            .field("Servis", &b.service)
            .field("Deneme", num(b.count))
            .field("Uzak", if b.remote { "evet" } else { "hayır (yerel)" })
            .field("İlk", &b.first)
            .field("Son", &b.last)
            .body(b.users.join("\n"));
        app.open(d);
    }
}

fn suspicious(app: &mut App, v: &View, ui: &mut Ui) {
    let s = &v.r.threats.suspicious;
    if s.is_empty() {
        return empty(ui, "Şüpheli süreç bulunmadı.");
    }
    for p in s {
        callout(ui, RED(), |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(icon(ic::BUG, 16.0, RED()));
                ui.label(title(format!("PID {} · {}", p.pid, p.user), 13.0));
                ui.label(dim(&p.reason));
            });
            mono(ui, &p.exe);
        });
        let comm: String =
            p.exe.rsplit('/').next().unwrap_or("").split(' ').next().unwrap_or("").chars().take(15).collect();
        if ADMIN
            && ui
                .small_button(egui::RichText::new(tr(format!("{} Sonlandır", ic::X_CIRCLE))).color(RED()))
                .clicked()
        {
            let a = cp_core::action::Action::Kill { pid: p.pid, comm: comm.clone() };
            let body =
                format!("{} (PID {}) sonlandırılacak. Önce TERM, 3 sn sonra KILL gönderilir.", p.exe, p.pid);
            app.request(a, format!("Sonlandır — PID {}", p.pid), body, "Sonlandır");
        }
        if ui.small_button(tr(format!("{} Ayrıntı", ic::INFO))).clicked() {
            app.open(
                Detail::new(&p.exe, ic::BUG, RED())
                    .field("PID", p.pid.to_string())
                    .field("Kullanıcı", &p.user)
                    .field("Neden", &p.reason)
                    .body(&p.cmdline),
            );
        }
    }
}

fn counters(v: &View, ui: &mut Ui) {
    let c = &v.r.threats.counters;
    if c.is_empty() {
        return unavailable(ui, false, "Çekirdek TCP sayaçları");
    }
    card(ui, |ui| {
        egui::Grid::new("counters").num_columns(4).spacing([24.0, 8.0]).striped(true).show(ui, |ui| {
            for (i, x) in c.iter().enumerate() {
                ui.label(dim(&x.title).size(12.5));
                let col = if x.value > 0 && x.key.contains("Syncookies") { AMBER() } else { STRONG() };
                ui.label(strong(num(x.value as usize), 13.0).color(col));
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    });
}

fn kernel(app: &mut App, v: &View, ui: &mut Ui) {
    let ev = &v.r.threats.kernel_events;
    if ev.is_empty() {
        return empty(ui, "Dikkat çeken çekirdek olayı yok.");
    }
    let sources = super::fwdetail::sources(ev);
    app.locate(sources.iter().map(String::as_str));
    let cols: &[Col] = &[("Zaman", 140.0), ("Tür", 170.0), ("Anlamı", 380.0), ("Mesaj", 0.0)];
    let spec = TableSpec::new("kernel-events", cols, 300.0);
    let key = |e: &KernelEvent, c: usize| match c {
        0 => e.time.clone(),
        1 => e.kind.clone(),
        2 => super::fwdetail::summary(e).unwrap_or_default(),
        _ => e.message.clone(),
    };
    let clicked =
        table(ui, &spec, &mut app.filters.sort, ev.iter().rev().collect(), key, |ui, c, e| match c {
            0 => cell_dim(ui, &rel(&e.time)),
            1 => {
                let red = e.kind == "SYN seli" || e.kind == "İmzasız modül";
                chip(ui, &e.kind, if red { RED() } else { AMBER() });
            }
            2 => cell(ui, &super::fwdetail::summary(e).unwrap_or_default()),
            _ => mono(ui, &e.message),
        });
    if let Some(e) = clicked {
        let d = super::fwdetail::detail(e, ev, &app.geo);
        app.open(d);
    }
}

fn denials(app: &mut App, v: &View, ui: &mut Ui) {
    let d = &v.r.threats.denials;
    if d.is_empty() {
        return empty(ui, "Engelleme kaydı yok.");
    }
    let cols: &[Col] = &[
        ("Son", 130.0),
        ("Profil", 220.0),
        ("İşlem", 110.0),
        ("Program", 140.0),
        ("Adet", 70.0),
        ("Hedef", 0.0),
    ];
    let spec = TableSpec::new("denials", cols, 300.0);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        d.iter().collect(),
        |x, c| match c {
            0 => x.time.clone(),
            1 => x.profile.clone(),
            2 => x.operation.clone(),
            3 => x.comm.clone(),
            4 => format!("{:08}", x.count),
            _ => x.name.clone(),
        },
        |ui, c, x| match c {
            0 => cell_dim(ui, &rel(&x.time)),
            1 => mono(ui, &x.profile),
            2 => cell(ui, &x.operation),
            3 => cell(ui, &x.comm),
            4 => cell(ui, &num(x.count)),
            _ => mono(ui, &x.name),
        },
    );
    if let Some(x) = clicked {
        let det = Detail::new(&x.profile, ic::HAND_PALM, AMBER())
            .field("İşlem", &x.operation)
            .field("Program", &x.comm)
            .field("Adet", num(x.count))
            .field("Son", &x.time)
            .body(&x.name);
        app.open(det);
    }
}

fn key_brute(b: &BruteGroup, c: usize) -> String {
    match c {
        0 => b.source.clone(),
        1 => String::new(),
        2 => b.service.clone(),
        3 => format!("{:08}", b.count),
        4 => b.users.join(","),
        5 => b.first.clone(),
        _ => b.last.clone(),
    }
}

fn draw_brute(ui: &mut Ui, c: usize, b: &BruteGroup) {
    match c {
        0 => {
            ui.label(icon(
                if b.remote { ic::GLOBE } else { ic::HOUSE },
                14.0,
                if b.remote { RED() } else { DIM() },
            ));
            mono(ui, &b.source);
        }
        1 => cell(ui, &b.service),
        2 => {
            ui.label(strong(num(b.count), 13.0).color(if b.count >= 10 { RED() } else { AMBER() }));
        }
        3 => cell_dim(ui, &b.users.join(", ")),
        4 => cell_dim(ui, &rel(&b.first)),
        _ => cell_dim(ui, &rel(&b.last)),
    }
}
