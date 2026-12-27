/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/geo.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: IP geolocation and map tiles from free public services, fetched */
/*            with `curl` and cached on disk.                                 */
/*                                                                            */
/* ************************************************************************** */

//! IP geolocation and map tiles from free public services, fetched with `curl` and cached on disk.
//!
//! Only the remote IP itself is sent; the user-agent is generic. Private/local addresses never leave the machine.

use crate::exec::{command, output};
use cp_core::model::Geo;
use cp_core::parse::geo;
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::Duration;

const UA: &str = "control-panel/1.0 (desktop security monitor)";
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(12);

/// Keyless tile servers in preference order. (CARTO now answers keyless requests with an
/// "API KEY REQUIRED" picture, so it is not used.) Tiles are cached on disk, as the OSM policy asks.
pub const TILE_SERVERS: &[&str] = &["https://tile.openstreetmap.org/{z}/{x}/{y}.png"];
pub const ATTRIBUTION: &str = "© OpenStreetMap katkıcıları";

fn cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    base.unwrap_or_else(|| {
        if cfg!(windows) {
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(crate::paths::home)
        } else {
            crate::paths::home().join(".cache")
        }
    })
    .join("control-panel")
}

/// Whether the address is routable on the public internet (only those are looked up).
pub fn is_public(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let cgnat = v.octets()[0] == 100 && (v.octets()[1] & 0xc0) == 64;
            !(v.is_private()
                || v.is_loopback()
                || v.is_link_local()
                || v.is_unspecified()
                || v.is_broadcast()
                || cgnat)
        }
        IpAddr::V6(v) => {
            let s = v.segments()[0];
            !(v.is_loopback() || v.is_unspecified() || (s & 0xfe00) == 0xfc00 || (s & 0xffc0) == 0xfe80)
        }
    }
}

/// Download `url`; with `to` the body goes straight to that file (binary-safe), else it is returned.
fn curl(url: &str, timeout: Duration, to: Option<&std::path::Path>) -> Option<String> {
    let secs = timeout.as_secs().to_string();
    let mut args = vec!["-fsSL", "--proto", "=https", "--max-time", &secs, "-A", UA];
    let dest = to.map(|p| p.to_string_lossy().into_owned());
    if let Some(d) = &dest {
        args.extend(["-o", d]);
    }
    args.extend(["--", url]);
    let o = output(command("curl", &args, false), timeout + Duration::from_secs(3));
    o.ok.then_some(o.stdout)
}

fn load_cache() -> HashMap<String, Geo> {
    let text = crate::fsx::read(cache_dir().join("geo.json"));
    serde_json::from_str(&text).unwrap_or_default()
}

fn store_cache(c: &HashMap<String, Geo>) {
    let dir = cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(t) = serde_json::to_string(c) {
        let _ = crate::fsx::write_atomic(&dir.join("geo.json"), &t);
    }
}

/// Parser of one service's JSON answer.
type Parser = fn(&str) -> Option<Geo>;

/// Ask the services in order until one answers.
fn fetch(ip: &str) -> Option<Geo> {
    let services: [(&str, Parser); 3] = [
        ("https://ipwho.is/{ip}", geo::ipwhois),
        ("https://ipinfo.io/{ip}/json", geo::ipinfo),
        ("https://get.geojs.io/v1/ip/geo/{ip}.json", geo::geojs),
    ];
    services.iter().find_map(|(url, parse)| parse(&curl(&url.replace("{ip}", ip), LOOKUP_TIMEOUT, None)?))
}

/// Location of each public address (cached for good); private ones are skipped.
pub fn lookup(ips: &[String]) -> HashMap<String, Geo> {
    let mut cache = load_cache();
    let mut fresh = false;
    for ip in ips {
        let public = ip.parse::<IpAddr>().is_ok_and(|a| is_public(&a));
        if !public || cache.contains_key(ip) {
            continue;
        }
        if let Some(g) = fetch(ip) {
            cache.insert(ip.clone(), g);
            fresh = true;
        }
    }
    if fresh {
        store_cache(&cache);
    }
    ips.iter().filter_map(|ip| cache.get(ip).map(|g| (ip.clone(), g.clone()))).collect()
}

/// Cached locations only (no network), for instant display at start-up.
pub fn cached() -> HashMap<String, Geo> {
    load_cache()
}

/// PNG bytes of one map tile, from the disk cache or the first server that answers.
pub fn tile(z: u8, x: u32, y: u32) -> Option<Vec<u8>> {
    let path = cache_dir().join("tiles-osm").join(format!("{z}-{x}-{y}.png"));
    if let Ok(b) = std::fs::read(&path) {
        return Some(b);
    }
    let fill = |u: &str| {
        u.replace("{z}", &z.to_string()).replace("{x}", &x.to_string()).replace("{y}", &y.to_string())
    };
    std::fs::create_dir_all(path.parent()?).ok()?;
    let part = path.with_extension(format!("part{}", std::process::id()));
    let got = TILE_SERVERS.iter().any(|u| curl(&fill(u), Duration::from_secs(15), Some(&part)).is_some());
    let bytes = std::fs::read(&part).ok().filter(|b| got && b.starts_with(b"\x89PNG"));
    match bytes {
        Some(b) => {
            let _ = std::fs::rename(&part, &path);
            Some(b)
        }
        None => {
            let _ = std::fs::remove_file(&part);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_addresses_are_looked_up() {
        let p = |s: &str| is_public(&s.parse().unwrap());
        assert!(p("8.8.8.8") && p("2a00:1450::1"));
        for s in
            ["10.1.2.3", "192.168.1.1", "127.0.0.1", "100.64.0.1", "169.254.1.1", "::1", "fe80::1", "fd00::1"]
        {
            assert!(!p(s), "{s}");
        }
    }
}
