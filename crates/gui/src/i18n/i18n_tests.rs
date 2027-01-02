/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/i18n/i18n_tests.rs                               */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: crates/gui/src/i18n/i18n_tests.rs for the Control Panel project */
/*                                                                            */
/* ************************************************************************** */

use super::catalog::{Catalog, fill};
use super::*;

/// A catalog from (Turkish, translation) pairs, with generated ids.
fn pairs(p: &[(&'static str, &'static str)]) -> Catalog {
    let file = |side: fn(&(&'static str, &'static str)) -> &'static str| {
        let m: serde_json::Map<String, serde_json::Value> =
            p.iter().enumerate().map(|(i, x)| (format!("k{i}"), side(x).into())).collect();
        serde_json::json!({ "gui": m }).to_string()
    };
    Catalog::build(&file(|x| x.0), &file(|x| x.1))
}

#[test]
fn exact_templates_dates_and_nesting() {
    let c = pairs(&[
        ("Servisler", "Services"),
        ("{} kayıt", "{} records"),
        ("Engellenen paket", "Blocked packet"),
        ("{} engellenen paket", "{} blocked packets"),
        ("{} · {}", "{} · {}"),
        ("bugün {}", "today {}"),
    ]);
    let en_lang = &LANGS[1];
    assert_eq!(lookup(&c, en_lang, "Servisler", 0), "Services");
    assert_eq!(lookup(&c, en_lang, "3 / 188 kayıt", 0), "3 / 188 records");
    assert_eq!(lookup(&c, en_lang, "bugün 19:31:33", 0), "today 19:31:33");
    assert_eq!(lookup(&c, en_lang, "29 Ara 19:13", 0), "29 Dec 19:13");
    // `{} · {}` has no words, so it is not a template; the most specific template wins.
    assert_eq!(lookup(&c, en_lang, "12 engellenen paket", 0), "12 blocked packets");
    assert_eq!(lookup(&c, en_lang, "/etc/hosts", 0), "/etc/hosts");
}

#[test]
fn placeholders_can_be_reordered() {
    assert_eq!(fill("{1} — {0}", &["a".into(), "b".into()]), "b — a");
    assert_eq!(fill("{} then {}", &["a".into(), "b".into()]), "a then b");
}

/// Every language has exactly the ids of Turkish, all translated (cp-norm checks them against the code).
#[test]
fn every_language_is_complete() {
    let flat = |json: &str| -> std::collections::BTreeMap<String, String> {
        let v: serde_json::Value = serde_json::from_str(json).expect("valid JSON");
        let groups = v.as_object().cloned().unwrap_or_default();
        groups
            .values()
            .flat_map(|g| g.as_object().cloned().unwrap_or_default())
            .map(|(k, t)| (k, t.as_str().unwrap_or_default().to_string()))
            .collect()
    };
    let tr = flat(LANGS[0].json);
    for l in &LANGS[1..] {
        let m = flat(l.json);
        assert_eq!(m.keys().collect::<Vec<_>>(), tr.keys().collect::<Vec<_>>(), "{}: keys differ", l.code);
        let empty: Vec<&String> = m.iter().filter(|(_, t)| t.trim().is_empty()).map(|(k, _)| k).collect();
        assert!(empty.is_empty(), "{}: {} untranslated, e.g. {:?}", l.code, empty.len(), empty.first());
    }
}

/// A translated file that is not in the list could never be chosen.
#[test]
fn every_catalog_can_be_chosen() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n");
    let files = std::fs::read_dir(dir).expect("catalog folder").flatten().map(|e| e.path());
    let mut codes: Vec<String> = files
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned()))
        .collect();
    codes.sort();
    let mut listed: Vec<String> = LANGS.iter().map(|l| l.code.to_string()).collect();
    listed.sort();
    assert_eq!(codes, listed);
    assert!(LANGS.iter().all(|l| (0..12).all(|i| l.month_index(l.month(i)) == Some(i))));
}

/// The refusal of the Store edition is shown in the chosen language, like every other text.
#[test]
fn store_refusal_is_translated() {
    for l in &LANGS[1..] {
        let c = Catalog::build(LANGS[0].json, l.json);
        let text = cp_platform::elevate::STORE_REFUSAL;
        assert_ne!(lookup(&c, l, text, 0), text, "{}", l.code);
    }
}

#[test]
fn locales_map_to_languages() {
    assert_eq!(langs::for_locale("nn-NO"), Some("nb"));
    assert_eq!(langs::for_locale("de-AT"), Some("de"));
    assert_eq!(langs::for_locale("pt_BR.UTF-8"), Some("pt"));
    assert_eq!(langs::for_locale("zh-Hans-CN"), Some("zh"));
    assert_eq!(langs::for_locale("xx"), None);
}

#[test]
fn leading_icons_are_kept_and_the_rest_translated() {
    let c = pairs(&[("Yetki ayarları", "Privilege settings"), ("{} değişti", "{} changed")]);
    let en_lang = &LANGS[1];
    assert_eq!(
        lookup(&c, en_lang, "\u{e001}  Yetki ayarları değişti", 0),
        "\u{e001}  Privilege settings changed"
    );
    assert_eq!(lookup(&c, en_lang, "\u{e001} Yetki ayarları", 0), "\u{e001} Privilege settings");
}
