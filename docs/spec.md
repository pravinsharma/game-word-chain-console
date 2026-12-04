# Word Chain Game - Specification

## Overview
A console-based word chain game where players build a chain of words by matching the first or last letter of the current chain ends. Each new word must start with either the leftmost letter (placed on the left) or the rightmost letter (placed on the right) of the existing chain.

## Game Rules

### Core Mechanics
1. **Starting Word**: Game begins with a random word (e.g., "START")
2. **Chain Extension**: Each turn, player enters a word that:
   - Starts with the **left-end letter** → placed on the **left** of chain
   - Starts with the **right-end letter** → placed on the **right** of chain
3. **Letter Tracking**: After each addition, the new left-end and right-end letters are the first/last letters of the newly added word
4. **Same Letter Rule**: When both chain ends have the same letter, the placement side is chosen **randomly**

### Example Flow
```
START                    (left: S, right: TAIL → right: L)
  ↓ TAIL (matches T)
START - TAIL             (left: S, right: L)
  ↓ SHOCK (matches S)
SHOCK - START - TAIL     (left: K, right: L)
  ↓ KITE (matches K)
KITE - SHOCK - START - TAIL  (left: E, right: L)
```

### Word Validation
- Words must be valid English words (dictionary lookup)
- Minimum length: 3 letters
- Maximum length: 15 letters
- No proper nouns, abbreviations, or hyphenated words
- No repeated words in the same game session

## Scoring System

### Base Points
| Word Length | Base Points |
|-------------|-------------|
| 3-4 letters | 10          |
| 5-6 letters | 20          |
| 7-8 letters | 35          |
| 9-10 letters| 55          |
| 11+ letters | 80          |

### Complexity Bonuses
- **Uncommon letters** (Q, Z, X, J, K, V, W, Y): +5 points each
- **Rare letter combinations** (QU, X, ZH, etc.): +10 points
- **Vowel-heavy words** (4+ vowels): +15 points
- **Consonant clusters** (3+ consecutive consonants): +10 points

### Chain Bonuses
- **Chain length 5+**: +25 points per word
- **Chain length 10+**: +50 points per word
- **Chain length 20+**: +100 points per word
- **Alternating sides** (L-R-L-R pattern): +10 points per alternation

### Penalties
- Invalid word: -20 points, turn lost
- Repeated word: -15 points, turn lost
- Word too short/long: -10 points, turn lost

## Visual Design

### Color Coding
Each link in the chain gets a unique color pair to show the connection:

```
SHOCK - START - TAIL - LAKE
  K        T        L        E
  │        │        │        │
  └────────┴────────┴────────┘
  Color 1  Color 2  Color 3  Color 4
```

**Color Palette** (16 distinct colors for links):
1. Bright Red
2. Bright Green
3. Bright Yellow
4. Bright Blue
5. Bright Magenta
6. Bright Cyan
7. Bright White
8. Orange
9. Lime
10. Pink
11. Turquoise
12. Violet
13. Gold
14. Coral
15. Sky Blue
16. Plum

### Display Format
```
┌─────────────────────────────────────────────────────┐
│  WORD CHAIN GAME                                    │
├─────────────────────────────────────────────────────┤
│  Score: 1,247    Chain: 8    Best: 2,156            │
├─────────────────────────────────────────────────────┤
│  KITE - SHOCK - START - TAIL - LAKE - ECHO - OVAL   │
│   │      │       │       │      │      │      │    │
│   K      H       T       L      E      O      L    │
├─────────────────────────────────────────────────────┤
│  Left: E  |  Right: L  |  Enter word: _            │
└─────────────────────────────────────────────────────┘
```

## Game Modes

### Classic Mode
- No time limit
- Play until no valid moves remain
- High score tracking

### Timed Mode
- 60 seconds per turn
- Bonus points for speed
- Penalty for timeout

### Challenge Mode
- Pre-defined starting words
- Target chain length goals
- Special constraints (no vowels, palindromes only, etc.)

## Technical Requirements

### Data Sources
- Word list: `/usr/share/dict/words` or bundled frequency list
- Minimum 50,000 valid words
- Frequency data for uncommon word detection

### Persistence
- High scores saved to `~/.word-chain/scores.json`
- Game state auto-save on exit
- Statistics tracking (games played, avg score, longest chain)

### Configuration
- Config file: `~/.word-chain/config.toml`
- Customizable: word list, colors, scoring weights, time limits

## User Interface

### Controls
| Key | Action |
|-----|--------|
| Enter | Submit word |
| Tab | Show hints (3 per game) |
| H | Show help |
| Q | Quit (with save prompt) |
| R | Restart game |
| S | Show statistics |
| ←/→ | Navigate history |

### Help Screen
```
WORD CHAIN - CONTROLS
=====================
Enter     Submit your word
Tab       Show hint (3 per game)
H / ?     Show this help
Q         Quit game
R         Restart current game
S         Show statistics
← / →     Browse word history

SCORING
=======
Length 3-4:    10 pts    Uncommon letters: +5 each
Length 5-6:    20 pts    Rare combos:      +10
Length 7-8:    35 pts    Chain 5+:         +25/word
Length 9-10:   55 pts    Chain 10+:        +50/word
Length 11+:    80 pts    Alternating:      +10/switch

RULES
=====
• Word must start with LEFT or RIGHT end letter
• Left match → placed on LEFT side
• Right match → placed on RIGHT side
• Same letter on both ends → random placement
• No repeated words
• Valid English words only (3-15 letters)
```

## Error Handling
- Graceful degradation if terminal doesn't support colors
- Fallback to ASCII-only display
- Input validation with clear error messages
- Auto-recovery from corrupted save files

## Accessibility
- High contrast mode
- Colorblind-friendly palette option
- Screen reader compatible output
- Adjustable text size (via terminal)