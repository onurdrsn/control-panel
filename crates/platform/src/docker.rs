/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/docker.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Docker management through the `docker` CLI (works with Docker   */
/*            Engine and Docker Desktop).                                     */
/*                                                                            */
/* ************************************************************************** */

//! Docker management through the `docker` CLI (works with Docker Engine and Docker Desktop).

use crate::exec::run_user;
use cp_core::action::{ContainerOp, valid_container_ref};
use cp_core::model::{Container, ContainerStats, Image};
use cp_core::parse::docker;

/// Everything shown on the Docker page.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub available: bool,
    pub error: String,
    pub version: String,
    pub containers: Vec<Container>,
    pub images: Vec<Image>,
    pub stats: Vec<ContainerStats>,
}

const JSON: &str = "{{json .}}";

/// Query containers, images and live stats.
pub fn snapshot() -> Snapshot {
    let v = run_user("docker", &["version", "--format", "{{.Server.Version}}"]);
    if !v.ok {
        let e = if v.stderr.is_empty() {
            "Docker kurulu değil veya çalışmıyor.".to_string()
        } else {
            v.stderr.trim().to_string()
        };
        return Snapshot { error: e, ..Default::default() };
    }
    let ps = run_user("docker", &["ps", "-a", "--no-trunc", "--format", JSON]);
    let im = run_user("docker", &["images", "--format", JSON]);
    let st = run_user("docker", &["stats", "--no-stream", "--format", JSON]);
    Snapshot {
        available: true,
        error: String::new(),
        version: v.stdout.trim().into(),
        containers: docker::containers(&ps.stdout),
        images: docker::images(&im.stdout),
        stats: docker::stats(&st.stdout),
    }
}

fn checked(id: &str) -> Result<(), String> {
    if valid_container_ref(id) { Ok(()) } else { Err(format!("geçersiz kimlik: {id}")) }
}

fn done(o: crate::exec::Output, ok: String) -> Result<String, String> {
    if o.ok { Ok(ok) } else { Err(o.stderr.trim().to_string()) }
}

/// `docker pull <image>` (can take minutes for large images).
pub fn pull(image: &str) -> Result<String, String> {
    checked(image)?;
    let o = crate::exec::output(
        crate::exec::command("docker", &["pull", "--", image], false),
        std::time::Duration::from_secs(1800),
    );
    done(o, format!("{image} indirildi"))
}

/// Create and start a container from the form.
pub fn run(spec: &cp_core::model::ContainerSpec) -> Result<String, String> {
    let args = cp_core::edit::docker::run_args(spec)?;
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let o = crate::exec::output(
        crate::exec::command("docker", &refs, false),
        std::time::Duration::from_secs(1800),
    );
    let id = short_id(o.stdout.trim()).to_string();
    done(o, format!("{} başlatıldı ({id})", if spec.name.is_empty() { &spec.image } else { &spec.name }))
}

/// Start/stop/restart/pause/unpause/remove a container.
pub fn act(op: ContainerOp, id: &str) -> Result<String, String> {
    checked(id)?;
    let mut args = vec![op.keyword()];
    if op == ContainerOp::Remove {
        args.push("-f");
    }
    args.extend(["--", id]);
    let o = run_user("docker", &args);
    if o.ok {
        Ok(format!("{}: {} tamamlandı", short_id(id), op.label()))
    } else {
        Err(o.stderr.trim().to_string())
    }
}

/// Remove an image.
pub fn remove_image(id: &str) -> Result<String, String> {
    checked(id)?;
    let o = run_user("docker", &["rmi", "--", id]);
    if o.ok { Ok(format!("{} silindi", short_id(id))) } else { Err(o.stderr.trim().to_string()) }
}

/// Last `tail` log lines (stdout and stderr interleaved by docker).
pub fn logs(id: &str, tail: usize) -> Result<String, String> {
    checked(id)?;
    let n = tail.to_string();
    let o = run_user("docker", &["logs", "--timestamps", "--tail", &n, "--", id]);
    if o.ok { Ok(format!("{}{}", o.stdout, o.stderr)) } else { Err(o.stderr.trim().to_string()) }
}

/// `docker inspect` JSON.
pub fn inspect(id: &str) -> Result<String, String> {
    checked(id)?;
    let o = run_user("docker", &["inspect", "--", id]);
    if o.ok { Ok(o.stdout) } else { Err(o.stderr.trim().to_string()) }
}

/// First 12 characters of an id (names are returned unchanged).
pub fn short_id(id: &str) -> &str {
    let is_hex = id.len() > 12 && id.bytes().all(|b| b.is_ascii_hexdigit());
    if is_hex { &id[..12] } else { id }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_ids_before_running_docker() {
        assert!(act(ContainerOp::Stop, "--all").is_err());
        assert!(logs("a b", 10).is_err());
        assert!(remove_image("").is_err());
    }

    #[test]
    fn short_ids() {
        assert_eq!(short_id("0123456789abcdef0123"), "0123456789ab");
        assert_eq!(short_id("web"), "web");
    }
}
