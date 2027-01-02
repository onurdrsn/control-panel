/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/manifest_tests.rs                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for signature, version and package checks. Key and        */
/*            signature are the published test vector                         */
/*                                                                            */
/* ************************************************************************** */

//! Tests for signature, version and package checks. Key and signature are the published test vector
//! of minisign-verify (signed text: `test`); no key is made for the tests.

use super::*;
use std::io::Write;

const KEY: &str = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
const SIG: &str = "untrusted comment: signature from minisign secret key
RUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=
trusted comment: timestamp:1556193335\tfile:test
y/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg==";
const LIST: &str = r#"{"version":"1.0.10","packages":[
    {"name":"security-manager_1.0.10_amd64.deb","size":3,"sha256":"ba7816bf"},
    {"name":"other.exe","size":1,"sha256":"00"}]}"#;

fn signed(manifest: &str, signature: &str) -> Signed {
    Signed { manifest: manifest.into(), signature: signature.into() }
}

#[test]
fn nothing_is_read_without_a_valid_signature() {
    let refused = |m: &str, s: &str, k: &str| {
        assert!(signed(m, s).open(k).unwrap_err().contains("imzası geçersiz"), "{m} {s} {k}");
    };
    refused(LIST, SIG, KEY);
    refused("Test", SIG, KEY);
    refused("test", "", KEY);
    refused("test", "not a signature", KEY);
    refused("test", &SIG.replace("RUQf6", "RUQf7"), KEY);
    refused("test", &SIG.replace("timestamp:1", "timestamp:2"), KEY);
    refused("test", SIG, "");
    refused("test", SIG, super::super::PUBLIC_KEY);
}

#[test]
fn the_release_key_is_usable() {
    assert!(PublicKey::from_base64(super::super::PUBLIC_KEY).is_ok());
}

#[test]
fn a_valid_signature_reaches_the_content() {
    // `test` is signed correctly but is no manifest: the error comes from the second step.
    assert!(signed("test", SIG).open(KEY).unwrap_err().contains("bozuk"));
}

#[test]
fn broken_manifests_are_refused() {
    for bad in ["", "{}", r#"{"version":"v1.0.0","packages":[]}"#, r#"{"version":"1.0","packages":[]}"#] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn only_newer_versions_and_expected_names() {
    let v = |s| Version::parse(s).unwrap();
    assert!(parse(LIST).unwrap().newer_than(v("1.0.10")).is_err());
    assert!(parse(LIST).unwrap().newer_than(v("1.1.0")).is_err());
    let m = parse(LIST).unwrap().newer_than(v("1.0.9")).unwrap();
    assert_eq!(m.package(Kind::Deb).unwrap().size, 3);
    assert!(m.package(Kind::Setup).is_err());
}

#[test]
fn size_and_hash_must_both_match() {
    let path = std::env::temp_dir().join(format!("cp-manifest-{}", std::process::id()));
    std::fs::File::create(&path).unwrap().write_all(b"abc").unwrap();
    let mut f = std::fs::File::open(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let p = |size, sha256: &str| Package { name: "x".into(), size, sha256: sha256.into() };
    assert!(p(3, sum).verify(&mut f).is_ok());
    assert!(p(3, sum).verify(&mut f).is_ok(), "the file is read from its start each time");
    assert!(p(4, sum).verify(&mut f).is_err());
    assert!(p(3, &sum.replace("ba", "bb")).verify(&mut f).is_err());
    assert!(p(3, "").verify(&mut f).is_err());
}
