/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/controls.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: One-click controls per protection topic (switches, install      */
/*            buttons, quick fixes) shared by the                             */
/*                                                                            */
/* ************************************************************************** */

//! One-click controls per protection topic (switches, install buttons, quick fixes) shared by the
//! threat cards and the overview's protection layers.

use super::{View, install};
use crate::app::App;
use crate::app::exec::ADMIN;
use crate::widgets::*;
use cp_core::action::choices::{LOCKOUT, LOCKOUT_MINUTES};
use cp_core::action::{Action, Priv, Proto, UnitOp};
use cp_core::analysis::{SecTab, Topic};
use cp_core::model::{Platform, Scope, Service};
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

/// Whether the topic has an inline control (so callers can reserve space).
pub fn has_control(t: Topic) -> bool {
    ADMIN && !matches!(t, Topic::SecureBoot | Topic::Disk | Topic::Kernel | Topic::Denial | Topic::Process)
}

/// Draw the control of a topic, right-aligned content expected from the caller's layout.
pub fn control(app: &mut App, v: &View, ui: &mut Ui, t: Topic) {
    if !has_control(t) {
        return;
    }
    match t {
        Topic::Firewall => firewall(app, v, ui),
        Topic::AccessControl => service(app, v, ui, &["apparmor.service"], "apparmor"),
        Topic::Audit => service(app, v, ui, &["auditd.service"], "auditd"),
        Topic::Integrity => install_if_missing(app, v, ui),
        Topic::Lockout => lockout(app, v, ui),
        Topic::Brute if v.r.meta.platform == Platform::Windows => lockout(app, v, ui),
        Topic::Fail2ban | Topic::Brute => service(app, v, ui, &["fail2ban.service"], "fail2ban"),
        Topic::Syn | Topic::Ddos => sysctl(app, v, ui, "net.ipv4.tcp_syncookies", "SYN cookies"),
        Topic::Ssh => ssh(app, v, ui),
        Topic::Scan => log_denied(app, v, ui),
        Topic::Sniff => promisc(app, v, ui),
        Topic::Sudo => go(app, ui, "Kuralları düzenle", SecTab::Privileges),
        Topic::Remote => go(app, ui, "Servisleri yönet", SecTab::Services),
        _ => {}
    }
}

fn go(app: &mut App, ui: &mut Ui, text: &str, tab: SecTab) {
    if ui.small_button(tr(format!("{} {text}", ic::ARROW_RIGHT))).clicked() {
        app.go(crate::app::Page::Security, Some(tab));
    }
}

fn find<'a>(v: &'a View, units: &[&str]) -> Option<&'a Service> {
    let all = &v.r.security.services;
    units.iter().find_map(|u| all.iter().find(|s| s.unit == *u && s.installed))
}

/// On/off switch of a service (enable --now / disable --now), or its install button.
pub fn service(app: &mut App, v: &View, ui: &mut Ui, units: &[&str], tool: &str) {
    let Some(s) = find(v, units) else { return install::for_tool(app, ui, tool) };
    let on = s.is_running() || s.is_on_demand();
    let tip =
        if on { format!("{} kapat", s.title) } else { format!("{} aç (şimdi ve açılışta)", s.title) };
    if switch(ui, on, true).on_hover_text(tr(tip)).clicked() {
        let op = if on { UnitOp::DisableNow } else { UnitOp::EnableNow };
        let a = Action::Unit { scope: Scope::System, op, name: s.unit.clone() };
        let body = format!("{} ({}) için \"{}\" uygulanacak.", s.title, s.unit, op.label());
        app.request(a, format!("{} — {}", op.label(), s.title), body, op.label());
    }
}

/// Windows account lockout policy, the counterpart of fail2ban.
fn lockout(app: &mut App, v: &View, ui: &mut Ui) {
    let Some(p) = &v.r.security.lockout else { return };
    let on = p.threshold > 0;
    let tip = if on {
        format!("Hesap kilitleme açık: {} yanlış şifre, {} dakika", p.threshold, p.duration_min)
    } else {
        "Hesap kilitleme kapalı: şifre sınırsız denenebilir".into()
    };
    if switch(ui, on, true).on_hover_text(tr(tip)).clicked() {
        let threshold = if on { 0 } else { LOCKOUT[LOCKOUT.len() - 1] };
        let body = if on {
            "Yanlış şifre ne kadar denenirse denensin hesaplar kilitlenmeyecek.".to_string()
        } else {
            format!(
                "{threshold} yanlış şifreden sonra hesap {LOCKOUT_MINUTES} dakika kilitlenecek. \
                 Ağdan şifre deneyen biri de hesabınızı bu süre boyunca kilitleyebilir."
            )
        };
        let a = Action::admin(Priv::Lockout { threshold }, "Hesap kilitleme");
        app.request(a, "Hesap kilitleme".into(), body, if on { "Kapat" } else { "Aç" });
    }
}

