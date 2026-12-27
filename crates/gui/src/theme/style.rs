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

fn visuals(v: &mut Visuals) {
    v.dark_mode = true;
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = WELL;
    v.faint_bg_color = Color32::from_rgb(14, 21, 38);
    v.override_text_color = Some(TEXT);
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.selection.bg_fill = ACCENT.gamma_multiply(0.32);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = ACCENT;
    v.warn_fg_color = AMBER;
    v.error_fg_color = RED;
    let w = &mut v.widgets;
    let states = [
        (&mut w.noninteractive, CARD, LINE, TEXT),
        (&mut w.inactive, CARD_HI, LINE, TEXT),
        (&mut w.hovered, Color32::from_rgb(31, 45, 78), ACCENT.gamma_multiply(0.55), STRONG),
        (&mut w.active, Color32::from_rgb(38, 56, 98), ACCENT, STRONG),
        (&mut w.open, CARD_HI, LINE, STRONG),
    ];
    for (wv, fill, stroke, fg) in states {
        wv.bg_fill = fill;
        wv.weak_bg_fill = fill;
        wv.bg_stroke = Stroke::new(1.0, stroke);
        wv.fg_stroke = Stroke::new(1.0, fg);
        wv.corner_radius = CornerRadius::same(8);
    }
}
