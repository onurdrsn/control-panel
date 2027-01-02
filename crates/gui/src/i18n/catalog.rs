/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/i18n/catalog.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: One language's catalog: exact strings and `{}` templates, built */
/*            from the embedded line files.                                   */
/*                                                                            */
/* ************************************************************************** */

//! One language's catalog: exact strings and `{}` templates, joined from `tr.json` and the language file.

use std::collections::HashMap;

pub struct Template {
    /// Literal pieces around the placeholders (`parts.len() == holes + 1`).
    parts: Vec<&'static str>,
    out: &'static str,
    weight: usize,
}

#[derive(Default)]
pub struct Catalog {
    exact: HashMap<&'static str, &'static str>,
    templates: Vec<Template>,
}

/// `id → text` with the sections merged (ids are unique across the file).
fn flat(json: &str) -> HashMap<String, String> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let groups = v.as_object().into_iter().flatten().flat_map(|(_, g)| g.as_object().into_iter().flatten());
    groups.map(|(id, t)| (id.clone(), t.as_str().unwrap_or_default().to_string())).collect()
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Letters outside placeholders: templates without words would match almost anything.
fn letters(parts: &[&str]) -> usize {
    parts.iter().map(|p| p.chars().filter(|c| c.is_alphabetic()).count()).sum()
}

impl Catalog {
    /// From two grouped catalog files with the same ids, `{ "section": { "id": "text" } }`: the Turkish
    /// one (the text the code shows) and the target language.
    pub fn build(turkish: &str, target: &str) -> Catalog {
        let (src, dst) = (flat(turkish), flat(target));
        let mut c = Catalog::default();
        for (id, k) in src {
            let Some(t) = dst.get(&id).filter(|t| !t.trim().is_empty()) else { continue };
            let (k, t) = (leak(k), leak(t.clone()));
            if !k.contains("{}") {
                c.exact.insert(k, t);
                continue;
            }
            let parts: Vec<&'static str> = k.split("{}").collect();
            let weight = letters(&parts);
            if weight >= 2 {
                c.templates.push(Template { parts, out: t, weight });
            }
        }
        c.templates.sort_by_key(|t| std::cmp::Reverse(t.weight));
        c
    }

    pub fn exact(&self, s: &str) -> Option<&'static str> {
        self.exact.get(s).copied()
    }

    /// The most specific template matching `s`, with the text of each placeholder.
    pub fn template(&self, s: &str) -> Option<(&'static str, Vec<String>)> {
        self.templates.iter().find_map(|t| captures(&t.parts, s).map(|c| (t.out, c)))
    }
}

/// Split `s` along the literal parts; `None` when they do not all occur in order.
fn captures(parts: &[&str], s: &str) -> Option<Vec<String>> {
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !s.starts_with(first) || !s.ends_with(last) || s.len() < first.len() + last.len() {
        return None;
    }
    let end = s.len() - last.len();
    let (mut pos, mut caps) = (first.len(), Vec::with_capacity(parts.len() - 1));
    for p in &parts[1..parts.len() - 1] {
        let at = if p.is_empty() { pos } else { pos + s.get(pos..end)?.find(p)? };
        caps.push(s[pos..at].to_string());
        pos = at + p.len();
    }
    caps.push(s.get(pos..end)?.to_string());
    Some(caps)
}

/// Put the captures into a translation: `{}` in order, or `{0}`, `{1}`… by index.
pub fn fill(out: &str, caps: &[String]) -> String {
    let (mut s, mut next, mut rest) = (String::with_capacity(out.len() + 16), 0usize, out);
    while let Some(i) = rest.find('{') {
        s.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(j) = after.find('}') else {
            s.push_str(&rest[i..]);
            return s;
        };
        let idx = if j == 0 { Some(next) } else { after[..j].parse::<usize>().ok() };
        match idx.and_then(|n| caps.get(n)) {
            Some(c) => s.push_str(c),
            None => s.push_str(&rest[i..i + j + 2]),
        }
        next += usize::from(j == 0);
        rest = &after[j + 1..];
    }
    s.push_str(rest);
    s
}
