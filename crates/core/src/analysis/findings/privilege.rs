/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/findings/privilege.rs                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Privilege rules: sudoers risks, UID-0 clones, empty passwords,  */
/*            docker group.                                                   */
/*                                                                            */
/* ************************************************************************** */

//! Privilege rules: sudoers risks, UID-0 clones, empty passwords, docker group.

use crate::analysis::{Ctx, Finding, SecTab, Sev, Target, finding};
use crate::model::{PasswordState, Risk, RuleKind};
use crate::text::base;

const PRIV: Target = Target::Security(SecTab::Privileges);
const ACC: Target = Target::Security(SecTab::Accounts);

pub(super) fn rules(ctx: &Ctx, f: &mut Vec<Finding>) {
    let s = &ctx.r.security;
    for rule in &s.sudoers {
        let file = base(&rule.file);
        match (rule.risk, rule.kind) {
            (Risk::Critical, RuleKind::Rule) => f.push(finding(
                Sev::Crit,
                "Yetki",
                format!("Şifresiz tam root yetkisi: {}", rule.principal),
                format!(
                    "{file} → \"{}\". Bu kullanıcı olarak çalışan HER program şifre sormadan root olabilir.",
                    rule.text
                ),
                PRIV,
            )),
            (Risk::Critical, _) => f.push(finding(
                Sev::Crit,
                "Yetki",
                "sudo kimlik doğrulaması kapalı".into(),
                rule.text.clone(),
                PRIV,
            )),
            (Risk::Warning, _) => f.push(finding(
                Sev::Warn,
                "Yetki",
                format!("Riskli sudo kuralı: {}", rule.principal),
                format!("{file}: {}", rule.text),
                PRIV,
            )),
            _ => {}
        }
    }
    accounts(ctx, f);
}

fn accounts(ctx: &Ctx, f: &mut Vec<Finding>) {
    for a in &ctx.r.security.accounts {
        if a.uid0 {
            f.push(finding(
                Sev::Crit,
                "Hesap",
                format!("root dışında UID 0 hesap: {}", a.name),
                "Bu hesap root ile aynı yetkiye sahip".into(),
                ACC,
            ));
        }
        if a.password == PasswordState::Empty && a.can_login {
            f.push(finding(
                Sev::Crit,
                "Hesap",
                format!("Şifresiz giriş yapılabilen hesap: {}", a.name),
                String::new(),
                ACC,
            ));
        }
        if a.uid >= 1000 && a.groups.iter().any(|g| g == "docker") {
            let d = "docker grubu fiilen root yetkisi verir (konteynerle tüm diske erişilebilir)";
            f.push(finding(Sev::Warn, "Yetki", format!("{} docker grubunda", a.name), d.into(), ACC));
        }
    }
}