fn firewall(app: &mut App, v: &View, ui: &mut Ui) {
    let fws = &v.r.security.firewalls;
    let main = fws.iter().find(|f| f.installed && f.name != "nftables" && f.name != "iptables");
    let Some(fw) = main else {
        let id =
            if install::manager().is_some_and(|m| m.binary() == "apt-get") { "ufw" } else { "firewalld" };
        return install::for_tool(app, ui, id);
    };
    if switch(ui, fw.active, true).on_hover_text(tr(format!("{} aç/kapat", fw.name))).clicked() {
        let on = !fw.active;
        let body = if on {
            format!("{} açılacak.", fw.name)
        } else {
            format!("{} kapatılacak; bütün portlar ağa açık kalır.", fw.name)
        };
        app.request(
            Action::admin(Priv::Firewall { on }, &fw.name),
            "Güvenlik duvarı".into(),
            body,
            if on { "Aç" } else { "Kapat" },
        );
    }
}

fn install_if_missing(app: &mut App, v: &View, ui: &mut Ui) {
    if v.r.activity.integrity.state == cp_core::model::IntegrityState::Missing {
        install::for_tool(app, ui, "aide");
    }
}

fn sysctl(app: &mut App, v: &View, ui: &mut Ui, key: &str, name: &str) {
    let Some(s) = v.r.security.kernel.iter().find(|k| k.key == key) else { return };
    let on = s.value == "1";
    if switch(ui, on, true).on_hover_text(tr(format!("{name} {}", if on { "kapat" } else { "aç" }))).clicked()
    {
        let value = if on { "0" } else { "1" };
        let a =
            Action::admin(Priv::Sysctl { key: key.into(), value: value.into() }, format!("{name}: {value}"));
        app.request(a, name.into(), format!("{key} = {value}"), "Uygula");
    }
}

fn ssh(app: &mut App, v: &View, ui: &mut Ui) {
    let open22 = v.a.exposure.iter().any(|e| e.port.port == 22 && e.port.public && e.allowed);
    if open22 && ui.small_button(tr(format!("{} 22'yi dışarıya kapat", ic::SHIELD_SLASH))).clicked() {
        let a = Action::admin(Priv::Port { close: true, port: 22, proto: Proto::Tcp }, "22/tcp kapatıldı");
        let body = "SSH portu (22/tcp) güvenlik duvarında dışarıya kapatılacak. \
                    Uzaktan bağlıysanız bağlantınız kopabilir.";
        app.request(a, "SSH portunu kapat".into(), body.into(), "Kapat");
    }
    service(app, v, ui, &["sshd.service", "ssh.service"], "openssh-server");
}

fn log_denied(app: &mut App, v: &View, ui: &mut Ui) {
    let Some(fw) = v.r.security.firewalls.iter().find(|f| f.name == "firewalld" && f.active) else { return };
    let on = !fw.log_denied.is_empty() && fw.log_denied != "off";
    if switch(ui, on, true)
        .on_hover_text(tr("Engellenen bağlantıları kaydet (port taramalarını görünür kılar)"))
        .clicked()
    {
        let value = if on { "off" } else { "all" };
        let a = Action::admin(Priv::LogDenied { value: value.into() }, format!("log-denied: {value}"));
        app.request(a, "Engellenen bağlantı kaydı".into(), format!("--set-log-denied={value}"), "Uygula");
    }
}

fn promisc(app: &mut App, v: &View, ui: &mut Ui) {
    for iface in &v.r.threats.promisc {
        if ui.small_button(tr(format!("{} {iface}: dinlemeyi kapat", ic::BINOCULARS))).clicked() {
            let a = Action::admin(
                Priv::PromiscOff { iface: iface.clone() },
                format!("{iface} promisc kapatıldı"),
            );
            app.request(
                a,
                format!("{iface} — promiscuous kapat"),
                format!("ip link set dev {iface} promisc off"),
                "Kapat",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_store_edition_has_no_controls() {
        for t in [Topic::Firewall, Topic::Lockout, Topic::Brute, Topic::Ssh, Topic::Remote, Topic::Sudo] {
            assert_eq!(has_control(t), ADMIN, "{t:?}");
        }
        assert!(!has_control(Topic::Disk));
    }
}
