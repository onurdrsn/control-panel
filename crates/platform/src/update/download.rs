/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/download.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Download and verification, before the user is asked to install. */
/*                                                                            */
/* ************************************************************************** */

//! Download and verification, before the user is asked to install.

use super::kind::{self, Kind};
use super::manifest::{Package, Signed};
use super::{PUBLIC_KEY, Version, asset};
use crate::{fetch, paths};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A downloaded file. It is deleted when this is dropped, so no failed step leaves one behind.
pub struct Download {
    pub path: PathBuf,
    /// Folder made for this file alone.
    own_dir: Option<PathBuf>,
    /// Open since the verification; on Windows nobody can change the file meanwhile.
    pub file: Option<File>,
}

impl Drop for Download {
    fn drop(&mut self) {
        self.file = None;
        let _ = std::fs::remove_file(&self.path);
        if let Some(d) = &self.own_dir {
            let _ = std::fs::remove_dir(d);
        }
    }
}

/// A verified package, waiting for the user's consent.
pub struct Prepared {
    pub version: Version,
    pub(super) kind: Kind,
    pub(super) package: Package,
    /// For the privileged helper, which checks it again.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(super) signed: Signed,
    pub(super) download: Download,
}

pub enum Prepare {
    Ready(Box<Prepared>),
    /// This copy cannot be updated from inside; show the release page.
    OpenPage,
}

fn folder() -> PathBuf {
    paths::cache_dir().join("updates")
}

/// Remove what an interrupted update or the running setup program left behind.
pub fn clean_leftovers() {
    let _ = std::fs::remove_dir_all(folder());
}

/// Signed manifest first, then the package it names, from this repository's release address only.
pub fn prepare(v: Version) -> Result<Prepare, String> {
    let Some(kind) = kind::detect().filter(|_| !PUBLIC_KEY.is_empty()) else {
        return Ok(Prepare::OpenPage);
    };
    let Some(mut download) = target(kind, v) else { return Ok(Prepare::OpenPage) };
    let get = |name: &str| {
        let t = fetch::text(&asset(v, name), Duration::from_secs(15));
        t.ok_or_else(|| format!("İndirilemedi: {name}"))
    };
    let signed = Signed { manifest: get("update.json")?, signature: get("update.json.minisig")? };
    let manifest = signed.open(PUBLIC_KEY)?.newer_than(Version::current())?;
    if manifest.version != v {
        return Err("Güncelleme bilgisi başka bir sürüme ait".into());
    }
    let package = manifest.package(kind)?.clone();
    let url = asset(v, &package.name);
    if !fetch::file(&url, Duration::from_secs(1800), package.size, &download.path) {
        return Err(format!("İndirilemedi: {}", package.name));
    }
    let mut f = open_locked(&download.path).map_err(|e| format!("Paket okunamadı: {e}"))?;
    package.verify(&mut f)?;
    download.file = Some(f);
    Ok(Prepare::Ready(Box::new(Prepared { version: v, kind, package, signed, download })))
}

/// Where the package goes: next to a running AppImage (so that it can replace it in one step), else
/// a new folder in the cache. `None` when the AppImage's folder is not writable.
fn target(kind: Kind, v: Version) -> Option<Download> {
    let unique = format!("{}-{}", std::process::id(), chrono::Utc::now().timestamp_millis());
    if let Some(dir) = beside(kind) {
        return reserve(dir.join(format!(".{}.{unique}", kind.file(v))));
    }
    let dir = folder().join(unique);
    private_dir(&dir).ok()?;
    Some(Download { path: dir.join(kind.file(v)), own_dir: Some(dir), file: None })
}

fn reserve(path: PathBuf) -> Option<Download> {
    File::options().write(true).create_new(true).open(&path).ok()?;
    Some(Download { path, own_dir: None, file: None })
}

#[cfg(target_os = "linux")]
fn beside(kind: Kind) -> Option<PathBuf> {
    let file = kind::appimage().filter(|_| kind == Kind::AppImage)?;
    file.parent().map(Path::to_path_buf)
}

#[cfg(not(target_os = "linux"))]
fn beside(_: Kind) -> Option<PathBuf> {
    None
}

fn private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder())?;
    std::fs::create_dir(dir)?;
    #[cfg(unix)]
    std::fs::set_permissions(dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(())
}

/// On Windows others may only read the file while it is open: it cannot be swapped or changed
/// between the verification and the start of the setup program.
pub(super) fn open_locked(p: &Path) -> std::io::Result<File> {
    let mut o = File::options();
    o.read(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut o, 1);
    o.open(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_download_is_deleted() {
        let dir = std::env::temp_dir().join(format!("cp-download-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("p");
        std::fs::write(&path, "x").unwrap();
        let file = Some(open_locked(&path).unwrap());
        drop(Download { path: path.clone(), own_dir: Some(dir.clone()), file });
        assert!(!path.exists() && !dir.exists());
    }

    #[test]
    fn an_existing_file_is_never_reused() {
        let path = std::env::temp_dir().join(format!("cp-reserve-{}", std::process::id()));
        let first = reserve(path.clone()).unwrap();
        assert!(reserve(path.clone()).is_none());
        drop(first);
        assert!(!path.exists());
    }

    #[test]
    fn without_a_known_install_the_page_is_opened() {
        assert!(matches!(prepare(Version::current()), Ok(Prepare::OpenPage)));
    }
}
