use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use colored::Colorize;
use launcher_core::docker::{self, LabState};
use launcher_core::{
    Lab, LabError, compose, find_lab, find_labs_dir, hosts, load_all, load_all_with_dirs, progress,
    proxy, run, update,
};

#[derive(Parser)]
#[command(
    name = "bountylab",
    version,
    about = "Bug bounty practice labs: hands-on security labs, scoped and scored like a real program"
)]
struct Cli {
    /// Path to the labs folder (auto-detected from the current directory if omitted)
    #[arg(long, global = true, env = "BOUNTYLAB_LABS_DIR")]
    dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show all available labs
    List,
    /// Check Docker, compose, the labs folder, and port safety
    Doctor,
    /// Show scope, rules, accounts and bugs for a lab
    Info { lab: String },
    /// Build and start a lab (ports are forced to 127.0.0.1)
    Start { lab: String },
    /// Stop a lab's containers (data is kept)
    Stop { lab: String },
    /// Wipe the lab's data and start it fresh
    Reset { lab: String },
    /// Show recent container logs for a lab
    Logs {
        lab: String,
        /// Number of log lines to show per container
        #[arg(long, default_value_t = 100)]
        tail: usize,
    },
    /// Start a lab and open it in your browser
    Dev { lab: String },
    /// Manage *.bountylab.local hosts entries and the Caddy proxy
    Hosts {
        #[command(subcommand)]
        action: HostsAction,
    },
    /// Reveal the next hint for a lab (one at a time)
    Hint { lab: String },
    /// Submit a flag for a lab; a correct flag awards its points
    Submit { lab: String, flag: String },
    /// Show the lab writeup (locked until every bug is found)
    Solution {
        lab: String,
        /// Reveal the solution even though not all bugs were found
        #[arg(long)]
        give_up: bool,
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// Download new or updated labs from the signed index
    Update {
        /// Index URL (default: this project's latest GitHub release)
        #[arg(long)]
        index_url: Option<String>,
        /// Re-download labs even when the version is unchanged
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
enum HostsAction {
    /// Show what would change, then edit the hosts file (asks for
    /// administrator rights) and start the hostname proxy
    Add {
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// Remove BountyLab's hosts entries and stop the proxy (reversible)
    Remove {
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// Show hosts entries, routes, proxy state and Burp Suite setup
    Status,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("error: failed to start async runtime: {err}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(cli)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli) -> anyhow::Result<()> {
    let labs_dir = resolve_dir(cli.dir)?;
    match cli.command {
        Command::List => list(&labs_dir).await?,
        Command::Doctor => doctor(&labs_dir).await?,
        Command::Info { lab } => info(&labs_dir, &lab)?,
        Command::Start { lab } => start(&labs_dir, &lab).await?,
        Command::Stop { lab } => stop(&labs_dir, &lab).await?,
        Command::Reset { lab } => reset(&labs_dir, &lab).await?,
        Command::Logs { lab, tail } => logs(&labs_dir, &lab, tail).await?,
        Command::Hosts { action } => hosts_cmd(&labs_dir, action).await?,
        Command::Dev { lab } => dev(&labs_dir, &lab).await?,
        Command::Hint { lab } => hint(&labs_dir, &lab)?,
        Command::Submit { lab, flag } => submit(&labs_dir, &lab, &flag)?,
        Command::Solution { lab, give_up, yes } => solution(&labs_dir, &lab, give_up, yes)?,
        Command::Update { index_url, force } => {
            update(&labs_dir, index_url.as_deref(), force).await?
        }
    }
    Ok(())
}

fn resolve_dir(dir: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    Ok(match dir {
        Some(dir) => dir,
        None => match find_labs_dir(&std::env::current_dir()?) {
            Ok(dir) => dir,
            // Installed CLI: labs usually live in the user profile.
            Err(_) => {
                let user_labs = progress::home_dir()?.join(".bountylab").join("labs");
                if user_labs.is_dir() {
                    user_labs
                } else {
                    return Err(LabError::LabsDirNotFound {
                        start: std::env::current_dir()?,
                    }
                    .into());
                }
            }
        },
    })
}

fn load_lab(labs_dir: &Path, id: &str) -> Result<(Lab, PathBuf), LabError> {
    find_lab(labs_dir, id)
}

fn compose_path(lab_dir: &Path) -> Result<PathBuf, LabError> {
    let path = lab_dir.join("docker-compose.yml");
    if path.is_file() {
        Ok(path)
    } else {
        Err(LabError::ComposeFileNotFound { path })
    }
}

async fn list(labs_dir: &Path) -> anyhow::Result<()> {
    let labs = load_all(labs_dir)?;
    if labs.is_empty() {
        println!("No labs found in {}", labs_dir.display());
        return Ok(());
    }
    let progress = load_progress();

    let header = ["ID", "NAME", "CATEGORY", "DIFFICULTY", "BUGS", "POINTS"];
    let rows: Vec<[String; 6]> = labs
        .iter()
        .map(|l| {
            let done = progress
                .as_ref()
                .map(|p| p.lab(&l.id).found.len())
                .unwrap_or(0);
            [
                l.id.clone(),
                l.name.clone(),
                l.category.clone(),
                l.difficulty.as_str().to_string(),
                format!("{done}/{}", l.bugs.len()),
                l.total_points().to_string(),
            ]
        })
        .collect();

    let mut widths: [usize; 6] = header.map(|h| h.len());
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.len());
        }
    }

    let format_row = |cells: &[&str]| -> String {
        cells
            .iter()
            .enumerate()
            .map(|(i, cell)| format!("{cell:<w$}", w = widths[i]))
            .collect::<Vec<_>>()
            .join("  ")
            .trim_end()
            .to_string()
    };

    println!("{}", format_row(&header).bold().blue());
    for row in &rows {
        println!(
            "{}",
            format_row(&[&row[0], &row[1], &row[2], &row[3], &row[4], &row[5]])
        );
    }
    println!(
        "\n{} lab(s), {} total points, {} earned",
        labs.len(),
        labs.iter().map(|l| l.total_points()).sum::<u32>(),
        progress.as_ref().map(|p| p.total_points()).unwrap_or(0)
    );
    // Docker is needed to run anything: say it plainly.
    if docker::engine_version().await.is_err() {
        println!(
            "{}",
            "[!!] Docker is not reachable - start Docker Desktop first, then `bountylab start <lab>`"
                .yellow()
        );
    }
    Ok(())
}

/// Load progress, or `None` (with a warning) when it is unreadable.
fn load_progress() -> Option<progress::Progress> {
    let path = match progress::Progress::default_path() {
        Ok(path) => path,
        Err(err) => {
            eprintln!("warning: {err}");
            return None;
        }
    };
    match progress::Progress::load_from(&path) {
        Ok(progress) => Some(progress),
        Err(err) => {
            eprintln!("warning: {err}");
            None
        }
    }
}

async fn doctor(labs_dir: &Path) -> anyhow::Result<()> {
    println!("{}", "BountyLab doctor".bold());
    println!();
    let mut failures = 0usize;

    // Labs folder + validation
    match load_all_with_dirs(labs_dir) {
        Ok(labs) => {
            println!(
                "{} labs: {} ({} lab(s) valid)",
                tick(),
                labs_dir.display(),
                labs.len()
            );
            for (_lab, lab_dir) in &labs {
                let compose_file = lab_dir.join("docker-compose.yml");
                if compose_file.is_file()
                    && let Err(err) = compose::check_compose_file(&compose_file)
                {
                    failures += 1;
                    println!("{} {}", cross(), err.to_string().red());
                }
            }
        }
        Err(err) => {
            failures += 1;
            println!("{} labs: {}", cross(), err.to_string().red());
        }
    }

    // Remove run files of labs that are not running anymore.
    if let Ok(labs) = load_all(labs_dir) {
        for lab in &labs {
            let project = docker::project_name(&lab.id);
            let running = docker::project_containers(&project)
                .await
                .map(|containers| docker::derive_state(&containers) == docker::LabState::Running)
                .unwrap_or(false);
            let stale = run::run_dir(&lab.id)
                .map(|dir| dir.exists())
                .unwrap_or(false);
            if !running && stale {
                let _ = run::clear(&lab.id);
                println!("{} removed stale run files for '{}'", tick(), lab.name);
            }
        }
    }

    // Docker engine (Docker API)
    match docker::engine_version().await {
        Ok(version) => println!("{} docker engine: {version}", tick()),
        Err(err) => {
            failures += 1;
            println!("{} docker engine: {}", cross(), err.to_string().red());
            println!(
                "   hint: start Docker Desktop first (install it if needed), then re-run doctor"
            );
        }
    }

    // WSL2 (required by Docker Desktop's default backend)
    let wsl = launcher_core::system::wsl_status();
    if wsl.available {
        println!("{} WSL2: {}", tick(), wsl.detail);
    } else {
        println!(
            "{} WSL2: {}",
            "[--]".dimmed(),
            if wsl.detail.is_empty() {
                "not available (run `wsl --install` in an admin terminal)".to_string()
            } else {
                wsl.detail
            }
        );
        println!(
            "   hint: `wsl --install` (admin) enables WSL2; Docker Desktop needs it or Hyper-V"
        );
    }

    // .wslconfig memory limit (optional, keeps the WSL VM in check)
    match launcher_core::system::wslconfig_info() {
        Ok(config) => match &config.memory {
            Some(memory) => println!(
                "{} .wslconfig: memory={memory} ({})",
                tick(),
                config.path.display()
            ),
            None => println!(
                "{} .wslconfig: no memory limit set ({})",
                "[--]".dimmed(),
                config.path.display()
            ),
        },
        Err(err) => println!("{} .wslconfig: {}", cross(), err.to_string().red()),
    }

    // docker compose CLI
    match docker::compose_version() {
        Ok(version) => println!("{} docker compose: {version}", tick()),
        Err(err) => {
            failures += 1;
            println!("{} docker compose: {}", cross(), err.to_string().red());
        }
    }

    // Port 80 for the *.bountylab.local proxy.
    match std::net::TcpListener::bind(("127.0.0.1", 80)) {
        Ok(listener) => {
            drop(listener);
            println!("{} port 80 on 127.0.0.1: free (proxy can start)", tick());
        }
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
            // Non-root users cannot bind port 80 directly; Docker publishes
            // it for the proxy container anyway.
            println!(
                "{} port 80 on 127.0.0.1: needs admin to bind directly (Docker publishes it anyway)",
                "[--]".dimmed()
            );
        }
        Err(err) => {
            let proxy_up = proxy::proxy_running().await.unwrap_or(false);
            if proxy_up {
                println!(
                    "{} port 80 on 127.0.0.1: used by the BountyLab proxy",
                    tick()
                );
            } else {
                failures += 1;
                println!(
                    "{} port 80 on 127.0.0.1: {}",
                    cross(),
                    format!("{err} (needed by the hostname proxy)").red()
                );
            }
        }
    }

    // Hosts entries for *.bountylab.local (optional until hosts add runs).
    match hosts::read_hosts() {
        Ok(content) => {
            if hosts::block_present(&content) {
                println!("{} hosts entries: present", tick());
            } else {
                println!(
                    "{} hosts entries: not added yet (optional: `bountylab hosts add`)",
                    "[--]".dimmed()
                );
            }
        }
        Err(err) => println!("{} hosts file: {}", cross(), err.to_string().red()),
    }

    println!();
    if failures == 0 {
        println!("{}", "All checks passed.".green());
    } else {
        anyhow::bail!("{failures} check(s) failed");
    }
    Ok(())
}

fn tick() -> String {
    "[ok]".green().to_string()
}

/// Make sure Docker is up, starting Docker Desktop when it is not running.
async fn ensure_docker() -> anyhow::Result<()> {
    if docker::engine_version().await.is_ok() {
        return Ok(());
    }
    println!(
        "{} Docker is not running - starting Docker Desktop (this can take a minute)...",
        "[--]".dimmed()
    );
    let version = docker::ensure_engine(std::time::Duration::from_secs(150)).await?;
    println!("{} docker engine: {version}", tick());
    Ok(())
}

fn cross() -> String {
    "[!!]".red().to_string()
}

fn info(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    let (lab, _) = load_lab(labs_dir, id)?;

    println!("{}  ({})", lab.name.bold(), lab.id.dimmed());
    println!("{}  {}", "Company:".dimmed(), lab.company);
    println!(
        "  {}  {} · {} · v{} · {}",
        "Meta:".dimmed(),
        lab.difficulty.as_str(),
        lab.category,
        lab.version,
        source_badge(&lab)
    );
    println!("  {}  {}", "Summary:".dimmed(), lab.summary);

    println!("\n{}", "Scope (in)".bold());
    for url in &lab.scope.in_scope {
        println!("  {url}");
    }
    if !lab.scope.out.is_empty() {
        println!("{}", "Scope (out)".bold());
        for entry in &lab.scope.out {
            println!("  {entry}");
        }
    }

    println!("{}", "Hosts".bold());
    for host in &lab.hosts {
        println!("  {host}");
    }

    if !lab.accounts.is_empty() {
        println!("{}", "Test accounts".bold());
        for account in &lab.accounts {
            println!(
                "  {} / {} ({})",
                account.email, account.password, account.role
            );
        }
    }

    println!("{}", "Bugs".bold());
    let progress = load_progress();
    let found = progress
        .as_ref()
        .map(|p| p.lab(&lab.id).found)
        .unwrap_or_default();
    for bug in &lab.bugs {
        println!(
            "  {} {} {} ({}, {} pts){}",
            severity_marker(bug.severity),
            bug.id,
            bug.title,
            bug.cwe,
            bug.points,
            if found.contains_key(&bug.id) {
                format!(" {}", "✓ found".green())
            } else {
                String::new()
            }
        );
    }
    println!(
        "  {}",
        format!(
            "total: {} points ({} earned)",
            lab.total_points(),
            found.values().map(|b| b.points).sum::<u32>()
        )
        .dimmed()
    );

    if !lab.hints.is_empty() {
        println!(
            "{}",
            format!("Hints: {} (reveal with `bountylab hint`)", lab.hints.len()).dimmed()
        );
    }
    Ok(())
}

/// `official` (green) or `community (@author)` (yellow) for display.
fn source_badge(lab: &Lab) -> String {
    match lab.source {
        launcher_core::LabSource::Official => "official".green().to_string(),
        launcher_core::LabSource::Community => lab.source_label().yellow().to_string(),
    }
}

fn severity_marker(severity: launcher_core::Severity) -> String {
    match severity {
        launcher_core::Severity::Low => "low".green().to_string(),
        launcher_core::Severity::Medium => "medium".yellow().to_string(),
        launcher_core::Severity::High => "high".truecolor(245, 165, 36).to_string(),
        launcher_core::Severity::Critical => "critical".red().to_string(),
    }
}

async fn start(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    let (lab, lab_dir) = load_lab(labs_dir, id)?;
    let compose_file = compose_path(&lab_dir)?;
    // Refuse unsafe bindings BEFORE touching Docker.
    compose::check_compose_file(&compose_file)?;

    // Community labs get a clear trust warning before anything runs.
    if let Some(warning) = lab.trust_warning() {
        println!();
        println!("{}", warning.yellow().bold());
        println!();
    }

    ensure_docker().await?;
    let project = docker::project_name(&lab.id);

    println!(
        "{} starting '{}' (first run may pull images — this can take a few minutes)...",
        tick(),
        lab.name.bold()
    );
    // Save the rendered config (what Docker actually reads) and run that.
    let rendered = run::prepare_compose(&lab, &lab_dir)?;
    docker::compose_up_rendered(&rendered, &lab_dir, &project, true, false)?;
    report_running(&lab, &project).await
}

/// `bountylab dev <lab>`: start the lab and open its URL in the browser.
async fn dev(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    start(labs_dir, id).await?;
    let project = docker::project_name(id);
    let containers = docker::project_containers(&project).await?;
    let url = containers
        .iter()
        .flat_map(|container| container.ports.iter())
        .find_map(|port| {
            port.split_once("->")
                .map(|(host, _)| format!("http://{host}"))
        });
    match url {
        Some(url) => {
            println!("opening {url}");
            open_browser(&url)?;
        }
        None => println!("no published port to open"),
    }
    Ok(())
}

/// Open a URL in the default browser without a console window.
fn open_browser(url: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("cmd");
        cmd.args(["/c", "start", "", url]);
        launcher_core::process::hidden(&mut cmd).spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }
    Ok(())
}

async fn stop(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    let (lab, _lab_dir) = load_lab(labs_dir, id)?;
    ensure_docker().await?;
    let project = docker::project_name(&lab.id);

    let containers = docker::project_containers(&project).await?;
    if containers.is_empty() {
        println!("{} '{}' is not started", tick(), lab.name);
        return Ok(());
    }
    let stopped = docker::stop_project(&project).await?;
    // The rendered config is only valid while the lab runs.
    run::clear(&lab.id)?;
    println!(
        "{} stopped {stopped} container(s) of '{}'",
        tick(),
        lab.name
    );
    Ok(())
}

async fn reset(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    let (lab, lab_dir) = load_lab(labs_dir, id)?;
    let compose_file = compose_path(&lab_dir)?;
    compose::check_compose_file(&compose_file)?;

    ensure_docker().await?;
    let project = docker::project_name(&lab.id);

    println!(
        "{} wiping data and restarting '{}'...",
        tick(),
        lab.name.bold()
    );
    docker::compose_down(&compose_file, &project, true)?;
    // Drop the old rendered config, then re-render and start.
    run::clear(&lab.id)?;
    let rendered = run::prepare_compose(&lab, &lab_dir)?;
    // Force-recreate so compose-file changes are picked up by a reset.
    docker::compose_up_rendered(&rendered, &lab_dir, &project, true, true)?;
    report_running(&lab, &project).await
}

async fn logs(labs_dir: &Path, id: &str, tail: usize) -> anyhow::Result<()> {
    let (lab, _lab_dir) = load_lab(labs_dir, id)?;
    ensure_docker().await?;
    let project = docker::project_name(&lab.id);

    let text = docker::project_logs(&project, tail).await?;
    if text.is_empty() {
        println!("{} '{}' has no containers running", tick(), lab.name);
    } else {
        print!("{text}");
    }
    Ok(())
}

// ----------------------------------------------------------------- hosts

async fn hosts_cmd(labs_dir: &Path, action: HostsAction) -> anyhow::Result<()> {
    match action {
        HostsAction::Add { yes } => hosts_add(labs_dir, yes).await,
        HostsAction::Remove { yes } => hosts_remove(labs_dir, yes).await,
        HostsAction::Status => hosts_status(labs_dir).await,
    }
}

/// Show a plan and ask for confirmation (`--yes` skips the prompt).
fn confirm(plan: &str, yes: bool) -> anyhow::Result<bool> {
    if yes {
        return Ok(true);
    }
    use std::io::Write as _;
    print!("{plan}");
    print!("Continue? [y/N] ");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

async fn hosts_add(labs_dir: &Path, yes: bool) -> anyhow::Result<()> {
    let (routes, warnings) = proxy::routes(labs_dir)?;
    for warning in &warnings {
        println!("{} {}", cross(), warning.yellow());
    }
    if routes.is_empty() {
        anyhow::bail!("no routable hostnames found (check lab.yml 'hosts' entries)");
    }

    let hostnames: Vec<String> = routes.iter().map(|r| r.host.clone()).collect();
    let block = hosts::render_block(&hostnames);
    let path = hosts::hosts_path();
    let current = hosts::read_hosts()?;
    let updated = hosts::apply_block(&current, &block);

    // Check Docker before changing anything: the proxy needs it.
    ensure_docker().await?;
    let proxy_compose = proxy::proxy_compose(labs_dir);
    if !proxy_compose.is_file() {
        anyhow::bail!("missing proxy compose file: {}", proxy_compose.display());
    }

    if updated == current {
        println!(
            "{} hosts file already contains these entries ({})",
            tick(),
            path.display()
        );
    } else {
        println!("{} will edit {}\n", "plan".bold(), path.display());
        println!("{}", "entries to add/replace:".dimmed());
        for line in block.lines() {
            println!("  + {line}");
        }
        println!();
        if !confirm("", yes)? {
            println!("{} aborted (nothing changed)", cross());
            return Ok(());
        }
        hosts::write_managed(&hostnames)?;
        println!("{} hosts entries written", tick());
    }

    // (Re)generate the Caddyfile and (re)start the proxy.
    let caddyfile = proxy::write_caddyfile(labs_dir, &routes)?;
    println!("{} proxy config: {}", tick(), caddyfile.display());

    // The proxy goes through the same render + policy as every lab.
    let proxy_dir = proxy::proxy_dir(labs_dir);
    let rendered = run::prepare_compose_path(
        &proxy_compose,
        proxy::PROXY_DIR,
        &proxy_dir,
        &run::run_root()?,
    )?;
    docker::compose_up_rendered(&rendered, &proxy_dir, proxy::PROXY_PROJECT, false, false)?;

    println!();
    println!("{} hostnames are live:", tick());
    for route in &routes {
        println!(
            "  {}  → 127.0.0.1:{} ({})",
            format!("http://{}", route.host).underline(),
            route.port,
            route.service
        );
    }
    println!();
    burp_help();
    Ok(())
}

async fn hosts_remove(labs_dir: &Path, yes: bool) -> anyhow::Result<()> {
    let path = hosts::hosts_path();
    let current = hosts::read_hosts()?;
    let updated = hosts::remove_block(&current);
    if updated == current {
        println!("{} no BountyLab entries in {}", tick(), path.display());
    } else {
        println!("{} will edit {}\n", "plan".bold(), path.display());
        println!("{}", "block to remove:".dimmed());
        let start = current.find(hosts::BEGIN);
        let end = current.find(hosts::END);
        if let (Some(start), Some(end)) = (start, end) {
            for line in current[start..end + hosts::END.len()].lines() {
                println!("  - {line}");
            }
        }
        println!();
        if !confirm("", yes)? {
            println!("{} aborted (nothing changed)", cross());
            return Ok(());
        }
        hosts::write_managed(&[])?;
        println!("{} hosts entries removed (reversible)", tick());
    }

    // Stop the proxy project (there is nothing else to route to).
    match docker::engine_version().await {
        Ok(_) => {
            let proxy_compose = proxy::proxy_compose(labs_dir);
            if proxy_compose.is_file() {
                docker::compose_down(&proxy_compose, proxy::PROXY_PROJECT, false)?;
                let _ = run::clear(proxy::PROXY_DIR);
                println!("{} proxy stopped", tick());
            }
        }
        Err(err) => println!("{} proxy not stopped: {}", cross(), err),
    }
    Ok(())
}

async fn hosts_status(labs_dir: &Path) -> anyhow::Result<()> {
    let path = hosts::hosts_path();
    let current = hosts::read_hosts()?;
    if hosts::block_present(&current) {
        println!("{} hosts entries: present in {}", tick(), path.display());
        let start = current.find(hosts::BEGIN).unwrap_or(0);
        let end = current.find(hosts::END).unwrap_or(current.len());
        for line in current[start..end.min(current.len())].lines() {
            println!("  {line}");
        }
    } else {
        println!(
            "{} hosts entries: not present in {} (run `bountylab hosts add`)",
            cross(),
            path.display()
        );
    }

    let (routes, warnings) = proxy::routes(labs_dir)?;
    for warning in &warnings {
        println!("{} {}", cross(), warning.yellow());
    }
    println!();
    println!("{}", "routes".bold());
    if routes.is_empty() {
        println!("  (none)");
    }
    for route in &routes {
        println!(
            "  http://{}  → 127.0.0.1:{} ({})",
            route.host, route.port, route.service
        );
    }

    match docker::engine_version().await {
        Ok(version) => {
            let running = proxy::proxy_running().await.unwrap_or(false);
            println!();
            println!("{} docker engine {version}", tick());
            println!(
                "{} proxy: {}",
                if running { tick() } else { cross() },
                if running {
                    "running (bountylab-proxy)".to_string()
                } else {
                    "not running (run `bountylab hosts add`)".to_string()
                }
            );
        }
        Err(err) => println!("\n{} docker: {}", cross(), err),
    }

    println!();
    burp_help();
    Ok(())
}

/// How to point Burp Suite at this lab.
fn burp_help() {
    println!("{}", "Burp Suite setup".bold());
    println!(
        "  proxy listener:  {}  (Proxy → Settings → Proxy listeners)",
        "127.0.0.1:8080".underline()
    );
    println!(
        "  target scope:    {}  (Target → Scope)",
        ".*\\.bountylab\\.local".underline()
    );
    println!("  also scope:      http://127.0.0.1:180xx lab ports");
    println!("  then browse the lab URL with Burp as your browser proxy.");
}

/// Print container status, local URLs, and the lab scope after up/reset.
async fn report_running(lab: &Lab, project: &str) -> anyhow::Result<()> {
    let containers = docker::project_containers(project).await?;
    let state = docker::derive_state(&containers);

    println!();
    println!(
        "{} '{}' is {}",
        if state == LabState::Running {
            tick()
        } else {
            cross()
        },
        lab.name,
        state.to_string().bold()
    );
    for container in &containers {
        println!(
            "  {} {} — {}",
            container.name,
            container.state,
            container.status.dimmed()
        );
        for port in &container.ports {
            // `127.0.0.1:18080->5678` → `http://127.0.0.1:18080`
            if let Some((host, _)) = port.split_once("->") {
                println!("    {}", format!("http://{host}").underline());
            }
        }
    }

    println!("\n{}", "Scope".bold());
    for url in &lab.scope.in_scope {
        println!("  {url}");
    }
    if lab.hosts.iter().any(|h| h.ends_with(".bountylab.local")) {
        println!(
            "{}",
            "  note: hostname URLs resolve after `bountylab hosts add`".dimmed()
        );
    }

    if state != LabState::Running {
        anyhow::bail!("lab did not reach the running state (got: {state})");
    }
    println!(
        "\n{}",
        "Stop with `bountylab stop`, wipe with `bountylab reset`.".dimmed()
    );
    println!(
        "{}",
        "Next: `bountylab submit <lab> <flag>` for found flags, `bountylab hint <lab>` for nudges, `bountylab solution <lab>` for the writeup.".dimmed()
    );
    Ok(())
}

// ------------------------------------------------- hints / flags / writeup

fn progress_path() -> anyhow::Result<PathBuf> {
    Ok(progress::Progress::default_path()?)
}

fn hint(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    let (lab, _lab_dir) = load_lab(labs_dir, id)?;
    let path = progress_path()?;
    // Locked read-modify-write: the GUI may be writing the same file.
    let revealed = progress::Progress::update_with(&path, |store| store.reveal_hint(&lab))?;

    match revealed {
        Some((index, total)) => {
            let hint = &lab.hints[index];
            println!(
                "{} hint {} of {} for '{}' (bug: {})",
                tick(),
                index + 1,
                total,
                lab.name,
                hint.bug
            );
            println!("  {}", hint.text);
            if index + 1 < total {
                println!(
                    "{}",
                    "  run `bountylab hint` again for the next one".dimmed()
                );
            }
        }
        None => println!(
            "{} no more hints for '{}' ({} of {} revealed)",
            tick(),
            lab.name,
            lab.hints.len(),
            lab.hints.len()
        ),
    }
    Ok(())
}

fn submit(labs_dir: &Path, id: &str, flag: &str) -> anyhow::Result<()> {
    let (lab, _lab_dir) = load_lab(labs_dir, id)?;
    let path = progress_path()?;

    let Some(bug) = progress::match_flag(&lab, flag) else {
        anyhow::bail!(
            "wrong flag for '{}' (no bug matches it) — check for typos, flags are case-sensitive",
            lab.name
        );
    };
    // Locked read-modify-write: the GUI may be writing the same file.
    let (newly_found, lab_progress, complete) = progress::Progress::update_with(&path, |store| {
        let newly_found = store.mark_found(&lab.id, &bug.id, bug.points);
        let lab_progress = store.lab(&lab.id);
        (newly_found, lab_progress, store.lab_complete(&lab))
    })?;
    if !newly_found {
        println!("{} bug '{}' was already found", tick(), bug.id);
        return Ok(());
    }

    println!(
        "{} correct flag! {} '{}' (+{} points)",
        tick(),
        severity_marker(bug.severity),
        bug.id,
        bug.points
    );
    println!(
        "  '{}': {}/{} bugs found, {} points",
        lab.name,
        lab_progress.found.len(),
        lab.bugs.len(),
        lab_progress.points()
    );
    if complete {
        println!(
            "{} lab complete! run `bountylab solution {}` for the writeup",
            tick(),
            lab.id
        );
    }
    Ok(())
}

fn solution(labs_dir: &Path, id: &str, give_up: bool, yes: bool) -> anyhow::Result<()> {
    let (lab, lab_dir) = load_lab(labs_dir, id)?;
    let path = progress_path()?;
    let store = progress::Progress::load_from(&path)?;

    let file = lab_dir.join("solution.md");
    if !file.is_file() {
        anyhow::bail!("no solution.md for lab '{}'", lab.id);
    }

    if !store.lab_complete(&lab) {
        if !give_up {
            let p = store.lab(&lab.id);
            anyhow::bail!(
                "'{}' is not finished ({}/{} bugs found) — pass --give-up to reveal the solution anyway",
                lab.name,
                p.found.len(),
                lab.bugs.len()
            );
        }
        let plan = format!(
            "This spoils '{}' before you finish it ({}/{} bugs found).\n",
            lab.name,
            store.lab(&lab.id).found.len(),
            lab.bugs.len()
        );
        if !confirm(&plan, yes)? {
            println!("{} aborted (solution stays locked)", cross());
            return Ok(());
        }
    }

    // Locked write: record the unlock.
    progress::Progress::update_with(&path, |store| store.unlock_solution(&lab.id))?;
    let text = std::fs::read_to_string(&file)?;
    println!("{text}");
    Ok(())
}

// ---------------------------------------------------------------- update

async fn update(labs_dir: &Path, index_url: Option<&str>, force: bool) -> anyhow::Result<()> {
    let url = index_url.unwrap_or(update::DEFAULT_INDEX_URL);
    println!("{} checking {}", tick(), url.dimmed());
    let report = update::fetch_update(url, labs_dir, force).await?;
    if report.updated.is_empty() {
        println!(
            "{} everything is up to date ({} lab(s))",
            tick(),
            report.unchanged.len()
        );
    } else {
        for id in &report.updated {
            println!("{} updated {}", tick(), id.bold());
        }
        if !report.unchanged.is_empty() {
            println!("{} unchanged: {}", tick(), report.unchanged.join(", "));
        }
    }
    Ok(())
}
