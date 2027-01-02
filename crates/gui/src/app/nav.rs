/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/app/nav.rs                                       */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Page identifiers, their labels/icons and navigation from        */
/*            analysis targets.                                               */
/*                                                                            */
/* ************************************************************************** */

//! Page identifiers, their labels/icons and navigation from analysis targets.

use cp_core::analysis::{SecTab, Target};
use cp_core::model::{Feature, Platform};
use egui_phosphor::regular as ic;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Page {
    Overview,
    Threats,
    Live,
    Sudo,
    Terminal,
    Sessions,
    Changes,
    Packages,
    Services,
    Startup,
    Schedule,
    Docker,
    Security,
    Settings,
}

impl Page {
    pub fn icon(self) -> &'static str {
        match self {
            Page::Overview => ic::GAUGE,
            Page::Threats => ic::SIREN,
            Page::Live => ic::PULSE,
            Page::Sudo => ic::LOCK_KEY,
            Page::Terminal => ic::TERMINAL_WINDOW,
            Page::Sessions => ic::USERS,
            Page::Changes => ic::FILE_MAGNIFYING_GLASS,
            Page::Packages => ic::PACKAGE,
            Page::Services => ic::GEAR_SIX,
            Page::Startup => ic::ROCKET_LAUNCH,
            Page::Schedule => ic::CALENDAR_CHECK,
            Page::Docker => ic::CUBE,
            Page::Security => ic::SLIDERS_HORIZONTAL,
            Page::Settings => ic::GEAR,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Page::Overview => "Genel Bakış",
            Page::Threats => "Tehdit Analizi",
            Page::Live => "Canlı Ağ",
            Page::Sudo => "sudo Komutları",
            Page::Terminal => "Terminal Komutları",
            Page::Sessions => "Oturumlar & Girişler",
            Page::Changes => "Dosya Değişiklikleri",
            Page::Packages => "Paketler",
            Page::Services => "Servisler",
            Page::Startup => "Başlangıç Uygulamaları",
            Page::Schedule => "Zamanlanmış Görevler",
            Page::Docker => "Docker",
            Page::Security => "Güvenlik Ayarları",
            Page::Settings => "Ayarlar",
        }
    }

    /// The name in the menu; Windows has its own kind of file changes.
    pub fn label_on(self, p: Platform) -> &'static str {
        match (self, p) {
            (Page::Changes, Platform::Windows) => "Sistem Değişiklikleri",
            (Page::Packages, Platform::Windows) => "Programlar",
            _ => self.label(),
        }
    }

    /// Whether the page's subject exists on the platform (otherwise it is left out of the menu).
    pub fn exists_on(self, p: Platform) -> bool {
        match self {
            Page::Sudo => p.has(Feature::Sudo),
            Page::Terminal => p.has(Feature::Terminal),
            Page::Changes => p.has(Feature::Changes),
            _ => true,
        }
    }

    /// Pages that need the privileged report (others work without it).
    pub fn needs_report(self) -> bool {
        !matches!(
            self,
            Page::Live | Page::Services | Page::Startup | Page::Docker | Page::Schedule | Page::Settings
        )
    }
}

/// Page (and security tab) a finding points at.
pub fn resolve(t: Target) -> (Page, Option<SecTab>) {
    match t {
        Target::Overview => (Page::Overview, None),
        Target::Threats => (Page::Threats, None),
        Target::Sessions => (Page::Sessions, None),
        Target::Sudo => (Page::Sudo, None),
        Target::Terminal => (Page::Terminal, None),
        Target::Changes => (Page::Changes, None),
        Target::Packages => (Page::Packages, None),
        Target::Security(tab) => (Page::Security, Some(tab)),
        Target::Services => (Page::Services, None),
        Target::Startup => (Page::Startup, None),
        Target::Schedule => (Page::Schedule, None),
        Target::Docker => (Page::Docker, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_resolve_to_pages() {
        assert_eq!(resolve(Target::Security(SecTab::Ssh)), (Page::Security, Some(SecTab::Ssh)));
        assert_eq!(resolve(Target::Docker).0, Page::Docker);
        assert!(!Page::Sudo.exists_on(Platform::Windows) && Page::Sudo.exists_on(Platform::Macos));
        assert_eq!(Page::Packages.label_on(Platform::Windows), "Programlar");
        for p in [Platform::Linux, Platform::Macos] {
            assert_eq!(Page::Packages.label_on(p), Page::Packages.label());
        }
        for p in [Page::Terminal, Page::Changes] {
            assert!(p.exists_on(Platform::Windows) && !p.exists_on(Platform::Macos));
        }
        assert!(Page::Sudo.exists_on(Platform::Linux) && Page::Security.exists_on(Platform::Windows));
        assert!(!Page::Live.needs_report() && Page::Sudo.needs_report());
    }
}
