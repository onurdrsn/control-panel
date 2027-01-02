/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/support.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: What exists on which operating system. This is a fixed property */
/*            of the platform: a feature that                                 */
/*                                                                            */
/* ************************************************************************** */

//! What exists on which operating system. This is a fixed property of the platform: a feature that
//! is merely not installed, or not readable without permission, still counts as existing.

use super::{Feature, Platform, Report};

impl Platform {
    /// Whether `f` exists on this platform at all.
    pub fn has(self, f: Feature) -> bool {
        use Feature::*;
        let unix_only = matches!(
            f,
            Audit | Terminal | Changes | Integrity | AccessControl | Kernel | Timers | EtcHistory
        );
        match self {
            Platform::Linux | Platform::Other => true,
            Platform::Macos => !unix_only,
            Platform::Windows => !unix_only && f != Sudo,
        }
    }
}

impl Report {
    /// Whether `f` exists on the platform the report was collected on.
    pub fn has(&self, f: Feature) -> bool {
        self.meta.platform.has(f)
    }

    /// The data exists but could not be read without administrator rights.
    pub fn denied(&self, f: Feature) -> bool {
        self.meta.denied.contains(&f)
    }

    /// An installed service with this unit name.
    pub fn has_service(&self, unit: &str) -> bool {
        self.security.services.iter().any(|s| s.unit == unit && s.installed)
    }
}
