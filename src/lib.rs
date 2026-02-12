use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;
use tokio::fs;
use notify::{Watcher, RecursiveMode, Event};
use std::sync::mpsc;
use std::time::Duration;

pub type Result<T> = std::result::Result<T, ConfigSyncError>;

#[derive(Error, Debug)]
pub enum ConfigSyncError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("TOML parsing error: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("Watch error: {0}")]
    Watch(#[from] notify::Error),
    #[error("Configuration validation failed: {0}")]
    Validation(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    pub source_path: PathBuf,
    pub target_paths: Vec<PathBuf>,
    pub watch_interval: u64,
    pub conflict_resolution: ConflictResolution,
    pub encryption_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    SourceWins,
    TargetWins,
    Manual,
}

impl SyncConfig {
    pub fn new(source_path: PathBuf) -> Self {
        Self {
            source_path,
            target_paths: Vec::new(),
            watch_interval: 1000,
            conflict_resolution: ConflictResolution::SourceWins,
            encryption_enabled: false,
        }
    }

    pub async fn load(path: &PathBuf) -> Result<Self> {
        let content = fs::read_to_string(path).await?;
        let config: SyncConfig = toml::from_str(&content)?;
        Ok(config)
    }

    pub async fn save(&self, path: &str) -> Result<()> {
        let content = toml::to_string_pretty(self).map_err(|e| {
            ConfigSyncError::Validation(format!("Failed to serialize config: {}", e))
        })?;
        fs::write(path, content).await?;
        Ok(())
    }
}

pub struct ConfigSync {
    config: SyncConfig,
}

impl ConfigSync {
    pub fn new(config: SyncConfig) -> Self {
        Self { config }
    }

    pub async fn start(&mut self) -> Result<()> {
        log::info!("Starting configuration sync for: {:?}", self.config.source_path);
        
        let (tx, rx) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(tx)?;
        
        watcher.watch(&self.config.source_path, RecursiveMode::Recursive)?;
        
        loop {
            match rx.recv_timeout(Duration::from_millis(self.config.watch_interval)) {
                Ok(Ok(event)) => {
                    self.handle_file_event(event).await?;
                }
                Ok(Err(e)) => log::error!("Watch error: {:?}", e),
                Err(_) => continue, // Timeout, continue watching
            }
        }
    }

    async fn handle_file_event(&self, event: Event) -> Result<()> {
        log::info!("File event detected: {:?}", event);
        
        for target_path in &self.config.target_paths {
            self.sync_to_target(target_path).await?;
        }
        
        Ok(())
    }

    async fn sync_to_target(&self, target_path: &PathBuf) -> Result<()> {
        if !self.config.source_path.exists() {
            return Err(ConfigSyncError::Validation("Source path does not exist".to_string()));
        }

        let source_content = fs::read(&self.config.source_path).await?;
        
        if target_path.exists() {
            let target_content = fs::read(target_path).await?;
            if source_content != target_content {
                self.resolve_conflict(&source_content, &target_content, target_path).await?;
            }
        } else {
            fs::write(target_path, &source_content).await?;
            log::info!("Synced to new target: {:?}", target_path);
        }
        
        Ok(())
    }

    async fn resolve_conflict(&self, source: &[u8], _target: &[u8], target_path: &PathBuf) -> Result<()> {
        match self.config.conflict_resolution {
            ConflictResolution::SourceWins => {
                fs::write(target_path, source).await?;
                log::info!("Conflict resolved: source wins for {:?}", target_path);
            }
            ConflictResolution::TargetWins => {
                log::info!("Conflict resolved: target wins for {:?}", target_path);
            }
            ConflictResolution::Manual => {
                log::warn!("Manual conflict resolution required for {:?}", target_path);
            }
        }
        Ok(())
    }
}