//! Docker control: engine access via the Docker API (`bollard`) and
//! compose operations through fixed-argument `docker compose` calls.
//!
//! Safety (AGENTS.md §1): no shell is ever spawned — commands are built
//! from a fixed argument vector plus validated paths and lab ids
//! (slugs: `[a-z0-9-]`), so lab files cannot inject anything.

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use bollard::Docker;
use bollard::query_parameters::{
    ListContainersOptionsBuilder, LogsOptionsBuilder, StopContainerOptionsBuilder,
};
use futures_util::StreamExt;

use crate::error::LabError;

/// Compose label used to find a project's containers.
pub const PROJECT_LABEL: &str = "com.docker.compose.project";

/// Overall state of a lab's containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabState {
    /// No containers exist yet.
    NotStarted,
    /// Every container is running.
    Running,
    /// Containers exist but none are running.
    Stopped,
    /// Some containers run, some don't.
    Degraded,
}

impl std::fmt::Display for LabState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotStarted => write!(f, "not started"),
            Self::Running => write!(f, "running"),
            Self::Stopped => write!(f, "stopped"),
            Self::Degraded => write!(f, "degraded"),
        }
    }
}

/// One container belonging to a lab project.
#[derive(Debug, Clone)]
pub struct ContainerInfo {
    /// Container name without the leading slash.
    pub name: String,
    /// Docker state (`running`, `exited`, `created`, …).
    pub state: String,
    /// Human-readable status (`Up 3 seconds`, `Exited (0) 2 minutes ago`).
    pub status: String,
    /// Published bindings, e.g. `127.0.0.1:18080->5678`.
    pub ports: Vec<String>,
}

/// Compose project name for a lab id (lab ids are `[a-z0-9-]` slugs).
pub fn project_name(lab_id: &str) -> String {
    format!("bountylab-{lab_id}")
}

fn connect() -> Result<Docker, LabError> {
    Docker::connect_with_local_defaults().map_err(|e| LabError::DockerUnavailable(e.to_string()))
}

/// Ping the Docker engine; returns its version string.
pub async fn engine_version() -> Result<String, LabError> {
    let docker = connect()?;
    let version = docker
        .version()
        .await
        .map_err(|e| LabError::DockerUnavailable(format!("engine not reachable: {e}")))?;
    Ok(version.version.unwrap_or_else(|| "unknown".to_string()))
}

