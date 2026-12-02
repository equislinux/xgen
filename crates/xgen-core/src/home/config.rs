//! Home generation configuration.

use std::path::PathBuf;

use crate::id::GenerationId;
use crate::util;

#[derive(Clone, Debug)]
pub struct HomeConfig {
    pub state: PathBuf,
    pub home: PathBuf,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub keep: usize,
    pub timestamp: Option<String>,
    pub skip: bool,
}

impl HomeConfig {
    pub fn defaults(home: PathBuf, state: PathBuf) -> Self {
        Self {
            state,
            home,
            include: vec![
                ".bashrc".to_string(),
                ".bash_profile".to_string(),
                ".profile".to_string(),
                ".zshrc".to_string(),
                ".zshenv".to_string(),
                ".gitconfig".to_string(),
                ".config".to_string(),
            ],
            exclude: vec![
                "Cache".to_string(),
                "CachedData".to_string(),
                "GPUCache".to_string(),
                "logs".to_string(),
            ],
            keep: 10,
            timestamp: None,
            skip: false,
        }
    }

    pub fn backup_stamp(&self) -> String {
        self.timestamp
            .clone()
            .unwrap_or_else(util::now_backup_stamp)
    }

    pub fn generation_dir(&self, id: &GenerationId) -> PathBuf {
        self.state.join(id.as_str())
    }
}
