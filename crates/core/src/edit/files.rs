/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/edit/files.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Generators for small files the app creates: systemd units,      */
/*            autostart entries, authorized_keys edits.                       */
/*                                                                            */
/* ************************************************************************** */

//! Generators for small files the app creates: systemd units, autostart entries, authorized_keys edits.

/// "New service" form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitDraft {
    pub description: String,
    pub exec_start: String,
    pub user: String,
    pub working_dir: String,
    pub restart: String,
    pub after_network: bool,
}

pub const RESTART: &[&str] = &["no", "on-failure", "always"];

impl UnitDraft {
    pub fn render(&self, user_scope: bool) -> String {
        let mut s = String::from("# Created with Security Manager (control-panel)\n[Unit]\n");
        s += &format!("Description={}\n", self.description.trim());
        if self.after_network {
            s += "Wants=network-online.target\nAfter=network-online.target\n";
        }
        s += &format!("\n[Service]\nType=simple\nExecStart={}\n", self.exec_start.trim());
        if !user_scope && !self.user.trim().is_empty() {
            s += &format!("User={}\n", self.user.trim());
        }
        if !self.working_dir.trim().is_empty() {
            s += &format!("WorkingDirectory={}\n", self.working_dir.trim());
        }
        s += &format!("Restart={}\n", if self.restart.is_empty() { "on-failure" } else { &self.restart });
        let target = if user_scope { "default.target" } else { "multi-user.target" };
        s + &format!("\n[Install]\nWantedBy={target}\n")
    }

    pub fn problems(&self, name: &str) -> Vec<&'static str> {
        let mut p = Vec::new();
        if !(crate::action::valid_unit_name(name) && name.ends_with(".service")) {
            p.push("Ad harf/rakam içermeli ve .service ile bitmeli (ör. yedek.service)");
        }
        if !self.exec_start.trim().starts_with('/') {
            p.push("Çalıştırılacak komut tam yolla başlamalı (/usr/bin/…)");
        }
        let one_line = |s: &str| !s.contains('\n');
        if ![&self.description, &self.exec_start, &self.user, &self.working_dir].iter().all(|s| one_line(s)) {
            p.push("Alanlar tek satır olmalı");
        }
        if !self.user.trim().is_empty() && !crate::action::valid_account_name(self.user.trim()) {
            p.push("Kullanıcı geçerli bir hesap adı olmalı");
        }
        if !RESTART.contains(&self.restart.as_str()) && !self.restart.is_empty() {
            p.push("Yeniden başlatma: no, on-failure veya always");
        }
        p
    }
}

/// XDG autostart entry for a startup program.
pub fn autostart_entry(name: &str, command: &str, comment: &str, enabled: bool) -> String {
    let mut s = format!("[Desktop Entry]\nType=Application\nName={}\nExec={}\n", name.trim(), command.trim());
    if !comment.trim().is_empty() {
        s += &format!("Comment={}\n", comment.trim());
    }
    s + &format!("X-GNOME-Autostart-enabled={enabled}\nHidden={}\n", !enabled)
}

/// File-name friendly id from a display name (`My App` → `my-app`).
pub fn slug(name: &str) -> String {
    let s: String =
        name.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "uygulama".into() } else { s }
}

/// Split an `authorized_keys` line into (type, base64 body) if it looks like a public key.
pub fn key_parts(line: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let is_type = |p: &str| p.starts_with("ssh-") || p.starts_with("ecdsa-") || p.starts_with("sk-");
    let i = parts.iter().position(|p| is_type(p))?;
    let body = parts.get(i + 1)?;
    crate::action::valid_key_body(body).then(|| (parts[i].to_string(), body.to_string()))
}

/// Add a key line (no duplicates) or remove every line carrying `body`.
pub fn edit_keys(content: &str, add: Option<&str>, remove_body: Option<&str>) -> String {
    let mut lines: Vec<String> = content
        .lines()
        .filter(|l| match remove_body {
            Some(b) => key_parts(l).is_none_or(|(_, body)| body != b),
            None => true,
        })
        .map(String::from)
        .collect();
    if let Some(a) = add {
        let body = key_parts(a).map(|(_, b)| b);
        if !lines.iter().any(|l| key_parts(l).map(|(_, b)| b) == body) {
            lines.push(a.trim().to_string());
        }
    }
    if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" }
}
