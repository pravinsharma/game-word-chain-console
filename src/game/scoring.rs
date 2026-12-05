//! Scoring system

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringConfig {
    pub length_weights: HashMap<String, u32>,
    pub uncommon_letter_bonus: u32,
    pub rare_combo_bonus: u32,
    pub vowel_heavy_bonus: u32,
    pub consonant_cluster_bonus: u32,
    pub chain_bonus_threshold: usize,
    pub chain_bonus_5: u32,
    pub chain_bonus_10: u32,
    pub chain_bonus_20: u32,
    pub alternating_bonus: u32,
    pub invalid_penalty: i32,
    pub repeat_penalty: i32,
    pub length_penalty: i32,
}

impl Default for ScoringConfig {
    fn default() -> Self {
        let mut length_weights = HashMap::new();
        length_weights.insert("3-4".to_string(), 10);
        length_weights.insert("5-6".to_string(), 20);
        length_weights.insert("7-8".to_string(), 35);
        length_weights.insert("9-10".to_string(), 55);
        length_weights.insert("11+".to_string(), 80);

        Self {
            length_weights,
            uncommon_letter_bonus: 5,
            rare_combo_bonus: 10,
            vowel_heavy_bonus: 15,
            consonant_cluster_bonus: 10,
            chain_bonus_threshold: 5,
            chain_bonus_5: 25,
            chain_bonus_10: 50,
            chain_bonus_20: 100,
            alternating_bonus: 10,
            invalid_penalty: -20,
            repeat_penalty: -15,
            length_penalty: -10,
        }
    }
}

pub struct Scorer {
    config: ScoringConfig,
    uncommon_letters: [char; 8],
    rare_combos: [&'static str; 10],
    vowels: [char; 5],
}

impl Scorer {
    pub fn new(config: &ScoringConfig) -> Self {
        Self {
            config: config.clone(),
            uncommon_letters: ['Q', 'Z', 'X', 'J', 'K', 'V', 'W', 'Y'],
            rare_combos: ["QU", "X", "ZH", "CH", "PH", "GH", "RH", "TH", "WH", "KN"],
            vowels: ['A', 'E', 'I', 'O', 'U'],
        }
    }

    pub fn score(
        &self,
        word: &str,
        chain: &crate::game::Chain,
        placement: crate::game::Placement,
    ) -> i32 {
        let mut score = 0;

        // Base score from length
        score += self.base_score(word);

        // Uncommon letters
        score += self.uncommon_letter_bonus(word);

        // Rare combinations
        score += self.rare_combo_bonus(word);

        // Vowel heavy
        score += self.vowel_heavy_bonus(word);

        // Consonant clusters
        score += self.consonant_cluster_bonus(word);

        // Chain length bonuses
        score += self.chain_bonus(chain);

        // Chain length penalties for short words
        score += self.short_word_penalty(word, chain);

        // Alternating sides bonus
        score += self.alternating_bonus(chain, placement);

        // Left placement multiplier (1.2x = 6/5)
        if placement == crate::game::Placement::Left {
            score = score * 6 / 5;
        }

        score.max(0)
    }

    fn short_word_penalty(&self, word: &str, chain: &crate::game::Chain) -> i32 {
        let len = word.len();
        let chain_len = chain.len();
        
        // After 12 words: 3-letter words get penalty
        // After 20 words: 4-letter words get penalty  
        // After 30 words: 5-letter words get penalty
        if len == 3 && chain_len >= 12 {
            -8 // Heavy penalty for 3-letter words
        } else if len == 4 && chain_len >= 20 {
            -6 // Penalty for 4-letter words
        } else if len == 5 && chain_len >= 30 {
            -4 // Penalty for 5-letter words
        } else {
            0
        }
    }

    fn base_score(&self, word: &str) -> i32 {
        let len = word.len();
        let key = match len {
            3..=4 => "3-4",
            5..=6 => "5-6",
            7..=8 => "7-8",
            9..=10 => "9-10",
            _ => "11+",
        };
        self.config.length_weights.get(key).copied().unwrap_or(0) as i32
    }

    fn uncommon_letter_bonus(&self, word: &str) -> i32 {
        let upper = word.to_uppercase();
        let count = upper
            .chars()
            .filter(|c| self.uncommon_letters.contains(c))
            .count();
        (count as u32 * self.config.uncommon_letter_bonus) as i32
    }

