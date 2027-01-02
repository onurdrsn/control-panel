/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/windows/snapshot.rs                         */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Snapshot of the places Windows programs use to start themselves */
/*            or redirect others. Read-only:                                  */
/*                                                                            */
/* ************************************************************************** */

//! Snapshot of the places Windows programs use to start themselves or redirect others. Read-only:
//! nothing is ever written to the registry here, only the snapshot file of the user.

use super::ps;
use crate::{fsx, paths};
use cp_core::model::{Area, Items, Snapshot, SystemChanges};
use cp_core::text::{fmt_epoch, parse_local};
use std::path::{Path, PathBuf};

const CURRENT: &str = "Microsoft\\Windows\\CurrentVersion";
const WINLOGON: &str =
    "'Shell','Userinit','Taskman','System','VmApplet','AppSetup','GinaDLL','AutoAdminLogon'";

fn file() -> PathBuf {
    paths::cache_dir().join("system-snapshot.json")
}

/// Compare with the previous snapshot, store the new one and return what was noticed since `since`.
pub fn collect(since: &str) -> SystemChanges {
    let mut s: Snapshot = serde_json::from_str(&fsx::read(file())).unwrap_or_default();
    let first_run = s.baseline == 0;
    let now = read_areas();
    let unread = now.iter().filter(|(_, i)| i.is_none()).map(|(a, _)| *a).collect();
    s.update(now, chrono::Local::now().timestamp());
    if let Ok(text) = serde_json::to_string(&s) {
        let _ = fsx::write_atomic(&file(), &text);
    }
    let from = parse_local(since).unwrap_or(0);
    SystemChanges {
        baseline: fmt_epoch(s.baseline),
        first_run,
        unread,
        items: s.changes.into_iter().filter(|c| c.epoch >= from).collect(),
    }
}

type Query = fn() -> Option<Items>;

fn read_areas() -> Vec<(Area, Option<Items>)> {
    let jobs: [(Area, Query); 7] = [
        (Area::Hosts, hosts),
        (Area::StartupFolder, startup_folders),
        (Area::Tasks, tasks),
        (Area::Services, services),
        (Area::RunKeys, run_keys),
        (Area::Winlogon, winlogon),
        (Area::ImageOptions, image_options),
    ];
    let running: Vec<_> = jobs.into_iter().map(|(a, f)| (a, std::thread::spawn(f))).collect();
    running.into_iter().map(|(a, h)| (a, h.join().unwrap_or(None))).collect()
}

/// Active lines of the hosts file (comments and spacing do not matter).
fn hosts() -> Option<Items> {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from)?;
    let bytes = std::fs::read(root.join("System32\\drivers\\etc\\hosts")).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let active = text.lines().map(|l| l.split('#').next().unwrap_or(""));
    let lines = active.map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "));
    Some(lines.filter(|l| !l.is_empty()).map(|l| (l, String::new())).collect())
}

fn startup_folders() -> Option<Items> {
    let mut v = Items::new();
    for var in ["APPDATA", "ProgramData"] {
        let base = std::env::var_os(var).map(PathBuf::from)?;
        folder(&base.join("Microsoft\\Windows\\Start Menu\\Programs\\Startup"), &mut v)?;
    }
    Some(v)
}

fn folder(dir: &Path, v: &mut Items) -> Option<()> {
    let list = match std::fs::read_dir(dir) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(()),
        Err(_) => return None,
    };
    for f in list.flatten().map(|e| e.path()).filter(|f| fsx::name(f) != "desktop.ini") {
        let size = std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
        v.insert(f.display().to_string(), format!("{size} B · {}", fmt_epoch(fsx::mtime(&f))));
    }
    Some(())
}

/// Run a script that emits `Id`/`Value` objects. The last object says that it got to the end, so an
/// error is never taken for an empty list.
fn query(code: &str) -> Option<Items> {
    let full =
        format!("& {{ $ErrorActionPreference='Stop'; {code}; [pscustomobject]@{{Id='';Value='complete'}} }}");
    let mut v: Items = ps::json(&full).iter().map(|r| (ps::s(r, "Id"), ps::s(r, "Value"))).collect();
    (v.remove("").as_deref() == Some("complete")).then_some(v)
}

fn tasks() -> Option<Items> {
    query(
        "Get-ScheduledTask | ForEach-Object { $t=$_; \
         $a=($t.Actions | ForEach-Object { (@($_.Execute,$_.Arguments,$_.ClassId) -ne $null) -join ' ' }) -join '; '; \
         [pscustomobject]@{Id=($t.TaskPath+$t.TaskName); \
         Value=(@($a,$t.Principal.UserId,('Enabled='+$t.Settings.Enabled)) -join ' | ')} }",
    )
}

/// Per-user service instances carry a random suffix (`name_1a2b3c`), which changes at every sign-in.
fn services() -> Option<Items> {
    query(
        "Get-CimInstance Win32_Service | ForEach-Object { \
         [pscustomobject]@{Id=($_.Name -replace '_[0-9a-f]{4,8}$',''); \
         Value=(@($_.PathName,$_.StartMode,$_.StartName) -join ' | ')} }",
    )
}

/// Values of registry keys; `names` limits them, an empty list means all.
fn values(keys: &[String], names: &str) -> Option<Items> {
    let keys: Vec<String> = keys.iter().map(|k| format!("'{k}'")).collect();
    query(&format!(
        "$only=@({names}); foreach($k in {}) {{ $p='Registry::'+$k; if(Test-Path -LiteralPath $p) {{ \
         $i=Get-Item -LiteralPath $p; foreach($n in $i.GetValueNames()) {{ \
         if($only.Count -eq 0 -or $only -contains $n) {{ [pscustomobject]@{{Id=($k+'\\'+$n); \
         Value=(@($i.GetValue($n,$null,'DoNotExpandEnvironmentNames')) -join ' ')}} }} }} }} }}",
        keys.join(",")
    ))
}

fn run_keys() -> Option<Items> {
    let roots = [
        "HKEY_LOCAL_MACHINE\\SOFTWARE",
        "HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node",
        "HKEY_CURRENT_USER\\Software",
    ];
    let keys = roots.iter().flat_map(|r| ["Run", "RunOnce"].map(|k| format!("{r}\\{CURRENT}\\{k}")));
    values(&keys.collect::<Vec<_>>(), "")
}

fn winlogon() -> Option<Items> {
    let key = |r: &str| format!("{r}\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon");
    values(&[key("HKEY_LOCAL_MACHINE\\SOFTWARE"), key("HKEY_CURRENT_USER\\Software")], WINLOGON)
}

/// Only the values that make Windows start another program instead of, or inside, the named one.
fn image_options() -> Option<Items> {
    query(
        "foreach($r in 'HKEY_LOCAL_MACHINE\\SOFTWARE','HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node') { \
         $p='Registry::'+$r+'\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options'; \
         if(Test-Path -LiteralPath $p) { Get-ChildItem -LiteralPath $p -Recurse | ForEach-Object { \
         foreach($n in 'Debugger','VerifierDlls','GlobalFlag') { $v=$_.GetValue($n); \
         if($null -ne $v) { [pscustomobject]@{Id=($_.Name+'\\'+$n); Value=[string]$v} } } } } }",
    )
}
