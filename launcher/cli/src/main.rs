use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use colored::Colorize;
use launcher_core::docker::{self, LabState};
use launcher_core::{
    Lab, LabError, compose, find_lab, find_labs_dir, load_all, load_all_with_dirs,
};

#[derive(Parser)]
#[command(
    name = "bountylab",
    version,
    about = "Run fake bug bounty labs locally in Docker"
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
        Command::List => list(&labs_dir)?,
        Command::Doctor => doctor(&labs_dir).await?,
        Command::Info { lab } => info(&labs_dir, &lab)?,
        Command::Start { lab } => start(&labs_dir, &lab).await?,
        Command::Stop { lab } => stop(&labs_dir, &lab).await?,
        Command::Reset { lab } => reset(&labs_dir, &lab).await?,
        Command::Logs { lab, tail } => logs(&labs_dir, &lab, tail).await?,
    }
    Ok(())
}

fn resolve_dir(dir: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    Ok(match dir {
        Some(dir) => dir,
        None => find_labs_dir(&std::env::current_dir()?)?,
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

fn list(labs_dir: &Path) -> anyhow::Result<()> {
    let labs = load_all(labs_dir)?;
    if labs.is_empty() {
        println!("No labs found in {}", labs_dir.display());
        return Ok(());
    }

    let header = ["ID", "NAME", "CATEGORY", "DIFFICULTY", "BUGS", "POINTS"];
    let rows: Vec<[String; 6]> = labs
        .iter()
        .map(|l| {
            [
                l.id.clone(),
                l.name.clone(),
                l.category.clone(),
                l.difficulty.as_str().to_string(),
                l.bugs.len().to_string(),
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
        "\n{} lab(s), {} total points",
        labs.len(),
        labs.iter().map(|l| l.total_points()).sum::<u32>()
    );
    Ok(())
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

    // Docker engine (Docker API)
    match docker::engine_version().await {
        Ok(version) => println!("{} docker engine: {version}", tick()),
        Err(err) => {
            failures += 1;
            println!("{} docker engine: {}", cross(), err.to_string().red());
            println!("   hint: install and start Docker Desktop, then re-run doctor");
        }
    }

    // docker compose CLI
    match docker::compose_version() {
        Ok(version) => println!("{} docker compose: {version}", tick()),
        Err(err) => {
            failures += 1;
            println!("{} docker compose: {}", cross(), err.to_string().red());
        }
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

fn cross() -> String {
    "[!!]".red().to_string()
}

fn info(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    let (lab, _) = load_lab(labs_dir, id)?;

    println!("{}  ({})", lab.name.bold(), lab.id.dimmed());
    println!("{}  {}", "Company:".dimmed(), lab.company);
    println!(
        "  {}  {} · {} · v{}",
        "Meta:".dimmed(),
        lab.difficulty.as_str(),
        lab.category,
        lab.version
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
    for bug in &lab.bugs {
        println!(
            "  {} {} {} ({}, {} pts)",
            severity_marker(bug.severity),
            bug.id,
            bug.title,
            bug.cwe,
            bug.points
        );
    }
    println!(
        "  {}",
        format!("total: {} points", lab.total_points()).dimmed()
    );

    if !lab.hints.is_empty() {
        println!(
            "{}",
            format!("Hints: {} (reveal with `bountylab hint`)", lab.hints.len()).dimmed()
        );
    }
    Ok(())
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

    docker::engine_version().await?;
    let project = docker::project_name(&lab.id);

    println!(
        "{} starting '{}' (first run may pull images — this can take a few minutes)...",
        tick(),
        lab.name.bold()
    );
    docker::compose_up(&compose_file, &project, true)?;
    report_running(&lab, &project).await
}

async fn stop(labs_dir: &Path, id: &str) -> anyhow::Result<()> {
    let (lab, _lab_dir) = load_lab(labs_dir, id)?;
    docker::engine_version().await?;
    let project = docker::project_name(&lab.id);

    let containers = docker::project_containers(&project).await?;
    if containers.is_empty() {
        println!("{} '{}' is not started", tick(), lab.name);
        return Ok(());
    }
    let stopped = docker::stop_project(&project).await?;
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

    docker::engine_version().await?;
    let project = docker::project_name(&lab.id);

    println!(
        "{} wiping data and restarting '{}'...",
        tick(),
        lab.name.bold()
    );
    docker::compose_down(&compose_file, &project, true)?;
    docker::compose_up(&compose_file, &project, true)?;
    report_running(&lab, &project).await
}

async fn logs(labs_dir: &Path, id: &str, tail: usize) -> anyhow::Result<()> {
    let (lab, _lab_dir) = load_lab(labs_dir, id)?;
    docker::engine_version().await?;
    let project = docker::project_name(&lab.id);

    let text = docker::project_logs(&project, tail).await?;
    if text.is_empty() {
        println!("{} '{}' has no containers running", tick(), lab.name);
    } else {
        print!("{text}");
    }
    Ok(())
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
            "  note: hostname URLs resolve after `bountylab hosts add` (Phase 4)".dimmed()
        );
    }

    if state != LabState::Running {
        anyhow::bail!("lab did not reach the running state (got: {state})");
    }
    println!(
        "\n{}",
        "Stop with `bountylab stop`, wipe with `bountylab reset`.".dimmed()
    );
    Ok(())
}