/// Path of Docker Desktop on Windows, if installed.
pub fn docker_desktop_path() -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    {
        for base in ["ProgramFiles", "ProgramW6432", "LOCALAPPDATA"] {
            if let Ok(dir) = std::env::var(base) {
                let exe = std::path::Path::new(&dir)
                    .join("Docker")
                    .join("Docker")
                    .join("Docker Desktop.exe");
                if exe.is_file() {
                    return Some(exe);
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Try to start Docker Desktop (Windows). Never opens a console window.
pub fn start_docker_desktop() -> Result<(), LabError> {
    #[cfg(windows)]
    {
        // The Docker Desktop CLI is the cleanest way to start the engine.
        let mut cmd = Command::new("docker");
        cmd.args(["desktop", "start"]);
        if crate::process::hidden(&mut cmd)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Ok(());
        }
        // Fallback: launch the app itself.
        if let Some(exe) = docker_desktop_path() {
            let mut cmd = Command::new(exe);
            crate::process::hidden(&mut cmd)
                .spawn()
                .map_err(LabError::ComposeLaunch)?;
            return Ok(());
        }
        Err(LabError::DockerUnavailable(
            "Docker Desktop is not installed (or not on this machine)".to_string(),
        ))
    }
    #[cfg(not(windows))]
    {
        Err(LabError::DockerUnavailable(
            "start Docker manually on this platform (e.g. `sudo systemctl start docker`)"
                .to_string(),
        ))
    }
}

/// Wait for the engine to answer, polling every 2 seconds.
pub async fn wait_for_engine(timeout: std::time::Duration) -> Result<String, LabError> {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if let Ok(version) = engine_version().await {
            return Ok(version);
        }
        if std::time::Instant::now() >= deadline {
            return Err(LabError::DockerUnavailable(format!(
                "engine still not reachable after {}s - open Docker Desktop and wait for it to start",
                timeout.as_secs()
            )));
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}

/// Make sure the engine is up: start Docker Desktop if needed and wait.
pub async fn ensure_engine(timeout: std::time::Duration) -> Result<String, LabError> {
    if let Ok(version) = engine_version().await {
        return Ok(version);
    }
    start_docker_desktop()?;
    wait_for_engine(timeout).await
}

/// List all containers (running or not) of a compose project.
pub async fn project_containers(project: &str) -> Result<Vec<ContainerInfo>, LabError> {
    let docker = connect()?;
    let mut filters = HashMap::new();
    // Docker filters by "label", with key=value as the value.
    filters.insert(
        "label".to_string(),
        vec![format!("{PROJECT_LABEL}={project}")],
    );
    let options = ListContainersOptionsBuilder::default()
        .all(true)
        .filters(&filters)
        .build();
    let containers = docker
        .list_containers(Some(options))
        .await
        .map_err(|e| LabError::DockerUnavailable(format!("listing containers: {e}")))?;

    Ok(containers
        .into_iter()
        .map(|c| {
            let name = c
                .names
                .and_then(|names| names.first().cloned())
                .map(|n| n.trim_start_matches('/').to_string())
                .unwrap_or_default();
            let ports = c
                .ports
                .unwrap_or_default()
                .into_iter()
                .filter_map(|p| match (p.ip, p.public_port) {
                    (Some(ip), Some(public)) => Some(format!("{ip}:{public}->{}", p.private_port)),
                    _ => None,
                })
                .collect();
            ContainerInfo {
                name,
                state: c
                    .state
                    .map(|s| s.to_string().to_lowercase())
                    .unwrap_or_default(),
                status: c.status.unwrap_or_default(),
                ports,
            }
        })
        .collect())
}

/// Derive the lab state from its container list.
pub fn derive_state(containers: &[ContainerInfo]) -> LabState {
    if containers.is_empty() {
        return LabState::NotStarted;
    }
    let running = containers.iter().filter(|c| c.state == "running").count();
    if running == containers.len() {
        LabState::Running
    } else if running == 0 {
        LabState::Stopped
    } else {
        LabState::Degraded
    }
}

/// Stop every running container of a project (Docker API). Returns how
/// many containers were stopped.
pub async fn stop_project(project: &str) -> Result<usize, LabError> {
    let docker = connect()?;
    let containers = project_containers(project).await?;
    let mut stopped = 0usize;
    for container in containers.iter().filter(|c| c.state == "running") {
        let options = StopContainerOptionsBuilder::default().t(10).build();
        docker
            .stop_container(&container.name, Some(options))
            .await
            .map_err(|e| {
                LabError::DockerUnavailable(format!("stopping '{}': {e}", container.name))
            })?;
        stopped += 1;
    }
    Ok(stopped)
}

/// Collect recent stdout/stderr of every container in a project.
pub async fn project_logs(project: &str, tail: usize) -> Result<String, LabError> {
    let docker = connect()?;
    let containers = project_containers(project).await?;
    if containers.is_empty() {
        return Ok(String::new());
    }
    let tail = tail.to_string();
    let mut out = String::new();
    for container in &containers {
        out.push_str(&format!("--- {} ---\n", container.name));
        let options = LogsOptionsBuilder::default()
            .stdout(true)
            .stderr(true)
            .follow(false)
            .tail(&tail)
            .build();
        let mut stream = Box::pin(docker.logs(&container.name, Some(options)));
        while let Some(frame) = stream.next().await {
            match frame {
                Ok(bollard::container::LogOutput::StdOut { message })
                | Ok(bollard::container::LogOutput::StdErr { message })
                | Ok(bollard::container::LogOutput::Console { message }) => {
                    out.push_str(&String::from_utf8_lossy(&message));
                }
                Ok(_) => {}
                Err(e) => {
                    return Err(LabError::DockerUnavailable(format!(
                        "reading logs of '{}': {e}",
                        container.name
                    )));
                }
            }
        }
    }
    Ok(out)
}

/// Check that the `docker compose` plugin is available.
pub fn compose_version() -> Result<String, LabError> {
    let mut cmd = Command::new("docker");
    cmd.arg("compose").arg("version");
    let output = crate::process::hidden(&mut cmd)
        .output()
        .map_err(LabError::ComposeLaunch)?;
    if !output.status.success() {
        return Err(LabError::ComposeFailed {
            code: output.status.code().unwrap_or(-1),
            stderr: tail_text(&String::from_utf8_lossy(&output.stderr)),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn compose_command(compose_file: &Path, project: &str) -> Command {
    let mut cmd = Command::new("docker");
    cmd.arg("compose")
        .arg("-f")
        .arg(compose_file)
        .arg("-p")
        .arg(project);
    cmd
}

/// `docker compose up -d [--build]` for a lab project. With
/// `force_recreate`, containers are replaced even when only their config
/// changed (what `reset` wants).
pub fn compose_up(
    compose_file: &Path,
    project: &str,
    build: bool,
    force_recreate: bool,
) -> Result<(), LabError> {
    let mut cmd = compose_command(compose_file, project);
    cmd.arg("up").arg("-d");
    if build {
        cmd.arg("--build");
    }
    if force_recreate {
        cmd.arg("--force-recreate");
    }
    run_compose(cmd)
}

/// `docker compose down [--volumes]` for a lab project.
pub fn compose_down(compose_file: &Path, project: &str, volumes: bool) -> Result<(), LabError> {
    let mut cmd = compose_command(compose_file, project);
    cmd.arg("down");
    if volumes {
        cmd.arg("--volumes");
    }
    run_compose(cmd)
}

/// `docker compose up -d [--build] [--force-recreate]` for a lab project
/// described by a rendered compose file. `project_dir` is the lab folder
/// (relative build paths resolve against it).
pub fn compose_up_rendered(
    rendered: &Path,
    project_dir: &Path,
    project: &str,
    build: bool,
    force_recreate: bool,
) -> Result<(), LabError> {
    let mut cmd = compose_command_at(rendered, project_dir, project);
    cmd.arg("up").arg("-d");
    if build {
        cmd.arg("--build");
    }
    if force_recreate {
        cmd.arg("--force-recreate");
    }
    run_compose(cmd)
}

/// `docker compose down [--volumes]` for a rendered lab project.
pub fn compose_down_rendered(
    rendered: &Path,
    project_dir: &Path,
    project: &str,
    volumes: bool,
) -> Result<(), LabError> {
    let mut cmd = compose_command_at(rendered, project_dir, project);
    cmd.arg("down");
    if volumes {
        cmd.arg("--volumes");
    }
    run_compose(cmd)
}

fn compose_command_at(rendered: &Path, project_dir: &Path, project: &str) -> Command {
    let mut cmd = Command::new("docker");
    cmd.arg("compose")
        .arg("-f")
        .arg(rendered)
        .arg("--project-directory")
        .arg(project_dir)
        .arg("-p")
        .arg(project);
    cmd
}

fn run_compose(mut cmd: Command) -> Result<(), LabError> {
    let output = crate::process::hidden(&mut cmd)
        .output()
        .map_err(LabError::ComposeLaunch)?;
    if output.status.success() {
        return Ok(());
    }
    let mut text = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if text.is_empty() {
        text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    }
    Err(LabError::ComposeFailed {
        code: output.status.code().unwrap_or(-1),
        stderr: tail_text(&text),
    })
}

/// Last ~1500 characters of a message, safe on UTF-8 boundaries.
fn tail_text(text: &str) -> String {
    let trimmed: String = text.chars().rev().take(1500).collect();
    trimmed.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn container(name: &str, state: &str) -> ContainerInfo {
        ContainerInfo {
            name: name.to_string(),
            state: state.to_string(),
            status: String::new(),
            ports: Vec::new(),
        }
    }

    #[test]
    fn state_derivation() {
        assert_eq!(derive_state(&[]), LabState::NotStarted);
        assert_eq!(
            derive_state(&[container("a", "running")]),
            LabState::Running
        );
        assert_eq!(
            derive_state(&[container("a", "exited"), container("b", "exited")]),
            LabState::Stopped
        );
        assert_eq!(
            derive_state(&[container("a", "running"), container("b", "exited")]),
            LabState::Degraded
        );
    }

    #[test]
    fn project_names_are_safe_slugs() {
        assert_eq!(project_name("hello"), "bountylab-hello");
        assert_eq!(project_name("paynest-2"), "bountylab-paynest-2");
    }
}
