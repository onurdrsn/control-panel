/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/geo.rs                                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: IP locations and map tiles: looked up in the background, kept   */
/*            for the whole session.                                          */
/*                                                                            */
/* ************************************************************************** */

//! IP locations and map tiles: looked up in the background, kept for the whole session.

use super::{App, Job, Msg};
use cp_core::model::Geo;
use eframe::egui;

pub type TileKey = (u8, u32, u32);

/// A map tile: being fetched, ready to draw, or unavailable.
pub enum Tile {
    Loading,
    Ready(egui::TextureHandle),
    Failed,
}

/// Decode a PNG tile into an egui image.
pub fn decode_png(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    let px = &buf[..info.buffer_size()];
    let size = [info.width as usize, info.height as usize];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px.chunks(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    (rgba.len() == size[0] * size[1] * 4).then(|| egui::ColorImage::from_rgba_unmultiplied(size, &rgba))
}

impl App {
    /// Look up the given addresses in the background (each at most once per session).
    pub fn locate<'a>(&mut self, ips: impl IntoIterator<Item = &'a str>) {
        let todo: Vec<String> = ips
            .into_iter()
            .filter(|ip| {
                !ip.is_empty() && !self.geo.contains_key(*ip) && self.geo_asked.insert(ip.to_string())
            })
            .map(String::from)
            .collect();
        if !todo.is_empty() {
            self.jobs.spawn(Job::Geo, move || {
                let mut found = cp_platform::geo::lookup(&todo);
                for ip in todo {
                    // Unknown (offline / private / not found): remembered as an empty entry.
                    found.entry(ip.clone()).or_insert_with(|| Geo { ip, ..Default::default() });
                }
                Msg::Geo(found)
            });
        }
    }

    /// Tile state, requesting it when first seen.
    pub fn tile(&mut self, key: TileKey) -> Option<&Tile> {
        if let std::collections::hash_map::Entry::Vacant(e) = self.tiles.entry(key) {
            e.insert(Tile::Loading);
            self.jobs.spawn(Job::Tile, move || Msg::Tile(key, cp_platform::geo::tile(key.0, key.1, key.2)));
        }
        self.tiles.get(&key)
    }

    pub(super) fn tile_arrived(&mut self, ctx: &egui::Context, key: TileKey, bytes: Option<Vec<u8>>) {
        let img = bytes.as_deref().and_then(decode_png);
        let t = match img {
            Some(i) => {
                Tile::Ready(ctx.load_texture(format!("tile-{key:?}"), i, egui::TextureOptions::LINEAR))
            }
            None => Tile::Failed,
        };
        self.tiles.insert(key, t);
    }
}
