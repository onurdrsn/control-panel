/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/i18n/ids.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: camelCase ids for catalog entries and section names.            */
/*                                                                            */
/* ************************************************************************** */

//! camelCase ids for catalog entries and section names.

use std::collections::HashSet;

/// `gui/pages/security` → `guiPagesSecurity`.
pub fn section(path: &str) -> String {
    camel(path.split(['/', '_', '-']).filter(|w| !w.is_empty()).map(str::to_string).collect())
}

/// A new id from the text (Turkish letters folded, placeholders dropped, at most six words), unique in `used`.
pub fn new_id(text: &str, used: &mut HashSet<String>) -> String {
    let base = camel(words(text).into_iter().take(6).collect());
    let mut id = base.clone();
    let mut n = 2;
    while used.contains(&id) {
        id = format!("{base}{n}");
        n += 1;
    }
    used.insert(id.clone());
    id
}

fn fold(c: char) -> char {
    match c {
        'ç' | 'Ç' => 'c',
        'ğ' | 'Ğ' => 'g',
        'ı' | 'İ' => 'i',
        'ö' | 'Ö' => 'o',
        'ş' | 'Ş' => 's',
        'ü' | 'Ü' => 'u',
        'â' => 'a',
        'î' => 'i',
        'û' => 'u',
        _ => c,
    }
}

fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut cur, mut hole) = (String::new(), false);
    for c in text.chars() {
        match c {
            '{' => hole = true,
            '}' => hole = false,
            '\'' | '’' => {}
            c if !hole && fold(c).is_ascii_alphanumeric() => cur.push(fold(c)),
            _ if !cur.is_empty() => out.push(std::mem::take(&mut cur)),
            _ => {}
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn camel(words: Vec<String>) -> String {
    let mut s = String::new();
    for (i, w) in words.iter().enumerate() {
        let w = w.to_lowercase();
        let mut c = w.chars();
        match (i, c.next()) {
            (0, Some(f)) => s.extend(std::iter::once(f).chain(c)),
            (_, Some(f)) => s.extend(f.to_uppercase().chain(c)),
            _ => {}
        }
    }
    match s.chars().next() {
        None => "text".into(),
        Some(d) if d.is_ascii_digit() => format!("n{s}"),
        Some(_) => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_camel_case_and_unique() {
        let mut used = HashSet::new();
        assert_eq!(new_id("Güvenlik duvarı açıldı", &mut used), "guvenlikDuvariAcildi");
        assert_eq!(new_id("Güvenlik duvarı açıldı", &mut used), "guvenlikDuvariAcildi2");
        assert_eq!(new_id("{} kayıt", &mut used), "kayit");
        assert_eq!(new_id("{} · {}", &mut used), "text");
        assert_eq!(new_id("2 gün", &mut used), "n2Gun");
        assert_eq!(section("gui/pages/security"), "guiPagesSecurity");
    }
}
