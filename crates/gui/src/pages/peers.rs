/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/peers.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Remote peers of the live page: address, location and the        */
/*            program (down to its folder).                                   */
/*                                                                            */
/* ************************************************************************** */

//! Remote peers of the live page: address, location and the program (down to its folder).

use super::geo;
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::text::num;
use cp_platform::live::{PeerProc, Remote};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;
use std::path::Path;

pub fn peers(app: &mut App, ui: &mut Ui, remotes: &[Remote]) {
    if remotes.is_empty() {
        return empty(ui, "Uzak bağlantı yok.");
    }
    app.locate(remotes.iter().filter(|r| r.public).map(|r| r.ip.as_str()));
    let cols: &[Col] = &[
        ("Adres", 150.0),
        ("Konum", 200.0),
        ("Program", 220.0),
        ("Bağlantı", 70.0),
        ("SYN", 44.0),
        ("Uzak port", 90.0),
        ("Yerel port", 0.0),
    ];
    let spec = TableSpec::new("live-peers", cols, 380.0);
    let (geos, mut map) = (&app.geo, None);
    let clicked =
        table(ui, &spec, &mut app.filters.sort, remotes.iter().collect(), key, |ui, c, r| match c {
            1 => map = map.take().or(geo::cell(ui, geos, &r.ip)),
            2 => program_cell(ui, r),
            _ => draw_peer(ui, c, r),
        });
    if let Some(g) = map {
        return geo::show_map(app, g);
    }
    if let Some(r) = clicked {
        app.open(peer_detail(r));
    }
}

fn key(r: &Remote, c: usize) -> String {
    match c {
        0 => r.ip.clone(),
        1 => String::new(),
        2 => r.procs.first().map(label).unwrap_or_default(),
        3 => format!("{:08}", r.count),
        4 => format!("{:08}", r.syn_recv),
        5 => ports(&r.ports),
        _ => ports(&r.local_ports),
    }
}

fn ports(v: &[u16]) -> String {
    v.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ")
}

/// Program name, or whose process it is when it cannot be seen.
fn label(p: &PeerProc) -> String {
    match (p.name.is_empty(), p.user.is_empty()) {
        (false, _) => p.name.clone(),
        (true, false) => format!("{} süreci", p.user),
        (true, true) => "bilinmiyor".into(),
    }
}

fn folder(p: &PeerProc) -> Option<&str> {
    Path::new(&p.exe).parent().and_then(|d| d.to_str()).filter(|d| !d.is_empty())
}

fn describe(p: &PeerProc) -> String {
    let pid = p.pid.map(|x| format!(" · PID {x}")).unwrap_or_default();
    let who = if p.user.is_empty() { String::new() } else { format!(" · {}", p.user) };
    let path = if p.exe.is_empty() {
        if p.pid.is_none() {
            crate::i18n::t("\nbaşka bir kullanıcının süreci: yol için yönetici yetkisi gerekir")
        } else {
            String::new()
        }
    } else {
        format!("\n{}", p.exe)
    };
    format!("{}{pid}{who}{path}", crate::i18n::t(&label(p)))
}

fn program_cell(ui: &mut Ui, r: &Remote) {
    let Some(first) = r.procs.first() else {
        return cell_dim(ui, "—");
    };
    let mut programs: Vec<String> = r.procs.iter().map(label).collect();
    programs.sort();
    programs.dedup();
    let more = if programs.len() > 1 { format!("  +{}", programs.len() - 1) } else { String::new() };
    let all: Vec<String> = r.procs.iter().map(describe).collect();
    if let Some(dir) = folder(first)
        && icon_button(ui, ic::FOLDER_OPEN, &format!("Klasörü aç: {dir}"), ACCENT(), true).clicked()
    {
        open_folder(ui, dir);
    }
    let color = if first.pid.is_some() { TEXT() } else { DIM() };
    let text = egui::RichText::new(tr(format!("{}{more}", label(first)))).size(12.5).color(color);
    ui.add(egui::Label::new(tr(text)).truncate()).on_hover_text(tr(all.join("\n\n")));
}

fn open_folder(ui: &mut Ui, dir: &str) {
    if let Err(e) = cp_platform::exec::open_folder(dir) {
        ui.ctx().debug_text(e);
    }
}

fn draw_peer(ui: &mut Ui, c: usize, r: &Remote) {
    match c {
        0 => {
            let (glyph, col) = if r.public { (ic::GLOBE, ACCENT()) } else { (ic::HOUSE_LINE, DIM()) };
            ui.label(icon(glyph, 14.0, col));
            mono(ui, &r.ip);
        }
        3 => cell(ui, &num(r.count)),
        4 => cell(ui, &num(r.syn_recv)),
        5 => cell_dim(ui, &ports(&r.ports)),
        _ => cell_dim(ui, &ports(&r.local_ports)),
    }
}

fn peer_detail(r: &Remote) -> Detail {
    let mut d = Detail::new(&r.ip, ic::GLOBE, ACCENT())
        .field("Bağlantı", num(r.count))
        .field("Yarım açık", num(r.syn_recv))
        .field("Genel internet", if r.public { "evet" } else { "hayır (yerel ağ)" })
        .field("Uzak portlar", ports(&r.ports))
        .field("Yerel portlar", ports(&r.local_ports));
    for (i, p) in r.procs.iter().enumerate() {
        let n = if r.procs.len() > 1 { format!(" {}", i + 1) } else { String::new() };
        d = d.field(&format!("Program{n}"), label(p));
        if let Some(pid) = p.pid {
            d = d.field(&format!("PID{n}"), pid.to_string());
        }
        d = d.field(&format!("Kullanıcı{n}"), &p.user);
        d = d.field(
            &format!("Dosya{n}"),
            if p.exe.is_empty() { "görülemiyor (yetki gerekli)" } else { &p.exe },
        );
        if let Some(dir) = folder(p) {
            d = d.field(&format!("Klasör{n}"), dir);
        }
    }
    d
}
