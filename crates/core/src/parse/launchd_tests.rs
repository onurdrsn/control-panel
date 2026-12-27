/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/launchd_tests.rs                          */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for the macOS launchd / lsof / last parsers.         */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for the macOS launchd / lsof / last parsers.

use super::*;

const PLIST: &str = "<plist><dict><key>Label</key><string>com.example.agent</string>\
<key>ProgramArguments</key><array><string>/usr/local/bin/agent</string><string>--quiet</string></array></dict></plist>";

#[test]
fn plist_fields() {
    assert_eq!(plist_string(PLIST, "Label"), "com.example.agent");
    assert_eq!(plist_program(PLIST), "/usr/local/bin/agent --quiet");
    assert_eq!(plist_string(PLIST, "Missing"), "");
}

#[test]
fn launchctl_outputs() {
    let l = list("PID\tStatus\tLabel\n123\t0\tcom.a\n-\t78\tcom.b\n");
    assert_eq!(l[1], ("com.b".into(), "-".into(), "78".into()));
    let d = disabled(
        "disabled services = {\n\t\"com.a\" => disabled\n\t\"com.b\" => enabled\n\t\"com.c\" => true\n}\n",
    );
    assert_eq!(d, ["com.a", "com.c"]);
}

#[test]
fn lsof_listening() {
    let t = "COMMAND PID USER FD TYPE DEVICE SIZE/OFF NODE NAME\nsshd 1 root 3u IPv4 0x1 0t0 TCP *:22 (LISTEN)\n\
cupsd 2 root 5u IPv6 0x2 0t0 TCP [::1]:631 (LISTEN)\n";
    let p = lsof_listen(t);
    assert_eq!((p[0].port, p[0].public, p[0].process.as_str()), (22, true, "sshd"));
    assert_eq!((p[1].addr.as_str(), p[1].public), ("::1", false));
}

#[test]
fn bsd_last() {
    let t = "alice  ttys000  10.0.0.5  Sat Dec 27 10:00   still logged in\nalice  console  Fri Dec 26 09:05 - \
        18:00  (08:55)\nreboot ~  Fri Dec 26 09:00\n";
    let v = last_bsd(t, 2026);
    assert_eq!(v[0].host, "10.0.0.5");
    assert_eq!(v[0].start, "2026-12-27 10:00:00");
    assert_eq!((v[1].host.as_str(), v[1].end.as_str()), ("", "18:00 (08:55)"));
    assert!(v[2].reboot);
}
