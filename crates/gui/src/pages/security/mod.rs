/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/mod.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Security settings window: one tab per area, each with its       */
/*            findings and raw configuration.                                 */
/*                                                                            */
/* ************************************************************************** */

//! Security settings window: one tab per area, each with its findings and raw configuration.

mod access;
mod accounts;
mod firewall;
mod ports;
mod privileges;
mod services;

use super::View;
use super::settings::{Kind, table_of};
use crate::app::App;
use crate::theme::*;
use crate::widgets::*;
use cp_core::analysis::{SecTab, Sev, Target, tab_visible};
use cp_core::model::Feature;
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

const TABS: &[(SecTab, &str, &str)] = &[
    (SecTab::Privileges, ic::LOCK_KEY, "Yetkiler (sudo)"),
    (SecTab::Access, ic::SHIELD_CHEVRON, "Erişim denetimi"),
    (SecTab::Firewall, ic::WALL, "Güvenlik duvarı"),
    (SecTab::Services, ic::GEAR_SIX, "Güvenlik servisleri"),
    (SecTab::Ports, ic::PLUGS, "Açık portlar"),
    (SecTab::Accounts, ic::USERS_THREE, "Hesaplar"),
    (SecTab::Ssh, ic::TERMINAL, "SSH"),
    (SecTab::Kernel, ic::CPU, "Çekirdek"),
    (SecTab::System, ic::DESKTOP_TOWER, "Sistem"),
];

pub fn page(app: &mut App, v: &View, ui: &mut Ui) {
    page_header(
        ui,
        ic::SLIDERS_HORIZONTAL,
        "Güvenlik Ayarları",
        "sistemin bütün güvenlik yapılandırması tek yerde",
        |_| {},
    );
    let items: Vec<(SecTab, &str, String)> = TABS
        .iter()
        .filter(|(t, _, _)| tab_visible(v.r, *t))
        .map(|(t, i, l)| (*t, *i, tab_label(v, *t, l)))
        .collect();
    if let Some((first, _, _)) = items.first().filter(|_| !tab_visible(v.r, app.sec_tab)) {
        app.sec_tab = *first;
    }
    if tabs(ui, &mut app.sec_tab, &items) {
        app.detail = None;
    }
    let tab = app.sec_tab;
    tab_findings(app, v, tab, ui);
    match app.sec_tab {
        SecTab::Privileges => privileges::tab(app, v, ui),
        SecTab::Access => access::tab(app, v, ui),
        SecTab::Firewall => firewall::tab(app, v, ui),
        SecTab::Services => services::tab(app, v, ui),
        SecTab::Ports => ports::ports(app, v, ui),
        SecTab::Accounts => accounts::tab(app, v, ui),
        SecTab::Ssh => ssh(app, v, ui),
        SecTab::Kernel => kernel(app, v, ui),
        SecTab::System => system(app, v, ui),
    }
}

/// Tab title with the number of warnings in that area.
fn tab_label(v: &View, t: SecTab, l: &str) -> String {
    let n = v.a.findings.iter().filter(|f| f.target == Target::Security(t) && f.sev <= Sev::Warn).count();
    if n > 0 { format!("{l} · {n}") } else { l.to_string() }
}

fn tab_findings(app: &mut App, v: &View, t: SecTab, ui: &mut Ui) {
    let mine = |f: &&cp_core::analysis::Finding| f.target == Target::Security(t);
    let open: Vec<_> = v.a.findings.iter().filter(|f| mine(f) && f.sev <= Sev::Info).collect();
    let reviewed: Vec<_> = v.a.reviewed.iter().filter(mine).collect();
    if !open.is_empty() || !reviewed.is_empty() {
        crate::pages::findings::list(app, ui, open.into_iter(), &reviewed);
        ui.add_space(6.0);
    }
}

fn ssh(app: &mut App, v: &View, ui: &mut Ui) {
    if v.r.lacks(Feature::Ssh) || v.r.security.ssh.is_empty() {
        return unavailable(ui, false, "SSH sunucusu yapılandırması");
    }
    section(ui, ic::TERMINAL, "SSH sunucu ayarları", "sshd -T ile etkin değerler");
    let svc = v.r.security.services.iter().find(|s| s.title == "SSH sunucusu" && s.installed);
    table_of(app, ui, Kind::Ssh, "ssh", &v.r.security.ssh, svc);
    ui.add_space(12.0);
    accounts::ssh_keys(app, v, ui);
}

fn kernel(app: &mut App, v: &View, ui: &mut Ui) {
    if v.r.lacks(Feature::Kernel) {
        return unavailable(ui, false, "Çekirdek ağ/güvenlik ayarları (sysctl)");
    }
    section(ui, ic::CPU, "Çekirdek ayarları", "sysctl değerleri ve önerilenler");
    table_of(app, ui, Kind::Kernel, "kernel", &v.r.security.kernel, None);
    if v.r.threats.tainted != 0 || !v.r.threats.ld_preload.is_empty() {
        ui.add_space(10.0);
        callout(ui, AMBER(), |ui| {
            ui.label(tr(format!("Çekirdek kirlilik (tainted) değeri: {}", v.r.threats.tainted)));
            if !v.r.threats.ld_preload.is_empty() {
                ui.label(tr(format!("/etc/ld.so.preload: {}", v.r.threats.ld_preload)));
            }
        });
    }
}

fn system(app: &mut App, v: &View, ui: &mut Ui) {
    section(ui, ic::DESKTOP_TOWER, "Platform güvenliği", "önyükleme, disk şifreleme, kilitler");
    table_of(app, ui, Kind::System, "system", &v.r.security.system, None);
    if !v.r.has(Feature::Audit) {
        return;
    }
    ui.add_space(12.0);
    let rules = &v.r.security.audit_rules;
    section(ui, ic::EYE, "Denetim (audit) kuralları", &format!("{} kural", rules.len()));
    if rules.is_empty() || rules.iter().any(|r| r.contains("No rules")) {
        return unavailable(ui, false, "Denetim kuralı listesi");
    }
    card(ui, |ui| {
        eframe::egui::ScrollArea::vertical().id_salt("audit-rules").max_height(320.0).show(ui, |ui| {
            for r in rules {
                ui.label(eframe::egui::RichText::new(tr(r)).monospace().size(12.0));
            }
        });
    });
}
