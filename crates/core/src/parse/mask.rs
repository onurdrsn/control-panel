/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/mask.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Hides values that may be passwords, tokens or keys in command   */
/*            lines. It errs on the side of                                   */
/*                                                                            */
/* ************************************************************************** */

//! Hides values that may be passwords, tokens or keys in command lines. It errs on the side of
//! hiding too much: a masked file hash is harmless, a visible password is not.

use regex::{Captures, Regex};
use std::sync::LazyLock;

pub const MASK: &str = "••••";

/// A quoted string (a missing closing quote takes the rest) or one word.
const VALUE: &str = r#"(?:"(?:[^"`]|`.|"")*"?|'(?:[^']|'')*'?|[^\s;|)}"',]+)"#;
/// Names whose value is secret, as part of a longer name too (`$dbPassword`, `GITHUB_TOKEN`).
const SECRET: &[&str] = &[
    "pass(?:word|wd|phrase|code)?",
    "pwd",
    "pw",
    "secret",
    "token",
    "cred(?:entials?)?",
    "(?:api|access|account|private|shared)[_-]?key",
    "connection[_-]?string",
    "auth(?:orization)?",
    "sifre",
    "şifre",
    "parola",
];
/// Beginnings of well-known tokens (GitHub, GitLab, Slack, OpenAI, Stripe, npm, AWS, Google, JWT …).
const TOKENS: &str =
    r"gh[pousr]_|github_pat_|glpat-|xox[a-z]-|sk-|[psr]k_live_|npm_|pypi-|hf_|AKIA|ASIA|AIza|ya29\.|eyJ";

static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    let v = VALUE;
    let s = format!("(?:{})", SECRET.join("|"));
    let list = [
        // Authorization: Bearer abc — before `name: value`, which would stop at "Bearer".
        (r"\b(bearer|basic|negotiate|digest)\s+[A-Za-z0-9+/=._~-]{6,}".to_string(), "${1} ••••"),
        // https://user:password@host
        (r"([a-z][a-z0-9+.-]*://[^\s/:@]*):[^\s/@]+@".to_string(), "${1}:••••@"),
        // -Password x, --token x, /pass:x, /p:x
        (format!(r"((?:^|\s)(?:--?|/)[\w-]*{s}[\w-]*(?:\s*[:=]\s*|\s+)){v}"), "${1}••••"),
        (format!(r"((?:^|\s)/(?:p|rp|pass|password):){v}"), "${1}••••"),
        // $token = x, "password": x, PWD=x; the name may be quoted, cast or indexed.
        (format!(r#"([\w.$:\[\]-]*{s}[\w-]*['"\])}}]*\s*[:=]\s*(?:\[[\w.\[\]]+\]\s*)?){v}"#), "${1}••••"),
        // ConvertTo-SecureString [-String] x
        (format!(r"(ConvertTo-SecureString\s+(?:-String\s+)?)({v})"), "${1}••••"),
        // net user name x / net use … x
        (format!(r"(\bnet1?(?:\.exe)?\s+user\s+{v}\s+)([^\s/]\S*)"), "${1}••••"),
        (r"(\bnet1?(?:\.exe)?\s+use\s+(?:[a-z*]:?\s+)?\\\\\S+\s+)([^\s/]\S*)".to_string(), "${1}••••"),
        // curl -u user:x, sshpass -p x, mysql -px
        (r#"((?:\s-u|--user|--proxy-user)[\s=]+["']?[^\s:"']+:)[^\s"']+"#.to_string(), "${1}••••"),
        (
            format!(r"(\b(?:sshpass|plink|pscp|putty|psexec|psexec64)(?:\.exe)?\b.*?\s-(?:p|pw)\s*){v}"),
            "${1}••••",
        ),
        (r"(\b(?:mysql|mysqldump|mysqladmin|mariadb)(?:\.exe)?\b.*?\s-p)([^\s]+)".to_string(), "${1}••••"),
        // echo x | docker login --password-stdin
        (
            format!(r"((?:echo|write-output|write-host)\s+){v}(.*\|.*(?:-stdin|with-token|login))"),
            "${1}••••${2}",
        ),
        (format!(r"(^\s*){v}(\s*\|.*(?:password-stdin|with-token))"), "${1}••••${2}"),
        // Well-known token shapes.
        (format!(r"\b(?:{TOKENS})[A-Za-z0-9._~+/=-]{{8,}}"), MASK),
    ];
    list.into_iter().map(|(re, to)| (Regex::new(&format!("(?is){re}")).unwrap(), to)).collect()
});

/// Long runs of letters and digits that look random.
static RANDOM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9_+=]{24,}").unwrap());

/// Apply one rule; `-PassThru` only looks like a secret's name.
fn hide(t: &str, re: &Regex, to: &str) -> String {
    let one = |c: &Captures| {
        if c[0].to_ascii_lowercase().contains("-passthru") {
            return c[0].to_string();
        }
        let mut out = String::new();
        c.expand(to, &mut out);
        out
    };
    re.replace_all(t, one).into_owned()
}

/// `text` with everything that may be a secret replaced by dots.
pub fn mask(text: &str) -> String {
    // A private key pasted into a command is dropped as a whole.
    if text.contains("PRIVATE KEY-----") {
        return MASK.into();
    }
    // A line continued with a backtick is one command.
    let joined = text.replace("`\r\n", "\n").replace("`\n", "\n");
    let out = RULES.iter().fold(joined, |t, (re, to)| hide(&t, re, to));
    let random = |c: &Captures| {
        let w = &c[0];
        let mixed = w.chars().any(|c| c.is_ascii_digit()) && w.chars().any(|c| c.is_ascii_alphabetic());
        if mixed { MASK.to_string() } else { w.to_string() }
    };
    RANDOM.replace_all(&out, random).into_owned()
}

#[cfg(test)]
#[path = "mask_tests.rs"]
mod tests;
