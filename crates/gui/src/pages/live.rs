/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/live.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Live network & system monitor: TCP states, traffic, CPU/RAM and */
/*            the busiest remote peers.                                       */
/*                                                                            */
/* ************************************************************************** */

//! Live network & system monitor: TCP states, traffic, CPU/RAM and the busiest remote peers.

use super::geo;
use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::text::num;
use cp_platform::live::{Iface, Remote, Sample};
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, ui: &mut Ui) {
    let (hist, remotes, ifaces) = match app.live.lock() {
        Ok(d) => (d.history.iter().cloned().collect::<Vec<_>>(), d.remotes.clone(), d.ifaces.clone()),
        Err(_) => return,
    };
    page_header(ui, ic::PULSE, "Canlı Ağ", "2 saniyede bir güncellenir · yetki gerektirmez", |_| {});
    let Some(last) = hist.last().cloned() else {
        ui.spinner();
        return;
    };
    kpis(ui, &last);
    alerts(ui, &last, &remotes);
    ui.add_space(12.0);
    charts(ui, &hist);
    ui.add_space(12.0);
    ui.columns(2, |cols| {
        section(
            &mut cols[0],
            ic::GLOBE_HEMISPHERE_WEST,
            "Uzak bağlantılar",
            &format!("{} uç nokta", remotes.len()),
        );
        peers(app, &mut cols[0], &remotes);
        section(&mut cols[1], ic::NETWORK, "Ağ arayüzleri", "");
        interfaces(&mut cols[1], &ifaces);
    });
}

fn kpis(ui: &mut Ui, s: &Sample) {
    let mem = if s.mem_total > 0 { s.mem_used as f64 / s.mem_total as f64 * 100.0 } else { 0.0 };
    let gb = |b: u64| b as f64 / 1024.0 / 1024.0 / 1024.0;
    let tiles = [
        Kpi::new(ic::PLUGS_CONNECTED, num(s.established), "kurulu bağlantı", ACCENT)
            .sub(format!("{} dinleyen", s.listen)),
        Kpi::new(
            ic::LIGHTNING,
            num(s.syn_recv),
            "yarım açık (SYN)",
            if s.syn_recv > 50 { RED } else { TEAL },
        )
        .sub(format!("{} SYN çerezi/2sn", s.syncookies_delta)),
        Kpi::new(ic::ARROW_FAT_DOWN, format!("{:.0}", s.rx_kbs), "indirme KB/s", GREEN)
            .sub(format!("yükleme {:.0} KB/s", s.tx_kbs)),
        Kpi::new(ic::CPU, format!("%{:.0}", s.cpu), "işlemci", VIOLET).sub(format!("yük {:.2}", s.load1)),
        Kpi::new(ic::MEMORY, format!("%{mem:.0}"), "bellek", PINK).sub(format!(
            "{:.1} / {:.1} GB",
            gb(s.mem_used),
            gb(s.mem_total)
        )),
    ];
    kpi_row(ui, &tiles);
}

fn alerts(ui: &mut Ui, s: &Sample, remotes: &[Remote]) {
    let flood = remotes.iter().find(|r| r.syn_recv >= 20);
    let many = remotes.iter().find(|r| r.public && r.count >= 100);
    if s.syn_recv < 50 && flood.is_none() && many.is_none() && s.listen_drops_delta == 0 {
        return;
    }
    ui.add_space(10.0);
    callout(ui, RED, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(icon(ic::SIREN, 18.0, RED));
            ui.label(title("Olası saldırı belirtisi", 14.0));
        });
        if let Some(r) = flood {
            ui.label(format!("{} adresinden {} yarım açık bağlantı (SYN seli olabilir)", r.ip, r.syn_recv));
        }
        if let Some(r) = many {
            ui.label(format!("{} adresinden {} eşzamanlı bağlantı", r.ip, r.count));
        }
        if s.listen_drops_delta > 0 {
            ui.label(format!(
                "Son 2 sn'de {} bağlantı isteği düşürüldü (kuyruk taştı)",
                s.listen_drops_delta
            ));
        }
    });
}

fn series<F: Fn(&Sample) -> f64>(h: &[Sample], f: F) -> Vec<[f64; 2]> {
    let t0 = h.first().map(|x| x.t).unwrap_or(0.0);
    h.iter().map(|x| [x.t - t0, f(x)]).collect()
}

