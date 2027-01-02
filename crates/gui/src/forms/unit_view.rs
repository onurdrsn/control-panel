/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/forms/unit_view.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Service detail window: live properties, unit file, journal and  */
/*            every action in one place.                                      */
/*                                                                            */
/* ************************************************************************** */

//! Service detail window: live properties, unit file, journal and every action in one place.

use super::files::FileEditor;
use super::{Modal, Out};
use crate::app::exec::ADMIN;
use crate::app::{App, Job};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, FileKind, Priv, UnitOp};
use cp_core::model::{Scope, Unit, UnitDetail};
use eframe::egui::{self, RichText, Ui};
use egui_phosphor::regular as ic;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    General,
    File,
    Logs,
}

pub struct UnitView {
    pub unit: Unit,
    tab: Tab,
    requested: bool,
    waiting: bool,
}

impl UnitView {
    pub fn new(unit: Unit) -> Self {
        UnitView { unit, tab: Tab::General, requested: false, waiting: false }
    }

    fn fresh(&self, app: &App) -> Unit {
        let list = app.manage.units.get(&self.unit.scope);
        list.and_then(|v| v.iter().find(|u| u.name == self.unit.name))
            .cloned()
            .unwrap_or_else(|| self.unit.clone())
    }

    fn load(&mut self, app: &mut App) {
        if !self.requested {
            self.requested = true;
            app.manage.unit_detail = None;
            app.jobs.unit_detail(self.unit.scope, self.unit.name.clone());
        }
        if self.waiting && !app.jobs.busy(Job::Action) {
            self.waiting = false;
            self.requested = false;
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, app: &mut App) -> Out {
        self.load(app);
        self.unit = self.fresh(app);
        let u = self.unit.clone();
        let color = if u.is_running() {
            GREEN()
        } else if u.is_failed() {
            RED()
        } else {
            DIM()
        };
        let detail = app.manage.unit_detail.clone().filter(|(n, _)| *n == u.name).map(|(_, d)| d);
        let mut out = Out::Keep;
        let r = dialog(ctx, (ic::GEAR_SIX, color, &u.name, &u.description), 860.0, |ui| {
            status_row(ui, &u);
            ui.add_space(8.0);
            if failure(ui, &u, detail.as_ref().and_then(|d| d.as_ref().ok())) {
                self.run_op(app, &u, UnitOp::ResetFailed);
            }
            out = self.actions(ui, app, &u, detail.as_ref().and_then(|d| d.as_ref().ok()));
            ui.add_space(10.0);
            let items = [
                (Tab::General, ic::INFO, "Genel".to_string()),
                (Tab::File, ic::FILE_CODE, "Unit dosyası".to_string()),
                (Tab::Logs, ic::SCROLL, "Günlükler".to_string()),
            ];
            tabs(ui, &mut self.tab, &items);
            match &detail {
                None => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(dim("yükleniyor…"));
                    });
                }
                Some(Err(e)) => problems(ui, &[e]),
                Some(Ok(d)) => self.body(ui, d),
            }
            Reply::Keep
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }

    fn body(&self, ui: &mut Ui, d: &UnitDetail) {
        match self.tab {
            Tab::General => props(ui, d),
            Tab::File => text_box(ui, &d.file, "unit-file", false),
            Tab::Logs => text_box(ui, &d.logs, "unit-logs", true),
        }
    }

    /// Operation buttons; returns `Out::Open` for the override editor.
    fn actions(&mut self, ui: &mut Ui, app: &mut App, u: &Unit, d: Option<&UnitDetail>) -> Out {
        let mut out = Out::Keep;
        if !ADMIN {
            return out;
        }
        let run = u.is_running();
        let busy = app.jobs.busy(Job::Action);
        ui.horizontal_wrapped(|ui| {
            for (op, glyph, color, on) in [
                (UnitOp::Start, ic::PLAY, GREEN(), !run),
                (UnitOp::Stop, ic::STOP, RED(), run),
                (UnitOp::Restart, ic::ARROW_CLOCKWISE, AMBER(), run),
                (UnitOp::EnableNow, ic::POWER, GREEN(), !(run && u.is_enabled())),
                (UnitOp::DisableNow, ic::PROHIBIT, RED(), run || u.is_enabled()),
            ] {
                let b = ui.add_enabled(
                    on && !busy,
                    egui::Button::new(RichText::new(tr(format!("{glyph}  {}", op.label()))).color(color)),
                );
                if b.clicked() {
                    self.run_op(app, u, op);
                }
            }
            if let (Some(d), Scope::System) = (d, u.scope) {
                out = edit_buttons(ui, app, u, d);
            }
        });
        out
    }

    fn run_op(&mut self, app: &mut App, u: &Unit, op: UnitOp) {
        self.waiting = true;
        let a = Action::Unit { scope: u.scope, op, name: u.name.clone() };
        let mut body = format!("{} için \"{}\" uygulanacak.", u.name, op.label());
        if u.scope == Scope::System {
            body += "\nYönetici şifresi istenebilir.";
        }
        app.request(a, format!("{} — {}", op.label(), u.name), body, op.label());
    }
}

