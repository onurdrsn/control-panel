/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/i18n/mod.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Translation catalog check: every interface string of the code   */
/*            is translated in every language.                                */
/*                                                                            */
/* ************************************************************************** */

//! Translation catalog check: every interface string of the code is translated in every language.
//!
//! `crates/gui/i18n/<lang>.json` holds `{ "section": { "camelCaseId": "text" } }`, grouped by the part
//! of the code a text comes from (`"guiPages": { "services": "Servisler" }`). `tr.json` has the Turkish
//! text the code shows; every other language translates the same ids. `--i18n-sync` gives new texts
//! an id (empty in the other languages, so the check reports them until translated) and drops the
//! ones that left the code.

mod ids;
mod json;
mod select;
mod strings;

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

const CRATES: &[&str] = &["gui", "core", "platform", "helper"];
const DIR: &str = "crates/gui/i18n";

/// (section, Turkish text) in source order.
pub type Keys = Vec<(String, String)>;

fn sources(root: &Path) -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    for c in CRATES {
        let src = root.join("crates").join(c).join("src");
        for p in crate::walk::files(&src) {
            let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if n.ends_with(".rs") && !n.ends_with("_tests.rs") && n != "tests.rs" {
                v.push((section(c, &src, &p), p));
            }
        }
    }
    v
}

/// `gui/pages/security` for `crates/gui/src/pages/security/ports.rs`; `core/lib` for top-level files.
fn section(krate: &str, src: &Path, p: &Path) -> String {
    let rel = p.strip_prefix(src).unwrap_or(p);
    let dirs: Vec<String> =
        rel.parent().into_iter().flatten().take(2).map(|d| d.to_string_lossy().into()).collect();
    match dirs.is_empty() {
        true => format!("{krate}/{}", rel.file_stem().map(|s| s.to_string_lossy()).unwrap_or_default()),
        false => format!("{krate}/{}", dirs.join("/")),
    }
}

/// A source file with the line ends the compiler sees: git on Windows checks out CRLF.
fn source(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok().map(|t| t.replace("\r\n", "\n"))
}

/// Interface strings of the code as catalog keys, in source order, without duplicates.
pub fn keys(root: &Path) -> Keys {
    let lits: Vec<(String, String)> = sources(root)
        .into_iter()
        .filter_map(|(sec, p)| Some((sec, source(&p)?)))
        .flat_map(|(sec, s)| strings::literals(&s).into_iter().map(move |(t, _)| (sec.clone(), t)))
        .collect();
    let ignore = read_lines(&root.join(DIR).join("ignore.txt"));
    let include = read_lines(&root.join(DIR).join("include.txt"));
    // English of the texts that are always selected (a Turkish letter), so the result does not depend on itself.
    let en = json::map(&root.join(DIR).join("en.json"));
    let tr = json::read(&root.join(DIR).join("tr.json")).unwrap_or_default();
    let english: Vec<&str> = tr
        .iter()
        .filter(|(_, t)| select::turkish(t))
        .filter_map(|(id, _)| en.get(id).map(String::as_str))
        .collect();
    let vocab = select::vocabulary(lits.iter().map(|(_, t)| t.as_str()), &include, english.into_iter());
    let mut seen = HashSet::new();
    lits.into_iter()
        .map(|(sec, s)| (sec, select::key(&s)))
        .filter(|(_, k)| {
            let e = escape(k);
            include.contains(&e) || select::is_text(&k.replace("{}", " "), &vocab) && !ignore.contains(&e)
        })
        .filter(|(_, k)| seen.insert(k.clone()))
        .collect()
}

/// One line per entry in ignore.txt / include.txt.
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r")
}

fn read_lines(p: &Path) -> Vec<String> {
    std::fs::read_to_string(p).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default()
}

/// Every language file except `tr.json`, the source.
fn languages(root: &Path) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = std::fs::read_dir(root.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| Some((p.file_stem()?.to_string_lossy().into_owned(), p)))
        .filter(|(l, _)| l != "tr")
        .collect();
    v.sort();
    v
}

fn placeholders(s: &str) -> usize {
    select::key(s).matches("{}").count()
}

/// Problems as printable lines (empty when every language is complete).
pub fn check(root: &Path) -> Vec<String> {
    let tr_path = root.join(DIR).join("tr.json");
    let tr = match json::read(&tr_path) {
        Ok(t) => t,
        Err(e) => return vec![format!("{DIR}/tr.json: [i18n] {e}")],
    };
    let known: HashSet<&str> = tr.iter().map(|(_, t)| t.as_str()).collect();
    let mut out: Vec<String> = keys(root)
        .iter()
        .filter(|(_, k)| !known.contains(k.as_str()))
        .map(|(_, k)| {
            format!("{DIR}/tr.json: [i18n] not in the catalog, run `make i18n-sync`: {}", escape(k))
        })
        .collect();
    for (lang, path) in languages(root) {
        out.extend(check_language(&format!("{DIR}/{lang}.json"), &path, &tr));
    }
    out
}

fn check_language(file: &str, path: &Path, tr: &[(String, String)]) -> Vec<String> {
    let have = match json::read(path) {
        Ok(t) => t.into_iter().collect::<std::collections::HashMap<_, _>>(),
        Err(e) => return vec![format!("{file}: [i18n] {e}")],
    };
    let mut out = Vec::new();
    for (id, k) in tr {
        match have.get(id) {
            None => out.push(format!("{file}: [i18n] missing id, run `make i18n-sync`: {id}")),
            Some(t) if t.trim().is_empty() => {
                out.push(format!("{file}: [i18n] missing translation: {id} ({})", escape(k)))
            }
            Some(t) if placeholders(k) != placeholders(t) => {
                out.push(format!("{file}: [i18n] placeholders differ: {id}"))
            }
            Some(_) => {}
        }
    }
    out
}

/// Rewrite every language file with the code's texts, grouped by section, keeping ids and translations.
pub fn sync(root: &Path) -> std::io::Result<usize> {
    let tr_path = root.join(DIR).join("tr.json");
    let old_tr = json::read(&tr_path).unwrap_or_default();
    let by_text: std::collections::HashMap<&str, &str> =
        old_tr.iter().map(|(id, t)| (t.as_str(), id.as_str())).collect();
    let code = keys(root);
    // Texts that kept their id first, so a new id never takes the name of an existing one.
    let mut used: HashSet<String> =
        code.iter().filter_map(|(_, k)| by_text.get(k.as_str())).map(|id| id.to_string()).collect();
    let entries: Vec<(String, String, String)> = code
        .into_iter()
        .map(|(sec, k)| {
            let id = by_text.get(k.as_str()).map_or_else(|| ids::new_id(&k, &mut used), |id| id.to_string());
            (ids::section(&sec), id, k)
        })
        .collect();
    write(&tr_path, &entries, |_, k| k.to_string())?;
    for (_, path) in languages(root) {
        let old = json::map(&path);
        write(&path, &entries, |id, _| old.get(id).cloned().unwrap_or_default())?;
    }
    Ok(entries.len())
}

fn write(
    path: &Path,
    entries: &[(String, String, String)],
    text: impl Fn(&str, &str) -> String,
) -> std::io::Result<()> {
    let values: Vec<String> = entries.iter().map(|(_, id, k)| text(id, k)).collect();
    let mut groups: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
    for ((sec, id, _), t) in entries.iter().zip(&values) {
        groups.entry(sec).or_default().push((id, t));
    }
    std::fs::write(path, json::write(&groups))
}
