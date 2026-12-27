/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/geo_tests.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for geolocation response parsing and tile maths.          */
/*                                                                            */
/* ************************************************************************** */

//! Tests for geolocation response parsing and tile maths.

use super::*;

#[test]
fn ipwhois_response() {
    let t = r#"{"ip":"8.8.8.8","success":true,"country":"United States","country_code":"US",
        "region":"California","city":"San Jose","latitude":37.33,"longitude":-121.89,
        "connection":{"asn":15169,"org":"Google LLC","isp":"Google LLC","type":"hosting"}}"#;
    let g = ipwhois(t).unwrap();
    assert_eq!((g.city.as_str(), g.asn.as_str(), g.kind.as_str()), ("San Jose", "15169", "hosting"));
    assert_eq!(g.place(), "San Jose, United States");
    assert!(ipwhois(r#"{"success":false,"message":"Reserved range"}"#).is_none());
}

#[test]
fn ipinfo_and_geojs_responses() {
    let i = ipinfo(
        r#"{"ip":"1.1.1.1","city":"Sydney","country":"AU","loc":"-33.86,151.20","org":"AS13335 Cloudflare"}"#,
    )
    .unwrap();
    assert_eq!((i.asn.as_str(), i.org.as_str(), i.lat), ("13335", "Cloudflare", -33.86));
    let g = geojs(r#"{"ip":"9.9.9.9","country":"Switzerland","latitude":"47.1","longitude":"8.1"}"#).unwrap();
    assert_eq!((g.lat, g.lon), (47.1, 8.1));
    assert_eq!(geojs("{}"), None);
}

#[test]
fn tiles() {
    let (x, y) = tile_xy(0.0, 0.0, 1);
    assert!((x - 1.0).abs() < 1e-9 && (y - 1.0).abs() < 1e-9);
    let (x, _) = tile_xy(41.0, 29.0, 5);
    assert_eq!(x.floor() as u32, 18);
}
