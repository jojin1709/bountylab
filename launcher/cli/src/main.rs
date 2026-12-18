use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use colored::Colorize;
use launcher_core::{find_labs_dir, load_all};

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
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::List => list(cli.dir),
    }
}

fn list(dir: Option<PathBuf>) -> anyhow::Result<()> {
    let labs_dir = match dir {
        Some(d) => d,
        None => find_labs_dir(&std::env::current_dir()?)?,
    };
    let labs = load_all(&labs_dir)?;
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
