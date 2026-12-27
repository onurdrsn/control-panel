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

mod fonts;
mod style;

pub use fonts::install as install_fonts;
pub use style::apply as apply_style;

use cp_core::analysis::Sev;
use cp_core::model::Status;
use eframe::egui::{self, Color32, FontFamily, FontId};
use egui_phosphor::regular as ic;

pub const BG: Color32 = Color32::from_rgb(8, 12, 22);
pub const PANEL: Color32 = Color32::from_rgb(12, 18, 32);
pub const CARD: Color32 = Color32::from_rgb(17, 25, 44);
pub const CARD_HI: Color32 = Color32::from_rgb(23, 33, 58);
pub const WELL: Color32 = Color32::from_rgb(6, 9, 17);
pub const LINE: Color32 = Color32::from_rgb(32, 44, 74);
pub const TEXT: Color32 = Color32::from_rgb(218, 225, 240);
pub const STRONG: Color32 = Color32::from_rgb(245, 248, 255);
pub const DIM: Color32 = Color32::from_rgb(132, 146, 180);
pub const FAINT: Color32 = Color32::from_rgb(86, 100, 134);
pub const ACCENT: Color32 = Color32::from_rgb(56, 189, 248);
pub const TEAL: Color32 = Color32::from_rgb(45, 212, 191);
pub const VIOLET: Color32 = Color32::from_rgb(167, 139, 250);
pub const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
pub const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const PINK: Color32 = Color32::from_rgb(236, 72, 153);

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
        Sev::Crit => RED,
        Sev::Warn => AMBER,
        Sev::Info => ACCENT,
        Sev::Ok => GREEN,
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
