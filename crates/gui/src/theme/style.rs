/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/theme/style.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Global egui style: text scale, spacing, dark visuals and widget */
/*            states.                                                         */
/*                                                                            */
/* ************************************************************************** */

//! Global egui style: text scale, spacing, dark visuals and widget states.

use super::*;
use eframe::egui::{CornerRadius, Stroke, TextStyle, Vec2, Visuals};

pub fn apply(ctx: &egui::Context) {
    ctx.all_styles_mut(|st| {
        st.text_styles = [
            (TextStyle::Heading, FontId::new(22.0, semibold())),
            (TextStyle::Body, FontId::proportional(13.5)),
            (TextStyle::Button, FontId::new(13.0, medium())),
            (TextStyle::Small, FontId::proportional(11.5)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        st.spacing.item_spacing = Vec2::new(8.0, 6.0);
        st.spacing.button_padding = Vec2::new(11.0, 5.0);
        st.spacing.interact_size.y = 28.0;
        st.spacing.scroll.bar_width = 8.0;
        st.interaction.tooltip_delay = 0.25;
        visuals(&mut st.visuals);
    });
}

/// Mix `a` towards `b` by `t` (0..1).
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn visuals(v: &mut Visuals) {
    let p = super::palette::active();
    *v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.dark_mode = p.dark;
    v.panel_fill = BG();
    v.window_fill = PANEL();
    v.extreme_bg_color = WELL();
    v.faint_bg_color = blend(PANEL(), CARD_HI(), 0.5);
    v.override_text_color = Some(TEXT());
    v.window_stroke = Stroke::new(1.0, LINE());
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.selection.bg_fill = ACCENT().gamma_multiply(0.32);
    v.selection.stroke = Stroke::new(1.0, ACCENT());
    v.hyperlink_color = ACCENT();
    v.warn_fg_color = AMBER();
    v.error_fg_color = RED();
    let w = &mut v.widgets;
    let states = [
        (&mut w.noninteractive, CARD(), LINE(), TEXT()),
        (&mut w.inactive, CARD_HI(), LINE(), TEXT()),
        (&mut w.hovered, blend(CARD_HI(), ACCENT(), 0.16), ACCENT().gamma_multiply(0.55), STRONG()),
        (&mut w.active, blend(CARD_HI(), ACCENT(), 0.28), ACCENT(), STRONG()),
        (&mut w.open, CARD_HI(), LINE(), STRONG()),
    ];
    for (wv, fill, stroke, fg) in states {
        wv.bg_fill = fill;
        wv.weak_bg_fill = fill;
        wv.bg_stroke = Stroke::new(1.0, stroke);
        wv.fg_stroke = Stroke::new(1.0, fg);
        wv.corner_radius = CornerRadius::same(8);
    }
}
