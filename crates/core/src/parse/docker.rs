/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/docker.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Docker CLI `--format '{{json .}}'` line parsing (containers,    */
/*            images, stats).                                                 */
/*                                                                            */
/* ************************************************************************** */

//! Docker CLI `--format '{{json .}}'` line parsing (containers, images, stats).

use crate::model::{Container, ContainerStats, Image};
use serde_json::Value;

fn rows(text: &str) -> impl Iterator<Item = Value> + '_ {
    text.lines().filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
}

fn s(v: &Value, k: &str) -> String {
    match &v[k] {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        x => x.to_string(),
    }
}

/// `docker ps -a --no-trunc --format '{{json .}}'`.
pub fn containers(text: &str) -> Vec<Container> {
    rows(text)
        .map(|v| Container {
            id: s(&v, "ID"),
            name: s(&v, "Names"),
            image: s(&v, "Image"),
            state: s(&v, "State").to_lowercase(),
            status: s(&v, "Status"),
            ports: s(&v, "Ports"),
            created: s(&v, "CreatedAt"),
            command: s(&v, "Command").trim_matches('"').to_string(),
        })
        .collect()
}

/// `docker images --format '{{json .}}'`.
pub fn images(text: &str) -> Vec<Image> {
    rows(text)
        .map(|v| Image {
            id: s(&v, "ID"),
            repository: s(&v, "Repository"),
            tag: s(&v, "Tag"),
            size: s(&v, "Size"),
            created: s(&v, "CreatedSince"),
        })
        .collect()
}

/// `docker stats --no-stream --format '{{json .}}'`.
pub fn stats(text: &str) -> Vec<ContainerStats> {
    rows(text)
        .map(|v| ContainerStats {
            id: s(&v, "ID"),
            name: s(&v, "Name"),
            cpu: s(&v, "CPUPerc"),
            mem_usage: s(&v, "MemUsage"),
            mem_perc: s(&v, "MemPerc"),
            net_io: s(&v, "NetIO"),
            block_io: s(&v, "BlockIO"),
            pids: s(&v, "PIDs"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_lines() {
        let t = concat!(
            r#"{"ID":"abc123","Names":"web","Image":"nginx:1","State":"running","Status":"Up 2 hours","#,
            r#""Ports":"0.0.0.0:80->80/tcp","Command":"\"/docker-entrypoint.sh\""}"#,
            r#"
not-json
{"ID":"def","Names":"db","Image":"postgres","State":"exited","Status":"Exited (0)"}"#
        );
        let v = containers(t);
        assert_eq!(v.len(), 2);
        assert!(v[0].is_running() && !v[1].is_running());
        assert_eq!(v[0].command, "/docker-entrypoint.sh");
    }

    #[test]
    fn images_and_stats() {
        let i = images(
            r#"{"ID":"sha","Repository":"nginx","Tag":"1","Size":"190MB","CreatedSince":"2 weeks ago"}"#,
        );
        assert_eq!((i[0].repository.as_str(), i[0].size.as_str()), ("nginx", "190MB"));
        let st = stats(r#"{"ID":"abc","Name":"web","CPUPerc":"0.50%","MemUsage":"10MiB / 1GiB","PIDs":"3"}"#);
        assert_eq!((st[0].cpu.as_str(), st[0].pids.as_str()), ("0.50%", "3"));
    }
}
