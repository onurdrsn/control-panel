/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/admin/windows.rs                            */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Windows implementations of the administrator actions            */
/*            (processes, firewall rules, local accounts).                    */
/*                                                                            */
/* ************************************************************************** */

//! Windows implementations of the administrator actions (processes, firewall rules, local accounts).

use super::{Ctx, UNSUPPORTED};
use crate::elevate::ps_quote;
use crate::windows::ps::script_input;
use cp_core::action::choices::LOCKOUT_MINUTES;
use cp_core::action::{Priv, Proto, UserOp};

const ADMINS_SID: &str = "S-1-5-32-544";
/// Reads the password from stdin into `$pw` (never on the command line).
const READ_PW: &str =
    "$pw = ConvertTo-SecureString ([Console]::In.ReadToEnd().TrimEnd()) -AsPlainText -Force;";

fn ps(code: &str, input: Option<&str>) -> Result<String, String> {
    let o = script_input(code, input);
    if o.ok { Ok(o.stdout) } else { Err(format!("{}{}", o.stderr.trim(), o.stdout.trim())) }
}

pub fn run(p: &Priv, ctx: &Ctx) -> Result<String, String> {
    match p {
        Priv::Kill { pid, comm } => kill(*pid, comm),
        Priv::Port { close, port, proto } => port_rule(*close, *port, *proto),
        Priv::Firewall { on } => {
            let st = if *on { "True" } else { "False" };
            ps(&format!("Set-NetFirewallProfile -All -Enabled {st}"), None)?;
            Ok(format!("Windows Güvenlik Duvarı {}", if *on { "açıldı" } else { "kapatıldı" }))
        }
        Priv::Lockout { threshold } => lockout(*threshold),
        Priv::UserAdd { name, admin } => add_user(name, *admin, ctx),
        Priv::User { op, name } => user(*op, name, ctx),
        _ => Err(UNSUPPORTED.into()),
    }
}

/// Duration and window are only accepted together with a threshold.
fn lockout(threshold: u32) -> Result<String, String> {
    let count = format!("/lockoutthreshold:{threshold}");
    if threshold == 0 {
        super::sh("net", &["accounts", &count])?;
        return Ok("Hesap kilitleme kapatıldı".into());
    }
    let (time, window) =
        (format!("/lockoutduration:{LOCKOUT_MINUTES}"), format!("/lockoutwindow:{LOCKOUT_MINUTES}"));
    super::sh("net", &["accounts", &count, &time, &window])?;
    Ok(format!("Hesap kilitleme açıldı: {threshold} yanlış şifre → {LOCKOUT_MINUTES} dakika"))
}

fn kill(pid: u32, comm: &str) -> Result<String, String> {
    let name = ps(&format!("(Get-Process -Id {pid}).ProcessName"), None)?;
    let base = comm.trim_end_matches(".exe");
    if !name.trim().eq_ignore_ascii_case(base) {
        return Err(format!("PID {pid} artık başka bir program ({}); durdurulmadı", name.trim()));
    }
    ps(&format!("Stop-Process -Id {pid} -Force"), None)?;
    Ok(format!("{comm} (PID {pid}) durduruldu"))
}

fn port_rule(close: bool, port: u16, proto: Proto) -> Result<String, String> {
    let p = proto.keyword().to_uppercase();
    let rule = ps_quote(&format!("Security Manager - block {p} {port}"));
    if close {
        let code = format!(
            "New-NetFirewallRule -DisplayName {rule} -Direction Inbound -Action Block \
             -Protocol {p} -LocalPort {port} | Out-Null"
        );
        ps(&code, None)?;
        Ok(format!("{port}/{p} gelen bağlantılara kapatıldı"))
    } else {
        ps(&format!("Remove-NetFirewallRule -DisplayName {rule}"), None)?;
        Ok(format!("{port}/{p} engel kuralı kaldırıldı"))
    }
}

fn add_user(name: &str, admin: bool, ctx: &Ctx) -> Result<String, String> {
    let n = ps_quote(name);
    let create = match ctx.input {
        Some(_) => format!("{READ_PW} New-LocalUser -Name {n} -Password $pw | Out-Null"),
        None => format!("New-LocalUser -Name {n} -NoPassword | Out-Null"),
    };
    let grant =
        if admin { format!("; Add-LocalGroupMember -SID '{ADMINS_SID}' -Member {n}") } else { String::new() };
    ps(&format!("{create}{grant}"), ctx.input.as_deref())?;
    Ok(format!("{name} hesabı oluşturuldu{}", if admin { " (yönetici)" } else { "" }))
}

fn user(op: UserOp, name: &str, ctx: &Ctx) -> Result<String, String> {
    if op.refused_on_self() && name.eq_ignore_ascii_case(&ctx.caller) {
        return Err("Kendi hesabınızda bu işlem yapılamaz.".into());
    }
    let n = ps_quote(name);
    let (code, msg) = match op {
        UserOp::Lock => (format!("Disable-LocalUser -Name {n}"), "kilitlendi"),
        UserOp::Unlock => (format!("Enable-LocalUser -Name {n}"), "kilidi açıldı"),
        UserOp::GrantAdmin => {
            (format!("Add-LocalGroupMember -SID '{ADMINS_SID}' -Member {n}"), "yönetici yapıldı")
        }
        UserOp::RevokeAdmin => {
            (format!("Remove-LocalGroupMember -SID '{ADMINS_SID}' -Member {n}"), "yönetici yetkisi alındı")
        }
        UserOp::Delete => (format!("Remove-LocalUser -Name {n}"), "silindi (profil klasörü korundu)"),
        UserOp::DeleteWithHome => (
            format!(
                "$sid = (Get-LocalUser -Name {n}).SID.Value; Remove-LocalUser -Name {n}; \
                 Get-CimInstance Win32_UserProfile | Where-Object SID -eq $sid | Remove-CimInstance"
            ),
            "profiliyle birlikte silindi",
        ),
        UserOp::Password => {
            (format!("{READ_PW} Set-LocalUser -Name {n} -Password $pw"), "şifresi değiştirildi")
        }
    };
    ps(&code, if op.needs_input() { Some(ctx.input()?) } else { None })?;
    Ok(format!("{name}: {msg}"))
}
