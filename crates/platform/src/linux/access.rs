/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/access.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Mandatory access control on Linux: LSM stack, lockdown,         */
/*            AppArmor profiles/processes, SELinux.                           */
/*                                                                            */
/* ************************************************************************** */

//! Mandatory access control on Linux: LSM stack, lockdown, AppArmor profiles/processes, SELinux.

use crate::exec::{run, which};
use crate::fsx::read;
use cp_core::model::{AccessControl, ConfinedProc, Profile};
use serde_json::Value;
use std::path::Path;

pub fn collect() -> AccessControl {
    let mut m = AccessControl {
        lsm: read("/sys/kernel/security/lsm").trim().into(),
        lockdown: read("/sys/kernel/security/lockdown").trim().into(),
        apparmor_enabled: read("/sys/module/apparmor/parameters/enabled").trim() == "Y",
        ..Default::default()
    };
    if let Some(aa) = which("aa-status") {
        apparmor(&run(&aa, &["--json"]), &mut m);
    }
    m.selinux = match read("/sys/fs/selinux/enforce").trim() {
        _ if !Path::new("/sys/fs/selinux/enforce").exists() => "yok".into(),
        "1" => "enforcing".into(),
        _ => "permissive".into(),
    };
    m
}

fn apparmor(json: &str, m: &mut AccessControl) {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return };
    if let Some(p) = v["profiles"].as_object() {
        m.profiles = p
            .iter()
            .map(|(k, v)| Profile { name: k.clone(), mode: v.as_str().unwrap_or("").into() })
            .collect();
    }
    for (exe, arr) in v["processes"].as_object().into_iter().flatten() {
        for x in arr.as_array().into_iter().flatten() {
            let s = |k: &str| x[k].as_str().unwrap_or("").to_string();
            m.processes.push(ConfinedProc {
                exe: exe.clone(),
                pid: s("pid"),
                profile: s("profile"),
                mode: s("status"),
            });
        }
    }
}
