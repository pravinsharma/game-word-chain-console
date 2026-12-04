//! Word Chain - Library

pub mod app;
pub mod game;
pub mod persistence;
pub mod ui;
pub mod utils;

/// Configuration for creating a new App
pub struct AppConfig {
    pub mode: String,
    pub word_list: Option<String>,
}

impl AppConfig {
    pub fn new(mode: String, word_list: Option<String>) -> Self {
        Self { mode, word_list }
    }
}