fn charts(ui: &mut Ui, h: &[Sample]) {
    ui.columns(3, |c| {
        card(&mut c[0], |ui| {
            ui.label(title("Bağlantılar", 13.5));
            let s = vec![
                ("kurulu", ACCENT, series(h, |x| x.established as f64)),
                ("SYN", RED, series(h, |x| x.syn_recv as f64)),
                ("TIME_WAIT", DIM, series(h, |x| x.time_wait as f64)),
            ];
            line_chart(ui, "live-conn", "", s, 190.0);
        });
        card(&mut c[1], |ui| {
            ui.label(title("Trafik (KB/s)", 13.5));
            let s = vec![
                ("indirme", GREEN, series(h, |x| x.rx_kbs)),
                ("yükleme", AMBER, series(h, |x| x.tx_kbs)),
            ];
            line_chart(ui, "live-traffic", "", s, 190.0);
        });
        card(&mut c[2], |ui| {
            ui.label(title("İşlemci & bellek (%)", 13.5));
            let mem = |x: &Sample| {
                if x.mem_total > 0 { x.mem_used as f64 / x.mem_total as f64 * 100.0 } else { 0.0 }
            };
            let s = vec![("CPU", VIOLET, series(h, |x| x.cpu as f64)), ("RAM", PINK, series(h, mem))];
            line_chart(ui, "live-cpu", "%", s, 190.0);
        });
    });
}

fn peers(app: &mut App, ui: &mut Ui, remotes: &[Remote]) {
    if remotes.is_empty() {
        return empty(ui, "Uzak bağlantı yok.");
    }
    app.locate(remotes.iter().filter(|r| r.public).map(|r| r.ip.as_str()));
    let cols: &[Col] = &[
        ("Adres", 170.0),
        ("Konum", 220.0),
        ("Bağlantı", 76.0),
        ("SYN", 50.0),
        ("Uzak port", 100.0),
        ("Yerel port", 0.0),
    ];
    let spec = TableSpec::new("live-peers", cols, 380.0);
    let (geos, mut map) = (&app.geo, None);
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        remotes.iter().collect(),
        |r, c| match c {
            0 => r.ip.clone(),
            1 => geos.get(&r.ip).map(|g| g.place()).unwrap_or_default(),
            2 => format!("{:08}", r.count),
            3 => format!("{:08}", r.syn_recv),
            4 => ports(&r.ports),
            _ => ports(&r.local_ports),
        },
        |ui, c, r| match c {
            1 => map = map.take().or(geo::cell(ui, geos, &r.ip)),
            _ => draw_peer(ui, c, r),
        },
    );
    if let Some(g) = map {
        return geo::show_map(app, g);
    }
    if let Some(r) = clicked {
        app.open(peer_detail(r));
    }
}

fn ports(v: &[u16]) -> String {
    v.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ")
}

fn draw_peer(ui: &mut Ui, c: usize, r: &Remote) {
    match c {
        0 => {
            let (glyph, col) = if r.public { (ic::GLOBE, ACCENT) } else { (ic::HOUSE_LINE, DIM) };
            ui.label(icon(glyph, 14.0, col));
            mono(ui, &r.ip);
        }
        2 => cell(ui, &num(r.count)),
        3 => cell(ui, &num(r.syn_recv)),
        4 => cell_dim(ui, &ports(&r.ports)),
        _ => cell_dim(ui, &ports(&r.local_ports)),
    }
}

fn peer_detail(r: &Remote) -> Detail {
    Detail::new(&r.ip, ic::GLOBE, ACCENT)
        .field("Bağlantı", num(r.count))
        .field("Yarım açık", num(r.syn_recv))
        .field("Genel internet", if r.public { "evet" } else { "hayır (yerel ağ)" })
        .field("Uzak portlar", ports(&r.ports))
        .field("Yerel portlar", ports(&r.local_ports))
}

fn interfaces(ui: &mut Ui, ifaces: &[Iface]) {
    if ifaces.is_empty() {
        return empty(ui, "Fiziksel ağ arayüzü bulunamadı.");
    }
    card(ui, |ui| {
        let top = ifaces.iter().map(|i| i.rx_kbs.max(i.tx_kbs)).fold(1.0, f64::max);
        for i in ifaces {
            ui.label(title(&i.name, 13.0));
            meter(ui, "indirme", &format!("{:.1} KB/s", i.rx_kbs), (i.rx_kbs / top) as f32, GREEN);
            meter(ui, "yükleme", &format!("{:.1} KB/s", i.tx_kbs), (i.tx_kbs / top) as f32, AMBER);
            ui.add_space(8.0);
        }
    });
}
