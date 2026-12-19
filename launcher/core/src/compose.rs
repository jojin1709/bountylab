//! Safety validation for lab `docker-compose.yml` files.
//!
//! Rule (AGENTS.md Â§1/Â§5): every published port must bind `127.0.0.1` only.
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
    #[serde(default)]
    networks: BTreeMap<String, NetworkConfig>,
}

#[derive(Debug, Deserialize, Default)]
struct NetworkConfig {
    #[serde(default)]
    internal: Option<bool>,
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
    cap_drop: Vec<String>,
    #[serde(default)]
    security_opt: Vec<String>,
    #[serde(default)]
    pids_limit: Option<u64>,
    #[serde(default)]
    mem_limit: Option<StringOrNumber>,
    #[serde(default)]
    cpus: Option<NumberOrString>,
    #[serde(default)]
    networks: Option<Networks>,
    #[serde(default)]
    volumes: Vec<VolumeSpec>,
}

/// `networks:` on a service: a list (`[a, b]`) or a mapping (`a: {}`).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Networks {
    List(Vec<String>),
    Map(BTreeMap<String, serde_yaml::Value>),
}

impl Networks {
    fn names(&self) -> Vec<String> {
        match self {
            Networks::List(list) => list.clone(),
            Networks::Map(map) => map.keys().cloned().collect(),
        }
    }
}

/// A number or a numeric string (`cpus: 0.5` / `cpus: "0.5"`).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum NumberOrString {
    Num(f64),
    Str(String),
}

