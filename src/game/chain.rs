//! Word chain data structure

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Placement {
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainLink {
    pub word: String,
    pub placement: Placement,
    pub link_color: usize,
    pub left_letter: char,
    pub right_letter: char,
}

impl ChainLink {
    pub fn new(word: String, placement: Placement, link_color: usize) -> Self {
        let chars: Vec<char> = word.chars().collect();
        Self {
            word,
            placement,
            link_color,
            left_letter: chars[0],
            right_letter: chars[chars.len() - 1],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chain {
    links: Vec<ChainLink>,
    next_color: usize,
}

impl Chain {
    pub fn new(start_word: String) -> Self {
        let mut chain = Self {
            links: Vec::new(),
            next_color: 0,
        };
        chain.add_start_word(start_word);
        chain
    }

    fn add_start_word(&mut self, word: String) {
        let link = ChainLink::new(word, Placement::Left, self.next_color);
        self.next_color = (self.next_color + 1) % 16;
        self.links.push(link);
    }

    pub fn left_letter(&self) -> char {
        self.links.first().map(|l| l.left_letter).unwrap_or(' ')
    }

    pub fn right_letter(&self) -> char {
        self.links.last().map(|l| l.right_letter).unwrap_or(' ')
    }

    pub fn len(&self) -> usize {
        self.links.len()
    }

    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }

    pub fn words(&self) -> Vec<String> {
        self.links.iter().map(|l| l.word.clone()).collect()
    }

    pub fn links(&self) -> &[ChainLink] {
        &self.links
    }

    pub fn try_add(&mut self, word: String, placement: Placement) -> Result<Placement, String> {
        let left = self.left_letter();
        let right = self.right_letter();

        let word_upper = word.to_uppercase();
        let first = word_upper.chars().next().unwrap_or(' ');
        let _last = word_upper.chars().last().unwrap_or(' ');

        let valid_left = first == left;
        let valid_right = first == right;

        let actual_placement = match (valid_left, valid_right) {
            (true, false) => Placement::Left,
            (false, true) => Placement::Right,
            (true, true) => {
                if left == right {
                    // Same letter on both ends - random placement
                    if rand::random() {
                        Placement::Left
                    } else {
                        Placement::Right
                    }
                } else {
                    // Both valid but different letters - use requested placement
                    placement
                }
            }
            (false, false) => {
                return Err(format!(
                    "Word must start with '{left}' (left) or '{right}' (right)"
                ));
            }
        };

        // Check for duplicates
        if self
            .links
            .iter()
            .any(|l| l.word.eq_ignore_ascii_case(&word_upper))
        {
            return Err("Word already used in this chain".to_string());
        }

        let link = ChainLink::new(word_upper, actual_placement, self.next_color);
        self.next_color = (self.next_color + 1) % 16;

        match actual_placement {
            Placement::Left => self.links.insert(0, link),
            Placement::Right => self.links.push(link),
        }

        Ok(actual_placement)
    }

    pub fn display_string(&self) -> String {
        self.links
            .iter()
            .map(|l| l.word.as_str())
            .collect::<Vec<_>>()
            .join(" - ")
    }
}

impl fmt::Display for Chain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_string())
    }
}
