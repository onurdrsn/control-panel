/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/theme/palette.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Colour themes: every colour of the interface comes from the     */
/*            active palette.                                                 */
/*                                                                            */
/* ************************************************************************** */

//! Colour themes: every colour of the interface comes from the active palette.

use eframe::egui::Color32;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy)]
pub struct Palette {
    /// Stable id stored in the settings file.
    pub id: &'static str,
    /// Shown name (Turkish source, translated like every other text).
    pub name: &'static str,
    pub dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub card_hi: Color32,
    pub well: Color32,
    pub line: Color32,
    pub text: Color32,
    pub strong: Color32,
    pub dim: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub teal: Color32,
    pub violet: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub pink: Color32,
}

const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Shared accent sets: bright ones read on dark backgrounds, deep ones on light backgrounds.
const fn dark(id: &'static str, name: &'static str, base: [Color32; 10]) -> Palette {
    let [bg, panel, card, card_hi, well, line, text, strong, dim, faint] = base;
    Palette {
        id,
        name,
        dark: true,
        bg,
        panel,
        card,
        card_hi,
        well,
        line,
        text,
        strong,
        dim,
        faint,
        accent: c(56, 189, 248),
        teal: c(45, 212, 191),
        violet: c(167, 139, 250),
        green: c(34, 197, 94),
        amber: c(245, 158, 11),
        red: c(239, 68, 68),
        pink: c(236, 72, 153),
    }
}

const fn light(id: &'static str, name: &'static str, base: [Color32; 10]) -> Palette {
    let p = dark(id, name, base);
    Palette {
        dark: false,
        accent: c(2, 132, 199),
        teal: c(13, 148, 136),
        violet: c(124, 58, 237),
        green: c(22, 163, 74),
        amber: c(202, 111, 4),
        red: c(220, 38, 38),
        pink: c(219, 39, 119),
        ..p
    }
}

pub const THEMES: &[Palette] = &[
    dark(
        "midnight",
        "Gece mavisi",
        [
            c(8, 12, 22),
            c(12, 18, 32),
            c(17, 25, 44),
            c(23, 33, 58),
            c(6, 9, 17),
            c(32, 44, 74),
            c(218, 225, 240),
            c(245, 248, 255),
            c(132, 146, 180),
            c(86, 100, 134),
        ],
    ),
    dark(
        "graphite",
        "Grafit",
        [
            c(17, 17, 19),
            c(24, 24, 27),
            c(32, 32, 36),
            c(42, 42, 47),
            c(12, 12, 14),
            c(58, 58, 64),
            c(228, 228, 231),
            c(250, 250, 250),
            c(161, 161, 170),
            c(113, 113, 122),
        ],
    ),
    dark(
        "nord",
        "Kuzey",
        [
            c(36, 41, 51),
            c(46, 52, 64),
            c(59, 66, 82),
            c(67, 76, 94),
            c(31, 35, 44),
            c(76, 86, 106),
            c(216, 222, 233),
            c(236, 239, 244),
            c(160, 170, 190),
            c(118, 128, 150),
        ],
    ),
    Palette {
        accent: c(189, 147, 249),
        violet: c(255, 121, 198),
        teal: c(139, 233, 253),
        green: c(80, 250, 123),
        amber: c(255, 184, 108),
        red: c(255, 85, 85),
        pink: c(255, 121, 198),
        ..dark(
            "dracula",
            "Gece moru",
            [
                c(30, 31, 41),
                c(40, 42, 54),
                c(50, 52, 68),
                c(61, 64, 83),
                c(25, 26, 34),
                c(68, 71, 90),
                c(232, 232, 226),
                c(248, 248, 242),
                c(168, 172, 200),
                c(118, 124, 160),
            ],
        )
    },
    Palette {
        accent: c(52, 211, 153),
        teal: c(94, 234, 212),
        ..dark(
            "forest",
            "Orman",
            [
                c(10, 20, 16),
                c(14, 28, 22),
                c(20, 38, 30),
                c(27, 50, 40),
                c(7, 15, 12),
                c(36, 64, 51),
                c(214, 232, 222),
                c(240, 250, 244),
                c(130, 165, 148),
                c(86, 118, 102),
            ],
        )
    },
    Palette {
        accent: c(0, 200, 255),
        green: c(0, 230, 118),
        amber: c(255, 196, 0),
        red: c(255, 82, 82),
        ..dark(
            "contrast",
            "Yüksek karşıtlık",
            [
                c(0, 0, 0),
                c(8, 8, 8),
                c(18, 18, 18),
                c(30, 30, 30),
                c(0, 0, 0),
                c(140, 140, 140),
                c(255, 255, 255),
                c(255, 255, 255),
                c(220, 220, 220),
                c(175, 175, 175),
            ],
        )
    },
    light(
        "light",
        "Aydınlık",
        [
            c(244, 246, 250),
            c(255, 255, 255),
            c(255, 255, 255),
            c(238, 242, 248),
            c(232, 236, 243),
            c(214, 220, 232),
            c(30, 41, 59),
            c(15, 23, 42),
            c(84, 98, 122),
            c(122, 136, 160),
        ],
    ),
    light(
        "sand",
        "Kum",
        [
            c(247, 243, 234),
            c(253, 250, 243),
            c(255, 252, 245),
            c(243, 236, 222),
            c(238, 231, 216),
            c(222, 210, 188),
            c(59, 50, 38),
            c(33, 27, 19),
            c(110, 96, 76),
            c(150, 135, 112),
        ],
    ),
];

static ACTIVE: AtomicUsize = AtomicUsize::new(0);

pub fn active() -> &'static Palette {
    &THEMES[ACTIVE.load(Ordering::Relaxed).min(THEMES.len() - 1)]
}

/// Switch the theme by id; unknown ids keep the default.
pub fn set(id: &str) {
    ACTIVE.store(THEMES.iter().position(|t| t.id == id).unwrap_or(0), Ordering::Relaxed);
}
