//! Configuration management

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::game::scoring::ScoringConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub game: GameConfig,
    pub display: DisplayConfig,
    pub scoring: ScoringConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub mode: String,
    pub word_list: String,
    pub hints_per_game: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    pub color_mode: String,
    pub colorblind: bool,
    pub high_contrast: bool,
    pub animations: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            game: GameConfig {
                mode: "classic".to_string(),
                word_list: "default".to_string(),
                hints_per_game: 3,
            },
            display: DisplayConfig {
                color_mode: "truecolor".to_string(),
                colorblind: false,
                high_contrast: false,
                animations: true,
            },
            scoring: ScoringConfig::default(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            Ok(toml::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    fn config_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("com", "word-chain", "word-chain")
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        Ok(proj_dirs.config_dir().join("config.toml"))
    }
}
