/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/sshd.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: OpenSSH server evaluation (`sshd -T`) and `authorized_keys`     */
/*            parsing.                                                        */
/*                                                                            */
/* ************************************************************************** */

//! OpenSSH server evaluation (`sshd -T`) and `authorized_keys` parsing.

use crate::model::{Setting, SshKey, Status};
use std::collections::HashMap;

/// (key, title, acceptable values, recommendation)
const CHECKS: &[(&str, &str, &[&str], &str)] = &[
    ("permitrootlogin", "Root ile giriş", &["no", "prohibit-password", "without-password"], "no"),
    ("passwordauthentication", "Şifreyle giriş", &["no"], "no (yalnızca anahtar)"),
    ("kbdinteractiveauthentication", "Klavye-etkileşimli giriş", &["no"], "no"),
    ("permitemptypasswords", "Boş şifreyle giriş", &["no"], "no"),
    ("pubkeyauthentication", "Anahtarla giriş", &["yes"], "yes"),
    ("maxauthtries", "En fazla deneme", &["1", "2", "3", "4"], "≤ 4"),
    ("x11forwarding", "X11 yönlendirme", &["no"], "no"),
    ("allowtcpforwarding", "TCP yönlendirme", &["no", "local"], "no"),
    ("port", "Port", &[], ""),
    ("listenaddress", "Dinlenen adres", &[], ""),
    ("allowusers", "İzinli kullanıcılar", &[], "tanımlı olması iyi"),
];

/// Evaluate effective sshd configuration. `active` is the service state (e.g. "active").
pub fn evaluate(sshd_t: &str, active: &str) -> Vec<Setting> {
    let mut m: HashMap<String, Vec<String>> = HashMap::new();
    for (k, v) in sshd_t.lines().filter_map(|l| l.split_once(' ')) {
        m.entry(k.to_lowercase()).or_default().push(v.to_string());
    }
    let on = active == "active";
    let mut res = vec![Setting {
        key: "state".into(),
        title: "SSH sunucusu".into(),
        value: if active.is_empty() { "kurulu değil".into() } else { active.into() },
        recommended: "gerekmiyorsa kapalı".into(),
        status: if on { Status::Warning } else { Status::Good },
        note: if on {
            "Çalışıyor: güvenlik duvarı izin verirse ağdan bağlanılabilir".into()
        } else {
            "Kapalı".into()
        },
    }];
    if m.is_empty() {
        return res;
    }
    for (k, title, good, rec) in CHECKS {
        let v = m
            .get(*k)
            .map(|v| v.join(", "))
            .unwrap_or_else(|| if *k == "allowusers" { "(herkes)".into() } else { "?".into() });
        let status = if good.is_empty() {
            Status::Info
        } else if good.iter().any(|g| v.eq_ignore_ascii_case(g)) {
            Status::Good
        } else if matches!(*k, "permitrootlogin" | "permitemptypasswords") && v == "yes" {
            Status::Bad
        } else {
            Status::Warning
        };
        res.push(Setting {
            key: k.to_string(),
            title: title.to_string(),
            value: v,
            recommended: rec.to_string(),
            status,
            note: String::new(),
        });
    }
    res
}

/// Parse an `authorized_keys` file (options before the key type are skipped).
pub fn authorized_keys(user: &str, file: &str, text: &str) -> Vec<SshKey> {
    let is_type = |p: &&str| p.starts_with("ssh-") || p.starts_with("ecdsa-") || p.starts_with("sk-");
    text.lines()
        .map(str::trim)
        .filter(|t| !t.is_empty() && !t.starts_with('#'))
        .map(|t| {
            let parts: Vec<&str> = t.split_whitespace().collect();
            let ki = parts.iter().position(is_type).unwrap_or(0);
            SshKey {
                user: user.into(),
                file: file.into(),
                kind: parts.get(ki).unwrap_or(&"").to_string(),
                comment: parts.get(ki + 2..).map(|s| s.join(" ")).unwrap_or_default(),
                key: parts.get(ki + 1).unwrap_or(&"").to_string(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluation_flags_dangerous_values() {
        let v =
            evaluate("permitrootlogin yes\npasswordauthentication no\nport 22\nmaxauthtries 6\n", "active");
        let by = |k: &str| v.iter().find(|s| s.key == k).unwrap().status;
        assert_eq!(by("state"), Status::Warning);
        assert_eq!(by("permitrootlogin"), Status::Bad);
        assert_eq!(by("passwordauthentication"), Status::Good);
        assert_eq!(by("maxauthtries"), Status::Warning);
        assert_eq!(by("port"), Status::Info);
        assert_eq!(evaluate("", "").len(), 1);
    }

    #[test]
    fn keys_with_options() {
        let t = "# c\nfrom=\"10.0.0.0/8\" ssh-ed25519 AAAA alice@laptop\necdsa-sha2-nistp256 BBBB\n";
        let k = authorized_keys("alice", "/home/alice/.ssh/authorized_keys", t);
        assert_eq!(k.len(), 2);
        assert_eq!((k[0].kind.as_str(), k[0].comment.as_str()), ("ssh-ed25519", "alice@laptop"));
        assert_eq!(k[1].comment, "");
        assert_eq!((k[0].key.as_str(), k[1].key.as_str()), ("AAAA", "BBBB"));
    }
}
