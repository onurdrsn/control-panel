/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/geo.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Geolocation of a public IP address as returned by a free lookup */
/*            service.                                                        */
/*                                                                            */
/* ************************************************************************** */

//! Geolocation of a public IP address as returned by a free lookup service.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Geo {
    pub ip: String,
    pub country: String,
    pub country_code: String,
    pub region: String,
    pub city: String,
    pub lat: f64,
    pub lon: f64,
    pub org: String,
    pub asn: String,
    /// `hosting`, `isp`, `business` … when the service tells.
    pub kind: String,
    pub source: String,
}

impl Geo {
    /// "City, Country" (or whichever part is known).
    pub fn place(&self) -> String {
        let parts: Vec<&str> =
            [self.city.as_str(), self.country.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
        if parts.is_empty() { "bilinmiyor".into() } else { parts.join(", ") }
    }
}
