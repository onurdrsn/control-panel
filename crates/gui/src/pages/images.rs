/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/images.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Docker images: list, run a container from one, remove.          */
/*                                                                            */
/* ************************************************************************** */

//! Docker images: list, run a container from one, remove.

use crate::app::App;
use crate::forms::{Modal, create::RunForm};
use crate::theme::*;
use crate::widgets::*;
use cp_core::action::Action;
use cp_core::model::Image;
use eframe::egui::Ui;
use egui_phosphor::regular as ic;

/// Image table; asks before removing, opens the run form for "run".
pub fn images(app: &mut App, ui: &mut Ui, imgs: &[Image]) {
    if let Some(img) = table_of(app, ui, imgs) {
        let body = format!(
            "{}:{} imajı silinecek. Kullanan konteyner varsa işlem başarısız olur.",
            img.repository, img.tag
        );
        app.request(Action::ImageRemove { id: img.id.clone() }, "İmajı sil".into(), body, "Sil");
    }
}

fn table_of(app: &mut App, ui: &mut Ui, imgs: &[Image]) -> Option<Image> {
    if imgs.is_empty() {
        empty(ui, "İmaj yok.");
        return None;
    }
    let cols: &[Col] =
        &[("Depo", 300.0), ("Etiket", 140.0), ("Boyut", 100.0), ("Oluşturulma", 200.0), ("", 0.0)];
    let spec = TableSpec::new("images", cols, 300.0);
    let (mut del, mut run) = (None, None);
    table(
        ui,
        &spec,
        &mut app.filters.sort,
        imgs.iter().collect(),
        |i, c| match c {
            0 => i.repository.clone(),
            1 => i.tag.clone(),
            2 => i.size.clone(),
            _ => i.created.clone(),
        },
        |ui, c, i| match c {
            0 => mono(ui, &i.repository),
            1 => cell(ui, &i.tag),
            2 => cell_dim(ui, &i.size),
            3 => cell_dim(ui, &i.created),
            _ => {
                if icon_button(ui, ic::PLAY, "Bu imajdan konteyner oluştur", GREEN(), true).clicked() {
                    run = Some(format!("{}:{}", i.repository, i.tag));
                }
                if icon_button(ui, ic::TRASH, "İmajı sil", RED(), true).clicked() {
                    del = Some(i.clone());
                }
            }
        },
    );
    if let Some(image) = run {
        app.dialog(Modal::Run(RunForm::new(&image)));
    }
    del
}