/// Override (drop-in) editor and delete for units created by the administrator.
fn edit_buttons(ui: &mut Ui, app: &mut App, u: &Unit, d: &UnitDetail) -> Out {
    let mut out = Out::Keep;
    ui.separator();
    let tip = "Paket dosyasına dokunmadan ayar ekleyin (/etc/systemd/system/<birim>.d/50-control-panel.conf)";
    if ui.button(tr(format!("{} Ayarları geçersiz kıl", ic::PENCIL_SIMPLE))).on_hover_text(tr(tip)).clicked()
    {
        let path = format!("/etc/systemd/system/{}.d/50-control-panel.conf", u.name);
        let text = if d.dropin.is_empty() {
            "# Security Manager override\n[Service]\n# Örnek: Restart=always\n# Örnek: Environment=AD=deger\n"
                .into()
        } else {
            std::fs::read_to_string(&d.dropin).unwrap_or_default()
        };
        let ed = FileEditor::new(FileKind::UnitDropin, &u.name, &path, &text).hint(
            "Buradaki satırlar paket dosyasındaki değerlerin üzerine yazılır. \
                 Kaydedince systemd yeniden yüklenir.",
        );
        out = Out::Open(Box::new(Modal::File(ed)));
    }
    if !d.dropin.is_empty() && ui.button(tr(format!("{} Override'ı kaldır", ic::ERASER))).clicked() {
        let req = Priv::FileDelete { kind: FileKind::UnitDropin, name: u.name.clone() };
        let body = format!("{} silinecek; servis paketteki ayarlarına döner.", d.dropin);
        app.request(Action::admin(req, "override kaldırıldı"), "Override'ı kaldır".into(), body, "Kaldır");
    }
    let custom = d.path.starts_with("/etc/systemd/system/") && !d.path.contains(".d/");
    let regular = std::fs::symlink_metadata(&d.path).is_ok_and(|m| m.file_type().is_file());
    if custom
        && regular
        && ui.button(RichText::new(tr(format!("{} Servisi sil", ic::TRASH))).color(RED())).clicked()
    {
        let req = Priv::FileDelete { kind: FileKind::Unit, name: u.name.clone() };
        let body = format!("{} durdurulup kapatılacak ve {} silinecek (yedek alınır).", u.name, d.path);
        app.request(Action::admin(req, "servis silindi"), format!("Sil — {}", u.name), body, "Sil");
    }
    out
}

fn status_row(ui: &mut Ui, u: &Unit) {
    ui.horizontal_wrapped(|ui| {
        if u.is_on_demand() {
            chip(ui, "SOKETLE HAZIR", TEAL())
                .on_hover_text(tr(format!("{} etkin; ilk bağlantıda başlar", u.trigger)));
        } else {
            state_chip(ui, &u.active);
        }
        let (t, c) =
            if u.is_enabled() { ("AÇILIŞTA BAŞLAR", VIOLET()) } else { ("AÇILIŞTA BAŞLAMAZ", FAINT()) };
        chip(ui, t, c);
        chip(ui, if u.scope == Scope::User { "KULLANICI" } else { "SİSTEM" }, ACCENT());
        if !u.sub.is_empty() {
            ui.label(dim(format!("alt durum: {}", u.sub)).size(12.0));
        }
    });
}

/// Why the unit failed, with a "clear the error" button; returns true when it was clicked.
fn failure(ui: &mut Ui, u: &Unit, d: Option<&UnitDetail>) -> bool {
    let result = d.and_then(|d| d.props.iter().find(|(k, _)| k == "Son sonuç")).map(|(_, v)| v.as_str());
    let hint = result.and_then(cp_core::parse::unit_detail::failure_hint);
    if !u.is_failed() && hint.is_none() {
        return false;
    }
    let mut clicked = false;
    callout(ui, if u.is_failed() { RED() } else { AMBER() }, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr(ic::WARNING_CIRCLE)).family(fill()).size(18.0).color(RED()));
            let what = format!("Son çalıştırma başarısız: {}", result.unwrap_or("bilinmiyor"));
            ui.label(title(&what, 13.5));
            if u.is_failed() && ADMIN {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    clicked = ui.button(tr(format!("{} Hatayı temizle", ic::BROOM))).clicked();
                });
            }
        });
        if let Some(h) = hint {
            ui.label(dim(h).size(12.5));
        }
    });
    ui.add_space(8.0);
    clicked
}

fn props(ui: &mut Ui, d: &UnitDetail) {
    card(ui, |ui| {
        egui::Grid::new("unit-props").num_columns(2).spacing([22.0, 7.0]).striped(true).show(ui, |ui| {
            for (k, v) in &d.props {
                ui.label(RichText::new(tr(k)).family(semibold()).size(12.5).color(DIM()));
                ui.add(egui::Label::new(RichText::new(tr(v)).size(12.5).color(TEXT())).wrap());
                ui.end_row();
            }
        });
    });
}

/// Scrollable monospace text; journal lines with errors/warnings are coloured.
fn text_box(ui: &mut Ui, text: &str, id: &str, logs: bool) {
    ui.horizontal(|ui| {
        if ui.button(tr(format!("{} Kopyala", ic::COPY))).clicked() {
            ui.ctx().copy_text(text.to_string());
        }
    });
    card(ui, |ui| {
        egui::ScrollArea::both().id_salt(id).max_height(380.0).stick_to_bottom(logs).show(ui, |ui| {
            for l in text.lines() {
                let low = l.to_lowercase();
                let c = if !logs {
                    if l.trim_start().starts_with('#') { FAINT() } else { TEXT() }
                } else if ["error", "failed", "fatal", "hata"].iter().any(|w| low.contains(w)) {
                    RED()
                } else if ["warn", "denied", "uyarı"].iter().any(|w| low.contains(w)) {
                    AMBER()
                } else {
                    TEXT()
                };
                ui.label(RichText::new(tr(l)).monospace().size(12.0).color(c));
            }
        });
    });
}
