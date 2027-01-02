/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/sessions.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Who is logged in, login history and failed authentication       */
/*            attempts.                                                       */
/*                                                                            */
/* ************************************************************************** */

//! Who is logged in, login history and failed authentication attempts.

use super::{View, account_note, count_line, geo};
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::{AuthFail, Feature, Login, Platform, Session};
use cp_core::text::rel;
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    let act = &v.r.activity;
    let sub = format!(
        "{} etkin oturum · {} giriş · {} başarısız deneme",
        act.sessions.len(),
        act.logins.len(),
        act.auth_failures.len()
    );
    page_header(ui, ic::USERS, "Oturumlar & Girişler", &sub, |_| {});
    section(ui, ic::USER_FOCUS, "Şu an açık oturumlar", "");
    sessions(app, &act.sessions, ui);
    ui.add_space(12.0);
    section(ui, ic::SIGN_IN, "Giriş geçmişi", "");
    if v.r.lacks(Feature::Logins) {
        unavailable(ui, v.r.denied(Feature::Logins), "Giriş geçmişi");
    } else {
        logins(app, v.r.meta.platform, &act.logins, ui);
    }
    ui.add_space(12.0);
    section(
        ui,
        ic::USER_CIRCLE_MINUS,
        "Başarısız kimlik doğrulama",
        "yanlış şifre, geçersiz kullanıcı, reddedilen anahtar",
    );
    if v.r.denied(Feature::AuthFailures) {
        return unavailable(ui, true, "Başarısız girişler");
    }
    failures(app, &act.auth_failures, ui);
}

fn sessions(app: &mut App, s: &[Session], ui: &mut Ui) {
    if s.is_empty() {
        return empty(ui, "Açık oturum bilgisi yok.");
    }
    let w = kpi_width(ui, 4);
    for row in s.chunks(4) {
        ui.horizontal(|ui| {
            for x in row {
                let c = if x.remote { AMBER() } else { GREEN() };
                let r = card_frame().show(ui, |ui| {
                    ui.set_width(w - 34.0);
                    ui.set_height(64.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(tr(if x.remote { ic::GLOBE } else { ic::MONITOR }))
                                .family(fill())
                                .size(22.0)
                                .color(c),
                        );
                        ui.vertical(|ui| {
                            ui.label(title(&x.user, 14.0));
                            let place = if x.remote {
                                format!("uzak · {}", x.remote_host)
                            } else {
                                format!("{} {}", x.kind, x.seat)
                            };
                            ui.label(dim(place).size(12.0));
                            ui.label(faint(format!("{} · {}", x.state, rel(&x.since))));
                        });
                    });
                });
                if r.response.interact(egui::Sense::click()).clicked() {
                    app.open(session_detail(x));
                }
            }
        });
    }
}

fn session_detail(x: &Session) -> Detail {
    Detail::new(
        format!("Oturum {} · {}", x.id, x.user),
        ic::USER_FOCUS,
        if x.remote { AMBER() } else { GREEN() },
    )
    .field("Kullanıcı", format!("{} (uid {})", x.user, x.uid))
    .field("Tür", &x.kind)
    .field("Sınıf", &x.class)
    .field("Koltuk", &x.seat)
    .field("Terminal", &x.tty)
    .field("Uzak", if x.remote { format!("evet · {}", x.remote_host) } else { "hayır".into() })
    .field("Durum", &x.state)
    .field("Başlangıç", &x.since)
}

fn logins(app: &mut App, platform: Platform, l: &[Login], ui: &mut Ui) {
    if l.is_empty() {
        return empty(ui, "Bu aralıkta giriş yok.");
    }
    let cols: &[Col] =
        &[("Başlangıç", 140.0), ("Kullanıcı", 260.0), ("Terminal", 90.0), ("Kaynak", 300.0), ("Bitiş", 0.0)];
    let spec = TableSpec::new("logins", cols, 300.0);
    app.locate(l.iter().map(|x| x.host.as_str()));
    let (geos, mut map) = (&app.geo, None);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        l.iter().collect(),
        |x, c| match c {
            0 => x.start.clone(),
            1 => x.user.clone(),
            2 => x.tty.clone(),
            3 => x.host.clone(),
            _ => x.end.clone(),
        },
        |ui, c, x| match c {
            0 => cell_dim(ui, &rel(&x.start)),
            1 => {
                if x.reboot {
                    ui.label(icon(ic::POWER, 13.0, VIOLET()));
                }
                cell(ui, &x.user);
                account_note(ui, platform, &x.user, &x.sid);
            }
            2 => cell_dim(ui, &x.tty),
            3 => {
                mono(ui, if x.host.is_empty() { "yerel" } else { &x.host });
                if !x.host.is_empty() {
                    map = map.take().or(geo::cell(ui, geos, &x.host));
                }
            }
            _ => cell_dim(ui, &x.end),
        },
    );
    if let Some(g) = map {
        return geo::show_map(app, g);
    }
    if let Some(x) = clicked {
        app.open(login_detail(x));
    }
}

fn login_detail(x: &Login) -> Detail {
    Detail::new(format!("{} girişi", x.user), ic::SIGN_IN, ACCENT())
        .field("Kullanıcı", &x.user)
        .field("Terminal", &x.tty)
        .field("Kaynak", &x.host)
        .field("Başlangıç", &x.start)
        .field("Bitiş", &x.end)
        .field("Tür", if x.reboot { "yeniden başlatma" } else { "oturum" })
}

fn failures(app: &mut App, f: &[AuthFail], ui: &mut Ui) {
    if f.is_empty() {
        return empty(ui, "Başarısız giriş denemesi yok.");
    }
    search(ui, app.filters.text("fail"), "kullanıcı, servis, adres ara…");
    let q = app.filters.get("fail");
    let rows: Vec<&AuthFail> =
        f.iter().rev().filter(|x| matches(&q, &[&x.user, &x.service, &x.rhost, &x.message])).collect();
    count_line(ui, rows.len(), f.len());
    let cols: &[Col] =
        &[("Zaman", 130.0), ("Servis", 120.0), ("Kullanıcı", 120.0), ("Kaynak", 360.0), ("Mesaj", 0.0)];
    let spec = TableSpec::new("failures", cols, 340.0);
    app.locate(rows.iter().map(|x| x.rhost.as_str()));
    let (geos, mut map) = (&app.geo, None);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows,
        |x, c| match c {
            0 => format!("{:012}", x.epoch),
            1 => x.service.clone(),
            2 => x.user.clone(),
            3 => x.rhost.clone(),
            _ => x.message.clone(),
        },
        |ui, c, x| match c {
            0 => cell_dim(ui, &rel(&x.time)),
            1 => cell(ui, &x.service),
            2 => cell(ui, &x.user),
            3 => {
                mono(ui, if x.rhost.is_empty() { &x.tty } else { &x.rhost });
                if !x.rhost.is_empty() {
                    map = map.take().or(geo::cell(ui, geos, &x.rhost));
                }
            }
            _ => mono(ui, &x.message),
        },
    );
    if let Some(g) = map {
        return geo::show_map(app, g);
    }
    if let Some(x) = clicked {
        let d = Detail::new(format!("{} · başarısız giriş", x.service), ic::USER_CIRCLE_MINUS, AMBER())
            .field("Zaman", &x.time)
            .field("Kullanıcı", &x.user)
            .field("Kaynak", &x.rhost)
            .field("Terminal", &x.tty)
            .body(&x.message);
        app.open(d);
    }
}
