/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/desktop.rs                                */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: freedesktop `.desktop` entry parsing and the XDG autostart      */
/*            override rules.                                                 */
/*                                                                            */
/* ************************************************************************** */

//! freedesktop `.desktop` entry parsing and the XDG autostart override rules.

/// Value of `key` inside the `[Desktop Entry]` group (localized keys are ignored).
pub fn get<'a>(text: &'a str, key: &str) -> &'a str {
    let mut in_main = false;
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            in_main = t == "[Desktop Entry]";
            continue;
        }
        if in_main && let Some(v) = t.strip_prefix(key).and_then(|r| r.trim_start().strip_prefix('=')) {
            return v.trim();
        }
    }
    ""
}

/// Whether an autostart entry would be launched on this desktop.
pub fn is_enabled(text: &str, desktop: &str) -> bool {
    if get(text, "Hidden").eq_ignore_ascii_case("true") || get(text, "X-GNOME-Autostart-enabled") == "false" {
        return false;
    }
    let only = get(text, "OnlyShowIn");
    let not = get(text, "NotShowIn");
    let has = |list: &str| {
        !desktop.is_empty() && list.split(';').any(|d| !d.is_empty() && desktop.split(':').any(|x| x == d))
    };
    (only.is_empty() || has(only)) && !has(not)
}

/// Return `text` with `Hidden=` set to the requested state (adds the key when missing).
pub fn with_hidden(text: &str, hidden: bool) -> String {
    let value = if hidden { "true" } else { "false" };
    let mut out = Vec::new();
    let (mut in_main, mut done) = (false, false);
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            if in_main && !done {
                out.push(format!("Hidden={value}"));
                done = true;
            }
            in_main = t == "[Desktop Entry]";
        } else if in_main && (t.starts_with("Hidden=") || t.starts_with("X-GNOME-Autostart-enabled=")) {
            if !done && t.starts_with("Hidden=") {
                out.push(format!("Hidden={value}"));
                done = true;
            }
            continue;
        }
        out.push(l.to_string());
    }
    if !done {
        out.push(format!("Hidden={value}"));
    }
    out.join("\n") + "\n"
}

/// Minimal override that hides a system-wide entry for one user.
pub fn hidden_override(name: &str) -> String {
    format!("[Desktop Entry]\nType=Application\nName={name}\nHidden=true\nX-Control-Panel-Override=true\n")
}

/// True when `text` is an override created by [`hidden_override`].
pub fn is_our_override(text: &str) -> bool {
    get(text, "X-Control-Panel-Override") == "true"
}

#[cfg(test)]
mod tests {
    use super::*;

    const E: &str = "[Desktop Entry]\nName=Foo\nName[tr]=Fu\nExec=foo --bg\nOnlyShowIn=GNOME;\n[Desktop Action \
        x]\nExec=bar\n";

    #[test]
    fn reads_main_group_only() {
        assert_eq!(get(E, "Exec"), "foo --bg");
        assert_eq!(get(E, "Name"), "Foo");
        assert_eq!(get(E, "Missing"), "");
    }

    #[test]
    fn desktop_filters() {
        assert!(is_enabled(E, "GNOME"));
        assert!(!is_enabled(E, "KDE"));
        assert!(!is_enabled("[Desktop Entry]\nHidden=true\n", "GNOME"));
        assert!(is_enabled("[Desktop Entry]\nNotShowIn=KDE;\n", "ubuntu:GNOME"));
    }

    #[test]
    fn hidden_toggle_roundtrip() {
        let off = with_hidden(E, true);
        assert_eq!(get(&off, "Hidden"), "true");
        assert!(!is_enabled(&off, "GNOME"));
        let on = with_hidden(&off, false);
        assert_eq!(on.matches("Hidden=").count(), 1);
        assert!(is_enabled(&on, "GNOME"));
        assert_eq!(get(&on, "Exec"), "foo --bg");
    }

    #[test]
    fn override_marker() {
        let o = hidden_override("Foo");
        assert!(is_our_override(&o) && !is_enabled(&o, ""));
        assert!(!is_our_override(E));
    }
}
