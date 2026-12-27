/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/geo.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Geolocation responses of the free lookup services: ipwho.is,    */
/*            ipinfo.io and geojs.io.                                         */
/*                                                                            */
/* ************************************************************************** */

//! Geolocation responses of the free lookup services: ipwho.is, ipinfo.io and geojs.io.

use crate::model::Geo;
use serde_json::Value;

fn s(v: &Value, k: &str) -> String {
    match &v[k] {
        Value::String(x) => x.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn f(v: &Value, k: &str) -> Option<f64> {
    v[k].as_f64().or_else(|| v[k].as_str().and_then(|x| x.parse().ok()))
}

/// `https://ipwho.is/<ip>`
pub fn ipwhois(text: &str) -> Option<Geo> {
    let v: Value = serde_json::from_str(text).ok()?;
    if v["success"] == false {
        return None;
    }
    let c = &v["connection"];
    Some(Geo {
        ip: s(&v, "ip"),
        country: s(&v, "country"),
        country_code: s(&v, "country_code"),
        region: s(&v, "region"),
        city: s(&v, "city"),
        lat: f(&v, "latitude")?,
        lon: f(&v, "longitude")?,
        org: if s(c, "org").is_empty() { s(c, "isp") } else { s(c, "org") },
        asn: s(c, "asn"),
        kind: s(c, "type"),
        source: "ipwho.is".into(),
    })
}

/// `https://ipinfo.io/<ip>/json` (`loc` is "lat,lon", `org` is "AS123 Name").
pub fn ipinfo(text: &str) -> Option<Geo> {
    let v: Value = serde_json::from_str(text).ok()?;
    let (lat, lon) = v["loc"].as_str()?.split_once(',')?;
    let org = s(&v, "org");
    let (asn, name) = match org.split_once(' ') {
        Some((a, n)) if a.starts_with("AS") => (a.trim_start_matches("AS").to_string(), n.to_string()),
        _ => (String::new(), org.clone()),
    };
    Some(Geo {
        ip: s(&v, "ip"),
        country: s(&v, "country"),
        country_code: s(&v, "country"),
        region: s(&v, "region"),
        city: s(&v, "city"),
        lat: lat.trim().parse().ok()?,
        lon: lon.trim().parse().ok()?,
        org: name,
        asn,
        kind: String::new(),
        source: "ipinfo.io".into(),
    })
}

/// `https://get.geojs.io/v1/ip/geo/<ip>.json`
pub fn geojs(text: &str) -> Option<Geo> {
    let v: Value = serde_json::from_str(text).ok()?;
    Some(Geo {
        ip: s(&v, "ip"),
        country: s(&v, "country"),
        country_code: s(&v, "country_code"),
        region: s(&v, "region"),
        city: s(&v, "city"),
        lat: f(&v, "latitude")?,
        lon: f(&v, "longitude")?,
        org: s(&v, "organization_name"),
        asn: s(&v, "asn"),
        kind: String::new(),
        source: "geojs.io".into(),
    })
}

/// Web-Mercator tile coordinates (fractional) of a point at zoom `z`.
pub fn tile_xy(lat: f64, lon: f64, z: u8) -> (f64, f64) {
    let n = f64::from(1u32 << z);
    let lat = lat.clamp(-85.05112878, 85.05112878).to_radians();
    let x = (lon + 180.0) / 360.0 * n;
    let y = (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / std::f64::consts::PI) / 2.0 * n;
    (x, y)
}

#[cfg(test)]
#[path = "geo_tests.rs"]
mod tests;
