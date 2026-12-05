//! Word dictionary and validation

use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::fs;

type WordsByLength = HashMap<usize, Vec<String>>;
type AllWords = HashSet<String>;
type WordLoadResult = (WordsByLength, AllWords);

const DEFAULT_WORDS: &str = include_str!("../../data/words.txt");

pub struct Dictionary {
    words_by_length: WordsByLength,
    all_words: AllWords,
    min_len: usize,
    max_len: usize,
}

impl Dictionary {
    pub fn load(custom_path: Option<&str>) -> Result<Self> {
        let (words_by_length, all_words) = if let Some(path) = custom_path {
            Self::load_from_file(path)?
        } else {
            Self::load_embedded()
        };

        Ok(Self {
            words_by_length,
            all_words,
            min_len: 3,
            max_len: 15,
        })
    }

    fn load_embedded() -> WordLoadResult {
        Self::process_words(DEFAULT_WORDS)
    }

    fn load_from_file(path: &str) -> Result<WordLoadResult> {
        let content = fs::read_to_string(path)?;
        Ok(Self::process_words(&content))
    }

    fn process_words(content: &str) -> WordLoadResult {
        let mut words_by_length: HashMap<usize, Vec<String>> = HashMap::new();
        let mut all_words = HashSet::new();

        for line in content.lines() {
            let word = line.trim().to_uppercase();
            if word.len() >= 3 && word.len() <= 15 && word.chars().all(|c| c.is_ascii_alphabetic())
            {
                all_words.insert(word.clone());
                words_by_length.entry(word.len()).or_default().push(word);
            }
        }

        // Sort each length group for consistent ordering
        for words in words_by_length.values_mut() {
            words.sort();
        }

        (words_by_length, all_words)
    }

    pub fn contains(&self, word: &str) -> bool {
        let upper = word.to_uppercase();
        upper.len() >= self.min_len
            && upper.len() <= self.max_len
            && self.all_words.contains(&upper)
    }

    pub fn get_random(&self) -> Option<String> {
        let words: Vec<&String> = self.all_words.iter().collect();
        if words.is_empty() {
            return None;
        }
        let idx = rand::random::<usize>() % words.len();
        Some(words[idx].clone())
    }

    pub fn get_random_of_length(&self, length: usize) -> Option<String> {
        self.words_by_length.get(&length).and_then(|words| {
            if words.is_empty() {
                None
            } else {
                let idx = rand::random::<usize>() % words.len();
                Some(words[idx].clone())
            }
        })
    }

    pub fn find_matching(&self, letter: char, exclude: &[String]) -> Vec<String> {
        let exclude_set: HashSet<String> = exclude.iter().cloned().collect();
        let mut matches = Vec::new();

        for words in self.words_by_length.values() {
            for word in words {
                if word.starts_with(letter) && !exclude_set.contains(word) {
                    matches.push(word.clone());
                }
            }
        }

        matches
    }

    pub fn find_matching_of_length(
        &self,
        letter: char,
        length: usize,
        exclude: &[String],
    ) -> Vec<String> {
        let exclude_set: HashSet<String> = exclude.iter().cloned().collect();
        self.words_by_length
            .get(&length)
            .map(|words| {
                words
                    .iter()
                    .filter(|w| w.starts_with(letter) && !exclude_set.contains(*w))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn len(&self) -> usize {
        self.all_words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all_words.is_empty()
    }

    pub fn words_of_length(&self, length: usize) -> &[String] {
        self.words_by_length
            .get(&length)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn available_lengths(&self) -> Vec<usize> {
        let mut lengths: Vec<usize> = self.words_by_length.keys().cloned().collect();
        lengths.sort();
        lengths
    }
}
