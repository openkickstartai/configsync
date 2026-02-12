use clap::{Parser, Subcommand};
use configsync::{ConfigSync, SyncConfig, Result};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "configsync")]
#[command(about = "High-performance configuration synchronization tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new sync configuration
    Init {
        #[arg(short, long)]
        path: PathBuf,
    },
    /// Start syncing configurations
    Sync {
        #[arg(short, long)]
        config: PathBuf,
    },
    /// Validate configuration files
    Validate {
        #[arg(short, long)]
        path: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { path } => {
            let config = SyncConfig::new(path);
            config.save("configsync.toml").await?;
            println!("Initialized configsync in current directory");
        }
        Commands::Sync { config } => {
            let sync_config = SyncConfig::load(&config).await?;
            let mut sync = ConfigSync::new(sync_config);
            sync.start().await?;
        }
        Commands::Validate { path } => {
            let sync_config = SyncConfig::load(&path).await?;
            println!("Configuration is valid: {}", sync_config.source_path.display());
        }
    }

    Ok(())
}