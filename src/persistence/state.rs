//! Game state persistence for auto-save/resume

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::game::GameState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub game_state: GameState,
    pub version: u32,
}

impl State {
    pub fn save(&self) -> Result<()> {
        let path = Self::state_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    pub fn load() -> Result<Option<Self>> {
        let path = Self::state_path()?;
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            let state: State = serde_json::from_str(&content)?;
            if state.version == 1 {
                Ok(Some(state))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    pub fn clear() -> Result<()> {
        let path = Self::state_path()?;
        if path.exists() {
            fs::remove_file(&path)?;
        }
        Ok(())
    }

    fn state_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("com", "word-chain", "word-chain")
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        Ok(proj_dirs.data_dir().join("state.json"))
    }
}
