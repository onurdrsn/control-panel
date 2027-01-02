/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/root.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Update of a .deb/.rpm installation inside the privileged        */
/*            helper. The helper trusts nothing from                          */
/*                                                                            */
/* ************************************************************************** */

//! Update of a .deb/.rpm installation inside the privileged helper. The helper trusts nothing from
//! the app: it copies the package to a folder only root can write, and verifies that copy.

use super::kind::{self, Kind};
use super::manifest::{Package, Signed};
use super::{PUBLIC_KEY, Version};
use crate::exec::{command, output};
use std::fs::File;
use std::io::Read;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Root-only folder, removed with its content when dropped.
struct Staging(PathBuf);

impl Staging {
    fn new(parent: &Path) -> Result<Staging, String> {
        let dir = parent.join(format!("control-panel-update-{}", std::process::id()));
        let made = std::fs::DirBuilder::new().mode(0o700).create(&dir);
        made.map(|_| Staging(dir)).map_err(|e| format!("Geçici klasör oluşturulamadı: {e}"))
    }

    /// Copy `from` here and verify the copy; nobody else can change it any more.
    fn take(&self, from: &Path, p: &Package) -> Result<PathBuf, String> {
        let fail = |e: std::io::Error| format!("Paket kopyalanamadı: {e}");
        if !std::fs::symlink_metadata(from).map_err(fail)?.file_type().is_file() {
            return Err("Paket normal bir dosya değil".into());
        }
        let to = self.0.join(&p.name);
        let mut copy = File::options().read(true).write(true).create_new(true).mode(0o600).open(&to);
        let copy = copy.as_mut().map_err(|e| format!("Paket kopyalanamadı: {e}"))?;
        // One byte more than expected is enough to notice a file that is too large.
        std::io::copy(&mut File::open(from).map_err(fail)?.take(p.size + 1), copy).map_err(fail)?;
        p.verify(copy)?;
        Ok(to)
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Install `package`; `input` is the signed manifest.
pub fn install(package: &Path, input: &str) -> Result<String, String> {
    let kind = kind::packaged().ok_or("Program bir .deb ya da .rpm paketinden kurulmamış")?;
    let signed: Signed = serde_json::from_str(input).map_err(|_| "Güncelleme bilgisi eksik")?;
    let manifest = signed.open(PUBLIC_KEY)?.newer_than(Version::current())?;
    let staging = Staging::new(Path::new("/var/cache"))?;
    let file = staging.take(package, manifest.package(kind)?)?;
    let file = file.to_string_lossy();
    let (cmd, args): (&str, &[&str]) = match kind {
        Kind::Deb => ("dpkg", &["-i", &file]),
        // The package itself carries no rpm signature; ours was checked above.
        _ => ("rpm", &["-U", "--nosignature", &file]),
    };
    let o = output(command(cmd, args, true), Duration::from_secs(900));
    if o.ok {
        return Ok(format!("Security Manager {} kuruldu", manifest.version));
    }
    Err(format!("{cmd}: {}", o.stderr.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn only_a_verified_private_copy_is_used() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("cp-root-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let (src, link) = (base.join("src"), base.join("link"));
        std::fs::write(&src, "abc").unwrap();
        std::os::unix::fs::symlink(&src, &link).unwrap();
        let p = |name: &str, size, sum: &str| Package { name: name.into(), size, sha256: sum.into() };
        let s = Staging::new(&base).unwrap();
        assert!(Staging::new(&base).is_err(), "an existing folder is never reused");
        assert_eq!(std::fs::metadata(&s.0).unwrap().permissions().mode() & 0o777, 0o700);
        let copy = s.take(&src, &p("a", 3, ABC)).unwrap();
        std::fs::write(&src, "changed later").unwrap();
        assert_eq!(std::fs::read(&copy).unwrap(), b"abc");
        assert!(s.take(&src, &p("b", 3, ABC)).is_err(), "wrong content");
        assert!(s.take(&link, &p("c", 3, ABC)).is_err(), "links are refused");
        let dir = s.0.clone();
        drop(s);
        assert!(!dir.exists());
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn unsigned_requests_install_nothing() {
        for bad in ["", "{}", r#"{"manifest":"{}","signature":""}"#] {
            assert!(install(Path::new("/nonexistent"), bad).is_err());
        }
    }
}
