//! Game state management

use anyhow::Result;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::game::{Chain, Dictionary, GameMode, Placement};

fn now_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn timestamp_to_instant(ts: u64) -> Instant {
    let now_ts = now_timestamp();
    let now = Instant::now();
    if ts <= now_ts {
        now - Duration::from_secs(now_ts - ts)
    } else {
        now + Duration::from_secs(ts - now_ts)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub mode: GameMode,
    pub chain: Chain,
    pub score: i32,
    pub high_score: i32,
    pub turn_start_ts: u64,
    pub turn_time_limit: Option<u64>,
    pub errors: Vec<String>,
    pub used_words: Vec<String>,
    pub game_over: bool,
    pub hints_used: usize,
}

impl GameState {
    pub fn new(mode: GameMode, dictionary: &Dictionary) -> Result<Self> {
        let start_word = dictionary
            .get_random()
            .ok_or_else(|| anyhow::anyhow!("No words in dictionary"))?;

        let chain = Chain::new(start_word.clone());
        let used_words = vec![start_word.to_uppercase()];

        Ok(Self {
            mode,
            chain,
            score: 0,
            high_score: 0,
            turn_start_ts: now_timestamp(),
            turn_time_limit: mode.turn_time_limit(),
            errors: Vec::new(),
            used_words,
            game_over: false,
            hints_used: 0,
        })
    }

    fn turn_start(&self) -> Instant {
        timestamp_to_instant(self.turn_start_ts)
    }

    fn set_turn_start(&mut self) {
        self.turn_start_ts = now_timestamp();
    }

    pub fn try_add_word(
        &mut self,
        word: &str,
        dictionary: &Dictionary,
    ) -> Result<(Placement, String, usize), String> {
        if word.len() < 3 || word.len() > 15 {
            return Err("Word must be 3-15 letters".to_string());
        }

        if !word.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err("Word must contain only letters".to_string());
        }

        if !dictionary.contains(word) {
            return Err("Not a valid word".to_string());
        }

        let upper = word.to_uppercase();
        if self
            .used_words
            .iter()
            .any(|w| w.eq_ignore_ascii_case(&upper))
        {
            return Err("Word already used".to_string());
        }

        // Determine placement based on first/last letter
        let first = upper.chars().next().unwrap();
        let last = upper.chars().last().unwrap();
        let left = self.chain.left_letter();
        let right = self.chain.right_letter();

        // For LEFT placement: word's LAST letter must match chain's LEFT letter
        // For RIGHT placement: word's FIRST letter must match chain's RIGHT letter
        let can_place_left = last == left;
        let can_place_right = first == right;

        let requested_placement = if can_place_left && !can_place_right {
            Placement::Left
        } else if can_place_right && !can_place_left {
            Placement::Right
        } else if can_place_left && can_place_right {
            // Both valid - use requested or default to Left
            Placement::Left
        } else {
            return Err(format!(
                "Rejected: '{upper}' does not match left '{left}' (needs last letter {left}) or right '{right}' (needs first letter {right})"
            ));
        };

        let (placement, added_index) = self.chain.try_add(upper.clone(), requested_placement, 0)?;
        self.used_words.push(upper.clone());
        self.set_turn_start();
        Ok((placement, upper, added_index))
    }

    pub fn shift_left(&mut self) -> Result<char, String> {
        let cost = self.chain.left_shift_cost();
        if self.score < cost {
            return Err(format!("Not enough points to shift left (need {cost})"));
        }
        let new_letter = self.chain.shift_left()?;
        self.score -= cost;
        self.add_error(format!("Shifted left to '{new_letter}' (-{cost} pts)"));
        Ok(new_letter)
    }

    pub fn left_shift_cost(&self) -> i32 {
        self.chain.left_shift_cost()
    }

    pub fn can_shift_left(&self) -> bool {
        self.chain.can_shift_left()
    }

    pub fn add_score(&mut self, points: i32) {
        self.score += points;
        if self.score > self.high_score {
            self.high_score = self.score;
        }
    }

    pub fn add_error(&mut self, error: String) {
        self.errors.push(error);
        if self.errors.len() > 10 {
            self.errors.remove(0);
        }
    }

    pub fn get_hint(&self, dictionary: &Dictionary) -> Option<String> {
        let left = self.chain.left_letter();
        let right = self.chain.right_letter();

        let mut candidates = Vec::new();
        candidates.extend(dictionary.find_matching(left, &self.used_words));
        candidates.extend(dictionary.find_matching(right, &self.used_words));

        candidates.shuffle(&mut rand::thread_rng());
        candidates.into_iter().next()
    }

    pub fn left_letter(&self) -> char {
        self.chain.left_letter()
    }

    pub fn right_letter(&self) -> char {
        self.chain.right_letter()
    }

    pub fn chain_len(&self) -> usize {
        self.chain.len()
    }

    pub fn time_remaining(&self) -> Option<u64> {
        self.turn_time_limit.map(|limit| {
            let elapsed = self.turn_start().elapsed().as_secs();
            limit.saturating_sub(elapsed)
        })
    }

    pub fn is_timed_out(&self) -> bool {
        if let Some(limit) = self.turn_time_limit {
            self.turn_start().elapsed().as_secs() >= limit
        } else {
            false
        }
    }

    pub fn update(&mut self) {
        if self.is_timed_out() {
            self.game_over = true;
            self.add_error("Time's up!".to_string());
        }
    }

    pub fn can_continue(&self, dictionary: &Dictionary) -> bool {
        if self.game_over {
            return false;
        }

        let left = self.left_letter();
        let right = self.right_letter();

        let left_matches = dictionary.find_matching(left, &self.used_words);
        let right_matches = dictionary.find_matching(right, &self.used_words);

        !left_matches.is_empty() || !right_matches.is_empty()
    }
}
