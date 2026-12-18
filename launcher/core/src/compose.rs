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

impl std::fmt::Display for StringOrNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Str(s) => write!(f, "{s}"),
            Self::Num(n) => write!(f, "{n}"),
        }
    }
}

/// Read a compose file and return a list of unsafe-port problems
/// (empty list = safe). Unreadable or unparseable files are errors.
pub fn check_compose_file(path: &Path) -> Result<(), LabError> {
    let text = std::fs::read_to_string(path).map_err(|source| LabError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let problems = port_problems(&text).map_err(|source| LabError::ComposeParse {
        path: path.to_path_buf(),
        source,
    })?;
    if problems.is_empty() {
        Ok(())
    } else {
        Err(LabError::UnsafePorts {
            path: path.to_path_buf(),
            problems: problems.join("\n  - "),
        })
    }
}

/// Analyze compose YAML text. `Ok(vec)` lists every unsafe binding
/// (empty = safe); `Err` means the file could not be parsed — which is
/// itself a refusal to start (fail closed).
pub fn port_problems(yaml: &str) -> Result<Vec<String>, serde_yaml::Error> {
    let file: ComposeFile = serde_yaml::from_str(yaml)?;
    let mut problems = Vec::new();
    for (service, cfg) in &file.services {
        for (index, port) in cfg.ports.iter().enumerate() {
            if let Err(reason) = check_port(port) {
                problems.push(format!("service '{service}' ports[{index}]: {reason}"));
            }
        }
    }
    Ok(problems)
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
}
