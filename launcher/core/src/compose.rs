//! Safety validation for lab `docker-compose.yml` files.
//!
//! Rule (AGENTS.md §1/§5): every published port must bind `127.0.0.1` only.
//! Anything we cannot prove is loopback-bound is refused (fail closed).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::error::LabError;

/// The only host IP a lab may publish on.
pub const LOOPBACK: &str = "127.0.0.1";

#[derive(Debug, Deserialize)]
struct ComposeFile {
    #[serde(default)]
    services: BTreeMap<String, ComposeService>,
}

#[derive(Debug, Deserialize, Default)]
struct ComposeService {
    #[serde(default)]
    ports: Vec<PortSpec>,
    #[serde(default)]
    privileged: Option<bool>,
    #[serde(default)]
    network_mode: Option<String>,
    #[serde(default)]
    pid: Option<String>,
    #[serde(default)]
    devices: Vec<String>,
    #[serde(default)]
    cap_add: Vec<String>,
    #[serde(default)]
    volumes: Vec<VolumeSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum PortSpec {
    /// Short syntax: `HOST:CONTAINER`, `IP:HOST:CONTAINER`, `CONTAINER` …
    Short(String),
    /// Long syntax: a mapping with `target` / `published` / `host_ip`.
    Long {
        published: Option<StringOrNumber>,
        host_ip: Option<String>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum StringOrNumber {
    Str(String),
    Num(u64),
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum VolumeSpec {
    /// Short syntax: `SOURCE:TARGET[:MODE]` (source may be a named volume).
    Short(String),
    /// Long syntax (extra keys like `read_only` are ignored).
    Long {
        #[serde(default)]
        source: Option<String>,
        #[serde(default, rename = "type")]
        kind: Option<String>,
    },
}

impl std::fmt::Display for StringOrNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Str(s) => write!(f, "{s}"),
            Self::Num(n) => write!(f, "{n}"),
        }
    }
}

/// Read a compose file and refuse it when anything is unsafe: ports not
/// loopback-bound, privileged mode, host namespaces, devices, dangerous
/// capabilities, or bind mounts of host paths outside the lab folder.
pub fn check_compose_file(path: &Path) -> Result<(), LabError> {
    let text = std::fs::read_to_string(path).map_err(|source| LabError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let problems = policy_problems(&text).map_err(|source| LabError::ComposeParse {
        path: path.to_path_buf(),
        source,
    })?;
    if problems.is_empty() {
        Ok(())
    } else {
        Err(LabError::UnsafeCompose {
            path: path.to_path_buf(),
            problems: problems.join("\n  - "),
        })
    }
}

/// Every safety problem in a compose file (empty = safe).
pub fn policy_problems(yaml: &str) -> Result<Vec<String>, serde_yaml::Error> {
    let file: ComposeFile = serde_yaml::from_str(yaml)?;
    let mut problems = problems_in(&file);
    problems.extend(hardening_problems(&file));
    Ok(problems)
}

/// Analyze compose YAML text for unsafe port bindings only. `Ok(vec)`
/// lists every unsafe binding (empty = safe); `Err` means the file could
/// not be parsed — which is itself a refusal to start (fail closed).
pub fn port_problems(yaml: &str) -> Result<Vec<String>, serde_yaml::Error> {
    let file: ComposeFile = serde_yaml::from_str(yaml)?;
    Ok(problems_in(&file))
}

fn problems_in(file: &ComposeFile) -> Vec<String> {
    let mut problems = Vec::new();
    for (service, cfg) in &file.services {
        for (index, port) in cfg.ports.iter().enumerate() {
            if let Err(reason) = check_port(port) {
                problems.push(format!("service '{service}' ports[{index}]: {reason}"));
            }
        }
    }
    problems
}

/// Container-hardening checks: a lab must stay a sandboxed web app, not
/// a way to take over the host.
fn hardening_problems(file: &ComposeFile) -> Vec<String> {
    let mut problems = Vec::new();
    for (service, cfg) in &file.services {
        if cfg.privileged == Some(true) {
            problems.push(format!(
                "service '{service}': privileged: true gives the container full host access"
            ));
        }
        if cfg.network_mode.as_deref() == Some("host") {
            problems.push(format!(
                "service '{service}': network_mode: host shares the host network"
            ));
        }
        if cfg.pid.as_deref() == Some("host") {
            problems.push(format!(
                "service '{service}': pid: host shares the host process namespace"
            ));
        }
        for device in &cfg.devices {
            problems.push(format!(
                "service '{service}': device {device:?} exposes host hardware"
            ));
        }
        for cap in &cfg.cap_add {
            if cap == "ALL" || cap == "SYS_ADMIN" {
                problems.push(format!(
                    "service '{service}': cap_add {cap:?} is too powerful for a lab"
                ));
            }
        }
        for (index, volume) in cfg.volumes.iter().enumerate() {
            if let Some(reason) = volume_problem(volume) {
                problems.push(format!("service '{service}' volumes[{index}]: {reason}"));
            }
        }
    }
    problems
}

/// True for `C:` / `C:\` style Windows drive prefixes.
fn has_drive_prefix(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// A bind mount is allowed only when it stays inside the lab folder.
fn volume_problem(volume: &VolumeSpec) -> Option<String> {
    match volume {
        VolumeSpec::Short(text) => {
            if text.contains("docker.sock") || text.contains("docker_engine") {
                return Some(format!("mounts the Docker socket ({text:?})"));
            }
            if !text.contains(':') {
                return None; // anonymous volume: container path only
            }
            let source = if has_drive_prefix(text) {
                // "C:\host\dir:/container" → source ends at the next ':'
                match text[2..].find(':') {
                    Some(index) => &text[..2 + index],
                    None => text.as_str(),
                }
            } else {
                text.split(':').next().unwrap_or("")
            };
            check_mount_source(source)
        }
        VolumeSpec::Long { source, kind } => {
            let source = source.as_deref()?;
            if kind.as_deref() == Some("bind") || looks_like_path(source) {
                check_mount_source(source)
            } else {
                None // named volume
            }
        }
    }
}

fn looks_like_path(source: &str) -> bool {
    source.starts_with('.')
        || source.starts_with('/')
        || source.starts_with('\\')
        || source.contains('/')
        || source.contains('\\')
        || has_drive_prefix(source)
}

fn check_mount_source(source: &str) -> Option<String> {
    let source = source.trim();
    if source.is_empty() || !looks_like_path(source) {
        return None; // named volume
    }
    if source.contains("docker.sock") || source.contains("docker_engine") {
        return Some(format!("mounts the Docker socket ({source:?})"));
    }
    if has_drive_prefix(source) || source.starts_with('/') || source.starts_with('\\') {
        return Some(format!(
            "mounts an absolute host path ({source:?}); keep mounts inside the lab folder"
        ));
    }
    if source.split(['/', '\\']).any(|part| part == "..") {
        return Some(format!("mounts a path outside the lab folder ({source:?})"));
    }
    None
}

/// One service's published host port, proven to bind loopback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServicePort {
    /// Compose service name (e.g. `web`, `api`).
    pub service: String,
    /// Host-side port the service publishes on `127.0.0.1`.
    pub host_port: u16,
}

/// Extract every service's published loopback host port from a compose
/// file. Fails closed: unsafe bindings or unparseable files are errors.
pub fn published_ports(path: &Path) -> Result<Vec<ServicePort>, LabError> {
    let text = std::fs::read_to_string(path).map_err(|source| LabError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let file: ComposeFile =
        serde_yaml::from_str(&text).map_err(|source| LabError::ComposeParse {
            path: path.to_path_buf(),
            source,
        })?;
    let problems = problems_in(&file);
    if !problems.is_empty() {
        return Err(LabError::UnsafeCompose {
            path: path.to_path_buf(),
            problems: problems.join("\n  - "),
        });
    }
    let mut out = Vec::new();
    for (service, cfg) in &file.services {
        for port in &cfg.ports {
            if let Some(host_port) = host_port_of(port) {
                out.push(ServicePort {
                    service: service.clone(),
                    host_port,
                });
            }
        }
    }
    Ok(out)
}

/// The host port a port entry publishes on, if it is statically known.
fn host_port_of(spec: &PortSpec) -> Option<u16> {
    match spec {
        PortSpec::Long {
            published: Some(published),
            ..
        } => first_u16(&published.to_string()),
        PortSpec::Long {
            published: None, ..
        } => None,
        PortSpec::Short(raw) => {
            let text = match raw.split_once('/') {
                Some((left, _proto)) => left,
                None => raw,
            };
            let parts: Vec<&str> = text.split(':').collect();
            match parts.len() {
                3 => first_u16(parts[1]),
                _ => None,
            }
        }
    }
}

/// First number of `8080` or `8000-8010` (empty for `::8080` ephemeral).
fn first_u16(text: &str) -> Option<u16> {
    text.split('-').next()?.trim().parse().ok()
}

/// A single port entry is safe only when we can prove it binds loopback.
fn check_port(spec: &PortSpec) -> Result<(), String> {
    match spec {
        PortSpec::Long { published, host_ip } => {
            if published.is_none() {
                return Ok(()); // not published at all (`expose`-like)
            }
            match host_ip {
                Some(ip) if ip == LOOPBACK => Ok(()),
                Some(ip) => Err(format!("binds host IP {ip:?}; only {LOOPBACK} is allowed")),
                None => Err(format!(
                    "published without host_ip (defaults to 0.0.0.0); set host_ip: \"{LOOPBACK}\""
                )),
            }
        }
        PortSpec::Short(text) => check_short(text),
    }
}

fn check_short(raw: &str) -> Result<(), String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("empty port entry".into());
    }
    if text.contains('[') {
        return Err(format!(
            "{text:?} uses an IPv6 literal; only {LOOPBACK} is allowed"
        ));
    }
    // Strip an optional `/protocol` suffix (`8080/tcp`).
    let text = match text.split_once('/') {
        Some((left, _proto)) => left,
        None => text,
    };
    let parts: Vec<&str> = text.split(':').collect();
    match parts.len() {
        // `CONTAINER` alone → Docker publishes a random host port on 0.0.0.0.
        1 => Err(format!(
            "{raw:?} publishes a random host port on 0.0.0.0; use \"{LOOPBACK}:{0}:{0}\" instead",
            parts[0]
        )),
        // `HOST:CONTAINER` with no IP → 0.0.0.0.
        2 => Err(format!(
            "{raw:?} binds 0.0.0.0 (no host IP); use \"{LOOPBACK}:{0}:{1}\" instead",
            parts[0], parts[1]
        )),
        3 => {
            if parts[0] == LOOPBACK {
                Ok(())
            } else {
                Err(format!(
                    "{raw:?} binds host IP {:?}; only {LOOPBACK} is allowed",
                    parts[0]
                ))
            }
        }
        _ => Err(format!(
            "{raw:?} could not be parsed as a safe binding; use \"{LOOPBACK}:HOST:CONTAINER\""
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(yaml: &str) -> Vec<String> {
        port_problems(yaml).expect("yaml must parse")
    }

    fn ok(yaml: &str) {
        assert_eq!(
            problems(yaml),
            Vec::<String>::new(),
            "should be safe: {yaml}"
        );
    }

    fn bad(yaml: &str) {
        assert!(!problems(yaml).is_empty(), "should be refused: {yaml}");
    }

    #[test]
    fn accepts_loopback_bindings() {
        ok("services:\n  web:\n    ports: [\"127.0.0.1:8080:8080\"]\n");
        ok("services:\n  web:\n    ports: [\"127.0.0.1::8080\"]\n");
        ok("services:\n  web:\n    ports: [\"127.0.0.1:8000-8010:8000-8010\"]\n");
        ok("services:\n  web:\n    ports: [\"127.0.0.1:5678:5678/udp\"]\n");
    }

    #[test]
    fn rejects_all_interfaces_bindings() {
        bad("services:\n  web:\n    ports: [\"8080:8080\"]\n");
        bad("services:\n  web:\n    ports: [\"0.0.0.0:8080:8080\"]\n");
        bad("services:\n  web:\n    ports: [\"192.168.1.10:8080:8080\"]\n");
    }

    #[test]
    fn rejects_random_host_port_binding() {
        // `- "8080"` publishes on a random port bound to 0.0.0.0.
        bad("services:\n  web:\n    ports: [\"8080\"]\n");
        bad("services:\n  web:\n    ports: [\"8000-8010\"]\n");
    }

    #[test]
    fn long_syntax_requires_loopback_host_ip() {
        ok(
            "services:\n  web:\n    ports:\n      - target: 8080\n        published: 8080\n        host_ip: \"127.0.0.1\"\n",
        );
        // not published → safe
        ok("services:\n  web:\n    ports:\n      - target: 8080\n");
        bad("services:\n  web:\n    ports:\n      - target: 8080\n        published: 8080\n");
        bad(
            "services:\n  web:\n    ports:\n      - target: 8080\n        published: 8080\n        host_ip: \"0.0.0.0\"\n",
        );
        ok(
            "services:\n  web:\n    ports:\n      - target: 8080\n        published: 8080\n        host_ip: 127.0.0.1\n",
        );
    }

    #[test]
    fn unparseable_yaml_fails_closed() {
        assert!(port_problems("services: [oops").is_err());
        // A map entry that is neither string nor {published,host_ip} shape
        // must fail to parse (refusal), not silently pass.
        assert!(port_problems("services:\n  web:\n    ports:\n      - 8080\n").is_err());
    }

    #[test]
    fn services_without_ports_are_safe() {
        ok("services:\n  db:\n    image: postgres:16\n");
        ok("services: {}\n");
        ok("{}\n");
    }

    #[test]
    fn real_compose_files_are_safe() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../labs");
        for file in ["_template/docker-compose.yml", "hello/docker-compose.yml"] {
            let path = root.join(file);
            if path.exists() {
                check_compose_file(&path).unwrap_or_else(|e| panic!("{file} must be safe: {e}"));
            }
        }
    }

    #[test]
    fn extracts_published_host_ports() {
        let yaml = "services:\n  web:\n    ports: [\"127.0.0.1:18081:80\"]\n  api:\n    ports: [\"127.0.0.1:18082:3000\"]\n  db:\n    image: postgres:16\n";
        let file: ComposeFile = serde_yaml::from_str(yaml).unwrap();
        let mut ports = Vec::new();
        for (service, cfg) in &file.services {
            for port in &cfg.ports {
                if let Some(host_port) = host_port_of(port) {
                    ports.push(ServicePort {
                        service: service.clone(),
                        host_port,
                    });
                }
            }
        }
        assert_eq!(
            ports,
            vec![
                ServicePort {
                    service: "api".into(),
                    host_port: 18082
                },
                ServicePort {
                    service: "web".into(),
                    host_port: 18081
                },
            ]
        );
    }

    #[test]
    fn host_port_edge_cases() {
        // Ephemeral host port (`::8080`) has no static port to route to.
        let file: ComposeFile =
            serde_yaml::from_str("services:\n  web:\n    ports: [\"127.0.0.1::8080\"]\n").unwrap();
        let cfg = &file.services["web"];
        assert_eq!(host_port_of(&cfg.ports[0]), None);

        // Ranges route on the first port of the range.
        let file: ComposeFile = serde_yaml::from_str(
            "services:\n  web:\n    ports: [\"127.0.0.1:8000-8010:8000-8010\"]\n",
        )
        .unwrap();
        let cfg = &file.services["web"];
        assert_eq!(host_port_of(&cfg.ports[0]), Some(8000));

        // Long syntax publishes by number or string.
        let file: ComposeFile = serde_yaml::from_str(
            "services:\n  web:\n    ports:\n      - target: 80\n        published: 18080\n        host_ip: \"127.0.0.1\"\n",
        )
        .unwrap();
        let cfg = &file.services["web"];
        assert_eq!(host_port_of(&cfg.ports[0]), Some(18080));
    }

    #[test]
    fn real_lab_ports_extract() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../labs");
        let hello = root.join("hello/docker-compose.yml");
        if hello.exists() {
            let ports = published_ports(&hello).expect("hello ports");
            assert_eq!(
                ports,
                vec![ServicePort {
                    service: "hello".into(),
                    host_port: 18080
                }]
            );
        }
        let paynest = root.join("paynest/docker-compose.yml");
        if paynest.exists() {
            let ports = published_ports(&paynest).expect("paynest ports");
            assert!(
                ports
                    .iter()
                    .any(|p| p.service == "web" && p.host_port == 18081)
            );
            assert!(
                ports
                    .iter()
                    .any(|p| p.service == "api" && p.host_port == 18082)
            );
            assert!(
                !ports.iter().any(|p| p.service == "db"),
                "db publishes no ports"
            );
        }
    }

    fn policy(yaml: &str) -> Vec<String> {
        policy_problems(yaml).expect("yaml must parse")
    }

    #[test]
    fn rejects_privileged_and_host_namespaces() {
        assert!(!policy("services:\n  web:\n    privileged: true\n").is_empty());
        assert!(!policy("services:\n  web:\n    network_mode: host\n").is_empty());
        assert!(!policy("services:\n  web:\n    pid: host\n").is_empty());
        assert!(!policy("services:\n  web:\n    cap_add: [ALL]\n").is_empty());
        assert!(!policy("services:\n  web:\n    cap_add: [SYS_ADMIN]\n").is_empty());
        assert!(!policy("services:\n  web:\n    devices: [\"/dev/sda\"]\n").is_empty());
        // Normal settings stay allowed.
        assert!(
            policy("services:\n  web:\n    image: nginx\n    cap_add: [NET_BIND_SERVICE]\n")
                .is_empty()
        );
        assert!(policy("services:\n  web:\n    privileged: false\n").is_empty());
    }

    #[test]
    fn rejects_host_path_mounts() {
        // Docker socket (short and long syntax).
        assert!(
            !policy(
                "services:\n  w:\n    volumes: [\"/var/run/docker.sock:/var/run/docker.sock\"]\n"
            )
            .is_empty()
        );
        assert!(
            !policy(
                "services:\n  w:\n    volumes:\n      - type: bind\n        source: /var/run/docker.sock\n        target: /sock\n"
            )
            .is_empty()
        );
        // Absolute host paths, both platforms.
        assert!(!policy("services:\n  w:\n    volumes: [\"/etc:/host-etc\"]\n").is_empty());
        assert!(!policy("services:\n  w:\n    volumes: [\"C:\\\\Users:/users\"]\n").is_empty());
        // Escaping the lab folder.
        assert!(!policy("services:\n  w:\n    volumes: [\"../../secret:/secret\"]\n").is_empty());
        // Legitimate: named volumes and paths inside the lab folder.
        assert!(
            policy("services:\n  db:\n    volumes: [\"paynest-db:/var/lib/postgresql/data\"]\n")
                .is_empty()
        );
        assert!(
            policy(
                "services:\n  web:\n    volumes: [\"./src/db/init.sql:/docker-entrypoint-initdb.d/init.sql:ro\"]\n"
            )
            .is_empty()
        );
        assert!(
            policy(
                "services:\n  web:\n    volumes: [\"data:/data\", \"./Caddyfile:/etc/caddy/Caddyfile:ro\"]\n"
            )
            .is_empty()
        );
    }

    #[test]
    fn real_compose_files_pass_the_full_policy() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../labs");
        for file in [
            "_template/docker-compose.yml",
            "_proxy/docker-compose.yml",
            "hello/docker-compose.yml",
            "paynest/docker-compose.yml",
        ] {
            let path = root.join(file);
            if path.exists() {
                check_compose_file(&path).unwrap_or_else(|e| panic!("{file} must pass: {e}"));
            }
        }
    }
}
