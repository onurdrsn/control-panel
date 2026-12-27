/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/edit/docker.rs                                  */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: `docker run` argument building from the "new container" form,   */
/*            with strict validation.                                         */
/*                                                                            */
/* ************************************************************************** */

//! `docker run` argument building from the "new container" form, with strict validation.

use crate::action::valid_container_ref;
use crate::model::ContainerSpec;

pub const RESTART: &[&str] = &["no", "unless-stopped", "always", "on-failure"];

fn port_ok(p: &str) -> bool {
    let (body, proto) = p.split_once('/').unwrap_or((p, "tcp"));
    let parts: Vec<&str> = body.split(':').collect();
    let num = |s: &str| s.parse::<u16>().is_ok_and(|n| n > 0);
    let ip = |s: &str| s.parse::<std::net::IpAddr>().is_ok();
    matches!(proto, "tcp" | "udp")
        && match parts.as_slice() {
            [c] => num(c),
            [h, c] => num(h) && num(c),
            [a, h, c] => ip(a) && num(h) && num(c),
            _ => false,
        }
}

fn env_ok(e: &str) -> bool {
    let (k, _) = e.split_once('=').unwrap_or(("", ""));
    !k.is_empty()
        && k.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !e.contains('\n')
}

fn volume_ok(v: &str) -> bool {
    let parts: Vec<&str> = v.split(':').collect();
    let path = |s: &str| !s.is_empty() && !s.starts_with('-') && !s.contains('\n');
    match parts.as_slice() {
        [h, c] => path(h) && c.starts_with('/'),
        [h, c, m] => path(h) && c.starts_with('/') && matches!(*m, "ro" | "rw"),
        _ => false,
    }
}

/// Problems that keep the form from being submitted.
pub fn problems(s: &ContainerSpec) -> Vec<String> {
    let mut p = Vec::new();
    if !valid_container_ref(s.image.trim()) {
        p.push("İmaj adı geçersiz (ör. nginx:latest)".to_string());
    }
    let name_ok = s.name.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
        && !s.name.starts_with(['-', '.', '_']);
    if !s.name.is_empty() && !name_ok {
        p.push("Ad yalnızca harf, rakam, _ . - içerebilir".into());
    }
    p.extend(
        s.ports.iter().filter(|x| !port_ok(x)).map(|x| format!("Port eşlemesi geçersiz: {x} (ör. 8080:80)")),
    );
    p.extend(
        s.env
            .iter()
            .filter(|x| !env_ok(x))
            .map(|x| format!("Ortam değişkeni geçersiz: {x} (ör. TZ=Europe/Istanbul)")),
    );
    p.extend(
        s.volumes
            .iter()
            .filter(|x| !volume_ok(x))
            .map(|x| format!("Klasör bağlama geçersiz: {x} (ör. /veri:/data)")),
    );
    if !s.restart.is_empty() && !RESTART.contains(&s.restart.as_str()) {
        p.push("Yeniden başlatma ilkesi geçersiz".into());
    }
    p
}

/// `docker run -d …` arguments (validated).
pub fn run_args(s: &ContainerSpec) -> Result<Vec<String>, String> {
    let bad = problems(s);
    if !bad.is_empty() {
        return Err(bad.join("\n"));
    }
    let mut a = vec!["run".to_string(), "-d".to_string()];
    if !s.name.is_empty() {
        a.extend(["--name".into(), s.name.clone()]);
    }
    if !s.restart.is_empty() {
        a.push(format!("--restart={}", s.restart));
    }
    for (flag, list) in [("-p", &s.ports), ("-e", &s.env), ("-v", &s.volumes)] {
        for v in list {
            a.extend([flag.to_string(), v.clone()]);
        }
    }
    a.extend(["--".into(), s.image.trim().to_string()]);
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_arguments_are_validated() {
        let mut s = ContainerSpec {
            image: "nginx:1.27".into(),
            name: "web".into(),
            ports: vec!["8080:80".into(), "127.0.0.1:5432:5432/tcp".into()],
            env: vec!["TZ=Europe/Istanbul".into()],
            volumes: vec!["/srv/www:/usr/share/nginx/html:ro".into()],
            restart: "unless-stopped".into(),
        };
        let a = run_args(&s).unwrap();
        assert_eq!(a[..4], ["run", "-d", "--name", "web"]);
        assert!(a.ends_with(&["--".to_string(), "nginx:1.27".to_string()]));
        s.ports.push("--privileged".into());
        s.env.push("1X=y".into());
        s.volumes.push("-v:/x".into());
        assert_eq!(problems(&s).len(), 3);
        assert!(run_args(&ContainerSpec { image: "-it".into(), ..Default::default() }).is_err());
    }
}
