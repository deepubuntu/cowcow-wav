use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod commands;

#[derive(Debug, Parser)]
#[command(author, version, about = "Priority data plane for physical AI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Create a local-first CowCow project
    Init { project_name: String },
    /// Register files as samples without moving originals
    Ingest {
        path: PathBuf,
        #[arg(long)]
        project: PathBuf,
    },
    /// Split registered files into content-addressed chunks
    Chunk {
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value = "64mb")]
        chunk_size: String,
    },
    /// Check project layout and data health
    Doctor {
        #[arg(long)]
        project: PathBuf,
    },
    /// Run cheap local quality checks
    Qc {
        #[arg(long)]
        project: PathBuf,
    },
    /// Score samples for priority-aware sync
    Score {
        #[arg(long)]
        project: PathBuf,
    },
    /// Sync selected priority classes to a filesystem destination
    Sync {
        destination: PathBuf,
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = false)]
        resume: bool,
        #[arg(long, default_value = "urgent,high,normal")]
        priority: String,
        #[arg(long, hide = true)]
        fail_after_chunks: Option<usize>,
    },
    /// Verify local chunk and manifest integrity
    Verify {
        #[arg(long)]
        project: PathBuf,
    },
    /// Generate dataset, sync, and integrity reports
    Report {
        #[arg(long)]
        project: PathBuf,
    },
    /// Run local failure simulations
    Simulate {
        #[command(subcommand)]
        command: SimulateCommands,
    },
}

#[derive(Debug, Subcommand)]
enum SimulateCommands {
    /// Start a sync, interrupt it, then resume it
    NetworkFailure {
        destination: PathBuf,
        #[arg(long)]
        project: PathBuf,
        #[arg(long, default_value_t = 2)]
        after_chunks: usize,
        #[arg(long, default_value = "urgent,high,normal")]
        priority: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { project_name } => commands::init::run(&project_name)?,
        Commands::Ingest { path, project } => commands::ingest::run(&project, &path)?,
        Commands::Chunk {
            project,
            chunk_size,
        } => commands::chunk::run(&project, &chunk_size)?,
        Commands::Doctor { project } => commands::doctor::run(&project)?,
        Commands::Qc { project } => commands::qc::run(&project)?,
        Commands::Score { project } => commands::score::run(&project)?,
        Commands::Sync {
            destination,
            project,
            resume,
            priority,
            fail_after_chunks,
        } => {
            commands::sync::run(&project, &destination, resume, &priority, fail_after_chunks)
                .await?
        }
        Commands::Verify { project } => commands::verify::run(&project)?,
        Commands::Report { project } => commands::report::run(&project)?,
        Commands::Simulate { command } => match command {
            SimulateCommands::NetworkFailure {
                destination,
                project,
                after_chunks,
                priority,
            } => {
                commands::simulate::network_failure(&project, &destination, after_chunks, &priority)
                    .await?
            }
        },
    }
    Ok(())
}
