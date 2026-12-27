/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/unix/cron.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Reads system crontabs, cron.d drop-ins, periodic directories,   */
/*            user spools and at jobs.                                        */
/*                                                                            */
/* ************************************************************************** */

//! Reads system crontabs, cron.d drop-ins, periodic directories, user spools and at jobs.

use crate::fsx;
use cp_core::model::CronEntry;
use cp_core::parse::cron::parse;
use std::path::Path;

const SPOOLS: &[&str] = &[
    "/var/spool/cron/tabs",
    "/var/spool/cron/crontabs",
    "/var/spool/cron",
    "/usr/lib/cron/tabs",
    "/var/at/tabs",
];
const PERIODIC: &[(&str, &str)] = &[
    ("/etc/cron.hourly", "@hourly"),
    ("/etc/cron.daily", "@daily"),
    ("/etc/cron.weekly", "@weekly"),
    ("/etc/cron.monthly", "@monthly"),
    ("/etc/periodic/daily", "@daily"),
    ("/etc/periodic/weekly", "@weekly"),
    ("/etc/periodic/monthly", "@monthly"),
];

/// Every scheduled cron/at job on the machine (needs root for user spools).
pub fn collect() -> Vec<CronEntry> {
    let mut res = parse("/etc/crontab", &fsx::read("/etc/crontab"), true, "");
    for f in fsx::entries("/etc/cron.d") {
        res.extend(parse(&f.to_string_lossy(), &fsx::read(&f), true, ""));
    }
    for (dir, when) in PERIODIC {
        for f in fsx::entries(dir).into_iter().filter(|f| f.is_file()) {
            let command = f.to_string_lossy().into_owned();
            res.push(CronEntry {
                source: dir.to_string(),
                user: "root".into(),
                schedule: when.to_string(),
                command,
            });
        }
    }
    for dir in SPOOLS {
        for f in fsx::entries(dir).into_iter().filter(|f| f.is_file()) {
            res.extend(parse(&f.to_string_lossy(), &fsx::read(&f), false, &fsx::name(&f)));
        }
    }
    res.extend(at_jobs(Path::new("/var/spool/atjobs")));
    res
}

fn at_jobs(dir: &Path) -> Vec<CronEntry> {
    fsx::entries(dir)
        .into_iter()
        .filter(|f| f.is_file() && !fsx::name(f).starts_with('.'))
        .map(|f| CronEntry {
            source: "at".into(),
            user: super::owner_uid(&f).to_string(),
            schedule: "bir kez (at)".into(),
            command: f.to_string_lossy().into_owned(),
        })
        .collect()
}
