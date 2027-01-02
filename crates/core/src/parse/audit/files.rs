/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/audit/files.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: What a file-watch audit event did: full paths of the touched    */
/*            files and the system call in words.                             */
/*                                                                            */
/* ************************************************************************** */

//! What a file-watch audit event did: full paths of the touched files and the system call in words.

/// x86_64 and aarch64 system calls that change files, by `arch` and number: (name, meaning).
pub fn syscall(arch: &str, num: &str) -> Option<(&'static str, &'static str)> {
    let n: u32 = num.parse().ok()?;
    let name = match arch {
        "c00000b7" => aarch64(n)?,
        _ => x86_64(n)?,
    };
    Some((name, meaning(name)))
}

fn x86_64(n: u32) -> Option<&'static str> {
    Some(match n {
        1 => "write",
        2 => "open",
        257 => "openat",
        437 => "openat2",
        85 => "creat",
        82 => "rename",
        264 => "renameat",
        316 => "renameat2",
        87 => "unlink",
        263 => "unlinkat",
        83 => "mkdir",
        258 => "mkdirat",
        84 => "rmdir",
        90 => "chmod",
        91 => "fchmod",
        268 => "fchmodat",
        452 => "fchmodat2",
        92 => "chown",
        93 => "fchown",
        94 => "lchown",
        260 => "fchownat",
        76 => "truncate",
        77 => "ftruncate",
        86 => "link",
        265 => "linkat",
        88 => "symlink",
        266 => "symlinkat",
        188..=190 => "setxattr",
        197..=199 => "removexattr",
        132 | 235 | 280 => "utimensat",
        59 | 322 => "execve",
        175 | 313 => "init_module",
        176 => "delete_module",
        159 | 164 | 227 => "settime",
        165 => "mount",
        166 => "umount",
        _ => return None,
    })
}

fn aarch64(n: u32) -> Option<&'static str> {
    Some(match n {
        64 => "write",
        56 => "openat",
        437 => "openat2",
        38 => "renameat",
        276 => "renameat2",
        35 => "unlinkat",
        34 => "mkdirat",
        52 => "fchmod",
        53 => "fchmodat",
        54 => "fchownat",
        55 => "fchown",
        45 => "truncate",
        46 => "ftruncate",
        37 => "linkat",
        36 => "symlinkat",
        5..=7 => "setxattr",
        14..=16 => "removexattr",
        88 => "utimensat",
        221 | 281 => "execve",
        105 | 273 => "init_module",
        106 => "delete_module",
        112 | 170 | 171 => "settime",
        40 => "mount",
        39 => "umount",
        _ => return None,
    })
}

fn meaning(name: &str) -> &'static str {
    match name {
        "write" => "dosyaya yazma",
        "open" | "openat" | "openat2" => "dosyayı yazmak için açma",
        "creat" => "dosya oluşturma",
        "rename" | "renameat" | "renameat2" => "yeniden adlandırma / taşıma",
        "unlink" | "unlinkat" => "silme",
        "mkdir" | "mkdirat" => "klasör oluşturma",
        "rmdir" => "klasör silme",
        "chmod" | "fchmod" | "fchmodat" | "fchmodat2" => "izinleri değiştirme",
        "chown" | "fchown" | "lchown" | "fchownat" => "sahibini değiştirme",
        "truncate" | "ftruncate" => "içeriği kısaltma / sıfırlama",
        "link" | "linkat" => "sabit bağ oluşturma",
        "symlink" | "symlinkat" => "sembolik bağ oluşturma",
        "setxattr" => "genişletilmiş öznitelik değiştirme",
        "removexattr" => "genişletilmiş öznitelik silme",
        "utimensat" => "zaman damgasını değiştirme",
        "execve" => "program çalıştırma",
        "init_module" => "çekirdek modülü yükleme",
        "delete_module" => "çekirdek modülü kaldırma",
        "settime" => "sistem saatini değiştirme",
        "mount" => "dosya sistemi bağlama",
        _ => "dosya sistemi bağlantısını kaldırma",
    }
}

/// Full paths of the touched files: relative names are joined to their PARENT record (or the
/// working directory); `(null)` names are dropped and rpm's temporary `name;hash` suffix removed.
pub fn full_paths(items: &[(String, String)], cwd: &str) -> Vec<String> {
    let parent = items.iter().rev().find(|(_, t)| t == "PARENT").map(|(n, _)| n.as_str()).unwrap_or("");
    let mut out: Vec<String> = Vec::new();
    for (name, kind) in items.iter().filter(|(n, t)| t != "PARENT" && n != "(null)" && !n.is_empty()) {
        let base = if parent.starts_with('/') { parent } else { cwd };
        let full = match name.starts_with('/') || base.is_empty() {
            true => name.clone(),
            false => format!("{}/{}", base.trim_end_matches('/'), name.trim_start_matches("./")),
        };
        let full = strip_rpm_tmp(&full);
        let mark = match kind.as_str() {
            "CREATE" => " (+)",
            "DELETE" => " (−)",
            _ => "",
        };
        let line = format!("{full}{mark}");
        if !out.contains(&line) {
            out.push(line);
        }
    }
    if out.is_empty() && parent.starts_with('/') {
        out.push(strip_rpm_tmp(parent));
    }
    out
}

fn strip_rpm_tmp(p: &str) -> String {
    match p.rsplit_once(';') {
        Some((head, tail)) if tail.len() == 8 && tail.bytes().all(|b| b.is_ascii_hexdigit()) => {
            head.to_string()
        }
        _ => p.to_string(),
    }
}
