/* ************************************************************************** */
/*                                                                            */
/*   File:    tools/norm/src/i18n/select.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/28                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Which literals are interface text, and their catalog key        */
/*            (format placeholders become `{}`).                              */
/*                                                                            */
/* ************************************************************************** */

//! Which literals are interface text, and their catalog key (format placeholders become `{}`).

use std::collections::HashSet;

const TURKISH: &[char] = &['ç', 'ğ', 'ı', 'ö', 'ş', 'ü', 'Ç', 'Ğ', 'İ', 'Ö', 'Ş', 'Ü'];

/// Words that also occur in Turkish sentences but alone do not make a literal Turkish.
const SHARED: &[&str] = &[
    "ssh",
    "sshd",
    "docker",
    "pid",
    "cpu",
    "ram",
    "sudo",
    "root",
    "aide",
    "systemd",
    "linux",
    "windows",
    "macos",
    "apparmor",
    "selinux",
    "audit",
    "auditd",
    "polkit",
    "pam",
    "cron",
    "tcp",
    "udp",
    "syn",
    "rst",
    "dns",
    "ddos",
    "port",
    "program",
    "service",
    "socket",
    "timer",
    "unit",
    "kernel",
    "firewalld",
    "ufw",
    "nftables",
    "fail2ban",
    "etckeeper",
    "zypper",
    "dnf",
    "apt",
    "pacman",
    "brew",
    "winget",
    "boot",
    "secure",
    "luks",
    "mac",
    "uid",
    "gid",
    "ipv4",
    "ipv6",
    "http",
    "https",
    "ufw",
    "block",
    "reject",
    "drop",
    "filter",
    "url",
    "api",
    "json",
    "id",
    "ttl",
    "rpm",
    "flatpak",
    "snap",
    "hosts",
    "networkmanager",
    "profile",
    "security",
    "sudoers",
    "pid",
    "tty",
    "user",
    "ssh-ed25519",
    "authorized_keys",
    "usb",
    "usbguard",
    "clamav",
    "rkhunter",
    "crowdsec",
    "ollama",
    "anydesk",
    "teamviewer",
    "rustdesk",
    "samba",
    "nfs",
    "avahi",
    "bluez",
    "bluetooth",
    "apache",
    "nginx",
    "snapper",
    "alpine",
    "latest",
    "all",
    "the",
    "and",
    "for",
    "not",
    "set",
    "exec",
    "path",
    "name",
    "type",
    "status",
    "state",
    "size",
    "image",
    "tag",
    "repo",
    "enabled",
    "disabled",
    "static",
    "masked",
    "active",
    "inactive",
    "failed",
    "running",
    "dead",
    "exited",
    "loaded",
    "web",
    "vnc",
    "rdp",
    "smb",
    "nat",
    "lan",
    "wan",
    "wlan",
    "eth",
    "mdns",
    "ssdp",
    "upnp",
    "netbios",
    "snmp",
    "ntp",
    "dhcp",
    "llmnr",
    "steam",
    "spotify",
    "plex",
    "tuya",
    "ubiquiti",
    "syncthing",
    "chromecast",
    "google",
    "cast",
    "kde",
    "connect",
    "discovery",
    "telnet",
    "online",
    "network",
    "target",
];

pub fn turkish(s: &str) -> bool {
    s.chars().any(|c| TURKISH.contains(&c))
}

fn words(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphabetic()).filter(|w| w.chars().count() >= 3).map(str::to_lowercase)
}

/// Starts like a path, an option, a variable, a URL or a comment.
fn path_like(t: &str) -> bool {
    t.starts_with(['/', '-', '.', '$', '%', '@', '\\', '^', '#', '~']) || t.starts_with("http")
}

/// Vocabulary of the Turkish literals (plus `extra`), minus words shared with code and words the
/// English catalog uses (technical words that also appear inside Turkish sentences).
pub fn vocabulary<'a>(
    lits: impl Iterator<Item = &'a str>,
    extra: &[String],
    english: impl Iterator<Item = &'a str>,
) -> HashSet<String> {
    let mut not: HashSet<String> = SHARED.iter().map(|w| w.to_string()).collect();
    not.extend(english.flat_map(words));
    let turkish_words = lits.filter(|s| turkish(s)).flat_map(words);
    let extra_words = extra.iter().flat_map(|s| words(s).collect::<Vec<_>>());
    turkish_words.chain(extra_words).filter(|w| !not.contains(w)).collect()
}

/// One token such as `apparmor-utils`, `kernel.sysrq` or `etc-uncommitted:{}`.
fn identifier(t: &str) -> bool {
    !t.contains(' ') && !t.trim_end_matches(':').chars().all(char::is_alphabetic)
}

/// Turkish interface text: a Turkish letter (a lone path does not count), or a word that only
/// Turkish literals use.
pub fn is_text(s: &str, vocab: &HashSet<String>) -> bool {
    let t = s.trim();
    if !t.chars().any(char::is_alphabetic) || t.starts_with("http") {
        return false;
    }
    if turkish(t) {
        return t.contains(' ') || !path_like(t);
    }
    !path_like(t) && !identifier(t) && words(t).any(|w| vocab.contains(&w))
}

/// Catalog key: every `{…}` placeholder becomes `{}`; `{{` and `}}` stay literal.
pub fn key(s: &str) -> String {
    let (mut out, mut it) = (String::new(), s.chars().peekable());
    while let Some(c) = it.next() {
        match c {
            '{' if it.peek() == Some(&'{') => out.push_str(&String::from_iter([c, it.next().unwrap_or(c)])),
            '{' => {
                for x in it.by_ref() {
                    if x == '}' {
                        break;
                    }
                }
                out.push_str("{}");
            }
            _ => out.push(c),
        }
    }
    out
}
