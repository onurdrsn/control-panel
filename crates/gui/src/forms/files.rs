/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/forms/files.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: sudo rule form (add / edit with live preview) and the raw       */
/*            editor for administrator-owned files.                           */
/*                                                                            */
/* ************************************************************************** */

//! sudo rule form (add / edit with live preview) and the raw editor for administrator-owned files.

use super::Out;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, FileKind, Priv, valid_dropin_name};
use cp_core::edit::sudoers::{SudoDraft, append_rule, replace_rule};
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

/// `/etc/sudoers` → `sudoers`, `/etc/sudoers.d/x` → `x` (the helper's file names).
pub fn sudoers_name(path: &str) -> String {
    if path == "/etc/sudoers" {
        "sudoers".into()
    } else {
        path.rsplit('/').next().unwrap_or(path).to_string()
    }
}

/// Add a rule to (or edit one rule of) a sudoers file.
pub struct SudoForm {
    /// Target file name for the helper; editable when creating a new drop-in.
    pub name: String,
    pub new_file: bool,
    /// Current text of the file (empty for a new file).
    pub content: String,
    /// 1-based first line of the rule being edited.
    pub line: Option<usize>,
    pub draft: SudoDraft,
    /// Names already present in /etc/sudoers.d (a new file must not overwrite them).
    pub taken: Vec<String>,
}

impl SudoForm {
    pub fn add(name: &str, content: &str, new_file: bool) -> Self {
        let draft = SudoDraft { commands: "ALL".into(), ..Default::default() };
        SudoForm {
            name: name.into(),
            new_file,
            content: content.into(),
            line: None,
            draft,
            taken: Vec::new(),
        }
    }

    pub fn taken(mut self, names: Vec<String>) -> Self {
        self.taken = names;
        self
    }

    pub fn edit(name: &str, content: &str, line: usize, text: &str) -> Option<Self> {
        let draft = SudoDraft::parse(text)?;
        let content = content.into();
        Some(SudoForm {
            name: name.into(),
            new_file: false,
            content,
            line: Some(line),
            draft,
            taken: Vec::new(),
        })
    }

    fn result(&self) -> Option<String> {
        match self.line {
            Some(l) => replace_rule(&self.content, l, &self.draft.line()),
            None => Some(append_rule(&self.content, &self.draft.line())),
        }
    }

    fn inputs(&mut self, ui: &mut Ui) {
        if self.new_file {
            field(
                ui,
                "Dosya adı",
                "/etc/sudoers.d/ altında; harf, rakam, - ve _",
                &mut self.name,
                "ör. 50-yedekleme",
            );
        }
        let d = &mut self.draft;
        field(ui, "Kim", "kullanıcı adı, %grup ya da ALL", &mut d.who, "ör. onur veya %wheel");
        ui.columns(2, |c| {
            field(&mut c[0], "Ana makine", "", &mut d.host, "ALL");
            field(&mut c[1], "Hangi kullanıcı olarak", "", &mut d.runas, "ALL (root dahil)");
        });
        field(
            ui,
            "Komutlar",
            "ALL ya da tam yollar, virgülle ayrılmış",
            &mut d.commands,
            "/usr/bin/systemctl restart nginx",
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if switch(ui, d.nopasswd, true).clicked() {
                d.nopasswd = !d.nopasswd;
            }
            ui.label(tr("Şifre sormadan çalıştır (NOPASSWD)"));
        });
        if d.nopasswd && d.commands.trim() == "ALL" {
            note(
                ui,
                ic::WARNING,
                RED(),
                "Şifresiz ve tüm komutlar: bu hesabı ele geçiren herkes anında root olur.",
            );
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let head = if self.line.is_some() { "sudo kuralını düzenle" } else { "Yeni sudo kuralı" };
        let file = if self.name == "sudoers" {
            "/etc/sudoers".to_string()
        } else {
            format!("/etc/sudoers.d/{}", self.name)
        };
        let mut out = Out::Keep;
        let r = dialog(ctx, (ic::LOCK_KEY, VIOLET(), head, &file), 560.0, |ui| {
            self.inputs(ui);
            let mut bad: Vec<String> = self.draft.problems().iter().map(|s| s.to_string()).collect();
            if self.new_file && !valid_dropin_name(&self.name) {
                bad.push("Dosya adı geçersiz".into());
            }
            if self.new_file && self.taken.contains(&self.name) {
                bad.push("Bu adda bir dosya zaten var; kuralı o dosyanın satırındaki + ile ekleyin".into());
            }
            preview(ui, "Yazılacak kural", &self.draft.line());
            problems(ui, &bad);
            note(
                ui,
                ic::SHIELD_CHECK,
                GREEN(),
                "Kaydetmeden önce visudo ile doğrulanır; hata olursa eski dosya geri yüklenir.",
            );
            let r = footer(ui, "Kaydet", VIOLET(), bad.is_empty());
            if r == Reply::Submit
                && let Some(text) = self.result()
            {
                let req = Priv::FileWrite { kind: FileKind::Sudoers, name: self.name.clone() };
                out = Out::Run(Action::admin_with(req, text, format!("sudo kuralı: {}", self.draft.line())));
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}

/// Raw editor for a whole file the helper writes (sudoers, cron.d, unit, override).
pub struct FileEditor {
    pub kind: FileKind,
    pub name: String,
    pub path: String,
    pub text: String,
    pub hint: String,
}

impl FileEditor {
    pub fn new(kind: FileKind, name: &str, path: &str, text: &str) -> Self {
        FileEditor { kind, name: name.into(), path: path.into(), text: text.into(), hint: String::new() }
    }

    pub fn hint(mut self, h: &str) -> Self {
        self.hint = h.into();
        self
    }

    fn color(&self) -> egui::Color32 {
        match self.kind {
            FileKind::Sudoers => VIOLET(),
            FileKind::CronD => TEAL(),
            FileKind::Unit | FileKind::UnitDropin => ACCENT(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let mut out = Out::Keep;
        let color = self.color();
        let r = dialog(ctx, (ic::FILE_CODE, color, "Dosyayı düzenle", &self.path), 760.0, |ui| {
            if !self.hint.is_empty() {
                note(ui, ic::INFO, ACCENT(), &self.hint);
                ui.add_space(4.0);
            }
            code_area(ui, &mut self.text, 22);
            let ok = self.kind.valid_name(&self.name) && !self.text.trim().is_empty();
            let r = footer(ui, "Kaydet", color, ok);
            if r == Reply::Submit {
                let req = Priv::FileWrite { kind: self.kind, name: self.name.clone() };
                out =
                    Out::Run(Action::admin_with(req, self.text.clone(), format!("{} kaydedildi", self.path)));
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}
