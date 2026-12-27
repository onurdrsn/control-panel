/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/edit/cron.rs                                    */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: crontab editing: schedule validation, line rendering and        */
/*            replace/remove/append of one job.                               */
/*                                                                            */
/* ************************************************************************** */

//! crontab editing: schedule validation, line rendering and replace/remove/append of one job.

use crate::model::CronEntry;
use crate::parse::cron;

/// Ready-made schedules offered by the form (label, expression).
pub const PRESETS: &[(&str, &str)] = &[
    ("Her 5 dakikada", "*/5 * * * *"),
    ("Saatte bir", "0 * * * *"),
    ("Her gün 03:00", "0 3 * * *"),
    ("Hafta içi 09:00", "0 9 * * 1-5"),
    ("Her pazartesi 03:00", "0 3 * * 1"),
    ("Her ayın 1'i 03:00", "0 3 1 * *"),
    ("Bilgisayar açılınca", "@reboot"),
];

const MACROS: &[&str] =
    &["@reboot", "@yearly", "@annually", "@monthly", "@weekly", "@daily", "@midnight", "@hourly"];

/// Five cron fields (numbers, ranges, steps, lists, names) or a macro.
pub fn valid_schedule(s: &str) -> bool {
    let s = s.trim();
    if s.starts_with('@') {
        return MACROS.contains(&s);
    }
    let fields: Vec<&str> = s.split_whitespace().collect();
    fields.len() == 5
        && fields.iter().all(|f| f.chars().all(|c| c.is_ascii_alphanumeric() || "*/,-".contains(c)))
}

/// The crontab line of an entry (`user_field` for /etc/crontab and cron.d files).
pub fn line(e: &CronEntry, user_field: bool) -> String {
    if user_field {
        format!("{} {} {}", e.schedule.trim(), e.user.trim(), e.command.trim())
    } else {
        format!("{} {}", e.schedule.trim(), e.command.trim())
    }
}

/// Problems with an entry before it is saved.
pub fn problems(e: &CronEntry, user_field: bool) -> Vec<&'static str> {
    let mut p = Vec::new();
    if !valid_schedule(&e.schedule) {
        p.push("Zamanlama 5 alan (dakika saat gün ay haftanın-günü) ya da @reboot gibi olmalı");
    }
    if e.command.trim().is_empty() || e.command.contains('\n') {
        p.push("Komut boş olamaz ve tek satır olmalı");
    }
    if user_field && !crate::action::valid_account_name(e.user.trim()) {
        p.push("Çalıştıracak kullanıcı geçerli bir hesap adı olmalı");
    }
    p
}

fn same(l: &str, e: &CronEntry, user_field: bool) -> bool {
    cron::parse("", l, user_field, &e.user).first().is_some_and(|x| {
        x.schedule == e.schedule && x.command == e.command && (!user_field || x.user == e.user)
    })
}

/// Apply one change to a crontab text: replace `old` with `new`, delete `old`, or append `new`.
pub fn save(
    content: &str,
    old: Option<&CronEntry>,
    new: Option<&CronEntry>,
    user_field: bool,
) -> Result<String, String> {
    let mut lines: Vec<String> = content.lines().map(String::from).collect();
    match old {
        Some(o) => {
            let i = lines
                .iter()
                .position(|l| same(l, o, user_field))
                .ok_or("Satır bulunamadı (değişmiş olabilir)")?;
            match new {
                Some(n) => lines[i] = line(n, user_field),
                None => {
                    lines.remove(i);
                }
            }
        }
        None => lines.push(line(new.ok_or("eklenecek satır yok")?, user_field)),
    }
    Ok(lines.join("\n") + "\n")
}

/// Every job line of a system table must have a valid schedule and user.
pub fn validate_table(content: &str) -> Result<(), String> {
    for (i, l) in content.lines().enumerate() {
        let t = l.trim();
        if t.is_empty() || t.starts_with('#') || cron::is_assignment(t) {
            continue;
        }
        let ok = cron::parse("", t, true, "").first().is_some_and(|e| problems(e, true).is_empty());
        if !ok {
            return Err(format!("{}. satır geçersiz: {t}", i + 1));
        }
    }
    Ok(())
}
