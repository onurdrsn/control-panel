/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/theme/cjk.rs                                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: System fonts with Chinese, Japanese or Korean glyphs (Inter has */
/*            none; they are too large to embed).                             */
/*                                                                            */
/* ************************************************************************** */

//! System fonts with Chinese, Japanese or Korean glyphs (Inter has none; they are too large to embed).

use std::path::PathBuf;

/// Font file for a CJK language code (`zh`, `ja`, `ko`) found on this system.
pub fn find(code: &str) -> Option<PathBuf> {
    candidates(code).into_iter().find(|p| p.is_file())
}

#[cfg(target_os = "linux")]
fn candidates(code: &str) -> Vec<PathBuf> {
    let lang = match code {
        "zh" => "zh-cn",
        other => other,
    };
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", &format!("sans-serif:lang={lang}")])
        .output();
    let mut v: Vec<PathBuf> =
        out.ok().map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim())).into_iter().collect();
    let region = match code {
        "zh" => "SC",
        "ja" => "JP",
        _ => "KR",
    };
    for dir in [
        "/usr/share/fonts/truetype",
        "/usr/share/fonts/opentype/noto",
        "/usr/share/fonts/noto-cjk",
        "/usr/share/fonts/google-noto-cjk",
        "/usr/share/fonts/noto",
    ] {
        for name in [
            format!("NotoSansCJK{}-Regular.otf", region.to_lowercase()),
            "NotoSansCJK-Regular.ttc".to_string(),
            format!("NotoSansCJK{}-VF.otf", region.to_lowercase()),
        ] {
            v.push(PathBuf::from(dir).join(name));
        }
    }
    v
}

#[cfg(target_os = "macos")]
fn candidates(code: &str) -> Vec<PathBuf> {
    let names: &[&str] = match code {
        "zh" => &["/System/Library/Fonts/PingFang.ttc", "/System/Library/Fonts/STHeiti Medium.ttc"],
        "ja" => {
            &["/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc", "/System/Library/Fonts/Hiragino Sans GB.ttc"]
        }
        _ => &["/System/Library/Fonts/AppleSDGothicNeo.ttc"],
    };
    let mut v: Vec<PathBuf> = names.iter().map(PathBuf::from).collect();
    v.push("/System/Library/Fonts/Supplemental/Arial Unicode.ttf".into());
    v
}

#[cfg(windows)]
fn candidates(code: &str) -> Vec<PathBuf> {
    let root = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let names: &[&str] = match code {
        "zh" => &["msyh.ttc", "simsun.ttc"],
        "ja" => &["YuGothM.ttc", "meiryo.ttc", "msgothic.ttc"],
        _ => &["malgun.ttf", "gulim.ttc"],
    };
    names.iter().map(|n| PathBuf::from(&root).join("Fonts").join(n)).collect()
}
