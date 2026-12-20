//! Tauri commands: thin wrappers around `launcher-core` plus the small
//! view types the Svelte UI consumes. All long-running work is async so
//! the window stays responsive; start/update also stream progress events
//! (`lab-progress`) to the frontend.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use launcher_core::{
    Lab, compose, docker, find_lab, find_labs_dir, hosts, load_all, progress, proxy, system, update,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// Lab ids are slugs; anything else never reaches Docker.
fn check_lab_id(id: &str) -> Result<(), String> {
    if launcher_core::lab::is_slug(id) {
        Ok(())
    } else {
        Err(format!("invalid lab id '{id}'"))
    }
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// What the app should do when its window closes, and the labs folder
/// (resolved once at startup - the WebView never chooses it).
#[derive(Default)]
pub struct ExitState {
    /// Stop running labs before quitting.
    pub stop_labs: AtomicBool,
    /// Where the labs live (set by the Rust setup hook).
    pub labs_dir: Mutex<String>,
    /// Set once the exit sequence has started (prevents recursion).
    pub stopping: AtomicBool,
}

impl ExitState {
    /// The labs folder, resolved at startup.
    pub fn labs_dir(&self) -> String {
        self.labs_dir.lock().map(|dir| dir.clone()).unwrap_or_default()
    }
}

/// Remember whether closing the app should stop the running labs.
#[tauri::command]
pub fn set_exit_behavior(state: tauri::State<'_, ExitState>, stop_labs: bool) {
    state.stop_labs.store(stop_labs, Ordering::SeqCst);
}

/// Stop every running container of every lab in the folder.
#[tauri::command]
pub async fn stop_all_labs(state: tauri::State<'_, ExitState>) -> Result<String, String> {
    let labs_dir = state.labs_dir();
    let stopped = stop_every_lab(&labs_dir).await?;
    Ok(format!("stopped {stopped} container(s)"))
}

/// Best effort: stops every lab project, ignoring Docker being down.
pub(crate) async fn stop_every_lab(labs_dir: &str) -> Result<usize, String> {
    if docker::engine_version().await.is_err() {
        return Ok(0); // Docker is already down: nothing to stop.
    }
    let labs = load_all(Path::new(labs_dir)).map_err(err)?;
    let mut stopped = 0;
    for lab in labs {
        let project = docker::project_name(&lab.id);
        stopped += docker::stop_project(&project).await.unwrap_or(0);
    }
    Ok(stopped)
}

fn progress_store() -> Result<progress::Progress, String> {
    let path = progress::Progress::default_path().map_err(err)?;
    progress::Progress::load_from(&path).map_err(err)
}

#[derive(Clone, Serialize)]
struct ProgressEvent {
    action: String,
    stage: String,
}

fn emit(app: &AppHandle, action: &str, stage: &str) {
    let _ = app.emit(
        "lab-progress",
        ProgressEvent {
            action: action.to_string(),
            stage: stage.to_string(),
        },
    );
}

// ----------------------------------------------------------------- views

#[derive(Serialize)]
pub struct LabSummary {
    pub id: String,
    pub name: String,
    pub company: String,
    pub category: String,
    pub difficulty: String,
    pub summary: String,
    pub bugs: usize,
    pub points: u32,
    pub found: usize,
    pub earned: u32,
    pub hints: usize,
    pub hints_revealed: usize,
    pub solution_unlocked: bool,
    pub source: String,
    pub author: Option<String>,
}

#[derive(Serialize)]
pub struct BugView {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub cwe: String,
    pub points: u32,
    pub found: bool,
}

#[derive(Serialize)]
pub struct AccountView {
    pub email: String,
    pub password: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct HintSlot {
    pub index: usize,
    pub bug: String,
    pub revealed: bool,
    pub text: Option<String>,
}

#[derive(Serialize)]
pub struct LabDetail {
    #[serde(flatten)]
    pub summary: LabSummary,
    pub scope_in: Vec<String>,
    pub scope_out: Vec<String>,
    pub hosts: Vec<String>,
    pub accounts: Vec<AccountView>,
    pub bugs_detail: Vec<BugView>,
    pub hints_detail: Vec<HintSlot>,
    /// Trust warning for community labs (None for official labs).
    pub trust_warning: Option<String>,
}

#[derive(Serialize, Default)]
pub struct EngineStatus {
    pub docker: Option<String>,
    pub compose: Option<String>,
    pub error: Option<String>,
    pub proxy_running: bool,
    pub hosts_block: bool,
    pub port_80_free: bool,
}

#[derive(Serialize)]
pub struct RouteView {
    pub host: String,
    pub port: u16,
    pub service: String,
    pub lab_id: String,
}

#[derive(Serialize)]
pub struct HostsStatus {
    pub block_present: bool,
    pub routes: Vec<RouteView>,
    pub warnings: Vec<String>,
    pub proxy_running: bool,
}

#[derive(Serialize)]
pub struct HintView {
    pub index: usize,
    pub total: usize,
    pub bug: String,
    pub text: String,
}

#[derive(Serialize)]
pub struct SubmitResult {
    pub ok: bool,
    pub message: String,
    pub bug: Option<String>,
    pub points: u32,
    pub found: usize,
    pub total: usize,
    pub lab_complete: bool,
}

#[derive(Serialize)]
pub struct UpdateView {
    pub updated: Vec<String>,
    pub unchanged: Vec<String>,
}

#[derive(Serialize)]
pub struct AppUpdate {
    /// Version of this installed app (`CARGO_PKG_VERSION`).
    pub current: String,
    /// Latest published version, without the leading `v`.
    pub latest: String,
    /// Release page URL.
    pub url: String,
    /// ISO-8601 publish timestamp.
    pub published_at: String,
    /// True when the latest release is not newer than this build.
    pub up_to_date: bool,
}

#[derive(Serialize)]
pub struct SystemStatus {
    pub wsl_available: bool,
    pub wsl_detail: String,
    pub wslconfig_path: String,
    pub wslconfig_exists: bool,
    pub wslconfig_memory: Option<String>,
    pub wslconfig_processors: Option<String>,
}

fn summary_of(lab: &Lab, store: &progress::Progress) -> LabSummary {
    let p = store.lab(&lab.id);
    LabSummary {
        id: lab.id.clone(),
        name: lab.name.clone(),
        company: lab.company.clone(),
        category: lab.category.clone(),
        difficulty: lab.difficulty.as_str().to_string(),
        summary: lab.summary.clone(),
        bugs: lab.bugs.len(),
        points: lab.total_points(),
        found: p.found.len(),
        earned: p.points(),
        hints: lab.hints.len(),
        hints_revealed: p.hints_revealed,
        solution_unlocked: p.solution_unlocked,
        source: lab.source.as_str().to_string(),
        author: lab.author.clone(),
    }
}

// --------------------------------------------------------------- basics

/// Best guess for the labs folder: `BOUNTYLAB_LABS_DIR`, then a `labs`
/// folder above the current directory, then `~/.bountylab/labs` (seeded
/// from the labs bundled with the installer on first run).
pub fn resolve_labs_dir(app: &AppHandle) -> String {
    if let Ok(dir) = std::env::var("BOUNTYLAB_LABS_DIR")
        && !dir.trim().is_empty()
    {
        return dir;
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if let Ok(dir) = find_labs_dir(&cwd) {
        return dir.display().to_string();
    }
    if let Ok(home) = progress::home_dir() {
        let user_labs = home.join(".bountylab").join("labs");
        if let Ok(resource) = app.path().resource_dir() {
            let bundled = resource.join("labs");
            if bundled.is_dir() {
                refresh_bundled_labs(&bundled, &user_labs);
            }
        }
        return user_labs.display().to_string();
    }
    "labs".to_string()
}

/// Copies the bundled labs on first run, and refreshes the infrastructure
/// folders (`_proxy`, `_template`) whenever the app version changes. The
/// version that last did this is stored in `.bundled-version`.
fn refresh_bundled_labs(bundled: &Path, user_labs: &Path) {
    let version_file = user_labs.join(".bundled-version");
    let current = env!("CARGO_PKG_VERSION");

    if !user_labs.exists() {
        let _ = copy_dir(bundled, user_labs);
    } else {
        let stored = std::fs::read_to_string(&version_file).ok();
        if stored.as_deref().map(str::trim) != Some(current) {
            for folder in ["_proxy", "_template"] {
                let from = bundled.join(folder);
                let to = user_labs.join(folder);
                if from.is_dir() {
                    let _ = std::fs::remove_dir_all(&to);
                    let _ = copy_dir(&from, &to);
                }
            }
        }
    }
    let _ = std::fs::write(&version_file, current);
}

/// Recursively copy a directory (used to seed the user's labs folder from
/// the read-only resources bundled with the installer).
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// The labs folder (read-only for the UI).
#[tauri::command]
pub fn labs_dir(state: tauri::State<'_, ExitState>) -> String {
    state.labs_dir()
}

#[tauri::command]
pub async fn list_labs(state: tauri::State<'_, ExitState>) -> Result<Vec<LabSummary>, String> {
    let labs_dir = state.labs_dir();
    let store = progress_store()?;
    let labs = load_all(Path::new(&labs_dir)).map_err(err)?;
    Ok(labs.iter().map(|lab| summary_of(lab, &store)).collect())
}

#[tauri::command]
pub async fn lab_detail(state: tauri::State<'_, ExitState>, id: String) -> Result<LabDetail, String> {
    let labs_dir = state.labs_dir();
    let store = progress_store()?;
    let (lab, _dir) = find_lab(Path::new(&labs_dir), &id).map_err(err)?;
    let p = store.lab(&lab.id);
    Ok(LabDetail {
        summary: summary_of(&lab, &store),
        scope_in: lab.scope.in_scope.clone(),
        scope_out: lab.scope.out.clone(),
        hosts: lab.hosts.clone(),
        accounts: lab
            .accounts
            .iter()
            .map(|a| AccountView {
                email: a.email.clone(),
                password: a.password.clone(),
                role: a.role.clone(),
            })
            .collect(),
        bugs_detail: lab
            .bugs
            .iter()
            .map(|bug| BugView {
                id: bug.id.clone(),
                title: bug.title.clone(),
                severity: format!("{:?}", bug.severity).to_lowercase(),
                cwe: bug.cwe.clone(),
                points: bug.points,
                found: p.found.contains_key(&bug.id),
            })
            .collect(),
        hints_detail: lab
            .hints
            .iter()
            .enumerate()
            .map(|(index, hint)| HintSlot {
                index,
                bug: hint.bug.clone(),
                revealed: index < p.hints_revealed,
                text: (index < p.hints_revealed).then(|| hint.text.clone()),
            })
            .collect(),
        trust_warning: lab.trust_warning(),
    })
}

#[tauri::command]
pub async fn engine_status() -> EngineStatus {
    let mut status = EngineStatus::default();
    match docker::engine_version().await {
        Ok(version) => status.docker = Some(version),
        Err(e) => status.error = Some(err(e)),
    }
    if let Ok(version) = docker::compose_version() {
        status.compose = Some(version);
    }
    status.proxy_running = proxy::proxy_running().await.unwrap_or(false);
    status.hosts_block = hosts::read_hosts()
        .map(|content| hosts::block_present(&content))
        .unwrap_or(false);
    status.port_80_free = std::net::TcpListener::bind(("127.0.0.1", 80))
        .map(|listener| {
            drop(listener);
            true
        })
        .unwrap_or(false);
    status
}

// --------------------------------------------------------------- docker

#[tauri::command]
pub async fn lab_state(id: String) -> Result<String, String> {
    check_lab_id(&id)?;
    let project = docker::project_name(&id);
    let containers = docker::project_containers(&project).await.map_err(err)?;
    Ok(docker::derive_state(&containers).to_string())
}

#[tauri::command]
pub async fn start_lab(app: AppHandle, state: tauri::State<'_, ExitState>, id: String) -> Result<String, String> {
    let labs_dir = state.labs_dir();
    let (lab, lab_dir) = find_lab(Path::new(&labs_dir), &id).map_err(err)?;
    let compose_file = lab_dir.join("docker-compose.yml");
    if !compose_file.is_file() {
        return Err(format!(
            "compose file not found: {}",
            compose_file.display()
        ));
    }

    emit(&app, "start", "checking port safety");
    compose::check_compose_file(&compose_file).map_err(err)?;

    emit(&app, "start", "connecting to Docker");
    docker::engine_version().await.map_err(err)?;
    let project = docker::project_name(&lab.id);

    emit(
        &app,
        "start",
        "building and starting containers (the first run may pull images)",
    );
    let rendered = launcher_core::run::prepare_compose(&lab, &lab_dir).map_err(err)?;
    docker::compose_up_rendered(&rendered, &lab_dir, &project, true, false).map_err(err)?;

    emit(&app, "start", "waiting for containers");
    let containers = docker::project_containers(&project).await.map_err(err)?;
    let state = docker::derive_state(&containers);
    emit(&app, "start", &format!("'{}' is {state}", lab.name));
    Ok(state.to_string())
}

#[tauri::command]
pub async fn stop_lab(id: String) -> Result<String, String> {
    check_lab_id(&id)?;
    docker::engine_version().await.map_err(err)?;
    let project = docker::project_name(&id);
    let stopped = docker::stop_project(&project).await.map_err(err)?;
    launcher_core::run::clear(&id).map_err(err)?;
    Ok(format!("stopped {stopped} container(s)"))
}

#[tauri::command]
pub async fn reset_lab(app: AppHandle, state: tauri::State<'_, ExitState>, id: String) -> Result<String, String> {
    let labs_dir = state.labs_dir();
    let (lab, lab_dir) = find_lab(Path::new(&labs_dir), &id).map_err(err)?;
    let compose_file = lab_dir.join("docker-compose.yml");
    if !compose_file.is_file() {
        return Err(format!(
            "compose file not found: {}",
            compose_file.display()
        ));
    }
    emit(&app, "reset", "checking port safety");
    compose::check_compose_file(&compose_file).map_err(err)?;
    docker::engine_version().await.map_err(err)?;
    let project = docker::project_name(&lab.id);

    emit(&app, "reset", "wiping data");
    docker::compose_down(&compose_file, &project, true).map_err(err)?;
    launcher_core::run::clear(&lab.id).map_err(err)?;
    emit(&app, "reset", "rebuilding and starting");
    let rendered = launcher_core::run::prepare_compose(&lab, &lab_dir).map_err(err)?;
    docker::compose_up_rendered(&rendered, &lab_dir, &project, true, true).map_err(err)?;
    let containers = docker::project_containers(&project).await.map_err(err)?;
    let state = docker::derive_state(&containers);
    emit(&app, "reset", &format!("'{}' is {state}", lab.name));
    Ok(state.to_string())
}

#[tauri::command]
pub async fn lab_logs(id: String, tail: usize) -> Result<String, String> {
    check_lab_id(&id)?;
    docker::engine_version().await.map_err(err)?;
    let project = docker::project_name(&id);
    docker::project_logs(&project, tail).await.map_err(err)
}

// ---------------------------------------------------------------- player

#[tauri::command]
pub async fn reveal_hint(state: tauri::State<'_, ExitState>, id: String) -> Result<Option<HintView>, String> {
    let labs_dir = state.labs_dir();
    let (lab, _dir) = find_lab(Path::new(&labs_dir), &id).map_err(err)?;
    let path = progress::Progress::default_path().map_err(err)?;
    // Locked read-modify-write: the CLI may be writing the same file.
    let revealed = progress::Progress::update_with(&path, |store| store.reveal_hint(&lab))
        .map_err(err)?;
    let Some((index, total)) = revealed else {
        return Ok(None);
    };
    let hint = &lab.hints[index];
    Ok(Some(HintView {
        index,
        total,
        bug: hint.bug.clone(),
        text: hint.text.clone(),
    }))
}

#[tauri::command]
pub async fn submit_flag(
    state: tauri::State<'_, ExitState>,
    id: String,
    flag: String,
) -> Result<SubmitResult, String> {
    let labs_dir = state.labs_dir();
    let (lab, _dir) = find_lab(Path::new(&labs_dir), &id).map_err(err)?;
    let path = progress::Progress::default_path().map_err(err)?;
    let total = lab.bugs.len();
    let Some(bug) = progress::match_flag(&lab, &flag) else {
        let found = progress_store()?.lab(&lab.id).found.len();
        return Ok(SubmitResult {
            ok: false,
            message: "wrong flag (no bug matches it)".to_string(),
            bug: None,
            points: 0,
            found,
            total,
            lab_complete: false,
        });
    };
    // Locked read-modify-write (CLI + GUI share the file).
    let (newly_found, found, lab_complete) =
        progress::Progress::update_with(&path, |store| {
            let newly_found = store.mark_found(&lab.id, &bug.id, bug.points);
            (
                newly_found,
                store.lab(&lab.id).found.len(),
                store.lab_complete(&lab),
            )
        })
        .map_err(err)?;
    if !newly_found {
        return Ok(SubmitResult {
            ok: true,
            message: format!("bug '{}' was already found", bug.id),
            bug: Some(bug.id.clone()),
            points: 0,
            found,
            total,
            lab_complete,
        });
    }
    Ok(SubmitResult {
        ok: true,
        message: format!("correct flag! +{} points", bug.points),
        bug: Some(bug.id.clone()),
        points: bug.points,
        found,
        total,
        lab_complete,
    })
}

#[tauri::command]
pub async fn lab_solution(state: tauri::State<'_, ExitState>, id: String, give_up: bool) -> Result<String, String> {
    let labs_dir = state.labs_dir();
    let (lab, lab_dir) = find_lab(Path::new(&labs_dir), &id).map_err(err)?;
    let store = progress_store()?;
    let file = lab_dir.join("solution.md");
    if !file.is_file() {
        return Err(format!("no solution.md for lab '{}'", lab.id));
    }
    if !store.lab_complete(&lab) && !give_up {
        let p = store.lab(&lab.id);
        return Err(format!(
            "'{}' is not finished ({}/{} bugs found)",
            lab.name,
            p.found.len(),
            lab.bugs.len()
        ));
    }
    // Locked write: record the unlock.
    let path = progress::Progress::default_path().map_err(err)?;
    progress::Progress::update_with(&path, |store| store.unlock_solution(&lab.id))
        .map_err(err)?;
    std::fs::read_to_string(&file).map_err(err)
}

#[tauri::command]
pub async fn report_template(state: tauri::State<'_, ExitState>, id: String) -> Result<String, String> {
    let labs_dir = state.labs_dir();
    let (lab, lab_dir) = find_lab(Path::new(&labs_dir), &id).map_err(err)?;
    let file = lab_dir.join("report-template.md");
    if !file.is_file() {
        return Err(format!("no report-template.md for lab '{}'", lab.id));
    }
    std::fs::read_to_string(&file).map_err(err)
}

// --------------------------------------------------------------- hosts

#[tauri::command]
pub async fn hosts_status(state: tauri::State<'_, ExitState>) -> Result<HostsStatus, String> {
    let labs_dir = state.labs_dir();
    let block_present = hosts::read_hosts()
        .map(|content| hosts::block_present(&content))
        .unwrap_or(false);
    let (routes, warnings) = proxy::routes(Path::new(&labs_dir)).map_err(err)?;
    Ok(HostsStatus {
        block_present,
        routes: routes
            .into_iter()
            .map(|r| RouteView {
                host: r.host,
                port: r.port,
                service: r.service,
                lab_id: r.lab_id,
            })
            .collect(),
        warnings,
        proxy_running: proxy::proxy_running().await.unwrap_or(false),
    })
}

#[tauri::command]
pub async fn hosts_add(state: tauri::State<'_, ExitState>) -> Result<String, String> {
    let labs_dir = state.labs_dir();
    let dir = PathBuf::from(&labs_dir);
    let (routes, _warnings) = proxy::routes(&dir).map_err(err)?;
    if routes.is_empty() {
        return Err("no routable hostnames found".to_string());
    }
    let hostnames: Vec<String> = routes.iter().map(|r| r.host.clone()).collect();
    let current = hosts::read_hosts().map_err(err)?;
    let updated = hosts::apply_block(&current, &hosts::render_block(&hostnames));

    docker::engine_version().await.map_err(err)?;
    if updated != current {
        // Blocking: the UAC prompt may wait for the user.
        let to_write = hostnames.clone();
        tokio::task::spawn_blocking(move || hosts::write_managed(&to_write))
            .await
            .map_err(err)?
            .map_err(err)?;
    }

    let caddyfile = proxy::write_caddyfile(&dir, &routes).map_err(err)?;
    // The proxy goes through the same render + policy as every lab.
    let proxy_dir = proxy::proxy_dir(&dir);
    let proxy_compose = proxy::proxy_compose(&dir);
    let rendered = launcher_core::run::prepare_compose_path(
        &proxy_compose,
        proxy::PROXY_DIR,
        &proxy_dir,
        &launcher_core::run::run_root().map_err(err)?,
    )
    .map_err(err)?;
    docker::compose_up_rendered(&rendered, &proxy_dir, proxy::PROXY_PROJECT, false, false)
        .map_err(err)?;
    Ok(format!(
        "{} hostname(s) routed via {}",
        routes.len(),
        caddyfile.display()
    ))
}

#[tauri::command]
pub async fn hosts_remove(state: tauri::State<'_, ExitState>) -> Result<String, String> {
    let labs_dir = state.labs_dir();
    let dir = PathBuf::from(&labs_dir);
    let current = hosts::read_hosts().map_err(err)?;
    let updated = hosts::remove_block(&current);
    let mut message = "no BountyLab hosts entries".to_string();
    if updated != current {
        tokio::task::spawn_blocking(move || hosts::write_managed(&[]))
            .await
            .map_err(err)?
            .map_err(err)?;
        message = "hosts entries removed".to_string();
    }
    if docker::engine_version().await.is_ok() {
        let proxy_compose = proxy::proxy_compose(&dir);
        if proxy_compose.is_file() {
            docker::compose_down(&proxy_compose, proxy::PROXY_PROJECT, false).map_err(err)?;
            message.push_str(", proxy stopped");
        }
    }
    Ok(message)
}

// -------------------------------------------------------------- update

#[tauri::command]
pub async fn update_labs(app: AppHandle, state: tauri::State<'_, ExitState>) -> Result<UpdateView, String> {
    let labs_dir = state.labs_dir();
    emit(&app, "update", "downloading the signed lab index");
    let report = update::fetch_update(update::DEFAULT_INDEX_URL, Path::new(&labs_dir), false)
        .await
        .map_err(err)?;
    emit(
        &app,
        "update",
        &format!("{} lab(s) updated", report.updated.len()),
    );
    Ok(UpdateView {
        updated: report.updated,
        unchanged: report.unchanged,
    })
}

/// Check GitHub for a newer launcher release.
#[tauri::command]
pub async fn check_app_update() -> Result<AppUpdate, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let release = update::check_latest_release().await.map_err(err)?;
    let latest = release
        .tag
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    Ok(AppUpdate {
        up_to_date: !update::is_newer(&release.tag, &current),
        current,
        latest,
        url: release.url,
        published_at: release.published_at,
    })
}

/// The privacy policy, embedded at build time (readable offline).
#[tauri::command]
pub fn privacy_policy() -> String {
    include_str!("../../../../PRIVACY.md").to_string()
}

/// The terms of use, embedded at build time (readable offline).
#[tauri::command]
pub fn terms_of_use() -> String {
    include_str!("../../../../TERMS.md").to_string()
}

/// Start Docker Desktop (when needed) and wait for the engine.
#[tauri::command]
pub async fn start_docker_engine(app: AppHandle) -> Result<String, String> {
    emit(&app, "docker", "starting Docker Desktop…");
    let version = docker::ensure_engine(std::time::Duration::from_secs(150))
        .await
        .map_err(err)?;
    emit(&app, "docker", &format!("Docker {version} is ready"));
    Ok(version)
}

// ---------------------------------------------------------------- setup

/// WSL2 availability and `.wslconfig` limits, for the Setup check screen.
#[tauri::command]
pub async fn system_status() -> Result<SystemStatus, String> {
    let wsl = tokio::task::spawn_blocking(system::wsl_status)
        .await
        .map_err(err)?;
    let config = system::wslconfig_info().map_err(err)?;
    Ok(SystemStatus {
        wsl_available: wsl.available,
        wsl_detail: wsl.detail,
        wslconfig_path: config.path.display().to_string(),
        wslconfig_exists: config.exists,
        wslconfig_memory: config.memory,
        wslconfig_processors: config.processors,
    })
}

/// Write a recommended `.wslconfig` (never overwrites an existing memory limit).
#[tauri::command]
pub async fn write_wslconfig() -> Result<String, String> {
    tokio::task::spawn_blocking(system::write_recommended_wslconfig)
        .await
        .map_err(err)?
        .map_err(err)
}

/// Install Docker Desktop with winget (fixed argv, no shell).
#[tauri::command]
pub async fn install_docker(app: AppHandle) -> Result<String, String> {
    emit(&app, "setup", "installing Docker Desktop with winget…");
    let output = tokio::task::spawn_blocking(|| {
        let mut cmd = std::process::Command::new("winget.exe");
        cmd.args([
            "install",
            "-e",
            "--id",
            "Docker.DockerDesktop",
            "--accept-package-agreements",
            "--accept-source-agreements",
        ]);
        launcher_core::process::hidden(&mut cmd).output()
    })
    .await
    .map_err(err)?
    .map_err(|e| format!("could not run winget: {e}"))?;

    if output.status.success() {
        Ok("Docker Desktop installed (a reboot may be required)".to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let text = if stderr.trim().is_empty() {
            stdout
        } else {
            stderr
        };
        let tail: String = text.chars().rev().take(800).collect();
        Err(format!(
            "winget exited with {}: {}",
            output.status,
            tail.chars().rev().collect::<String>().trim()
        ))
    }
}
