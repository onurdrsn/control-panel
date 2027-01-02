/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/security/privileges.rs                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Privileges tab: every sudoers rule (NOPASSWD highlighted),      */
/*            sudoers files and administrators.                               */
/*                                                                            */
/* ************************************************************************** */

//! Privileges tab: every sudoers rule (NOPASSWD highlighted), sudoers files and administrators.

use crate::app::{App, Detail};
use crate::forms::Modal;
use crate::forms::files::{FileEditor, SudoForm, sudoers_name};
use crate::pages::View;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, FileKind, Priv};
use cp_core::edit::sudoers::remove_rule;
use cp_core::model::{Feature, FileInfo, Risk, RuleKind, SudoRule};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

fn risk_sev(r: Risk) -> cp_core::analysis::Sev {
    use cp_core::analysis::Sev;
    match r {
        Risk::Critical => Sev::Crit,
        Risk::Warning => Sev::Warn,
        Risk::Normal => Sev::Ok,
    }
}

pub fn tab(app: &mut App, v: &View, ui: &mut Ui) {
    let s = &v.r.security;
    section(ui, ic::CROWN, "Yönetici yetkisi olanlar", "");
    ui.horizontal_wrapped(|ui| {
        if s.admins.is_empty() {
            ui.label(dim("yok"));
        }
        for a in &s.admins {
            chip(ui, a, AMBER());
        }
    });
    if v.r.lacks(Feature::Sudo) {
        return unavailable(ui, false, "sudoers");
    }
    ui.add_space(10.0);
    let nopass = s.sudoers.iter().filter(|r| r.nopasswd).count();
    section(
        ui,
        ic::LOCK_KEY,
        "sudo kuralları",
        &format!("{} kural · {} şifresiz (NOPASSWD)", s.sudoers.len(), nopass),
    );
    ui.horizontal(|ui| {
        if action_button(ui, ic::PLUS, "Yeni kural", VIOLET())
            .on_hover_text(tr("/etc/sudoers.d altında yeni dosyaya"))
            .clicked()
        {
            let taken: Vec<String> = s.sudoers_files.iter().map(|f| sudoers_name(&f.path)).collect();
            let name =
                (1..).map(|i| format!("{}-local", 40 + i)).find(|n| !taken.contains(n)).unwrap_or_default();
            app.dialog(Modal::Sudo(SudoForm::add(&name, "", true).taken(taken)));
        }
        toggle(ui, app.filters.flag("sudo_rules_all"), "Defaults ve takma adları da göster");
    });
    let all = app.filters.is("sudo_rules_all");
    let rows: Vec<&SudoRule> =
        s.sudoers.iter().filter(|r| all || matches!(r.kind, RuleKind::Rule | RuleKind::Include)).collect();
    if let Some((r, delete)) = rules(app, ui, rows) {
        rule_action(app, v, &r, delete);
    }
    ui.add_space(12.0);
    section(ui, ic::FILES, "sudoers dosyaları", "izinler 0440 / sahip 0:0 olmalı");
    files(app, v, ui);
}

fn file_of<'a>(v: &'a View, path: &str) -> Option<&'a FileInfo> {
    v.r.security.sudoers_files.iter().find(|f| f.path == path)
}

/// Edit (form, or raw editor for complex rules) or delete one rule.
fn rule_action(app: &mut App, v: &View, r: &SudoRule, delete: bool) {
    let Some(f) = file_of(v, &r.file) else {
        return app.toasts.push(false, format!("{} içeriği okunamadı; raporu yenileyin", r.file));
    };
    let name = sudoers_name(&r.file);
    if delete {
        let Some(text) = remove_rule(&f.content, r.line) else { return };
        let req = Priv::FileWrite { kind: FileKind::Sudoers, name };
        let body = format!(
            "Bu kural {} dosyasından silinecek:\n\n{}\n\nKaydetmeden önce visudo ile doğrulanır.",
            r.file, r.text
        );
        return app.request(
            Action::admin_with(req, text, "sudo kuralı silindi"),
            "sudo kuralını sil".into(),
            body,
            "Sil",
        );
    }
    match SudoForm::edit(&name, &f.content, r.line, &r.text) {
        Some(form) => app.dialog(Modal::Sudo(form)),
        None => app.dialog(Modal::File(raw_editor(f))),
    }
}

fn raw_editor(f: &FileInfo) -> FileEditor {
    FileEditor::new(FileKind::Sudoers, &sudoers_name(&f.path), &f.path, &f.content)
        .hint("Kaydetmeden önce visudo -c ile doğrulanır; hatalıysa hiçbir şey değişmez.")
}

fn editable(r: &SudoRule) -> bool {
    r.kind == RuleKind::Rule && (r.file == "/etc/sudoers" || r.file.starts_with("/etc/sudoers.d/"))
}

