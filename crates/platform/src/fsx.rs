/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/fsx.rs                                      */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Small, infallible filesystem helpers used by the collectors.    */
/*                                                                            */
/* ************************************************************************** */

//! Small, infallible filesystem helpers used by the collectors.

use std::path::{Path, PathBuf};

/// File content, or an empty string when unreadable.
pub fn read(p: impl AsRef<Path>) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

/// File content decoded lossily (logs may contain invalid UTF-8).
pub fn read_lossy(p: impl AsRef<Path>) -> String {
    std::fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// Sorted entries of a directory (empty when missing).
pub fn entries(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> =
        std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// File name as a string.
pub fn name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Modification time (unix seconds), 0 when unknown.
pub fn mtime(p: impl AsRef<Path>) -> i64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Write atomically (temp file + rename) so a crash never leaves half a file.
pub fn write_atomic(p: &Path, content: &str) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("cp-tmp");
    std::fs::write(&tmp, content)?;
    std::fs::rename(&tmp, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_and_read() {
        let dir = std::env::temp_dir().join(format!("cp-fsx-{}", std::process::id()));
        let f = dir.join("a/b.txt");
        write_atomic(&f, "hello").unwrap();
        assert_eq!(read(&f), "hello");
        assert!(mtime(&f) > 0);
        assert_eq!(entries(dir.join("a")).len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(read(&f), "");
    }
}
