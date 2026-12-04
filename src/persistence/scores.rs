//! High scores persistence

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreEntry {
    pub score: i32,
    pub chain_length: usize,
    pub mode: String,
    pub date: String,
    pub words: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scores {
    pub entries: Vec<ScoreEntry>,
    pub max_entries: usize,
}

impl Default for Scores {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            max_entries: 100,
        }
    }
}

impl Scores {
    pub fn load() -> Result<Self> {
        let path = Self::scores_path()?;
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::scores_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    pub fn add(&mut self, entry: ScoreEntry) {
        self.entries.push(entry);
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));
        if self.entries.len() > self.max_entries {
            self.entries.truncate(self.max_entries);
        }
    }

    pub fn top(&self, n: usize) -> Vec<&ScoreEntry> {
        self.entries.iter().take(n).collect()
    }

    pub fn best_score(&self) -> Option<i32> {
        self.entries.first().map(|e| e.score)
    }

    fn scores_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("com", "word-chain", "word-chain")
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        Ok(proj_dirs.data_dir().join("scores.json"))
    }
}
