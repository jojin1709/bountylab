//! The shared `*.bountylab.local` reverse proxy: a Caddy container that
//! routes hostnames to each lab's loopback-published ports.
//!
//! Routing is derived, never configured by hand: for every hostname a
//! lab declares in `lab.yml`, the label before `<lab-id>.bountylab.local`
//! selects the compose service (`api.paynest.…` → service `api`), and a
//! bare `<lab-id>.bountylab.local` falls back to the `web` service or the
//! first published port. The Caddyfile is generated from that mapping —
//! lab files never reach the proxy configuration verbatim.

use std::path::{Path, PathBuf};

use crate::compose;
use crate::error::LabError;
use crate::hosts::valid_hostname;
use crate::loader::load_all_with_dirs;

/// Compose project name of the proxy container.
pub const PROXY_PROJECT: &str = "bountylab-proxy";
/// Directory inside `labs/` holding the proxy compose file (underscore
/// prefix keeps it out of lab discovery).
pub const PROXY_DIR: &str = "_proxy";
/// Generated Caddyfile name (gitignored — regenerated on `hosts add`).
pub const CADDYFILE: &str = "Caddyfile";

/// One route: hostname → loopback host port of a lab service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// Hostname from `lab.yml` (validated `[a-z0-9.-]`).
    pub host: String,
    /// Loopback port the target service publishes on.
    pub port: u16,
    /// Lab the hostname belongs to.
    pub lab_id: String,
    /// Compose service that answers for this hostname.
    pub service: String,
}

/// `labs/_proxy` directory.
pub fn proxy_dir(labs_dir: &Path) -> PathBuf {
    labs_dir.join(PROXY_DIR)
}

/// `labs/_proxy/docker-compose.yml`.
pub fn proxy_compose(labs_dir: &Path) -> PathBuf {
    proxy_dir(labs_dir).join("docker-compose.yml")
}

/// `labs/_proxy/Caddyfile` (generated).
pub fn caddyfile_path(labs_dir: &Path) -> PathBuf {
    proxy_dir(labs_dir).join(CADDYFILE)
}

/// Build routes for every lab. Returns the routes plus warnings for
/// hostnames that cannot be routed (invalid name, no matching service).
pub fn routes(labs_dir: &Path) -> Result<(Vec<Route>, Vec<String>), LabError> {
    let labs = load_all_with_dirs(labs_dir)?;
    let mut routes: Vec<Route> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    for (lab, lab_dir) in labs {
        let compose_file = lab_dir.join("docker-compose.yml");
        let ports = if compose_file.is_file() {
            compose::published_ports(&compose_file)?
        } else {
            Vec::new()
        };

        for host in &lab.hosts {
            if !valid_hostname(host) {
                warnings.push(format!(
                    "lab '{}': refusing hostname {host:?} (invalid characters)",
                    lab.id
                ));
                continue;
            }
            if routes.iter().any(|r| r.host == *host) {
                continue; // first lab wins; duplicates are harmless
            }
            let Some(label) = host_label(host, &lab.id) else {
                warnings.push(format!(
                    "hostname '{host}' does not belong to lab '{}' - not routed",
                    lab.id
                ));
                continue;
            };
            let target = pick_service(&label, &ports);
            match target {
                Some((service, port)) => routes.push(Route {
                    host: host.clone(),
                    port,
                    lab_id: lab.id.clone(),
                    service,
                }),
                None => warnings.push(format!(
                    "hostname '{host}': lab '{}' has no service publishing a port for label '{label}'",
                    lab.id
                )),
            }
        }
    }
    routes.sort_by(|a, b| a.host.cmp(&b.host));
    Ok((routes, warnings))
}

/// The label a hostname contributes to a lab, or `None` when the host does
/// not belong to it. The suffix match requires a label boundary: lab
/// `nest` must not claim `paynest.bountylab.local`.
fn host_label(host: &str, lab_id: &str) -> Option<String> {
    let suffix = format!("{lab_id}.bountylab.local");
    let remainder = host.strip_suffix(&suffix)?;
    if !remainder.is_empty() && !remainder.ends_with('.') {
        return None; // matched inside another label ("pay" + "nest…")
    }
    Some(remainder.trim_end_matches('.').to_string())
}

/// Map a hostname label to a service's published port: a non-empty label
/// must name a compose service; an empty label prefers `web`, else the
/// first service with a published port.
fn pick_service(label: &str, ports: &[compose::ServicePort]) -> Option<(String, u16)> {
    if label.is_empty() {
        ports
            .iter()
            .find(|p| p.service == "web")
            .or_else(|| ports.first())
            .map(|p| (p.service.clone(), p.host_port))
    } else if label.contains('.') {
        None // multi-label hostnames are not mapped to services
    } else {
        ports
            .iter()
            .find(|p| p.service == label)
            .map(|p| (p.service.clone(), p.host_port))
    }
}

/// Port Caddy listens on inside the container (the host publishes it on
/// 80). Using 8080 lets Caddy run as an unprivileged user.
pub const CADDY_PORT: u16 = 8080;

