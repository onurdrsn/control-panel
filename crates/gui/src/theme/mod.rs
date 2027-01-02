/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/theme/mod.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Design tokens: palette, typography families, severity mapping   */
/*            and the window icon.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Design tokens: palette, typography families, severity mapping and the window icon.

pub mod cjk;
mod fonts;
pub mod palette;
mod style;

pub use fonts::install as install_fonts;
pub use style::apply as apply_style;

use cp_core::analysis::Sev;
use cp_core::model::Status;
use eframe::egui::{self, Color32, FontFamily, FontId};
use egui_phosphor::regular as ic;

// Colours of the active theme (functions so that the theme can change at run time).
#[allow(non_snake_case)]
pub fn BG() -> Color32 {
    palette::active().bg
}
#[allow(non_snake_case)]
pub fn PANEL() -> Color32 {
    palette::active().panel
}
#[allow(non_snake_case)]
pub fn CARD() -> Color32 {
    palette::active().card
}
#[allow(non_snake_case)]
pub fn CARD_HI() -> Color32 {
    palette::active().card_hi
}
#[allow(non_snake_case)]
pub fn WELL() -> Color32 {
    palette::active().well
}
#[allow(non_snake_case)]
pub fn LINE() -> Color32 {
    palette::active().line
}
#[allow(non_snake_case)]
pub fn TEXT() -> Color32 {
    palette::active().text
}
#[allow(non_snake_case)]
pub fn STRONG() -> Color32 {
    palette::active().strong
}
#[allow(non_snake_case)]
pub fn DIM() -> Color32 {
    palette::active().dim
}
#[allow(non_snake_case)]
pub fn FAINT() -> Color32 {
    palette::active().faint
}
#[allow(non_snake_case)]
pub fn ACCENT() -> Color32 {
    palette::active().accent
}
#[allow(non_snake_case)]
pub fn TEAL() -> Color32 {
    palette::active().teal
}
#[allow(non_snake_case)]
pub fn VIOLET() -> Color32 {
    palette::active().violet
}
#[allow(non_snake_case)]
pub fn GREEN() -> Color32 {
    palette::active().green
}
#[allow(non_snake_case)]
pub fn AMBER() -> Color32 {
    palette::active().amber
}
#[allow(non_snake_case)]
pub fn RED() -> Color32 {
    palette::active().red
}
#[allow(non_snake_case)]
pub fn PINK() -> Color32 {
    palette::active().pink
}

/// Font families registered by [`install_fonts`].
pub fn medium() -> FontFamily {
    FontFamily::Name("medium".into())
}
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}
pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}
pub fn fill() -> FontFamily {
    FontFamily::Name("phosphor-fill".into())
}

pub fn font(size: f32, family: FontFamily) -> FontId {
    FontId::new(size, family)
}

pub fn sev_color(s: Sev) -> Color32 {
    match s {
        Sev::Crit => RED(),
        Sev::Warn => AMBER(),
        Sev::Info => ACCENT(),
        Sev::Ok => GREEN(),
    }
}

pub fn sev_icon(s: Sev) -> &'static str {
    match s {
        Sev::Crit => ic::WARNING_OCTAGON,
        Sev::Warn => ic::WARNING,
        Sev::Info => ic::INFO,
        Sev::Ok => ic::CHECK_CIRCLE,
    }
}

pub fn sev_label(s: Sev) -> &'static str {
    match s {
        Sev::Crit => "KRİTİK",
        Sev::Warn => "DİKKAT",
        Sev::Info => "BİLGİ",
        Sev::Ok => "TEMİZ",
    }
}

pub fn status_sev(s: Status) -> Sev {
    match s {
        Status::Bad => Sev::Crit,
        Status::Warning => Sev::Warn,
        Status::Good => Sev::Ok,
        Status::Info => Sev::Info,
    }
}

/// Application icon decoded from the embedded PNG.
pub fn window_icon() -> egui::IconData {
    decode_png(include_bytes!("../../../../assets/icons/control-panel.png")).unwrap_or_default()
}

fn decode_png(bytes: &[u8]) -> Option<egui::IconData> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    (info.color_type == png::ColorType::Rgba).then_some(egui::IconData {
        rgba: buf,
        width: info.width,
        height: info.height,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_icon_decodes() {
        let i = super::window_icon();
        assert_eq!((i.width, i.height, i.rgba.len()), (256, 256, 256 * 256 * 4));
    }
}
