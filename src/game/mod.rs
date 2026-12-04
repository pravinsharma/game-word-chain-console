//! Game module - core game logic

pub mod chain;
pub mod dictionary;
pub mod modes;
pub mod scoring;
pub mod state;

pub use chain::{Chain, ChainLink, Placement};
pub use dictionary::Dictionary;
pub use modes::GameMode;
pub use scoring::Scorer;
pub use state::GameState;
