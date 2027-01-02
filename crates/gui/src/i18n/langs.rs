/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/i18n/langs.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Supported languages: native name, catalog file and month        */
/*            abbreviations.                                                  */
/*                                                                            */
/* ************************************************************************** */

//! Supported languages: native name, catalog file and month abbreviations.

pub struct Lang {
    pub code: &'static str,
    /// Name in the language itself (never translated).
    pub native: &'static str,
    /// Embedded catalog (`i18n/<code>.json`): `{ "section": { "camelCaseId": "text" } }`. Turkish is the
    /// source language: its file holds the text the code shows, the others translate the same ids.
    pub json: &'static str,
    /// The twelve month abbreviations, separated by `|`.
    months: &'static str,
    /// Needs a system font with Chinese/Japanese/Korean glyphs.
    pub cjk: bool,
}

impl Lang {
    /// Abbreviation of month `i` (0 = January).
    pub fn month(&self, i: usize) -> &'static str {
        self.months.split('|').nth(i).unwrap_or_default()
    }

    /// Index of a month abbreviation (0 = January).
    pub fn month_index(&self, name: &str) -> Option<usize> {
        self.months.split('|').position(|m| m == name)
    }
}

macro_rules! lang {
    ($code:literal, $native:literal, $months:literal) => {
        lang!($code, $native, $months, false)
    };
    ($code:literal, $native:literal, $months:literal, $cjk:literal) => {
        Lang {
            code: $code,
            native: $native,
            json: include_str!(concat!("../../i18n/", $code, ".json")),
            months: $months,
            cjk: $cjk,
        }
    };
}

pub const TURKISH: Lang = lang!("tr", "Türkçe", "Oca|Şub|Mar|Nis|May|Haz|Tem|Ağu|Eyl|Eki|Kas|Ara");

/// Turkish first (the source); the rest in the order the settings page lists them.
pub const LANGS: &[Lang] = &[
    TURKISH,
    lang!("en", "English", "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec"),
    lang!("de", "Deutsch", "Jan|Feb|Mär|Apr|Mai|Jun|Jul|Aug|Sep|Okt|Nov|Dez"),
    lang!("fr", "Français", "janv.|févr.|mars|avr.|mai|juin|juil.|août|sept.|oct.|nov.|déc."),
    lang!("es", "Español", "ene|feb|mar|abr|may|jun|jul|ago|sept|oct|nov|dic"),
    lang!("it", "Italiano", "gen|feb|mar|apr|mag|giu|lug|ago|set|ott|nov|dic"),
    lang!("pt", "Português", "jan|fev|mar|abr|mai|jun|jul|ago|set|out|nov|dez"),
    lang!("nl", "Nederlands", "jan|feb|mrt|apr|mei|jun|jul|aug|sep|okt|nov|dec"),
    lang!("sv", "Svenska", "jan|feb|mars|apr|maj|juni|juli|aug|sep|okt|nov|dec"),
    lang!("da", "Dansk", "jan.|feb.|mar.|apr.|maj|jun.|jul.|aug.|sep.|okt.|nov.|dec."),
    lang!("nb", "Norsk bokmål", "jan.|feb.|mars|apr.|mai|juni|juli|aug.|sep.|okt.|nov.|des."),
    lang!("fi", "Suomi", "tammi|helmi|maalis|huhti|touko|kesä|heinä|elo|syys|loka|marras|joulu"),
    lang!("pl", "Polski", "sty|lut|mar|kwi|maj|cze|lip|sie|wrz|paź|lis|gru"),
    lang!("ru", "Русский", "янв.|февр.|мар.|апр.|мая|июн.|июл.|авг.|сент.|окт.|нояб.|дек."),
    lang!("uk", "Українська", "січ.|лют.|бер.|квіт.|трав.|черв.|лип.|серп.|вер.|жовт.|лист.|груд."),
    lang!("zh", "简体中文", "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月", true),
    lang!("ja", "日本語", "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月", true),
    lang!("ko", "한국어", "1월|2월|3월|4월|5월|6월|7월|8월|9월|10월|11월|12월", true),
];

/// Locale languages that share a catalog (`no`/`nn` Norwegian → Bokmål).
const ALIASES: &[(&str, &str)] = &[("no", "nb"), ("nn", "nb")];

/// Best supported language for a locale such as `de-AT`, `pt_BR.UTF-8` or `zh-Hans-CN`.
pub fn for_locale(locale: &str) -> Option<&'static str> {
    let base = locale.split(['-', '_', '.', '@']).next()?.to_ascii_lowercase();
    let base = ALIASES.iter().find(|(a, _)| *a == base).map_or(base.as_str(), |(_, c)| c);
    LANGS.iter().find(|l| l.code == base).map(|l| l.code)
}
