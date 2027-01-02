/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/i18n/mod.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Interface translation. The code is written in Turkish; every    */
/*            text shown on screen goes through                               */
/*                                                                            */
/* ************************************************************************** */

//! Interface translation. The code is written in Turkish; every text shown on screen goes through
//! [`tr`], which looks it up in the active language (exact strings, then `{}` templates for text
//! built at run time) and falls back to the original. Data from the system is left as it is.

mod catalog;
pub mod langs;
mod missing;

pub use langs::{LANGS, Lang};

use catalog::Catalog;
use eframe::egui::{RichText, WidgetText};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static CATALOGS: OnceLock<Vec<OnceLock<Catalog>>> = OnceLock::new();

thread_local! {
    static MEMO: RefCell<(usize, HashMap<String, String>)> = RefCell::new((0, HashMap::new()));
}

pub fn lang() -> &'static Lang {
    &LANGS[ACTIVE.load(Ordering::Relaxed).min(LANGS.len() - 1)]
}

/// Switch language by code (`"auto"` or unknown codes pick the system language).
pub fn set(code: &str) {
    let code = if code == "auto" { system() } else { code };
    let i = LANGS.iter().position(|l| l.code == code).unwrap_or(0);
    ACTIVE.store(i, Ordering::Relaxed);
}

/// The system's preferred language among the supported ones (English when none matches).
pub fn system() -> &'static str {
    sys_locale::get_locales().find_map(|l| langs::for_locale(&l)).unwrap_or("en")
}

fn catalog(i: usize) -> &'static Catalog {
    let all = CATALOGS.get_or_init(|| LANGS.iter().map(|_| OnceLock::new()).collect());
    all[i].get_or_init(|| Catalog::build(LANGS[0].json, LANGS[i].json))
}

/// Translate one text to the active language.
pub fn t(s: &str) -> String {
    let i = ACTIVE.load(Ordering::Relaxed);
    if i == 0 || s.trim().is_empty() {
        return s.to_string();
    }
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.0 != i || m.1.len() > 20_000 {
            *m = (i, HashMap::new());
        }
        if let Some(hit) = m.1.get(s) {
            return hit.clone();
        }
        let out = lookup(catalog(i), &LANGS[i], s, 0);
        missing::note(s, &out);
        m.1.insert(s.to_string(), out.clone());
        out
    })
}

fn lookup(c: &Catalog, l: &Lang, s: &str, depth: u8) -> String {
    if let Some(x) = c.exact(s) {
        return x.to_string();
    }
    if let Some(d) = date(l, s) {
        return d;
    }
    if depth < 3
        && let Some((out, caps)) = c.template(s)
    {
        let caps: Vec<String> = caps.iter().map(|x| lookup(c, l, x, depth + 1)).collect();
        return catalog::fill(out, &caps);
    }
    if let Some((icon, rest)) = split_icon(s) {
        return format!("{icon}{}", lookup(c, l, rest, depth));
    }
    if depth < 3
        && let Some(sep) = ['\n', '·'].into_iter().find(|x| s.contains(*x))
    {
        return s
            .split(sep)
            .map(|p| padded(p, |x| lookup(c, l, x, depth + 1)))
            .collect::<Vec<_>>()
            .join(&sep.to_string());
    }
    s.to_string()
}

/// Translate the text between the leading and trailing spaces of `p`.
fn padded(p: &str, f: impl Fn(&str) -> String) -> String {
    let core = p.trim();
    if core.is_empty() {
        return p.to_string();
    }
    let at = p.find(core).unwrap_or(0);
    format!("{}{}{}", &p[..at], f(core), &p[at + core.len()..])
}

/// `85` → `%85` in Turkish, `85%` elsewhere.
pub fn percent(n: impl std::fmt::Display) -> String {
    match lang().code {
        "tr" => format!("%{n}"),
        "fr" | "de" => format!("{n}\u{a0}%"),
        _ => format!("{n}%"),
    }
}

/// `"\u{e001}  Servisler"` → (`"\u{e001}  "`, `"Servisler"`): icon-font glyphs and spaces in front.
fn split_icon(s: &str) -> Option<(&str, &str)> {
    let icon = |c: char| ('\u{e000}'..='\u{f8ff}').contains(&c) || c.is_whitespace() || "→•".contains(c);
    let at = s.char_indices().find(|(_, c)| !icon(*c)).map(|(i, _)| i)?;
    (at > 0).then(|| s.split_at(at))
}

/// `29 Ara 19:13` / `3 Oca 2025`: dates written with a Turkish month abbreviation.
fn date(l: &Lang, s: &str) -> Option<String> {
    let mut w = s.splitn(3, ' ');
    let (day, month, rest) = (w.next()?, w.next()?, w.next()?);
    if day.is_empty() || day.len() > 2 || !day.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let m = langs::TURKISH.month_index(month)?;
    Some(format!("{day} {} {rest}", l.month(m)))
}

/// Anything that can carry interface text.
pub trait Tr {
    type Out;
    fn tr(self) -> Self::Out;
}

impl Tr for &str {
    type Out = String;
    fn tr(self) -> String {
        t(self)
    }
}

impl Tr for String {
    type Out = String;
    fn tr(self) -> String {
        t(&self)
    }
}

impl Tr for &String {
    type Out = String;
    fn tr(self) -> String {
        t(self)
    }
}

impl Tr for &&str {
    type Out = String;
    fn tr(self) -> String {
        t(self)
    }
}

/// Styled text is translated where it is built (`title`, `dim`, …).
impl Tr for RichText {
    type Out = RichText;
    fn tr(self) -> RichText {
        self
    }
}

impl Tr for WidgetText {
    type Out = WidgetText;
    fn tr(self) -> WidgetText {
        self
    }
}

pub fn tr<T: Tr>(x: T) -> T::Out {
    x.tr()
}

#[cfg(test)]
#[path = "i18n_tests.rs"]
mod tests;
