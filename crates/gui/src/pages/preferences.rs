/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/pages/preferences.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Application settings page: language, colour theme, interface    */
/*            size and about.                                                 */
/*                                                                            */
/* ************************************************************************** */

//! Application settings page: language, colour theme, interface size and about.

use crate::app::App;
use crate::app::prefs::{Prefs, ZOOMS};
use crate::i18n::{self, LANGS};
use crate::theme::palette::{self, Palette, THEMES};
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, CornerRadius, RichText, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as ic;

pub fn page(app: &mut App, ui: &mut Ui) {
    page_header(ui, ic::GEAR, "Ayarlar", "dil, tema ve görünüm", |_| {});
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        language(app, ui);
        ui.add_space(18.0);
        themes(app, ui);
        ui.add_space(18.0);
        size(app, ui);
        ui.add_space(18.0);
        #[cfg(not(feature = "store"))]
        app.update_settings(ui);
        #[cfg(feature = "store")]
        section(ui, ic::ARROW_CIRCLE_UP, "Güncellemeler", "Güncellemeler Microsoft Store'dan gelir.");
        ui.add_space(18.0);
        about(ui);
    });
}

fn change(app: &mut App, ui: &Ui, f: impl FnOnce(&mut Prefs)) {
    let mut p = app.prefs.clone();
    f(&mut p);
    if p != app.prefs {
        app.set_prefs(ui.ctx(), p);
    }
}

/// Choice button with the language's own name (never translated).
fn lang_button(ui: &mut Ui, selected: bool, name: &str, sub: &str) -> bool {
    let text = RichText::new(format!("{name}\n{sub}")).size(13.0);
    let b = egui::Button::new(text).selected(selected).min_size(Vec2::new(168.0, 44.0));
    ui.add(b).clicked()
}

fn language(app: &mut App, ui: &mut Ui) {
    section(ui, ic::TRANSLATE, "Dil", "ilk açılışta bilgisayarın dili kullanılır");
    let cur = app.prefs.language.clone();
    let system = LANGS.iter().find(|l| l.code == i18n::system()).map_or("English", |l| l.native);
    let mut pick = None;
    ui.horizontal_wrapped(|ui| {
        if lang_button(ui, cur == "auto", &tr("Sistem dili"), system) {
            pick = Some("auto".to_string());
        }
        for l in LANGS {
            if lang_button(ui, cur == l.code, l.native, &l.code.to_uppercase()) {
                pick = Some(l.code.to_string());
            }
        }
    });
    let l = i18n::lang();
    if l.cjk && cjk::find(l.code).is_none() {
        ui.add_space(6.0);
        note(
            ui,
            ic::WARNING,
            AMBER(),
            "Bu dil için sistemde uygun yazı tipi bulunamadı; Noto Sans CJK yazı tipini kurun.",
        );
    }
    if let Some(code) = pick {
        change(app, ui, |p| p.language = code);
    }
}

fn swatch(ui: &mut Ui, t: &Palette, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(176.0, 104.0), Sense::click());
    let p = ui.painter();
    let stroke = if selected { Stroke::new(2.0, ACCENT()) } else { Stroke::new(1.0, LINE()) };
    p.rect(rect, CornerRadius::same(12), t.bg, stroke, egui::StrokeKind::Inside);
    let side = egui::Rect::from_min_size(rect.min + Vec2::splat(8.0), Vec2::new(34.0, 58.0));
    p.rect_filled(side, CornerRadius::same(6), t.panel);
    let card = egui::Rect::from_min_size(rect.min + Vec2::new(50.0, 8.0), Vec2::new(118.0, 58.0));
    p.rect_filled(card, CornerRadius::same(6), t.card);
    for (i, c) in [t.accent, t.green, t.amber, t.red].iter().enumerate() {
        p.circle_filled(card.min + Vec2::new(14.0 + i as f32 * 16.0, 16.0), 5.0, *c);
    }
    p.rect_filled(
        egui::Rect::from_min_size(card.min + Vec2::new(8.0, 32.0), Vec2::new(80.0, 6.0)),
        3.0,
        t.text,
    );
    p.rect_filled(
        egui::Rect::from_min_size(card.min + Vec2::new(8.0, 44.0), Vec2::new(56.0, 5.0)),
        3.0,
        t.dim,
    );
    let name = format!("{}{}", if selected { "✓ " } else { "" }, tr(t.name));
    p.text(
        rect.left_bottom() + Vec2::new(12.0, -18.0),
        egui::Align2::LEFT_CENTER,
        name,
        font(13.0, medium()),
        t.strong,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn themes(app: &mut App, ui: &mut Ui) {
    section(ui, ic::PALETTE, "Tema", "renkler hemen değişir");
    let mut pick = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(12.0);
        for t in THEMES {
            if swatch(ui, t, palette::active().id == t.id) {
                pick = Some(t.id.to_string());
            }
        }
    });
    if let Some(id) = pick {
        change(app, ui, |p| p.theme = id);
    }
}

fn size(app: &mut App, ui: &mut Ui) {
    section(ui, ic::TEXT_AA, "Arayüz boyutu", "Ctrl + / Ctrl − ile de değişir");
    let mut pick = None;
    ui.horizontal(|ui| {
        for z in ZOOMS {
            let sel = (app.prefs.zoom - z).abs() < 0.01;
            let b = egui::Button::new(crate::i18n::percent(format!("{:.0}", z * 100.0)))
                .selected(sel)
                .min_size(Vec2::new(72.0, 34.0));
            if ui.add(b).clicked() {
                pick = Some(*z);
            }
        }
    });
    if let Some(z) = pick {
        change(app, ui, |p| p.zoom = z);
    }
}

fn about(ui: &mut Ui) {
    section(ui, ic::INFO, "Hakkında", "");
    card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(title(format!("Security Manager {}", env!("CARGO_PKG_VERSION")), 15.0));
        let license = "Lisans: Apache 2.0 + Commons Clause — geliştirip paylaşabilirsiniz; satışı yasaktır.";
        ui.label(dim(license));
        ui.hyperlink_to(
            format!("{} github.com/onurdrsn/control-panel", ic::GITHUB_LOGO),
            "https://github.com/onurdrsn/control-panel",
        );
        let cfg = cp_platform::paths::config_dir().join("control-panel").join("settings.json");
        ui.label(faint(format!("{}: {}", tr("Ayar dosyası"), home_short(&cfg))));
    });
}

/// `/home/ayse/.config/…` → `~/.config/…`: the user name stays off the screen (and screenshots).
fn home_short(p: &std::path::Path) -> String {
    let home =
        std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(std::path::PathBuf::from);
    match home.as_deref().and_then(|h| p.strip_prefix(h).ok()) {
        Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        None => p.display().to_string(),
    }
}
