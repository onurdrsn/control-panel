/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/aide_tests.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: crates/core/src/parse/aide_tests.rs for the Control Panel       */
/*            project                                                         */
/*                                                                            */
/* ************************************************************************** */

use super::aide::*;

const REPORT: &str = "AIDE found differences between database and filesystem!!

Summary:
  Total number of entries:\t10
  Added entries:\t\t1
  Removed entries:\t\t1
  Changed entries:\t\t1

---------------------------------------------------
Added entries:
---------------------------------------------------

f++++++++++++++++: /etc/new.conf

---------------------------------------------------
Removed entries:
---------------------------------------------------

f----------------: /etc/old.conf

---------------------------------------------------
Changed entries:
---------------------------------------------------

f   ...    .C... : /etc/ssh/sshd_config

---------------------------------------------------
Detailed information about changes:
---------------------------------------------------

File: /etc/ssh/sshd_config
  Size      : 3200                             | 3300
  SHA512    : AAAA                             | BBBB
";

#[test]
fn report_entries_with_details() {
    let e = entries(REPORT, 100);
    let kinds: Vec<(&str, &str)> = e.iter().map(|x| (x.kind.as_str(), x.path.as_str())).collect();
    assert_eq!(
        kinds,
        [("added", "/etc/new.conf"), ("removed", "/etc/old.conf"), ("changed", "/etc/ssh/sshd_config")]
    );
    assert_eq!(e[2].detail, ["Size : 3200 | 3300", "SHA512 : AAAA | BBBB"]);
    assert_eq!(entries(REPORT, 1).len(), 1);
}

#[test]
fn database_paths_follow_defines() {
    let conf = "@@define DBDIR /var/lib/aide\ndatabase_in=file:@@{DBDIR}/aide.db\n\
                database_out=file:@@{DBDIR}/aide.db.new.gz\n";
    assert_eq!(databases(conf), ("/var/lib/aide/aide.db".into(), "/var/lib/aide/aide.db.new.gz".into()));
    assert_eq!(databases("").0, "/var/lib/aide/aide.db");
}

#[test]
fn ignore_rules_are_escaped_and_bounded() {
    assert_eq!(ignore_rule("/dev").as_deref(), Some("!/dev"));
    assert_eq!(
        ignore_rule("/etc/firewalld/firewalld.conf.old").as_deref(),
        Some("!/etc/firewalld/firewalld\\.conf\\.old")
    );
    for bad in ["/", "/etc", "/usr/", "relative/x", "/etc/../x", "/etc/a b", "/var/lib"] {
        assert_eq!(ignore_rule(bad), None, "{bad}");
    }
    let once = add_ignore("database_in=x\n", "!/dev").unwrap();
    assert!(once.contains(IGNORE_MARK) && once.ends_with("!/dev\n"));
    assert_eq!(add_ignore(&once, "!/dev"), None);
    let twice = add_ignore(&once, "!/run").unwrap();
    assert_eq!(twice.matches(IGNORE_MARK).count(), 1);
}