/// Generate the Caddyfile for these routes. Plain HTTP on the container
/// port (the hosts file points names at 127.0.0.1); targets go through
/// `host.docker.internal` because the proxy container must reach the
/// host-published loopback ports of other compose projects.
pub fn build_caddyfile(routes: &[Route]) -> String {
    let mut out = String::from(
        "# Generated by BountyLab — do not edit.\n\
         # Regenerated by `bountylab hosts add` from lab.yml + docker-compose.yml.\n\
         {\n\
         \tauto_https off\n\
         }\n\n",
    );
    out.push_str(&format!(
        ":{CADDY_PORT} {{\n\trespond \"BountyLab proxy: unknown or unrouted host\" 404\n}}\n"
    ));
    for route in routes {
        out.push_str(&format!(
            "\nhttp://{}:{CADDY_PORT} {{\n\treverse_proxy host.docker.internal:{}\n}}\n",
            route.host, route.port
        ));
    }
    out
}

/// Write the generated Caddyfile next to the proxy compose file.
pub fn write_caddyfile(labs_dir: &Path, routes: &[Route]) -> Result<PathBuf, LabError> {
    let path = caddyfile_path(labs_dir);
    std::fs::write(&path, build_caddyfile(routes)).map_err(|source| LabError::Read {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// True when the proxy compose project has at least one container.
pub async fn proxy_running() -> Result<bool, LabError> {
    let containers = crate::docker::project_containers(PROXY_PROJECT).await?;
    Ok(!containers.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(service: &str, host_port: u16) -> compose::ServicePort {
        compose::ServicePort {
            service: service.to_string(),
            host_port,
        }
    }

    #[test]
    fn label_maps_to_named_service() {
        let ports = vec![port("web", 18081), port("api", 18082)];
        assert_eq!(
            pick_service("api", &ports),
            Some(("api".to_string(), 18082))
        );
        assert_eq!(pick_service("db", &ports), None);
        assert_eq!(
            pick_service("web", &ports),
            Some(("web".to_string(), 18081))
        );
    }

    #[test]
    fn bare_host_prefers_web_then_first() {
        let ports = vec![port("hello", 18080)];
        assert_eq!(pick_service("", &ports), Some(("hello".to_string(), 18080)));
        let ports = vec![port("api", 18082), port("web", 18081)];
        assert_eq!(pick_service("", &ports), Some(("web".to_string(), 18081)));
        let ports = vec![port("api", 18082)];
        assert_eq!(pick_service("", &ports), Some(("api".to_string(), 18082)));
        assert_eq!(pick_service("", &[]), None);
        // Multi-label leftovers are not mapped.
        assert_eq!(pick_service("a.b", &ports), None);
    }

    #[test]
    fn caddyfile_contains_routes_and_safety() {
        let routes = vec![
            Route {
                host: "api.paynest.bountylab.local".into(),
                port: 18082,
                lab_id: "paynest".into(),
                service: "api".into(),
            },
            Route {
                host: "paynest.bountylab.local".into(),
                port: 18081,
                lab_id: "paynest".into(),
                service: "web".into(),
            },
        ];
        let caddy = build_caddyfile(&routes);
        assert!(caddy.contains("auto_https off"));
        assert!(caddy.contains(":8080 {"));
        assert!(caddy.contains("api.paynest.bountylab.local:8080 {"));
        assert!(caddy.contains("reverse_proxy host.docker.internal:18082"));
        assert!(caddy.contains("reverse_proxy host.docker.internal:18081"));
        assert!(caddy.contains("404"));
        // No absolute/other target IPs can appear — ports are u16 only.
        assert!(!caddy.contains("0.0.0.0"));
    }

    #[test]
    fn suffix_match_needs_a_label_boundary() {
        // A lab owns its exact host and any subdomain of it...
        assert_eq!(
            host_label("paynest.bountylab.local", "paynest"),
            Some(String::new())
        );
        assert_eq!(
            host_label("api.paynest.bountylab.local", "paynest"),
            Some("api".to_string())
        );
        assert_eq!(
            host_label("hello.bountylab.local", "hello"),
            Some(String::new())
        );
        // ...but not a host that merely ends with its name inside a label.
        assert_eq!(host_label("paynest.bountylab.local", "nest"), None);
        assert_eq!(host_label("api.paynest.bountylab.local", "nest"), None);
        assert_eq!(host_label("notpaynest.bountylab.local", "paynest"), None);
        assert_eq!(host_label("paynest.example.com", "paynest"), None);
    }

    #[test]
    fn real_lab_routes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../labs");
        let (routes, warnings) = routes(&root).expect("labs must load");
        // No unrouted warnings for the shipped labs.
        assert_eq!(warnings, Vec::<String>::new(), "warnings: {warnings:?}");

        let host = routes.iter().find(|r| r.host == "paynest.bountylab.local");
        assert_eq!(
            host.map(|r| (r.port, r.service.as_str())),
            Some((18081, "web"))
        );
        let api = routes
            .iter()
            .find(|r| r.host == "api.paynest.bountylab.local");
        assert_eq!(
            api.map(|r| (r.port, r.service.as_str())),
            Some((18082, "api"))
        );
        let hello = routes.iter().find(|r| r.host == "hello.bountylab.local");
        assert_eq!(
            hello.map(|r| (r.port, r.service.as_str())),
            Some((18080, "hello"))
        );
        // `_template` and `_proxy` contribute nothing.
        assert!(!routes.iter().any(|r| r.host.contains("_")));
    }
}