fn rules(app: &mut App, ui: &mut Ui, rows: Vec<&SudoRule>) -> Option<(SudoRule, bool)> {
    let cols: &[Col] = &[
        ("Risk", 90.0),
        ("Kim", 140.0),
        ("Şifre", 110.0),
        ("Dosya", 230.0),
        ("İşlem", 76.0),
        ("Kural", 0.0),
    ];
    let spec = TableSpec::new("sudo-rules", cols, 380.0);
    let mut req = None;
    let clicked = table(ui, &spec, &mut app.filters.sort, rows, key_rule, |ui, c, r| {
        if c == 4 {
            if let Some(delete) = edit_delete(ui, editable(r)) {
                req = Some((r.clone(), delete));
            }
        } else {
            draw_rule(ui, c, r);
        }
    });
    if req.is_some() {
        return req;
    }
    if let Some(r) = clicked {
        app.open(rule_detail(r));
    }
    None
}

fn key_rule(r: &SudoRule, c: usize) -> String {
    match c {
        0 => format!("{:?}", risk_sev(r.risk)),
        1 => r.principal.clone(),
        2 => r.nopasswd.to_string(),
        3 => format!("{}:{:05}", r.file, r.line),
        4 => String::new(),
        _ => r.text.clone(),
    }
}

fn draw_rule(ui: &mut Ui, c: usize, r: &SudoRule) {
    match c {
        0 => {
            sev_chip(ui, risk_sev(r.risk));
        }
        1 => cell(ui, &r.principal),
        2 => {
            if r.nopasswd {
                chip(ui, "ŞİFRESİZ", RED());
            } else if r.kind == RuleKind::Rule {
                chip(ui, "şifre ister", GREEN());
            }
        }
        3 => mono(ui, &format!("{}:{}", r.file, r.line)),
        _ => mono(ui, &r.text),
    }
}

fn rule_detail(r: &SudoRule) -> Detail {
    let sev = risk_sev(r.risk);
    Detail::new(format!("{} · {}", r.principal, r.file), ic::LOCK_KEY, sev_color(sev))
        .field("Dosya", format!("{}:{}", r.file, r.line))
        .field("Tür", format!("{:?}", r.kind))
        .field("Şifresiz", if r.nopasswd { "EVET" } else { "hayır" })
        .field("Tüm komutlar", if r.all_cmds { "evet" } else { "hayır" })
        .field("Not", &r.note)
        .body(&r.text)
}

fn files(app: &mut App, v: &View, ui: &mut Ui) {
    card(ui, |ui| {
        egui::Grid::new("sudoers-files").num_columns(5).spacing([18.0, 6.0]).striped(true).show(ui, |ui| {
            for h in ["Dosya", "İzin", "Sahip", "Değişiklik", "İşlem"] {
                caption(ui, h);
            }
            ui.end_row();
            for f in &v.r.security.sudoers_files {
                let bad = f.mode != "440" || f.owner != "0:0";
                if ui
                    .add(
                        egui::Label::new(egui::RichText::new(tr(&f.path)).monospace().size(12.0))
                            .sense(egui::Sense::click()),
                    )
                    .clicked()
                {
                    app.open(
                        Detail::new(&f.path, ic::FILE_LOCK, if bad { AMBER() } else { GREEN() })
                            .field("İzin", &f.mode)
                            .field("Sahip", &f.owner)
                            .field("Değişiklik", &f.modified),
                    );
                }
                ui.label(egui::RichText::new(tr(&f.mode)).monospace().color(if bad {
                    AMBER()
                } else {
                    GREEN()
                }));
                ui.label(tr(&f.owner));
                ui.label(dim(cp_core::text::rel(&f.modified)));
                file_buttons(app, ui, f);
                ui.end_row();
            }
        });
    });
}

fn file_buttons(app: &mut App, ui: &mut Ui, f: &FileInfo) {
    let name = sudoers_name(&f.path);
    let ok = FileKind::Sudoers.valid_name(&name) && !f.content.is_empty();
    ui.horizontal(|ui| {
        if icon_button(ui, ic::PLUS, "Bu dosyaya kural ekle", VIOLET(), ok).clicked() {
            app.dialog(Modal::Sudo(SudoForm::add(&name, &f.content, false)));
        }
        if icon_button(ui, ic::FILE_CODE, "Dosyayı düzenle", ACCENT(), ok).clicked() {
            app.dialog(Modal::File(raw_editor(f)));
        }
        if icon_button(ui, ic::TRASH, "Dosyayı sil", RED(), ok && name != "sudoers").clicked() {
            let body = format!("{} silinecek (yedeği /var/lib/control-panel/backup altına alınır).", f.path);
            let a =
                Action::admin(Priv::FileDelete { kind: FileKind::Sudoers, name }, "sudoers dosyası silindi");
            app.request(a, format!("Sil — {}", f.path), body, "Sil");
        }
    });
}
