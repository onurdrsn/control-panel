/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/lexer_tests.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for the norm lexer.                                  */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for the norm lexer.

use super::*;

#[test]
fn masks_comments_and_strings() {
    let m = code_mask("let a = \"{ fn x() }\"; // fn y() {\n/* { */ let b = '{'; let c: &'a str = r#\"}\"#;");
    assert!(!m.contains("fn x") && !m.contains("fn y"));
    assert_eq!(m.matches('{').count(), 0);
    assert_eq!(m.matches('}').count(), 0);
    assert!(m.contains("&'a str"), "lifetimes must survive: {m}");
    assert_eq!(m.lines().count(), 2);
}

#[test]
fn nested_block_comments() {
    assert_eq!(code_mask("/* a /* b */ c */x").trim(), "x");
}

#[test]
fn finds_functions_and_body_length() {
    let src = "fn a() {\n    1;\n    2;\n}\n\ntrait T {\n    fn decl(&self);\n    fn def(&self) { }\n}\nfn b<F: \
        Fn() -> u8>(f: [u8; 2]) -> u8 { f[0] }\n";
    let f = functions(src);
    let names: Vec<&str> = f.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["a", "def", "b"]);
    assert_eq!((f[0].line, f[0].body_lines), (1, 2));
    assert_eq!(f[1].body_lines, 0);
}

#[test]
fn ignores_fn_inside_identifiers_and_strings() {
    let f = functions("fn real() {}\nlet dfn = 1; let s = \"fn fake() {}\";\n");
    assert_eq!(f.len(), 1);
}
