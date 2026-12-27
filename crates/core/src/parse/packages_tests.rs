/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/packages_tests.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for package history parsers.                         */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for package history parsers.

use super::*;

#[test]
fn zypper_history() {
    let t = "# header\n2026-12-26 18:45:00|command|root@pc|'zypper' 'dup'|\n\
2026-12-26 18:46:00|install|vim|9.1-1|x86_64|root@pc|repo|sha|\n\
2026-12-26 18:47:00|remove |nano|8.0-1|x86_64|root@pc|\n2025-01-01 00:00:00|install|old|1|x|r|\n";
    let v = zypper(t, "2026-01-01 00:00:00");
    assert_eq!(v.len(), 3);
    assert_eq!((v[0].action.as_str(), v[0].name.as_str()), ("command", "zypper dup"));
    assert_eq!((v[1].action.as_str(), v[1].version.as_str()), ("install", "9.1-1"));
    assert_eq!(v[2].action, "remove");
    assert_eq!(zypper_last_update(t).unwrap(), "2026-12-26 18:45:00");
}

#[test]
fn apt_history() {
    let t = "Start-Date: 2026-12-27  10:00:00\nCommandline: apt install curl\nRequested-By: alice (1000)\n\
Install: curl:amd64 (8.5.0-2), libcurl4:amd64 (8.5.0-2, automatic)\nEnd-Date: 2026-12-27  10:00:05\n";
    let v = apt(t, "2026-12-27 00:00:00");
    assert_eq!(v[0].action, "command");
    assert_eq!(v.len(), 3);
    assert_eq!((v[1].name.as_str(), v[1].version.as_str()), ("curl", "8.5.0-2"));
    assert_eq!(v[2].version, "automatic");
}

#[test]
fn pacman_log() {
    let t = "[2026-12-27T10:00:00+0300] [PACMAN] Running 'pacman -Syu'\n\
[2026-12-27T10:00:01+0300] [ALPM] upgraded linux (6.1-1 -> 6.2-1)\n\
[2026-12-27T10:00:02+0300] [ALPM] removed foo (1.0-1)\n[2026-12-27T10:00:03+0300] [ALPM] transaction completed\n";
    let v = pacman(t, "2026-12-27 00:00:00");
    assert_eq!(v.len(), 3);
    assert_eq!(v[0].name, "pacman -Syu");
    assert_eq!((v[1].action.as_str(), v[1].name.as_str()), ("install", "linux"));
    assert_eq!(v[2].action, "remove");
}
