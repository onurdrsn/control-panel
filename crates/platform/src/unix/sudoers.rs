/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/unix/sudoers.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Walks /etc/sudoers and every included file, returning rated     */
/*            rules and file metadata.                                        */
/*                                                                            */
/* ************************************************************************** */

//! Walks /etc/sudoers and every included file, returning rated rules and file metadata.

use super::file_info;
use crate::fsx;
use cp_core::model::{FileInfo, SudoRule};
use cp_core::parse::sudoers::{includedir_accepts, parse};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const ROOTS: &[&str] = &["/etc/sudoers", "/usr/etc/sudoers", "/private/etc/sudoers"];

/// All sudoers rules reachable from the main files (cycle-safe).
pub fn collect() -> (Vec<SudoRule>, Vec<FileInfo>) {
    let mut queue: Vec<PathBuf> = ROOTS.iter().rev().map(PathBuf::from).collect();
    let (mut seen, mut files, mut rules) = (HashSet::new(), Vec::new(), Vec::new());
    while let Some(f) = queue.pop() {
        let canon = f.canonicalize().unwrap_or_else(|_| f.clone());
        if !f.is_file() || !seen.insert(canon) {
            continue;
        }
        let dir = f.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let text = fsx::read(&f);
        let (r, includes) = parse(&f.to_string_lossy(), &dir, &text);
        rules.extend(r);
        files.push(FileInfo { content: text, ..file_info(&f) });
        for inc in includes.into_iter().rev() {
            if inc.dir {
                let mut v: Vec<PathBuf> = fsx::entries(&inc.path)
                    .into_iter()
                    .filter(|p| includedir_accepts(&fsx::name(p)))
                    .collect();
                v.reverse();
                queue.extend(v);
            } else {
                queue.push(Path::new(&inc.path).to_path_buf());
            }
        }
    }
    (rules, files)
}
