//! Game modes

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    Classic,
    Timed,
    Challenge,
}

impl GameMode {
    pub fn parse(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "timed" => GameMode::Timed,
            "challenge" => GameMode::Challenge,
            _ => GameMode::Classic,
        }
    }

    pub fn turn_time_limit(&self) -> Option<u64> {
        match self {
            GameMode::Timed => Some(60),
            _ => None,
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            GameMode::Classic => "Classic mode - no time limit",
            GameMode::Timed => "Timed mode - 60 seconds per turn",
            GameMode::Challenge => "Challenge mode - special constraints",
        }
    }
}
