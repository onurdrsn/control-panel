/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/model/known.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Built-in and well-known service accounts that look strange in a */
/*            sign-in list (UMFD-0, DWM-1 …).                                 */
/*                                                                            */
/* ************************************************************************** */

//! Built-in and well-known service accounts that look strange in a sign-in list (UMFD-0, DWM-1 …).
//! A note only explains the name: it never hides a finding and never changes the score.

use super::Platform;

/// What an unfamiliar account belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownAccount {
    /// User-mode font driver host, `S-1-5-96-*`.
    FontDriver,
    /// Desktop window manager, `S-1-5-90-*`.
    WindowManager,
    /// Ordinary local accounts of the OpenAI Codex sandbox; only the name identifies them.
    CodexSandbox,
}

/// A recognised account; `by_name` when no SID confirmed it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountNote {
    pub kind: KnownAccount,
    pub by_name: bool,
}

fn has_prefix(s: &str, prefix: &str) -> bool {
    s.get(..prefix.len()).is_some_and(|p| p.eq_ignore_ascii_case(prefix))
}

/// Recognise a Windows account. A known SID decides; a name is trusted only when there is no SID
/// (reports of older versions) or when nothing but the name exists (Codex).
pub fn known_account(platform: Platform, name: &str, sid: &str) -> Option<AccountNote> {
    use KnownAccount::*;
    if platform != Platform::Windows {
        return None;
    }
    if ["CodexSandboxOffline", "CodexSandboxOnline"].iter().any(|n| n.eq_ignore_ascii_case(name)) {
        return Some(AccountNote { kind: CodexSandbox, by_name: true });
    }
    let kinds = [(FontDriver, "S-1-5-96-", "UMFD-"), (WindowManager, "S-1-5-90-", "DWM-")];
    kinds.into_iter().find_map(|(kind, by_sid, by_name)| {
        let hit = if sid.is_empty() { has_prefix(name, by_name) } else { has_prefix(sid, by_sid) };
        hit.then_some(AccountNote { kind, by_name: sid.is_empty() })
    })
}

#[cfg(test)]
#[path = "known_tests.rs"]
mod tests;
