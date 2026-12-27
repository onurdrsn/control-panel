/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/header_tests.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for header rendering and fixing.                     */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for header rendering and fixing.

use super::*;

#[test]
fn rendered_header_is_boxed_and_valid() {
    let h = render(Style::Block, "crates/core/src/lib.rs", "Pure model and analysis.");
    assert!(h.lines().all(|l| l.chars().count() == 80), "{h}");
    assert!(has_header(&h));
    assert!(h.contains("File:    crates/core/src/lib.rs"));
}

#[test]
fn long_purpose_wraps() {
    let p = "word ".repeat(40);
    let h = render(Style::Hash, "Makefile", &p);
    assert!(h.lines().filter(|l| l.contains("word")).count() >= 3);
    assert!(h.lines().all(|l| l.chars().count() == 80));
}

#[test]
fn purpose_comes_from_doc_comment() {
    assert_eq!(purpose_of("//! Live sampler.\n\nfn x() {}").as_deref(), Some("Live sampler."));
    assert_eq!(purpose_of("# x\n# Purpose: build files\n[package]").as_deref(), Some("build files"));
    assert_eq!(purpose_of("fn x() {}"), None);
}

#[test]
fn fix_keeps_shebang_and_replaces_old_hash_header() {
    let out = fix(Style::Hash, "scripts/a.sh", "#!/bin/sh\n# old\n# Purpose: x\nset -e\n", "x");
    assert!(out.starts_with("#!/bin/sh\n# *"));
    assert!(!out.contains("# old"));
    assert!(out.trim_end().ends_with("set -e"));
    assert!(has_header(&out));
}

#[test]
fn fix_xml_goes_after_declaration() {
    let out = fix(Style::Xml, "a.policy", "<?xml version=\"1.0\"?>\n<root/>\n", "policy");
    assert!(out.starts_with("<?xml version=\"1.0\"?>\n<!--"));
    assert!(out.ends_with("<root/>\n"));
}

#[test]
fn xml_purpose_comment_is_used_and_replaced() {
    let src = "<?xml version=\"1.0\"?>\n<!-- Purpose: app icon -->\n<svg/>\n";
    assert_eq!(purpose_of(src).as_deref(), Some("app icon"));
    let out = fix(Style::Xml, "a.svg", src, "app icon");
    assert!(out.starts_with("<?xml version=\"1.0\"?>\n<!-- ="));
    assert!(!out.contains("<!-- Purpose:"));
    assert!(out.ends_with("<svg/>\n"));
    assert!(has_header(&out));
}