    fn rare_combo_bonus(&self, word: &str) -> i32 {
        let upper = word.to_uppercase();
        let mut bonus = 0;
        for combo in &self.rare_combos {
            if upper.contains(combo) {
                bonus += self.config.rare_combo_bonus;
            }
        }
        bonus as i32
    }

    fn vowel_heavy_bonus(&self, word: &str) -> i32 {
        let upper = word.to_uppercase();
        let vowel_count = upper.chars().filter(|c| self.vowels.contains(c)).count();
        if vowel_count >= 4 {
            self.config.vowel_heavy_bonus as i32
        } else {
            0
        }
    }

    fn consonant_cluster_bonus(&self, word: &str) -> i32 {
        let upper = word.to_uppercase();
        let mut max_consecutive = 0;
        let mut current = 0;

        for c in upper.chars() {
            if !self.vowels.contains(&c) {
                current += 1;
                max_consecutive = max_consecutive.max(current);
            } else {
                current = 0;
            }
        }

        if max_consecutive >= 3 {
            self.config.consonant_cluster_bonus as i32
        } else {
            0
        }
    }

    pub fn score_breakdown(
        &self,
        word: &str,
        chain: &crate::game::Chain,
        placement: crate::game::Placement,
    ) -> String {
        let mut parts = Vec::new();
        let len = word.len();
        let chain_len = chain.len();

        // Base score
        let base = self.base_score(word);
        if base != 0 {
            parts.push(format!("Base({len}):{base}"));
        }

        // Uncommon letters
        let uncommon = self.uncommon_letter_bonus(word);
        if uncommon != 0 {
            parts.push(format!("Uncommon:+{uncommon}"));
        }

        // Rare combos
        let rare = self.rare_combo_bonus(word);
        if rare != 0 {
            parts.push(format!("Rare:+{rare}"));
        }

        // Vowel heavy
        let vowel = self.vowel_heavy_bonus(word);
        if vowel != 0 {
            parts.push(format!("Vowel:+{vowel}"));
        }

        // Consonant clusters
        let cluster = self.consonant_cluster_bonus(word);
        if cluster != 0 {
            parts.push(format!("Cluster:+{cluster}"));
        }

        // Chain bonus
        let chain_bonus = self.chain_bonus(chain);
        if chain_bonus != 0 {
            parts.push(format!("Chain({chain_len}):+{chain_bonus}"));
        }

        // Short word penalty
        let penalty = self.short_word_penalty(word, chain);
        if penalty != 0 {
            parts.push(format!("Penalty:{penalty}"));
        }

        // Alternating bonus
        let alt = self.alternating_bonus(chain, placement);
        if alt != 0 {
            parts.push(format!("Alt:+{alt}"));
        }

        // Left multiplier
        let mut total: i32 = parts.iter().filter_map(|p| {
            if p.starts_with("Base") || p.starts_with("Uncommon") || p.starts_with("Rare") 
                || p.starts_with("Vowel") || p.starts_with("Cluster") || p.starts_with("Chain")
                || p.starts_with("Penalty") || p.starts_with("Alt") {
                p.split(':').nth(1)?.parse::<i32>().ok()
            } else {
                None
            }
        }).sum();
        
        if placement == crate::game::Placement::Left {
            total = total * 6 / 5;
            parts.push("Left×1.2".to_string());
        }

        format!("{} = {}", parts.join(" + "), total.max(0))
    }

    fn chain_bonus(&self, chain: &crate::game::Chain) -> i32 {
        let len = chain.len();
        if len >= 20 {
            self.config.chain_bonus_20 as i32
        } else if len >= 10 {
            self.config.chain_bonus_10 as i32
        } else if len >= 5 {
            self.config.chain_bonus_5 as i32
        } else {
            0
        }
    }

    fn alternating_bonus(
        &self,
        chain: &crate::game::Chain,
        placement: crate::game::Placement,
    ) -> i32 {
        if chain.len() < 2 {
            return 0;
        }

        let links = chain.links();
        if links.len() < 2 {
            return 0;
        }

        let last_placement = links.last().unwrap().placement;
        if last_placement != placement {
            self.config.alternating_bonus as i32
        } else {
            0
        }
    }
}