impl NumberOrString {
    fn as_f64(&self) -> Option<f64> {
        match self {
            NumberOrString::Num(n) => Some(*n),
            NumberOrString::Str(s) => s.trim().parse().ok(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum PortSpec {
    /// Short syntax: `HOST:CONTAINER`, `IP:HOST:CONTAINER`, `CONTAINER` â€¦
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
/// not be parsed â€” which is itself a refusal to start (fail closed).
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

/// Maximum allowed `pids_limit` (fork-bomb protection).
pub const MAX_PIDS: u64 = 128;
/// Maximum allowed memory limit (1 GiB).
pub const MAX_MEMORY_BYTES: u64 = 1024 * 1024 * 1024;
/// Maximum allowed CPU quota.
pub const MAX_CPUS: f64 = 4.0;

/// Parse a compose memory size (`256m`, `1g`, `512mb`, `268435456`).
pub fn parse_memory(text: &str) -> Option<u64> {
    let text = text.trim().to_ascii_lowercase();
    let split = text
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let value: f64 = number.trim().parse().ok()?;
    let multiplier = match unit.trim() {
        "" | "b" => 1.0,
        "k" | "kb" => 1e3,
        "m" | "mb" => 1e6,
        "g" | "gb" => 1e9,
        "ki" | "kib" => 1024.0,
        "mi" | "mib" => 1024.0 * 1024.0,
        "gi" | "gib" => 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    let bytes = value * multiplier;
    (bytes > 0.0 && bytes.is_finite()).then_some(bytes as u64)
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

        // Required sandbox settings: refuse a lab without them.
        let unprivileged = cfg.security_opt.iter().any(|opt| {
            matches!(
                opt.trim(),
                "no-new-privileges" | "no-new-privileges:true" | "no-new-privileges=true"
            )
        });
        if !unprivileged {
            problems.push(format!(
                "service '{service}': missing security_opt: [\"no-new-privileges:true\"]"
            ));
        }
        if !cfg
            .cap_drop
            .iter()
            .any(|cap| cap.eq_ignore_ascii_case("ALL"))
        {
            problems.push(format!(
                "service '{service}': missing cap_drop: [\"ALL\"] (drop every capability)"
            ));
        }
        match cfg.pids_limit {
            Some(limit) if limit > 0 && limit <= MAX_PIDS => {}
            Some(limit) => problems.push(format!(
                "service '{service}': pids_limit {limit} exceeds the maximum of {MAX_PIDS}"
            )),
            None => problems.push(format!(
                "service '{service}': missing pids_limit (max {MAX_PIDS}, fork-bomb protection)"
            )),
        }
        let memory = cfg.mem_limit.as_ref().and_then(|limit| match limit {
            StringOrNumber::Str(text) => parse_memory(text),
            StringOrNumber::Num(bytes) => Some(*bytes),
        });
        match memory {
            Some(bytes) if bytes <= MAX_MEMORY_BYTES => {}
            Some(_) => problems.push(format!(
                "service '{service}': mem_limit exceeds the {} MiB maximum",
                MAX_MEMORY_BYTES / (1024 * 1024)
            )),
            None => problems.push(format!(
                "service '{service}': missing mem_limit (e.g. \"256m\")"
            )),
        }
        match cfg.cpus.as_ref().and_then(NumberOrString::as_f64) {
            Some(cpus) if cpus > 0.0 && cpus <= MAX_CPUS => {}
            Some(_) => problems.push(format!(
                "service '{service}': cpus exceeds the maximum of {MAX_CPUS}"
            )),
            None => problems.push(format!("service '{service}': missing cpus (e.g. 0.5)")),
        }

        for (index, volume) in cfg.volumes.iter().enumerate() {
            if let Some(reason) = volume_problem(volume) {
                problems.push(format!("service '{service}' volumes[{index}]: {reason}"));
            }
        }
    }

    // Network isolation: a service that publishes nothing must be on an
    // internal network (no outbound internet). A service that publishes a
    // loopback port cannot be internal-only: Docker does not publish ports
    // on internal networks, so it needs a regular bridge (that bridge is
    // the documented residual egress path).
    if !file.services.is_empty() {
        let internal: Vec<&str> = file
            .networks
            .iter()
            .filter(|(_, config)| config.internal == Some(true))
            .map(|(name, _)| name.as_str())
            .collect();
        for (service, cfg) in &file.services {
            let attached: Vec<String> = match &cfg.networks {
                Some(networks) => networks.names(),
                None => vec!["default".to_string()],
            };
            let on_internal = attached
                .iter()
                .any(|name| internal.iter().any(|inner| inner == name));
            let on_regular = attached
                .iter()
                .any(|name| !internal.iter().any(|inner| inner == name));
            let publishes = cfg.ports.iter().any(port_publishes);

            if publishes {
                if on_internal && !on_regular {
                    problems.push(format!(
                        "service '{service}': publishes ports but is only on internal networks (Docker will not publish them)"
                    ));
                }
            } else if !on_internal {
                problems.push(format!(
                    "service '{service}': publishes no ports, so it must be attached to an internal network (no outbound internet)"
                ));
            }
        }
        if internal.is_empty()
            && file
                .services
                .values()
                .any(|cfg| !cfg.ports.iter().any(port_publishes))
        {
            problems.push(
                "networks: define an internal network (networks: <name>: internal: true) for services that publish no ports"
                    .to_string(),
            );
        }
    }
    problems
}

/// True when a port entry publishes a host port.
fn port_publishes(spec: &PortSpec) -> bool {
    match spec {
        PortSpec::Short(_) => true, // any short entry binds a host port
        PortSpec::Long { published, .. } => published.is_some(),
    }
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
                // "C:\host\dir:/container" â†’ source ends at the next ':'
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
        // `CONTAINER` alone â†’ Docker publishes a random host port on 0.0.0.0.
        1 => Err(format!(
            "{raw:?} publishes a random host port on 0.0.0.0; use \"{LOOPBACK}:{0}:{0}\" instead",
            parts[0]
        )),
        // `HOST:CONTAINER` with no IP â†’ 0.0.0.0.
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
        // not published â†’ safe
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

    // ------------------------------------------------- sandbox policy

    fn policy(yaml: &str) -> Vec<String> {
        policy_problems(yaml).expect("yaml must parse")
    }

    /// A service that satisfies every required sandbox setting, plus
    /// `extra` lines, attached to a regular network (for published ports)
    /// and an internal one (for everything else).
    fn hardened(extra: &str) -> String {
        format!(
            "services:\n  web:\n    security_opt: [\"no-new-privileges:true\"]\n    cap_drop: [ALL]\n    pids_limit: 128\n    mem_limit: 256m\n    cpus: 0.5\n{extra}    networks: [default, isolated]\nnetworks:\n  default: {{}}\n  isolated:\n    internal: true\n"
        )
    }

    fn ok_policy(extra: &str) {
        assert_eq!(policy(&hardened(extra)), Vec::<String>::new());
    }

    fn bad_policy(extra: &str) {
        assert!(
            !policy(&hardened(extra)).is_empty(),
            "should be refused: {extra}"
        );
    }

    #[test]
    fn rejects_privileged_and_host_namespaces() {
        bad_policy("    privileged: true\n");
        bad_policy("    network_mode: host\n");
        bad_policy("    pid: host\n");
        bad_policy("    cap_add: [ALL]\n");
        bad_policy("    cap_add: [SYS_ADMIN]\n");
        bad_policy("    devices: [\"/dev/sda\"]\n");
        // Minimal extra capabilities are allowed.
        ok_policy("    cap_add: [NET_BIND_SERVICE]\n");
        ok_policy("    privileged: false\n");
    }

    #[test]
    fn requires_the_sandbox_settings() {
        // Each required setting is refused when missing.
        for missing in [
            "    security_opt: [\"no-new-privileges:true\"]\n",
            "    cap_drop: [ALL]\n",
            "    pids_limit: 128\n",
            "    mem_limit: 256m\n",
            "    cpus: 0.5\n",
        ] {
            let yaml = hardened("").replace(missing, "");
            assert!(
                !policy(&yaml).is_empty(),
                "missing setting must be refused: {missing}"
            );
        }
        // Out-of-budget values are refused.
        for (from, to) in [
            ("pids_limit: 128", "pids_limit: 100000"),
            ("mem_limit: 256m", "mem_limit: 8g"),
            ("cpus: 0.5", "cpus: 32"),
        ] {
            assert!(
                !policy(&hardened("").replace(from, to)).is_empty(),
                "{to} must be refused"
            );
        }
        // String forms are accepted.
        assert_eq!(
            policy(&hardened("").replace("cpus: 0.5", "cpus: \"2.0\"")),
            Vec::<String>::new()
        );
        assert_eq!(
            policy(&hardened("").replace("mem_limit: 256m", "mem_limit: 512MiB")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn requires_an_internal_network() {
        // No internal network while a service publishes nothing.
        let yaml = hardened("")
            .replace("networks: [default, isolated]", "networks: [default]")
            .replace("  isolated:\n    internal: true\n", "");
        assert!(!policy(&yaml).is_empty());
        // Internal network exists but the service is not attached to it.
        let yaml = hardened("").replace("networks: [default, isolated]", "networks: [default]");
        assert!(!policy(&yaml).is_empty());
        // Attached explicitly.
        let yaml = hardened("").replace("networks: [default, isolated]", "networks: [isolated]");
        assert_eq!(policy(&yaml), Vec::<String>::new());
        // A service that publishes a loopback port does not need internal.
        let yaml = hardened("    ports: [\"127.0.0.1:8080:8080\"]\n")
            .replace("networks: [default, isolated]", "networks: [default]")
            .replace("  isolated:\n    internal: true\n", "");
        assert_eq!(policy(&yaml), Vec::<String>::new());
        // Publishing on an internal-only network is refused: Docker would
        // silently drop the port mapping.
        let yaml = hardened("    ports: [\"127.0.0.1:8080:8080\"]\n")
            .replace("networks: [default, isolated]", "networks: [isolated]");
        assert!(!policy(&yaml).is_empty());
    }

    #[test]
    fn parses_memory_sizes() {
        assert_eq!(parse_memory("256m"), Some(256_000_000));
        assert_eq!(parse_memory("1g"), Some(1_000_000_000));
        assert_eq!(parse_memory("512MiB"), Some(512 * 1024 * 1024));
        assert_eq!(parse_memory("268435456"), Some(268_435_456));
        assert_eq!(parse_memory("nope"), None);
        assert_eq!(parse_memory("0"), None);
    }

    #[test]
    fn rejects_host_path_mounts() {
        // Docker socket (short and long syntax).
        bad_policy("    volumes: [\"/var/run/docker.sock:/var/run/docker.sock\"]\n");
        bad_policy(
            "    volumes:\n      - type: bind\n        source: /var/run/docker.sock\n        target: /sock\n",
        );
        // Absolute host paths, both platforms.
        bad_policy("    volumes: [\"/etc:/host-etc\"]\n");
        bad_policy("    volumes: [\"C:\\\\Users:/users\"]\n");
        // Escaping the lab folder.
        bad_policy("    volumes: [\"../../secret:/secret\"]\n");
        // Legitimate: named volumes and paths inside the lab folder.
        ok_policy("    volumes: [\"paynest-db:/var/lib/postgresql/data\"]\n");
        ok_policy("    volumes: [\"./src/db/init.sql:/docker-entrypoint-initdb.d/init.sql:ro\"]\n");
        ok_policy("    volumes: [\"data:/data\", \"./Caddyfile:/etc/caddy/Caddyfile:ro\"]\n");
    }

    #[test]
    fn real_compose_files_pass_the_full_policy() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../labs");
        // The proxy is infrastructure, not a downloadable lab: it needs
        // host access for routing, so only its port bindings are checked.
        let proxy = root.join("_proxy/docker-compose.yml");
        if proxy.exists() {
            let text = std::fs::read_to_string(&proxy).unwrap();
            assert_eq!(port_problems(&text).unwrap(), Vec::<String>::new());
        }
        // Every real lab must pass the full sandbox policy.
        let mut checked = 0;
        for entry in std::fs::read_dir(&root).expect("labs folder") {
            let entry = entry.expect("dir entry");
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('_') || name.starts_with('.') {
                continue;
            }
            let path = entry.path().join("docker-compose.yml");
            if path.is_file() {
                check_compose_file(&path)
                    .unwrap_or_else(|e| panic!("{name}/docker-compose.yml must pass: {e}"));
                checked += 1;
            }
        }
        assert!(checked >= 4, "expected at least 4 labs, checked {checked}");
    }
}
