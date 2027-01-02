/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/ports.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Listening-ports tab: exposure per port and one-click close /    */
/*            open / stop-service / kill.                                     */
/*                                                                            */
/* ************************************************************************** */

//! Listening-ports tab: exposure per port and one-click close / open / stop-service / kill.

use crate::app::{App, Detail};
use crate::pages::View;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, Priv, Proto, UnitOp};
use cp_core::analysis::Exposure;
use cp_core::model::{Port, Scope};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

pub fn ports(app: &mut App, v: &View, ui: &mut Ui) {
    let ex = &v.a.exposure;
    let open = ex.iter().filter(|e| e.port.public && e.allowed).count();
    section(
        ui,
        ic::PLUGS,
        "Dinleyen portlar",
        &format!("{} port · {open} tanesi dışarıdan erişilebilir", ex.len()),
    );
    if ex.is_empty() {
        return empty(ui, "Dinleyen port yok.");
    }
    let cols: &[Col] = &[
        ("Erişim", 120.0),
        ("Port", 90.0),
        ("Adres", 150.0),
        ("Program", 140.0),
        ("İşlemler", 250.0),
        ("Güvenlik duvarı", 0.0),
    ];
    let spec = TableSpec { row_h: 32.0, ..TableSpec::new("ports", cols, 520.0).admin_col(4) };
    let mut req: Option<(PortOp, Exposure)> = None;
    let clicked = table(ui, &spec, &mut app.filters.sort, ex.iter().collect(), key_port, |ui, c, e| {
        if let Some(op) = draw_port(ui, c, e) {
            req = Some((op, e.clone()));
        }
    });
    if let Some((op, e)) = req {
        return port_action(app, op, &e);
    }
    if let Some(e) = clicked {
        app.open(detail(e));
    }
}

fn key_port(e: &Exposure, c: usize) -> String {
    match c {
        0 => format!("{}{}", e.port.public, e.allowed),
        1 => format!("{:05}", e.port.port),
        2 => e.port.addr.clone(),
        3 => e.port.process.clone(),
        4 => String::new(),
        _ => e.via.clone(),
    }
}

fn draw_port(ui: &mut Ui, c: usize, e: &Exposure) -> Option<PortOp> {
    match c {
        0 => {
            let (l, col) = exposure_label(e);
            chip(ui, l, col);
        }
        1 => {
            ui.label(strong(format!("{}/{}", e.port.port, e.port.proto), 13.0));
        }
        2 => mono(ui, &e.port.addr),
        3 => cell(ui, &e.port.process),
        4 => return port_ops(ui, e),
        _ => cell_dim(ui, &e.via),
    }
    None
}

fn detail(e: &Exposure) -> Detail {
    let (l, col) = exposure_label(e);
    Detail::new(format!("Port {}/{}", e.port.port, e.port.proto), ic::PLUGS, col)
        .field("Durum", l)
        .field("Adres", &e.port.addr)
        .field("Program", &e.port.process)
        .field("PID", &e.port.pid)
        .field("Güvenlik duvarı", &e.via)
}

fn exposure_label(e: &Exposure) -> (&'static str, egui::Color32) {
    match (e.port.public, e.allowed) {
        (true, true) => ("DIŞARI AÇIK", RED()),
        (true, false) => ("ENGELLİ", GREEN()),
        _ => ("YEREL", FAINT()),
    }
}

#[derive(Clone, Copy)]
enum PortOp {
    Close,
    Open,
    StopService,
    Kill,
}

fn port_ops(ui: &mut Ui, e: &Exposure) -> Option<PortOp> {
    let mut op = None;
    let docker = e.port.process.starts_with("docker");
    let has_pid = e.port.pid.parse::<u32>().is_ok();
    ui.horizontal(|ui| {
        if e.port.public && e.allowed {
            let tip = if docker {
                "Docker portları güvenlik duvarını atlar — Docker sayfasından konteyneri durdurun"
            } else {
                "Güvenlik duvarında bu portu kapat"
            };
            let b = egui::Button::new(
                egui::RichText::new(tr(format!("{} Kapat", ic::SHIELD_SLASH))).color(STRONG()),
            )
            .fill(RED().gamma_multiply(0.5));
            if ui.add_enabled(!docker, b).on_hover_text(tr(tip)).on_disabled_hover_text(tr(tip)).clicked() {
                op = Some(PortOp::Close);
            }
        } else if e.port.public
            && ui
                .button(tr(format!("{} Aç", ic::SHIELD_CHECK)))
                .on_hover_text(tr("Güvenlik duvarında bu porta izin ver"))
                .clicked()
        {
            op = Some(PortOp::Open);
        }
        if cfg!(target_os = "linux")
            && icon_button(
                ui,
                ic::POWER,
                "Portu açan servisi kapat (durdur + açılışta başlatma)",
                AMBER(),
                has_pid,
            )
            .clicked()
        {
            op = Some(PortOp::StopService);
        }
        if icon_button(ui, ic::X_CIRCLE, "Programı sonlandır", RED(), has_pid).clicked() {
            op = Some(PortOp::Kill);
        }
    });
    op
}

/// systemd service owning a process, from its cgroup path (Linux).
fn unit_of(pid: &str) -> Option<String> {
    let cg = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    cg.lines()
        .flat_map(|l| l.rsplit('/'))
        .find(|s| s.ends_with(".service") || s.ends_with(".socket"))
        .map(String::from)
}

fn port_action(app: &mut App, op: PortOp, e: &Exposure) {
    let p = &e.port;
    let proto = if p.proto.starts_with("udp") { Proto::Udp } else { Proto::Tcp };
    let spec = format!("{}/{}", p.port, proto.keyword());
    let (a, title, body, yes) = match op {
        PortOp::Close | PortOp::Open => firewall_change(matches!(op, PortOp::Close), p, proto, &spec),
        PortOp::StopService => match unit_of(&p.pid) {
            Some(u) => (
                Action::Unit { scope: Scope::System, op: UnitOp::DisableNow, name: u.clone() },
                format!("Servisi kapat — {u}"),
                format!("{spec} portunu {u} açıyor. Servis durdurulacak ve açılışta başlamayacak."),
                "Kapat",
            ),
            None => {
                return app.toasts.push(
                    false,
                    format!("{} bir sistem servisine ait değil; programı sonlandırabilirsiniz", p.process),
                );
            }
        },
        PortOp::Kill => {
            let pid = p.pid.parse().unwrap_or(0);
            let a = Action::Kill { pid, comm: p.process.clone() };
            (
                a,
                format!("Sonlandır — {}", p.process),
                format!("{} (PID {pid}) sonlandırılacak; servisse yeniden başlayabilir.", p.process),
                "Sonlandır",
            )
        }
    };
    app.request(a, title, body, yes);
}

/// Close or open the port in the firewall: (action, title, body, button).
fn firewall_change(
    close: bool,
    p: &Port,
    proto: Proto,
    spec: &str,
) -> (Action, String, String, &'static str) {
    let body = if close {
        format!(
            "{spec} ({}) güvenlik duvarında dışarıya kapatılacak (kalıcı). \
             Program çalışmaya devam eder; yalnızca ağdan erişilemez.",
            p.process
        )
    } else {
        format!("{spec} varsayılan bölgede dışarıya açılacak.")
    };
    let label = format!("{spec} {}", if close { "kapatıldı" } else { "açıldı" });
    let a = Action::admin(Priv::Port { close, port: p.port, proto }, label);
    (
        a,
        format!("Port {spec} — {}", if close { "kapat" } else { "aç" }),
        body,
        if close { "Kapat" } else { "Aç" },
    )
}
