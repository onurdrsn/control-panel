/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/forms/create.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Creation dialogs: a new systemd service, `docker pull` and      */
/*            `docker run`.                                                   */
/*                                                                            */
/* ************************************************************************** */

//! Creation dialogs: a new systemd service, `docker pull` and `docker run`.

use super::Out;
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::{Action, FileKind, Priv, valid_container_ref};
use cp_core::edit::docker::{RESTART as DOCKER_RESTART, problems as docker_problems, run_args};
use cp_core::edit::files::{RESTART, UnitDraft};
use cp_core::model::ContainerSpec;
use eframe::egui::{self, Ui};
use egui_phosphor::regular as ic;

/// New system service from a small form; the unit file is previewed and can be fine-tuned by hand.
pub struct ServiceForm {
    pub name: String,
    pub draft: UnitDraft,
    pub raw: Option<String>,
}

impl ServiceForm {
    pub fn new() -> Self {
        let draft = UnitDraft { restart: "on-failure".into(), after_network: true, ..Default::default() };
        ServiceForm { name: String::new(), draft, raw: None }
    }

    fn inputs(&mut self, ui: &mut Ui) {
        let d = &mut self.draft;
        field(
            ui,
            "Servis adı",
            "harf, rakam, - _ . ve .service ile biter",
            &mut self.name,
            "ör. yedekleme.service",
        );
        field(ui, "Açıklama", "", &mut d.description, "Gece yedekleme servisi");
        field(ui, "Komut", "tam yolla", &mut d.exec_start, "/usr/local/bin/backup --quiet");
        ui.columns(2, |c| {
            field(&mut c[0], "Çalışacağı kullanıcı", "boş: root", &mut d.user, "ör. onur");
            field(&mut c[1], "Çalışma klasörü", "isteğe bağlı", &mut d.working_dir, "/srv/app");
        });
        label(ui, "Çökerse", "");
        let labels = ["yeniden başlatma", "hata verince başlat", "her zaman başlat"];
        choice(ui, "svc-restart", &mut d.restart, RESTART, &labels);
        ui.horizontal(|ui| {
            if switch(ui, d.after_network, true).clicked() {
                d.after_network = !d.after_network;
            }
            ui.label(tr("Ağ hazır olunca başlat"));
        });
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let mut out = Out::Keep;
        let r = dialog(
            ctx,
            (ic::GEAR_SIX, ACCENT(), "Yeni servis", "/etc/systemd/system altına yazılır"),
            640.0,
            |ui| {
                if self.raw.is_none() {
                    self.inputs(ui);
                }
                let bad = self.draft.problems(&self.name);
                let text = self.raw.clone().unwrap_or_else(|| self.draft.render(false));
                match &mut self.raw {
                    Some(raw) => {
                        label(ui, "Unit dosyası", "elle düzenleme");
                        code_area(ui, raw, 16);
                    }
                    None => {
                        preview(ui, "Oluşacak unit dosyası", &text);
                        if ui.link(tr(format!("{} Dosyayı elle düzenle", ic::PENCIL_SIMPLE))).clicked() {
                            self.raw = Some(text.clone());
                        }
                    }
                }
                let bad: Vec<&str> = match self.raw {
                    Some(_) => bad.into_iter().filter(|p| p.contains(".service")).collect(),
                    None => bad,
                };
                problems(ui, &bad);
                note(
                    ui,
                    ic::INFO,
                    ACCENT(),
                    "Kaydedildikten sonra servis listesinde açıp başlatabilirsiniz.",
                );
                let r = footer(ui, "Servisi oluştur", ACCENT(), bad.is_empty());
                if r == Reply::Submit {
                    let req = Priv::FileWrite { kind: FileKind::Unit, name: self.name.clone() };
                    out = Out::Run(Action::admin_with(req, text, format!("{} oluşturuldu", self.name)));
                }
                r
            },
        );
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}

#[derive(Default)]
pub struct PullForm {
    pub image: String,
}

impl PullForm {
    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let mut out = Out::Keep;
        let r = dialog(ctx, (ic::CLOUD_ARROW_DOWN, ACCENT(), "İmaj indir", "docker pull"), 480.0, |ui| {
            field(ui, "İmaj", "ad[:etiket] — etiket yoksa latest", &mut self.image, "ör. nginx:1.27-alpine");
            let ok = valid_container_ref(self.image.trim());
            if !ok && !self.image.is_empty() {
                problems(ui, &["İmaj adı geçersiz"]);
            }
            let r = footer(ui, "İndir", ACCENT(), ok);
            if r == Reply::Submit {
                out = Out::Run(Action::ImagePull { image: self.image.trim().to_string() });
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}

/// `docker run -d` form; lists are edited one entry per line.
pub struct RunForm {
    pub spec: ContainerSpec,
    pub ports: String,
    pub env: String,
    pub volumes: String,
}

fn lines(s: &str) -> Vec<String> {
    s.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

impl RunForm {
    pub fn new(image: &str) -> Self {
        let spec =
            ContainerSpec { image: image.into(), restart: "unless-stopped".into(), ..Default::default() };
        RunForm { spec, ports: String::new(), env: String::new(), volumes: String::new() }
    }

    fn inputs(&mut self, ui: &mut Ui) {
        ui.columns(2, |c| {
            field(&mut c[0], "İmaj", "", &mut self.spec.image, "nginx:latest");
            field(&mut c[1], "Konteyner adı", "isteğe bağlı", &mut self.spec.name, "web");
        });
        label(
            ui,
            "Port eşlemeleri",
            "her satıra bir tane: bilgisayar:konteyner  (127.0.0.1:8080:80 yalnızca yerelden erişim)",
        );
        code_area(ui, &mut self.ports, 2);
        label(ui, "Ortam değişkenleri", "her satıra AD=değer");
        code_area(ui, &mut self.env, 2);
        label(ui, "Klasör bağlamaları", "her satıra /bilgisayar/yolu:/konteyner/yolu[:ro]");
        code_area(ui, &mut self.volumes, 2);
        label(ui, "Yeniden başlatma", "");
        let labels = ["hiçbir zaman", "ben durdurana kadar", "her zaman", "hata verirse"];
        choice(ui, "docker-restart", &mut self.spec.restart, DOCKER_RESTART, &labels);
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Out {
        let mut out = Out::Keep;
        let r = dialog(ctx, (ic::CUBE, TEAL(), "Yeni konteyner", "docker run -d"), 640.0, |ui| {
            self.inputs(ui);
            (self.spec.ports, self.spec.env, self.spec.volumes) =
                (lines(&self.ports), lines(&self.env), lines(&self.volumes));
            let bad = docker_problems(&self.spec);
            if let Ok(args) = run_args(&self.spec) {
                preview(ui, "Çalışacak komut", &format!("docker {}", args.join(" ")));
            }
            if self.spec.ports.iter().any(|p| p.split(':').count() == 2) {
                note(
                    ui,
                    ic::WARNING,
                    AMBER(),
                    "Docker portları güvenlik duvarını atlar: 0.0.0.0'a açılan port internetten erişilebilir olabilir.",
                );
            }
            problems(ui, &bad);
            let r = footer(ui, "Oluştur ve başlat", TEAL(), bad.is_empty());
            if r == Reply::Submit {
                out = Out::Run(Action::ContainerRun { spec: self.spec.clone() });
            }
            r
        });
        if matches!(out, Out::Keep) { r.into() } else { out }
    }
}
