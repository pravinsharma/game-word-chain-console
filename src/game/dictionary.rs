//! Word dictionary and validation

use anyhow::Result;
use std::collections::HashSet;
use std::fs;

const DEFAULT_WORDS: &str = include_str!("../../data/words.txt");

pub struct Dictionary {
    words: HashSet<String>,
    min_len: usize,
    max_len: usize,
}

impl Dictionary {
    pub fn load(custom_path: Option<&str>) -> Result<Self> {
        let words = if let Some(path) = custom_path {
            Self::load_from_file(path)?
        } else {
            Self::load_embedded()
        };

        Ok(Self {
            words,
            min_len: 3,
            max_len: 15,
        })
    }

    fn load_embedded() -> HashSet<String> {
        DEFAULT_WORDS
            .lines()
            .map(|w| w.trim().to_uppercase())
            .filter(|w| w.len() >= 3 && w.len() <= 15 && w.chars().all(|c| c.is_ascii_alphabetic()))
            .collect()
    }

    fn load_from_file(path: &str) -> Result<HashSet<String>> {
        let content = fs::read_to_string(path)?;
        Ok(content
            .lines()
            .map(|w| w.trim().to_uppercase())
            .filter(|w| w.len() >= 3 && w.len() <= 15 && w.chars().all(|c| c.is_ascii_alphabetic()))
            .collect())
    }

    pub fn contains(&self, word: &str) -> bool {
        let upper = word.to_uppercase();
        upper.len() >= self.min_len && upper.len() <= self.max_len && self.words.contains(&upper)
    }

    pub fn get_random(&self) -> Option<String> {
        let words: Vec<&String> = self.words.iter().collect();
        if words.is_empty() {
            return None;
        }
        let idx = rand::random::<usize>() % words.len();
        Some(words[idx].clone())
    }

    pub fn find_matching(&self, letter: char, exclude: &[String]) -> Vec<String> {
        let exclude_set: HashSet<String> = exclude.iter().cloned().collect();
        self.words
            .iter()
            .filter(|w| w.starts_with(letter) && !exclude_set.contains(*w))
            .cloned()
            .collect()
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}
