/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/linux/audit.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Reads every audit.log rotation newer than the window and feeds  */
/*            the core assembler.                                             */
/*                                                                            */
/* ************************************************************************** */

//! Reads every audit.log rotation newer than the window and feeds the core assembler.

use crate::fsx;
use crate::unix::Users;
use cp_core::parse::audit::{Assembler, AuditOut};

/// Parse the audit trail (oldest rotation first) since `since_epoch`.
pub fn collect(since_epoch: i64, users: &Users) -> AuditOut {
    let mut files: Vec<(std::path::PathBuf, i64)> = fsx::entries("/var/log/audit")
        .into_iter()
        .filter(|p| fsx::name(p).starts_with("audit.log"))
        .map(|p| {
            let m = fsx::mtime(&p);
            (p, m)
        })
        .filter(|(_, m)| *m >= since_epoch)
        .collect();
    files.sort_by_key(|(_, m)| *m);
    let mut a = Assembler::new(since_epoch, |v: &str| users.name(v));
    for (f, _) in files {
        fsx::read_lossy(&f).lines().for_each(|l| a.line(l));
    }
    a.finish()
}
