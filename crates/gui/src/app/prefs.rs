/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/prefs.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Application settings (language, theme, interface size), stored  */
/*            in `~/.config/control-panel/settings.json`.                     */
/*                                                                            */
/* ************************************************************************** */

//! Application settings (language, theme, interface size), stored in `~/.config/control-panel/settings.json`.

use crate::{i18n, theme};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// Language code, or `auto` to follow the system language.
    pub language: String,
    pub theme: String,
    /// Interface scale (1.0 = 100 %).
    pub zoom: f32,
    /// Ask GitHub for a new version once a day.
    #[cfg(not(feature = "store"))]
    pub check_updates: bool,
    /// Version the user does not want to hear about.
    #[cfg(not(feature = "store"))]
    pub skip_version: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            language: "auto".into(),
            theme: "midnight".into(),
            zoom: 1.0,
            #[cfg(not(feature = "store"))]
            check_updates: true,
            #[cfg(not(feature = "store"))]
            skip_version: String::new(),
        }
    }
}

pub const ZOOMS: &[f32] = &[0.85, 1.0, 1.15, 1.3, 1.5];

fn path() -> PathBuf {
    cp_platform::paths::config_dir().join("control-panel").join("settings.json")
}

impl Prefs {
    pub fn load() -> Prefs {
        std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let p = path();
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        cp_platform::fsx::write_atomic(&p, &text).map_err(|e| e.to_string())
    }

    /// Make the settings visible: language, fonts (CJK fallback), colours and scale.
    pub fn apply(&self, ctx: &egui::Context) {
        i18n::set(&self.language);
        let l = i18n::lang();
        theme::install_fonts(ctx, l.cjk.then_some(l.code));
        theme::palette::set(&self.theme);
        theme::apply_style(ctx);
        ctx.set_zoom_factor(self.zoom.clamp(0.7, 2.0));
    }
}
