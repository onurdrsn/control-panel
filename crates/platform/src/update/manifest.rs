/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/manifest.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: `update.json`: which files belong to a release. It counts only  */
/*            with a valid minisign signature.                                */
/*                                                                            */
/* ************************************************************************** */

//! `update.json`: which files belong to a release. It counts only with a valid minisign signature.

use super::Version;
use super::kind::Kind;
use minisign_verify::{PublicKey, Signature};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Seek};

#[derive(Deserialize, Clone, Debug)]
pub struct Package {
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize, Debug)]
pub struct Manifest {
    pub version: Version,
    packages: Vec<Package>,
}

/// The manifest exactly as downloaded, with its signature (also handed to the privileged helper,
/// which checks both again).
#[derive(Serialize, Deserialize, Clone)]
pub struct Signed {
    pub manifest: String,
    pub signature: String,
}

impl Signed {
    /// Verify first, read afterwards.
    pub fn open(&self, key: &str) -> Result<Manifest, String> {
        let bad = |_| "Güncelleme bilgisinin imzası geçersiz".to_string();
        let key = PublicKey::from_base64(key).map_err(bad)?;
        let sig = Signature::decode(&self.signature).map_err(bad)?;
        key.verify(self.manifest.as_bytes(), &sig, false).map_err(bad)?;
        parse(&self.manifest)
    }
}

fn parse(json: &str) -> Result<Manifest, String> {
    serde_json::from_str(json).map_err(|e| format!("Güncelleme bilgisi bozuk: {e}"))
}

impl Manifest {
    /// Refuse a signed but old manifest: it would put a version with known faults back.
    pub fn newer_than(self, current: Version) -> Result<Manifest, String> {
        let v = self.version;
        if v > current { Ok(self) } else { Err(format!("Sürüm {v} kurulu olandan yeni değil")) }
    }

    /// The package for an install type. Its name follows from the version, never from the manifest.
    pub fn package(&self, kind: Kind) -> Result<&Package, String> {
        let name = kind.file(self.version);
        let p = self.packages.iter().find(|p| p.name == name);
        p.ok_or_else(|| format!("Sürümde bu kurulum için paket yok: {name}"))
    }
}

impl Package {
    /// Check size and SHA-256 of an open file.
    pub fn verify(&self, f: &mut std::fs::File) -> Result<(), String> {
        let (size, sum) = digest(f).map_err(|e| format!("Paket okunamadı: {e}"))?;
        if size != self.size || !sum.eq_ignore_ascii_case(&self.sha256) {
            return Err("İndirilen paket imzalı bilgiyle uyuşmuyor; silindi".into());
        }
        Ok(())
    }
}

fn digest(f: &mut std::fs::File) -> std::io::Result<(u64, String)> {
    f.rewind()?;
    let (mut h, mut buf, mut size) = (Sha256::new(), vec![0u8; 64 * 1024], 0);
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        size += n as u64;
    }
    Ok((size, h.finalize().iter().map(|b| format!("{b:02x}")).collect()))
}

#[cfg(test)]
#[path = "manifest_tests.rs"]
mod tests;
