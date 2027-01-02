/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/install_tests.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for the package-manager command builder and the tool      */
/*            catalog.                                                        */
/*                                                                            */
/* ************************************************************************** */

//! Tests for the package-manager command builder and the tool catalog.

use super::*;

#[test]
fn every_manager_is_non_interactive_and_cache_free() {
    let s = |m| render(&install_steps(m, &["fail2ban"], "/tmp/cp-cache"));
    assert_eq!(
        s(Apt),
        "DEBIAN_FRONTEND=noninteractive apt-get update -q && DEBIAN_FRONTEND=noninteractive apt-get install \
         -y -q --no-install-recommends fail2ban && DEBIAN_FRONTEND=noninteractive apt-get clean"
    );
    assert!(s(Dnf).contains("install -y") && s(Dnf).contains("keepcache=0"));
    assert!(s(Yum).contains("-y") && s(Yum).contains("keepcache=0"));
    assert!(s(Zypper).starts_with("zypper --non-interactive install --auto-agree-with-licenses"));
    assert!(s(Zypper).ends_with("zypper --non-interactive clean"));
    assert!(s(Pacman).contains("--noconfirm") && s(Pacman).contains("--cachedir /tmp/cp-cache"));
    assert_eq!(s(Apk), "apk add --no-cache fail2ban");
    assert!(s(Brew).starts_with("HOMEBREW_NO_AUTO_UPDATE=1 brew install --quiet fail2ban"));
    assert!(s(Brew).ends_with("brew cleanup fail2ban"));
    assert!(s(Winget).starts_with("winget install --id fail2ban --exact --source winget --silent"));
    assert!(s(Winget).contains("--silent") && s(Winget).contains("--accept-package-agreements"));
    assert!(s(Choco).contains("-y") && s(Choco).contains("--cache-location=/tmp/cp-cache"));
}

#[test]
fn packages_follow_the_distribution() {
    let a = tool("auditd").unwrap();
    assert_eq!(a.packages_for(Apt), Some(&["auditd"][..]));
    assert_eq!(a.packages_for(Zypper), Some(&["audit"][..]));
    assert_eq!(a.packages_for(Brew), None);
    assert_eq!(tool_for_unit("clamd.service").map(|t| t.id), Some("clamav"));
    assert!(tool("rm -rf").is_none());
}

/// Only IDs checked against github.com/microsoft/winget-pkgs; the units are the Windows services.
#[test]
fn winget_ids() {
    let id = |t: &str| tool(t).and_then(|t| t.packages_for(Winget)).map(|p| p[0]);
    assert_eq!(id("docker"), Some("Docker.DockerDesktop"));
    assert_eq!(id("clamav"), Some("Cisco.ClamAV"));
    assert_eq!(id("ollama"), Some("Ollama.Ollama"));
    for (unit, id) in [
        ("com.docker.service", "Docker.DockerDesktop"),
        ("AnyDesk", "AnyDesk.AnyDesk"),
        ("TeamViewer", "TeamViewer.TeamViewer"),
    ] {
        assert_eq!(tool_for_unit(unit).and_then(|t| t.packages_for(Winget)), Some(&[id][..]));
    }
    assert_eq!((id("rustdesk"), id("crowdsec"), id("openssh-server")), (None, None, None));
}

#[test]
fn root_requirements() {
    assert!(Apt.needs_root() && Zypper.needs_root() && Choco.needs_root());
    assert!(!Brew.needs_root() && !Winget.needs_root());
    assert!(PkgManager::ALL.iter().all(|m| !m.binary().is_empty()));
}

#[test]
fn catalog_ids_are_safe_words() {
    let mut ids = Vec::new();
    for t in all() {
        assert!(crate::action::valid_word(t.id), "{}", t.id);
        assert!(!t.packages.is_empty() || t.site.starts_with("https://"), "{} cannot be installed", t.id);
        assert!(!ids.contains(&t.id), "duplicate {}", t.id);
        ids.push(t.id);
    }
    assert_eq!(tool_for_unit("ufw.service").and_then(|t| t.packages_for(Zypper)), Some(&["ufw"][..]));
    assert_eq!(tool_for_unit("libvirtd.service").map(|t| t.id), Some("libvirt"));
}

#[test]
fn native_manager_follows_os_release() {
    let suse = "NAME=\"openSUSE Tumbleweed\"\nID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n";
    assert_eq!(PkgManager::native(suse), vec![Zypper]);
    assert_eq!(PkgManager::native("ID=ubuntu\nID_LIKE=debian\n"), vec![Apt]);
    assert_eq!(PkgManager::native("ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n"), vec![Dnf, Yum]);
    assert_eq!(PkgManager::native("ID=nixos\n"), Vec::<PkgManager>::new());
}
