/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/settings.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Settings tables (SSH, kernel, platform) with a control per row  */
/*            chosen by the setting's type.                                   */
/*                                                                            */
/* ************************************************************************** */

//! Settings tables (SSH, kernel, platform) with a control per row chosen by the setting's type.

use crate::app::{App, Detail};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::choices::{LOCKDOWN, sshd_choices, sysctl_choices, sysctl_irreversible};
use cp_core::action::{Action, Priv, UnitOp};
use cp_core::model::{Service, Setting};
use eframe::egui::{self, RichText, Ui};
use egui_phosphor::regular as ic;

/// Which configuration a table shows (decides how a row can be changed).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ssh,
    Kernel,
    System,
}

/// What a row asks to change.
enum Change {
    Value(String),
    Service(Service, UnitOp),
}

fn choices(kind: Kind, s: &Setting) -> Vec<&'static str> {
    match kind {
        Kind::Kernel => sysctl_choices(&s.key).to_vec(),
        Kind::Ssh => sshd_choices(&s.key).to_vec(),
        Kind::System if s.key == "lockdown" && cfg!(target_os = "linux") => {
            std::iter::once("none").chain(LOCKDOWN.iter().copied()).collect()
        }
        Kind::System => Vec::new(),
    }
}

/// `none [integrity] confidentiality` → `integrity`.
fn current(s: &Setting) -> String {
    match (s.value.find('['), s.value.find(']')) {
        (Some(a), Some(b)) if a < b => s.value[a + 1..b].to_string(),
        _ => s.value.trim().to_string(),
    }
}

/// Segmented buttons, one per allowed value; the secure value carries a shield.
fn segmented(ui: &mut Ui, kind: Kind, s: &Setting, values: &[&str]) -> Option<String> {
    let cur = current(s);
    let pos = values.iter().position(|v| *v == cur);
    let mut pick = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (i, v) in values.iter().enumerate() {
            let secure = i == 0 && kind != Kind::System || kind == Kind::System && i + 1 == values.len();
            let text = if secure { format!("{} {v}", ic::SHIELD_CHECK) } else { v.to_string() };
            let lower = kind == Kind::System && pos.is_some_and(|p| i < p);
            let sel = *v == cur;
            let col = if sel { if secure { GREEN() } else { AMBER() } } else { DIM() };
            let b = egui::Button::selectable(sel, RichText::new(tr(text)).size(12.0).color(col));
            let tip = if lower {
                "Kilit seviyesi yalnızca yükseltilebilir (yeniden başlatınca sıfırlanır)"
            } else {
                "Bu değeri uygula"
            };
            if ui
                .add_enabled(!sel && !lower, b)
                .on_hover_text(tr(tip))
                .on_disabled_hover_text(tr(tip))
                .clicked()
            {
                pick = Some(v.to_string());
            }
        }
    });
    pick
}

fn control(ui: &mut Ui, kind: Kind, s: &Setting, svc: Option<&Service>) -> Option<Change> {
    if kind == Kind::Ssh && s.key == "state" {
        let svc = svc?;
        let on = svc.is_running();
        let r = switch(ui, on, true).on_hover_text(tr(if on {
            "SSH sunucusunu kapat"
        } else {
            "SSH sunucusunu aç"
        }));
        return r
            .clicked()
            .then(|| Change::Service(svc.clone(), if on { UnitOp::DisableNow } else { UnitOp::EnableNow }));
    }
    let values = choices(kind, s);
    if values.is_empty() {
        let hint = match s.key.as_str() {
            "secureboot" => "UEFI/BIOS ayarlarından açılır",
            "disk_encryption" => "kurulumda (LUKS / BitLocker / FileVault) açılır",
            _ => "—",
        };
        ui.label(faint(hint).size(11.5));
        return None;
    }
    segmented(ui, kind, s, &values).map(Change::Value)
}

