/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/walk.rs                                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Repository traversal: which files the norm applies to and with  */
/*            which comment style.                                            */
/*                                                                            */
/* ************************************************************************** */

//! Repository traversal: which files the norm applies to and with which comment style.

use crate::header::Style;
use std::path::{Path, PathBuf};

const SKIP_DIRS: &[&str] = &["target", ".git", "fonts", "node_modules", "graphify-out", ".claude", "build"];

/// Comment style for a file, or None when the file is not subject to the norm.
pub fn style_of(p: &Path) -> Option<Style> {
    let name = p.file_name()?.to_string_lossy();
    if matches!(name.as_ref(), "Makefile" | "CMakeLists.txt" | ".gitignore") {
        return Some(Style::Hash);
    }
    if name == "Cargo.lock" {
        return None;
    }
    match p.extension()?.to_string_lossy().as_ref() {
        "rs" => Some(Style::Block),
        "toml" | "sh" | "ps1" | "yml" | "yaml" | "desktop" | "cmake" => Some(Style::Hash),
        "policy" | "svg" | "xml" | "plist" => Some(Style::Xml),
        _ => None,
    }
}

/// All norm-relevant files under `root`, sorted.
pub fn files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    visit(root, &mut out);
    out.sort();
    out
}

fn visit(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        if style_of(dir).is_some() {
            out.push(dir.to_path_buf());
        }
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                visit(&p, out);
            }
        } else if style_of(&p).is_some() {
            out.push(p);
        }
    }
}

/// Path shown in headers and reports: relative to `root`, with `/` separators.
pub fn display(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_by_name_and_extension() {
        assert_eq!(style_of(Path::new("a/b.rs")), Some(Style::Block));
        assert_eq!(style_of(Path::new("Makefile")), Some(Style::Hash));
        assert_eq!(style_of(Path::new("x/CMakeLists.txt")), Some(Style::Hash));
        assert_eq!(style_of(Path::new("p.policy")), Some(Style::Xml));
        assert_eq!(style_of(Path::new("README.md")), None);
        assert_eq!(style_of(Path::new("Cargo.lock")), None);
    }

    #[test]
    fn display_is_relative_with_slashes() {
        assert_eq!(display(Path::new("/r"), Path::new("/r/crates/a.rs")), "crates/a.rs");
    }
}
