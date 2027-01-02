/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/mask_tests.rs                             */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Tests for hiding secrets in commands. `S3cr3t…` must never      */
/*            survive.                                                        */
/*                                                                            */
/* ************************************************************************** */

//! Tests for hiding secrets in commands. What replaces `<X>` must never survive.

use super::*;

#[test]
fn secrets_are_hidden() {
    for c in [
        "$env:GITHUB_TOKEN = '<X> x'",
        "$dbPassword=\"<X> with spaces\"; Connect-Db",
        "$pw = <X>",
        "Connect-It -User ayse -Password <X> -Verbose",
        "tool --api-key=<X>",
        "tool --token <X>",
        "curl -H \"Authorization: Bearer <X>.<X>\" https://example.com",
        "curl -u ayse:<X> https://example.com",
        "git clone https://ayse:<X>@example.com/x.git",
        "$s = ConvertTo-SecureString '<X>' -AsPlainText -Force",
        "ConvertTo-SecureString -String <X> -AsPlainText -Force",
        "net user ayse <X> /add",
        "net use Z: \\\\server\\share <X> /user:ayse",
        "cmdkey /add:server /user:ayse /pass:<X>",
        "sshpass -p <X> ssh ayse@server",
        "plink -ssh server -pw <X>",
        "mysql -u root -p<X> db",
        "echo <X> | docker login -u ayse --password-stdin",
        "'<X>' | gh auth login --with-token",
        "@{ \"password\" = \"<X>\" } | ConvertTo-Json",
        "Invoke-RestMethod -Body '{\"client_secret\": \"<X>\"}'",
        "$cs = \"Server=.;User Id=sa;Password=<X>;\"",
        "[string]$parola = '<X>'",
        "$token = `\n\"<X>\"",
        "git push https://ghp_<X><X><X>@github.com/a/b",
        "setx OPENAI sk-<X><X><X>",
        "Set-It abcdef<X>abcdef0123456789",
        "-----BEGIN OPENSSH PRIVATE KEY-----\n<X>\n-----END OPENSSH PRIVATE KEY-----",
    ] {
        // Put in here, so that secret scanners do not take the examples for real secrets.
        let c = c.replace("<X>", "S3cr3t");
        let m = mask(&c);
        assert!(!m.contains("S3cr3t") && m.contains(MASK), "{c}\n → {m}");
    }
}

#[test]
fn ordinary_commands_stay_readable() {
    for c in [
        "Get-ChildItem C:\\Users\\ayse\\Documents -Recurse",
        "git commit -m \"fix the login page\"",
        "cargo test --workspace --locked",
        "Get-Service -Name wuauserv | Restart-Service",
        "net user ayse",
        "net user ayse /delete",
        "winget install --id Docker.DockerDesktop --exact",
        "cd ..",
        "Start-Process a.exe -PassThru -Wait",
        "Get-WinEvent -LogName Microsoft-Windows-PowerShell/Operational",
        "ssh -p 2222 ayse@server",
    ] {
        assert_eq!(mask(c), c);
    }
}

#[test]
fn the_rest_of_the_command_is_kept() {
    assert_eq!(mask("login -User ayse -Password 'a b' -Verbose"), "login -User ayse -Password •••• -Verbose");
    assert_eq!(mask("net user ayse gizli /add"), "net user ayse •••• /add");
}
