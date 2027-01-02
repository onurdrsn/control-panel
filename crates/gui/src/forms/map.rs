/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/forms/map.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Location window: a slippy map (dark CARTO / OSM tiles) centred  */
/*            on an IP address, with a pin.                                   */
/*                                                                            */
/* ************************************************************************** */

//! Location window: a slippy map (dark CARTO / OSM tiles) centred on an IP address, with a pin.

use super::Out;
use crate::app::{App, Tile};
use crate::theme::*;
use crate::widgets::*;
use cp_core::model::Geo;
use cp_core::parse::geo::tile_xy;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as ic;

/// Light OSM tiles dimmed a little to sit in the dark theme.
const TILE_TINT: Color32 = Color32::from_rgb(200, 204, 212);
const TILE: f32 = 256.0;
const MIN_Z: u8 = 2;
const MAX_Z: u8 = 16;

pub struct MapView {
    pub geo: Geo,
    zoom: u8,
    /// Pan offset in screen pixels from the pin.
    pan: Vec2,
}

impl MapView {
    pub fn new(geo: Geo) -> Self {
        // IP locations are city-level at best: start at a zoom where that is honest.
        let zoom = if geo.city.is_empty() { 5 } else { 10 };
        MapView { geo, zoom, pan: Vec2::ZERO }
    }

    pub fn show(&mut self, ctx: &egui::Context, app: &mut App) -> Out {
        let g = self.geo.clone();
        let sub = format!("{} · {}", g.ip, g.place());
        dialog(ctx, (ic::MAP_PIN, PINK(), "Konum", &sub), 760.0, |ui| {
            self.canvas(ui, app);
            ui.add_space(8.0);
            info(ui, &g);
            Reply::Keep
        })
        .into()
    }

    fn zoom_to(&mut self, z: u8) {
        let z = z.clamp(MIN_Z, MAX_Z);
        let f = 2f32.powi(i32::from(z) - i32::from(self.zoom));
        self.pan *= f;
        self.zoom = z;
    }

    fn canvas(&mut self, ui: &mut Ui, app: &mut App) {
        let size = Vec2::new(ui.available_width(), 420.0);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
        self.pan += resp.drag_delta();
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 8.0 {
                self.zoom_to(if scroll > 0.0 { self.zoom + 1 } else { self.zoom.saturating_sub(1) });
            }
        }
        if resp.double_clicked() {
            self.zoom_to(self.zoom + 1);
        }
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::same(10), WELL());
        let (fx, fy) = tile_xy(self.geo.lat, self.geo.lon, self.zoom);
        let pin = rect.center() + self.pan;
        let origin = pin - Vec2::new(fx as f32 * TILE, fy as f32 * TILE);
        self.tiles(ui, app, rect, origin);
        draw_pin(&painter, pin);
        self.controls(ui, rect);
        let attr = cp_platform::geo::ATTRIBUTION;
        let g = painter.layout_no_wrap(crate::i18n::t(attr), font(10.0, medium()), DIM());
        let at = rect.right_bottom() - g.size() - Vec2::new(8.0, 6.0);
        painter.rect_filled(
            Rect::from_min_size(at - Vec2::splat(3.0), g.size() + Vec2::splat(6.0)),
            CornerRadius::same(4),
            BG().gamma_multiply(0.8),
        );
        painter.galley(at, g, DIM());
    }

    /// Draw (and request) every tile that intersects the viewport.
    fn tiles(&self, ui: &Ui, app: &mut App, rect: Rect, origin: Pos2) {
        let n = 1i64 << self.zoom;
        let x0 = ((rect.left() - origin.x) / TILE).floor() as i64;
        let x1 = ((rect.right() - origin.x) / TILE).floor() as i64;
        let y0 = (((rect.top() - origin.y) / TILE).floor() as i64).max(0);
        let y1 = (((rect.bottom() - origin.y) / TILE).floor() as i64).min(n - 1);
        let painter = ui.painter_at(rect);
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let key = (self.zoom, tx.rem_euclid(n) as u32, ty as u32);
                let min = origin + Vec2::new(tx as f32 * TILE, ty as f32 * TILE);
                let r = Rect::from_min_size(min, Vec2::splat(TILE));
                match app.tile(key) {
                    Some(Tile::Ready(tex)) => {
                        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                        painter.image(tex.id(), r, uv, TILE_TINT);
                    }
                    Some(Tile::Failed) => {
                        painter.rect_stroke(
                            r.shrink(0.5),
                            0,
                            Stroke::new(1.0, LINE()),
                            egui::StrokeKind::Inside,
                        );
                    }
                    _ => {
                        painter.rect_filled(r.shrink(1.0), 0, CARD().gamma_multiply(0.6));
                    }
                }
            }
        }
    }

    fn controls(&mut self, ui: &mut Ui, rect: Rect) {
        let area = Rect::from_min_size(rect.left_top() + Vec2::splat(10.0), Vec2::new(36.0, 116.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
        child.vertical(|ui| {
            for (glyph, tip, dz) in [(ic::PLUS, "Yakınlaştır", 1i8), (ic::MINUS, "Uzaklaştır", -1)] {
                if icon_button(ui, glyph, tip, STRONG(), true).clicked() {
                    self.zoom_to(self.zoom.saturating_add_signed(dz));
                }
            }
            if icon_button(ui, ic::CROSSHAIR, "Konuma dön", STRONG(), true).clicked() {
                self.pan = Vec2::ZERO;
            }
        });
    }
}

fn draw_pin(p: &egui::Painter, at: Pos2) {
    p.circle_filled(at, 26.0, PINK().gamma_multiply(0.12));
    p.circle_stroke(at, 26.0, Stroke::new(1.0, PINK().gamma_multiply(0.5)));
    let head = at - Vec2::new(0.0, 22.0);
    p.add(egui::Shape::convex_polygon(
        vec![at, head + Vec2::new(-8.0, 6.0), head + Vec2::new(8.0, 6.0)],
        PINK(),
        Stroke::NONE,
    ));
    p.circle_filled(head, 10.0, PINK());
    p.circle_filled(head, 4.0, STRONG());
    p.circle_filled(at, 3.0, STRONG());
}

fn info(ui: &mut Ui, g: &Geo) {
    let rows = [
        ("IP adresi", g.ip.clone()),
        (
            "Ülke",
            format!(
                "{} {}",
                g.country,
                if g.country_code.is_empty() { String::new() } else { format!("({})", g.country_code) }
            ),
        ),
        (
            "Bölge / şehir",
            [g.region.as_str(), g.city.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
        ),
        ("Koordinat", format!("{:.4}, {:.4}", g.lat, g.lon)),
        ("Kurum / ISS", g.org.clone()),
        ("ASN", g.asn.clone()),
        ("Tür", g.kind.clone()),
        ("Kaynak", g.source.clone()),
    ];
    card(ui, |ui| {
        egui::Grid::new("geo-info").num_columns(4).spacing([18.0, 6.0]).show(ui, |ui| {
            for (i, (k, v)) in rows.iter().filter(|(_, v)| !v.trim().is_empty()).enumerate() {
                ui.label(RichText::new(tr(*k)).family(semibold()).size(12.0).color(DIM()));
                ui.label(RichText::new(tr(v)).size(12.5).color(TEXT()));
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    });
    note(
        ui,
        ic::INFO,
        FAINT(),
        "IP konumu yaklaşıktır (genellikle şehir veya ISS merkezi); \
         VPN/proxy kullanan saldırganlar farklı görünebilir.",
    );
}
