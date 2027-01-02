/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/theme/fonts.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Embedded typography: Inter (UI), JetBrains Mono (code) and      */
/*            Phosphor icons (regular + fill).                                */
/*                                                                            */
/* ************************************************************************** */

//! Embedded typography: Inter (UI), JetBrains Mono (code) and Phosphor icons (regular + fill).
//!
//! Fonts are compiled into the binary, so the UI looks identical on every OS
//! regardless of what the system provides. `make install` additionally places
//! them in the user font directory for other applications.

use eframe::egui::{FontData, FontDefinitions, FontFamily, FontTweak};
use std::sync::Arc;

const INTER_REGULAR: &[u8] = include_bytes!("../../../../assets/fonts/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../../../../assets/fonts/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../../../assets/fonts/Inter-SemiBold.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../../../../assets/fonts/Inter-Bold.ttf");
const MONO_REGULAR: &[u8] = include_bytes!("../../../../assets/fonts/JetBrainsMono-Regular.ttf");
const MONO_BOLD: &[u8] = include_bytes!("../../../../assets/fonts/JetBrainsMono-Bold.ttf");

fn data(bytes: &'static [u8]) -> Arc<FontData> {
    Arc::new(FontData::from_static(bytes).tweak(FontTweak { y_offset_factor: 0.0, ..Default::default() }))
}

/// Register every family and make Inter / JetBrains Mono the defaults; for Chinese, Japanese and
/// Korean a system font is added as the last fallback of every family.
pub fn install(ctx: &eframe::egui::Context, cjk: Option<&str>) {
    let mut f = definitions();
    if let Some(bytes) = cjk.and_then(super::cjk::find).and_then(|p| std::fs::read(p).ok()) {
        f.font_data.insert("cjk".into(), Arc::new(FontData::from_owned(bytes)));
        for fam in f.families.values_mut() {
            fam.push("cjk".into());
        }
    }
    ctx.set_fonts(f);
}

pub fn definitions() -> FontDefinitions {
    let mut f = FontDefinitions::default();
    for (name, bytes) in [
        ("inter", INTER_REGULAR),
        ("inter-medium", INTER_MEDIUM),
        ("inter-semibold", INTER_SEMIBOLD),
        ("inter-bold", INTER_BOLD),
        ("mono", MONO_REGULAR),
        ("mono-bold", MONO_BOLD),
    ] {
        f.font_data.insert(name.into(), data(bytes));
    }
    let fallback: Vec<String> = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let chain = |first: &str| -> Vec<String> {
        std::iter::once(first.to_string()).chain(fallback.iter().cloned()).collect()
    };
    f.families.insert(FontFamily::Proportional, chain("inter"));
    let mut mono = vec!["mono".to_string(), "inter".to_string()];
    mono.extend(f.families.get(&FontFamily::Monospace).cloned().unwrap_or_default());
    f.families.insert(FontFamily::Monospace, mono);
    egui_phosphor::add_to_fonts(&mut f, egui_phosphor::Variant::Regular);
    for (fam, first) in [
        ("medium", "inter-medium"),
        ("semibold", "inter-semibold"),
        ("bold", "inter-bold"),
        ("mono-bold", "mono-bold"),
    ] {
        let mut v = chain(first);
        v.insert(1, "phosphor".into());
        f.families.insert(FontFamily::Name(fam.into()), v);
    }
    egui_phosphor::add_font_bytes_as_family(
        &mut f,
        "phosphor-fill",
        egui_phosphor::Variant::Fill.font_bytes(),
    );
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_are_registered_with_icons_second() {
        let f = definitions();
        let p = &f.families[&FontFamily::Proportional];
        assert_eq!(p[0], "inter");
        assert_eq!(p[1], "phosphor");
        for n in ["medium", "semibold", "bold", "phosphor-fill"] {
            assert!(f.families.contains_key(&FontFamily::Name(n.into())), "{n}");
        }
        assert_eq!(f.families[&FontFamily::Monospace][0], "mono");
    }
}
