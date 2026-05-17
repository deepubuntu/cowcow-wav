use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::CowcowError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub project: ProjectSection,
    pub storage: StorageSection,
    pub sync: SyncSection,
    pub policy: PolicySection,
    pub privacy: PrivacySection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSection {
    pub name: String,
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageSection {
    pub chunk_size_mb: u64,
    pub hash: String,
    pub compression: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncSection {
    pub default_destination: String,
    pub upload_classes: Vec<String>,
    pub hold_classes: Vec<String>,
    pub max_parallel_uploads: u32,
    pub retry: RetrySection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrySection {
    pub max_attempts: u32,
    pub backoff_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicySection {
    pub never_upload: Vec<String>,
    pub upload_immediately: Vec<String>,
    pub upload_when_online: Vec<String>,
    pub archive_locally: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySection {
    pub default_status: String,
    pub require_consent_for_audio: bool,
    pub require_consent_for_faces: bool,
}

impl ProjectConfig {
    pub fn default_for(name: &str) -> Self {
        Self {
            project: ProjectSection {
                name: name.to_string(),
                version: 1,
            },
            storage: StorageSection {
                chunk_size_mb: 64,
                hash: "blake3".to_string(),
                compression: "none".to_string(),
            },
            sync: SyncSection {
                default_destination: "./remote".to_string(),
                upload_classes: vec![
                    "urgent".to_string(),
                    "high".to_string(),
                    "normal".to_string(),
                ],
                hold_classes: vec!["hold".to_string()],
                max_parallel_uploads: 4,
                retry: RetrySection {
                    max_attempts: 10,
                    backoff_ms: 500,
                },
            },
            policy: PolicySection {
                never_upload: vec![
                    "privacy_status == \"unsafe\"".to_string(),
                    "consent_status == \"missing\"".to_string(),
                ],
                upload_immediately: vec!["sync_class == \"urgent\"".to_string()],
                upload_when_online: vec![
                    "sync_class == \"high\"".to_string(),
                    "sync_class == \"normal\"".to_string(),
                ],
                archive_locally: vec!["sync_class == \"low\"".to_string()],
            },
            privacy: PrivacySection {
                default_status: "unknown".to_string(),
                require_consent_for_audio: true,
                require_consent_for_faces: true,
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Project {
    pub root: PathBuf,
    pub config: ProjectConfig,
}

impl Project {
    pub fn init<P: AsRef<Path>>(root: P, name: &str) -> Result<Self> {
        let root = root.as_ref();
        fs::create_dir_all(root)?;
        let project = Self {
            root: root.to_path_buf(),
            config: ProjectConfig::default_for(name),
        };
        for dir in [
            ".cowcow/chunks",
            ".cowcow/manifests",
            ".cowcow/queue",
            "data",
            "metadata",
            "qc",
            "reports",
            "exports",
        ] {
            fs::create_dir_all(root.join(dir))?;
        }
        fs::write(root.join(".cowcow/journal.jsonl"), "")?;
        fs::write(root.join(".cowcow/state.sqlite"), "")?;
        fs::write(
            root.join("cowcow.yml"),
            toml::to_string_pretty(&project.config)?,
        )?;
        Ok(project)
    }

    pub fn open<P: AsRef<Path>>(root: P) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        let config_path = root.join("cowcow.yml");
        if !config_path.exists() {
            return Err(CowcowError::ProjectNotInitialized(root.display().to_string()).into());
        }
        let config = toml::from_str(&fs::read_to_string(config_path)?)?;
        Ok(Self { root, config })
    }

    pub fn cowcow_dir(&self) -> PathBuf {
        self.root.join(".cowcow")
    }

    pub fn chunks_dir(&self) -> PathBuf {
        self.cowcow_dir().join("chunks")
    }

    pub fn manifests_dir(&self) -> PathBuf {
        self.cowcow_dir().join("manifests")
    }

    pub fn queue_dir(&self) -> PathBuf {
        self.cowcow_dir().join("queue")
    }

    pub fn reports_dir(&self) -> PathBuf {
        self.root.join("reports")
    }
}
