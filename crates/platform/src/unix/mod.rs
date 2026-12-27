/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/unix/mod.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Code shared by the Linux and macOS collectors (sudoers, cron    */
/*            spools, file metadata, users).                                  */
/*                                                                            */
/* ************************************************************************** */

//! Code shared by the Linux and macOS collectors (sudoers, cron spools, file metadata, users).

pub mod cron;
pub mod sudoers;

use cp_core::model::FileInfo;
use cp_core::text::fmt_epoch;
use std::collections::HashMap;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

/// Permission bits, owner uid:gid and mtime of a file.
pub fn file_info(p: &Path) -> FileInfo {
    let m = std::fs::metadata(p).ok();
    FileInfo {
        path: p.to_string_lossy().into(),
        mode: m.as_ref().map(|m| format!("{:o}", m.permissions().mode() & 0o7777)).unwrap_or_default(),
        owner: m.as_ref().map(|m| format!("{}:{}", m.uid(), m.gid())).unwrap_or_default(),
        modified: m.as_ref().map(|m| fmt_epoch(m.mtime())).unwrap_or_default(),
        content: String::new(),
    }
}

/// uid → login name from a passwd-format file.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Users(HashMap<u32, String>);

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl Users {
    pub fn load(passwd: &str) -> Self {
        let m = passwd
            .lines()
            .filter_map(|l| {
                let p: Vec<&str> = l.split(':').collect();
                Some((p.get(2)?.parse().ok()?, p.first()?.to_string()))
            })
            .collect();
        Users(m)
    }

    /// Resolve an audit uid string; unset ids become "sistem".
    pub fn name(&self, v: &str) -> String {
        match v {
            "4294967295" | "-1" | "unset" | "" => "sistem".into(),
            _ => v.parse::<u32>().ok().and_then(|u| self.0.get(&u).cloned()).unwrap_or_else(|| v.to_string()),
        }
    }
}

/// Owner uid of a path (0 when unknown).
pub fn owner_uid(p: &Path) -> u32 {
    std::fs::metadata(p).map(|m| m.uid()).unwrap_or(0)
}
