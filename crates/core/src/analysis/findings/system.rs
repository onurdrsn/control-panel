/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/analysis/findings/system.rs                     */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: System rules: mandatory access control, kernel hardening and    */
/*            platform security settings.                                     */
/*                                                                            */
/* ************************************************************************** */

//! System rules: mandatory access control, kernel hardening and platform security settings.

use crate::analysis::{Ctx, Finding, SecTab, Sev, Target, finding};
use crate::model::{Feature, Status};

pub(super) fn rules(ctx: &Ctx, f: &mut Vec<Finding>) {
    let s = &ctx.r.security;
    let m = &s.access;
    if !ctx.r.lacks(Feature::AccessControl) && !m.apparmor_enabled && m.selinux != "enforcing" {
        f.push(finding(
            Sev::Crit,
            "Erişim denetimi",
            "AppArmor/SELinux etkin değil".into(),
            String::new(),
            Target::Security(SecTab::Access),
        ));
    }
    let complain = m.profiles.iter().filter(|p| p.mode == "complain").count();
    if complain > 0 {
        let t = format!("{complain} AppArmor profili yalnızca uyarı (complain) modunda");
        f.push(finding(Sev::Info, "Erişim denetimi", t, String::new(), Target::Security(SecTab::Access)));
    }
    let weak: Vec<&str> =
        s.kernel.iter().filter(|k| k.status == Status::Warning).map(|k| k.key.as_str()).collect();
    if !weak.is_empty() {
        let t = format!("{} çekirdek ayarı önerilenden farklı", weak.len());
        f.push(finding(Sev::Info, "Çekirdek", t, weak.join(", "), Target::Security(SecTab::Kernel)));
    }
    for st in s.system.iter().filter(|x| matches!(x.status, Status::Warning | Status::Bad)) {
        let sev = if st.status == Status::Bad { Sev::Crit } else { Sev::Warn };
        f.push(finding(
            sev,
            "Sistem",
            format!("{}: {}", st.title, st.value),
            st.note.clone(),
            Target::Security(SecTab::System),
        ));
    }
}