/// Table of evaluated settings with a status chip and a control each.
pub fn table_of(app: &mut App, ui: &mut Ui, kind: Kind, id: &str, rows: &[Setting], svc: Option<&Service>) {
    let cols: &[Col] =
        &[("Durum", 90.0), ("Ayar", 250.0), ("Değer", 170.0), ("Değiştir", 300.0), ("Açıklama", 0.0)];
    let spec = TableSpec { row_h: 32.0, ..TableSpec::new(id, cols, 560.0).admin_col(3) };
    let mut change: Option<(Setting, Change)> = None;
    let clicked = table(
        ui,
        &spec,
        &mut app.filters.sort,
        rows.iter().collect(),
        |s, c| match c {
            0 => format!("{:?}", status_sev(s.status)),
            1 => s.title.clone(),
            2 => s.value.clone(),
            3 => s.recommended.clone(),
            _ => s.note.clone(),
        },
        |ui, c, s| match c {
            0 => {
                sev_chip(ui, status_sev(s.status));
            }
            1 => cell(ui, &s.title),
            2 => {
                mono(ui, &s.value);
            }
            3 => {
                if let Some(ch) = control(ui, kind, s, svc) {
                    change = Some((s.clone(), ch));
                }
            }
            _ => cell_dim(ui, &format!("{} · önerilen: {}", s.note, s.recommended)),
        },
    );
    if let Some((s, ch)) = change {
        return apply(app, kind, &s, ch);
    }
    if let Some(s) = clicked {
        let sev = status_sev(s.status);
        let d = Detail::new(&s.title, sev_icon(sev), sev_color(sev))
            .field("Anahtar", &s.key)
            .field("Değer", &s.value)
            .field("Önerilen", &s.recommended)
            .field("Açıklama", &s.note);
        app.open(d);
    }
}

fn apply(app: &mut App, kind: Kind, s: &Setting, ch: Change) {
    let value = match ch {
        Change::Service(svc, op) => {
            let body = format!(
                "{} için \"{}\" uygulanacak. Uzaktan bağlıysanız bağlantınız kopabilir.",
                svc.unit,
                op.label()
            );
            let a = Action::Unit { scope: cp_core::model::Scope::System, op, name: svc.unit.clone() };
            return app.request(a, format!("{} — {}", op.label(), svc.title), body, op.label());
        }
        Change::Value(v) => v,
    };
    let (req, mut body) = match kind {
        Kind::Kernel => (
            Priv::Sysctl { key: s.key.clone(), value: value.clone() },
            format!(
                "{} = {value} hemen uygulanacak ve /etc/sysctl.d/90-control-panel.conf ile kalıcı yapılacak.",
                s.key
            ),
        ),
        Kind::Ssh => (
            Priv::Sshd { key: s.key.clone(), value: value.clone() },
            format!("SSH: {} {value}. Önce sshd -t ile doğrulanır, sonra servis yeniden yüklenir.", s.title),
        ),
        Kind::System => (
            Priv::Lockdown { mode: value.clone() },
            format!(
                "Çekirdek kilidi \"{value}\" seviyesine yükseltilecek. Yeniden başlatana kadar geri alınamaz; \
                 bazı sürücü/araçlar (ör. hibernate, bazı DKMS modülleri) çalışmayabilir."
            ),
        ),
    };
    if kind == Kind::Kernel && sysctl_irreversible(&s.key, &value) {
        body += "\n\nDİKKAT: Bu değer yeniden başlatana kadar geri alınamaz.";
    }
    if kind == Kind::Ssh && (s.key == "pubkeyauthentication" || s.key == "passwordauthentication") {
        body += "\n\nUzaktan bağlıysanız, başka bir giriş yolunuz olduğundan emin olun.";
    }
    let label = format!("{} → {value}", s.title);
    app.request(Action::admin(req, label), format!("Ayarı değiştir — {}", s.title), body, "Uygula");
}
