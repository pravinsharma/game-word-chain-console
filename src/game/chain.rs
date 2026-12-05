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
    pub score: i32,
}

impl ChainLink {
    pub fn new(word: String, placement: Placement, link_color: usize, score: i32) -> Self {
        let chars: Vec<char> = word.chars().collect();
        Self {
            word,
            placement,
            link_color,
            left_letter: chars[0],
            right_letter: chars[chars.len() - 1],
            score,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chain {
    links: Vec<ChainLink>,
    next_color: usize,
    // Left shift mechanism: allows using subsequent letters of leftmost word
    left_shift_index: usize, // Current position in leftmost word (0 = first letter)
    total_left_shifts: usize, // Total shifts across game for cost scaling
}

impl Chain {
    pub fn new(start_word: String) -> Self {
        let mut chain = Self {
            links: Vec::new(),
            next_color: 0,
            left_shift_index: 0,
            total_left_shifts: 0,
        };
        chain.add_start_word(start_word);
        chain
    }

    fn add_start_word(&mut self, word: String) {
        let link = ChainLink::new(word, Placement::Left, self.next_color, 0);
        self.next_color = (self.next_color + 1) % 16;
        self.links.push(link);
        self.left_shift_index = 0;
    }

    pub fn left_letter(&self) -> char {
        // If shifted, return the shifted letter; otherwise first letter
        if let Some(first_link) = self.links.first() {
            let chars: Vec<char> = first_link.word.chars().collect();
            if self.left_shift_index < chars.len() {
                return chars[self.left_shift_index];
            }
        }
        ' '
    }

    pub fn right_letter(&self) -> char {
        self.links.last().map(|l| l.right_letter).unwrap_or(' ')
    }

    pub fn left_shift_cost(&self) -> i32 {
        // Base cost 1000, multiplier of 3x every 2 shifts
        // Formula: 1000 * 3^(total_shifts / 2)
        let base = 1000;
        let multiplier_exp = self.total_left_shifts / 2;
        let multiplier = 3_i32.pow(multiplier_exp as u32);
        base * multiplier
    }

    pub fn can_shift_left(&self) -> bool {
        if let Some(first_link) = self.links.first() {
            let chars: Vec<char> = first_link.word.chars().collect();
            self.left_shift_index + 1 < chars.len()
        } else {
            false
        }
    }

    pub fn shift_left(&mut self) -> Result<char, String> {
        if !self.can_shift_left() {
            return Err("Cannot shift left further".to_string());
        }
        self.left_shift_index += 1;
        self.total_left_shifts += 1;
        Ok(self.left_letter())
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

    pub fn try_add(
        &mut self,
        word: String,
        placement: Placement,
        score: i32,
    ) -> Result<(Placement, usize), String> {
        let left = self.left_letter();
        let right = self.right_letter();

        let word_upper = word.to_uppercase();
        let first = word_upper.chars().next().unwrap_or(' ');
        let last = word_upper.chars().last().unwrap_or(' ');

        // For LEFT placement: word's LAST letter must match chain's LEFT letter
        // For RIGHT placement: word's FIRST letter must match chain's RIGHT letter
        let valid_left = last == left;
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
                    "Word must end with '{left}' (left) or start with '{right}' (right)"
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

        let link = ChainLink::new(word_upper, actual_placement, self.next_color, score);
        self.next_color = (self.next_color + 1) % 16;

        let added_index = match actual_placement {
            Placement::Left => {
                self.links.insert(0, link);
                0
            }
            Placement::Right => {
                self.links.push(link);
                self.links.len() - 1
            }
        };

        Ok((actual_placement, added_index))
    }

    pub fn set_score_at(&mut self, index: usize, score: i32) {
        if let Some(link) = self.links.get_mut(index) {
            link.score = score;
        }
    }

    pub fn last_added_index(&self) -> Option<usize> {
        if self.links.is_empty() {
            None
        } else {
            Some(self.links.len() - 1)
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_chain() {
        let chain = Chain::new("CAT".to_string());
        assert_eq!(chain.len(), 1);
        assert_eq!(chain.left_letter(), 'C');
        assert_eq!(chain.right_letter(), 'T');
        assert_eq!(chain.words(), vec!["CAT"]);
    }

    #[test]
    fn test_add_to_right() {
        let mut chain = Chain::new("CAT".to_string());
        // CAT ends with T, so we need a word starting with T
        let result = chain.try_add("TOY".to_string(), Placement::Right, 10);
        assert!(result.is_ok());
        let (placement, idx) = result.unwrap();
        assert_eq!(placement, Placement::Right);
        assert_eq!(idx, 1); // Added at index 1 (right side)
        assert_eq!(chain.len(), 2);
        assert_eq!(chain.words(), vec!["CAT", "TOY"]);
        assert_eq!(chain.left_letter(), 'C');
        assert_eq!(chain.right_letter(), 'Y');
    }

    #[test]
    fn test_add_to_left() {
        let mut chain = Chain::new("TOY".to_string());
        // TOY starts with T, so we need a word ending with T (placed on left)
        let result = chain.try_add("CAT".to_string(), Placement::Left, 10);
        assert!(result.is_ok());
        let (placement, idx) = result.unwrap();
        assert_eq!(placement, Placement::Left);
        assert_eq!(idx, 0); // Added at index 0 (left side)
        assert_eq!(chain.len(), 2);
        assert_eq!(chain.words(), vec!["CAT", "TOY"]);
        assert_eq!(chain.left_letter(), 'C');
        assert_eq!(chain.right_letter(), 'Y');
    }

    #[test]
    fn test_multiple_words_chain() {
        let mut chain = Chain::new("CAT".to_string());

        // CAT -> TOY (right)
        chain
            .try_add("TOY".to_string(), Placement::Right, 10)
            .unwrap();
        assert_eq!(chain.words(), vec!["CAT", "TOY"]);

        // TOY -> YAK (right)
        chain
            .try_add("YAK".to_string(), Placement::Right, 10)
            .unwrap();
        assert_eq!(chain.words(), vec!["CAT", "TOY", "YAK"]);

        // YAK -> KITE (right)
        chain
            .try_add("KITE".to_string(), Placement::Right, 10)
            .unwrap();
        assert_eq!(chain.words(), vec!["CAT", "TOY", "YAK", "KITE"]);

        // KITE -> EGG (right)
        chain
            .try_add("EGG".to_string(), Placement::Right, 10)
            .unwrap();
        assert_eq!(chain.words(), vec!["CAT", "TOY", "YAK", "KITE", "EGG"]);

        assert_eq!(chain.len(), 5);
        assert_eq!(chain.left_letter(), 'C');
        assert_eq!(chain.right_letter(), 'G');
    }

    #[test]
    fn test_alternating_placements() {
        let mut chain = Chain::new("CAT".to_string());

        // Add to right (CAT ends with T, TOY starts with T)
        chain
            .try_add("TOY".to_string(), Placement::Right, 10)
            .unwrap();
        assert_eq!(chain.words(), vec!["CAT", "TOY"]);
        // Chain now: CAT-TOY, left=C, right=Y

        // Add to left (need word ending with C)
        chain
            .try_add("ARC".to_string(), Placement::Left, 10)
            .unwrap();
        assert_eq!(chain.words(), vec!["ARC", "CAT", "TOY"]);
        assert_eq!(chain.left_letter(), 'A');
        assert_eq!(chain.right_letter(), 'Y');
    }

    #[test]
    fn test_error_duplicate_word() {
        let mut chain = Chain::new("XAX".to_string()); // Starts and ends with X
                                                       // Add MAX to right (starts with X)
        chain
            .try_add("MAX".to_string(), Placement::Right, 10)
            .unwrap();
        // Chain: XAX-MAX, left=X, right=X (MAX ends with X)

        // Try to add MAX again (already used) - chain right is X, MAX starts with M... wait
        // MAX ends with X, so it was valid for right. But MAX starts with M.
        // After adding, right = X. To add again to right, need word starting with X.
        // So MAX can't be added again to right.

        // Let's use a word that starts and ends with same letter
        // Start with "ABA" (A...A)
        let mut chain2 = Chain::new("ABA".to_string());
        // Add "ANT" to right (starts with A)
        chain2
            .try_add("ANT".to_string(), Placement::Right, 10)
            .unwrap();
        // Chain: ABA-ANT, left=A, right=T

        // Try to add ABA again to left (ABA ends with A, chain left is A)
        let result = chain2.try_add("ABA".to_string(), Placement::Left, 10);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Word already used in this chain");
    }

    #[test]
    fn test_error_invalid_letter() {
        let mut chain = Chain::new("CAT".to_string());
        // CAT ends with T, so right needs word starting with T
        // DOG starts with D - neither C (left) nor T (right)
        let result = chain.try_add("DOG".to_string(), Placement::Right, 10);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.contains("must end with") || err.contains("must start with"));
    }

    #[test]
    fn test_error_wrong_placement() {
        let mut chain = Chain::new("CAT".to_string());
        // CAT: left=C, right=T
        // TOY: first=T, last=Y
        // For LEFT: need word ending with C (TOY ends with Y, not C)
        // For RIGHT: need word starting with T (TOY starts with T, valid)
        // When requesting LEFT but only RIGHT is valid, it should place on RIGHT
        let result = chain.try_add("TOY".to_string(), Placement::Left, 10);
        // Should succeed but place on RIGHT
        assert!(result.is_ok());
        let (placement, idx) = result.unwrap();
        assert_eq!(placement, Placement::Right);
        assert_eq!(idx, 1); // Added at index 1 (right side)
        assert_eq!(chain.words(), vec!["CAT", "TOY"]);
    }

    #[test]
    fn test_same_letter_both_ends() {
        let mut chain = Chain::new("ABA".to_string()); // Starts with A, ends with A
                                                       // Both ends are A, so a word starting with A could go either way
        let result = chain.try_add("ANT".to_string(), Placement::Left, 10);
        assert!(result.is_ok());
        let (_, idx) = result.unwrap();
        // Could be Left (0) or Right (1) - random
        assert!(idx == 0 || idx == 1);
    }

    #[test]
    fn test_case_insensitive_duplicate() {
        let mut chain = Chain::new("Cat".to_string());
        let result = chain.try_add("cat".to_string(), Placement::Right, 10);
        assert!(result.is_err());
    }

    #[test]
    fn test_score_stored() {
        let mut chain = Chain::new("CAT".to_string());
        chain
            .try_add("TOY".to_string(), Placement::Right, 25)
            .unwrap();

        let links = chain.links();
        let last_link = links.last().unwrap();
        assert_eq!(last_link.score, 25);
    }

    #[test]
    fn test_set_score_at() {
        let mut chain = Chain::new("CAT".to_string());
        chain
            .try_add("TOY".to_string(), Placement::Right, 0)
            .unwrap();
        chain.set_score_at(1, 50);

        let links = chain.links();
        let last_link = links.last().unwrap();
        assert_eq!(last_link.score, 50);
    }

    #[test]
    fn test_last_added_index() {
        let mut chain = Chain::new("CAT".to_string());
        assert_eq!(chain.last_added_index(), Some(0));

        chain
            .try_add("TOY".to_string(), Placement::Right, 10)
            .unwrap();
        assert_eq!(chain.last_added_index(), Some(1));

        chain
            .try_add("YAK".to_string(), Placement::Right, 10)
            .unwrap();
        assert_eq!(chain.last_added_index(), Some(2));
    }

    #[test]
    fn test_left_shift() {
        let mut chain = Chain::new("VINE".to_string());
        // Initial left letter is V
        assert_eq!(chain.left_letter(), 'V');
        assert_eq!(chain.left_shift_cost(), 1000);

        // Shift to I (index 1)
        assert!(chain.can_shift_left());
        let new_letter = chain.shift_left().unwrap();
        assert_eq!(new_letter, 'I');
        assert_eq!(chain.left_letter(), 'I');
        assert_eq!(chain.left_shift_index, 1);
        assert_eq!(chain.total_left_shifts, 1);
        // Cost stays 1000 for first 2 shifts
        assert_eq!(chain.left_shift_cost(), 1000);

        // Shift to N (index 2)
        assert!(chain.can_shift_left());
        let new_letter = chain.shift_left().unwrap();
        assert_eq!(new_letter, 'N');
        assert_eq!(chain.left_letter(), 'N');
        assert_eq!(chain.left_shift_index, 2);
        assert_eq!(chain.total_left_shifts, 2);
        // Cost becomes 3000 (3x) after 2 shifts
        assert_eq!(chain.left_shift_cost(), 3000);

        // Shift to E (index 3)
        assert!(chain.can_shift_left());
        let new_letter = chain.shift_left().unwrap();
        assert_eq!(new_letter, 'E');
        assert_eq!(chain.left_letter(), 'E');
        assert_eq!(chain.left_shift_index, 3);
        assert_eq!(chain.total_left_shifts, 3);
        // Cost stays 3000 for shifts 2-3
        assert_eq!(chain.left_shift_cost(), 3000);

        // Cannot shift further (at last letter)
        assert!(!chain.can_shift_left());
        assert!(chain.shift_left().is_err());
    }

    #[test]
    fn test_left_shift_cost_scaling() {
        let mut chain = Chain::new("VINE".to_string());
        // First 2 shifts: 1000 each
        assert_eq!(chain.left_shift_cost(), 1000);

        // Simulate 2 shifts
        chain.total_left_shifts = 2;
        // 3rd shift: 1000 * 3^1 = 3000
        assert_eq!(chain.left_shift_cost(), 3000);

        // Simulate 4 shifts
        chain.total_left_shifts = 4;
        // 5th shift: 1000 * 3^2 = 9000
        assert_eq!(chain.left_shift_cost(), 9000);

        // Simulate 6 shifts
        chain.total_left_shifts = 6;
        // 7th shift: 1000 * 3^3 = 27000
        assert_eq!(chain.left_shift_cost(), 27000);
    }
}
