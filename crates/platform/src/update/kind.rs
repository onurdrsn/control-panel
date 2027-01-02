/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/update/kind.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: How this copy was installed. Every type needs positive proof;   */
/*            anything else (portable zip, MSIX,                              */
/*                                                                            */
/* ************************************************************************** */

//! How this copy was installed. Every type needs positive proof; anything else (portable zip, MSIX,
//! `make install`, macOS) is `None` and is updated from the release page.

use super::Version;

// Each system can only find its own types.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Windows setup program.
    Setup,
    AppImage,
    Deb,
    Rpm,
}

impl Kind {
    /// File name of this type in a release (see release.yml).
    pub fn file(self, v: Version) -> String {
        match self {
            Kind::Setup => format!("SecurityManager-{v}-windows-x64-setup.exe"),
            Kind::AppImage => format!("SecurityManager-{v}-x86_64.AppImage"),
            Kind::Deb => format!("security-manager_{v}_amd64.deb"),
            Kind::Rpm => format!("security-manager-{v}-1.x86_64.rpm"),
        }
    }
}

/// Releases are built for 64-bit x86 only.
pub fn detect() -> Option<Kind> {
    if cfg!(target_arch = "x86_64") { platform() } else { None }
}

/// Program installed by the distribution package.
#[cfg(target_os = "linux")]
pub const PACKAGED: &str = "/usr/bin/control-panel";

#[cfg(target_os = "linux")]
fn platform() -> Option<Kind> {
    if appimage().is_some() {
        return Some(Kind::AppImage);
    }
    (std::env::current_exe().ok()? == std::path::Path::new(PACKAGED)).then(packaged).flatten()
}

/// Which package manager owns the installed program?
#[cfg(target_os = "linux")]
pub fn packaged() -> Option<Kind> {
    let deb = crate::exec::run("dpkg-query", &["-S", PACKAGED]);
    if owned_by_deb(&deb) {
        return Some(Kind::Deb);
    }
    let rpm = crate::exec::run("rpm", &["-qf", "--qf", "%{NAME}", PACKAGED]);
    (rpm.trim() == NAME).then_some(Kind::Rpm)
}

#[cfg(target_os = "linux")]
const NAME: &str = "security-manager";

#[cfg(target_os = "linux")]
fn owned_by_deb(out: &str) -> bool {
    out.lines().any(|l| l.split(':').next() == Some(NAME) && l.ends_with(&format!(" {PACKAGED}")))
}

/// The AppImage file this program runs from. The variables are also inherited by programs started
/// from some other AppImage, so the program must really lie in the mounted image.
#[cfg(target_os = "linux")]
pub fn appimage() -> Option<std::path::PathBuf> {
    use std::io::Read;
    let mount = std::fs::canonicalize(std::env::var_os("APPDIR")?).ok()?;
    let exe = std::env::current_exe().ok()?;
    let file = std::fs::canonicalize(std::env::var_os("APPIMAGE")?).ok()?;
    let mut head = [0u8; 11];
    std::fs::File::open(&file).ok()?.read_exact(&mut head).ok()?;
    (exe.starts_with(mount) && &head[8..] == b"AI\x02").then_some(file)
}

/// Installed by our setup program: its uninstall entry names the folder this program runs from.
#[cfg(windows)]
fn platform() -> Option<Kind> {
    const ENTRY: &str = "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\\
                         {6E0C3C1B-5B7E-4E43-9D35-0F1E4C2B9A11}_is1";
    let out = crate::exec::run("reg", &["query", ENTRY, "/v", "InstallLocation", "/reg:64"]);
    let values = cp_core::parse::winreg::reg_values(&out);
    let folder = std::fs::canonicalize(&values.first()?.2).ok()?;
    let exe = std::fs::canonicalize(std::env::current_exe().ok()?).ok()?;
    (exe.parent() == Some(folder.as_path())).then_some(Kind::Setup)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn platform() -> Option<Kind> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_the_release_files() {
        let yml = include_str!("../../../../.github/workflows/release.yml");
        let iss = include_str!("../../../../packaging/windows/installer.iss");
        let v = Version::parse("1.0.10").unwrap();
        let has = |k: Kind, var: &str, text: &str| text.contains(&k.file(v).replace("1.0.10", var));
        assert!(has(Kind::AppImage, "${VERSION}", yml));
        assert!(has(Kind::Deb, "${VERSION}", yml) && has(Kind::Rpm, "${VERSION}", yml));
        assert!(iss.contains(Kind::Setup.file(v).replace("1.0.10", "{#Version}").trim_end_matches(".exe")));
        assert!(iss.contains("AppId={{6E0C3C1B-5B7E-4E43-9D35-0F1E4C2B9A11}"));
    }

    #[test]
    fn an_unknown_install_is_not_guessed() {
        // The test program is neither packaged nor in an AppImage nor set up.
        assert_eq!(detect(), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_our_own_package_counts() {
        assert!(owned_by_deb("security-manager: /usr/bin/control-panel\n"));
        assert!(!owned_by_deb("other: /usr/bin/control-panel\n"));
        assert!(!owned_by_deb("security-manager: /usr/bin/control-panel-x\n") && !owned_by_deb(""));
    }
}
