# Word Chain

A console-based word chain game built with Rust and Ratatui. Build chains of words by matching first and last letters!

## Gameplay

```
SHOCK - START - TAIL - LAKE - ECHO
  K       T       L       E       O
```

Each new word must start with either the **left-end** or **right-end** letter of the current chain:
- Matches left letter → placed on **left**
- Matches right letter → placed on **right**
- Same letter on both ends → **random placement**

## Features

- **Three game modes**: Classic, Timed (60s/turn), Challenge
- **Smart scoring**: Length, complexity, chain bonuses, rarity bonuses
- **Color-coded links**: Each connection gets a unique color
- **Persistence**: High scores, statistics, auto-save
- **Accessibility**: Colorblind mode, high contrast, screen reader friendly
- **Daily challenges**: Same seed for all players

## Installation

### From Source
```bash
git clone https://github.com/example/word-chain
cd word-chain
cargo install --path .
```

### Pre-built Binaries
Download from [Releases](https://github.com/example/word-chain/releases)

### Package Managers (planned)
```bash
# Homebrew (macOS/Linux)
brew install word-chain

# Scoop (Windows)
scoop install word-chain

# Chocolatey (Windows)
choco install word-chain
```

## Quick Start

```bash
word-chain              # Classic mode
word-chain --timed      # Timed mode
word-chain --challenge  # Challenge mode
word-chain --help       # All options
```

## Controls

| Key | Action |
|-----|--------|
| `Enter` | Submit word |
| `Tab` | Show hint (3/game) |
| `H` / `?` | Help screen |
| `Q` | Quit |
| `R` | Restart |
| `S` | Statistics |
| `←` / `→` | Browse history |

## Scoring

| Category | Points |
|----------|--------|
| 3-4 letters | 10 |
| 5-6 letters | 20 |
| 7-8 letters | 35 |
| 9-10 letters | 55 |
| 11+ letters | 80 |

**Bonuses**: Uncommon letters (+5), rare combos (+10), chain length (+25/50/100), alternating sides (+10)

## Configuration

Config file: `~/.word-chain/config.toml`

```toml
[game]
mode = "classic"          # classic, timed, challenge
word_list = "default"     # default, extended, minimal
hints_per_game = 3

[display]
color_mode = "truecolor"  # truecolor, 256, 16, mono
colorblind = false
high_contrast = false
animations = true

[scoring]
length_weights = { "3-4" = 10, "5-6" = 20, "7-8" = 35, "9-10" = 55, "11+" = 80 }
uncommon_letter_bonus = 5
chain_bonus_threshold = 5
```

## Development

### Prerequisites
- Rust 1.75+
- Cargo

### Build
```bash
cargo build --release
```

### Test
```bash
cargo test
cargo test --all-features
```

### Lint
```bash
cargo clippy -- -D warnings
cargo fmt --check
```

### Run
```bash
cargo run -- --help
```

## Project Structure

```
word-chain/
├── src/
│   ├── main.rs           # Entry point
│   ├── app.rs            # Application state
│   ├── game/
│   │   ├── mod.rs
│   │   ├── chain.rs      # Chain logic
│   │   ├── scoring.rs    # Scoring engine
│   │   ├── dictionary.rs # Word validation
│   │   └── modes.rs      # Game modes
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── render.rs     # Ratatui rendering
│   │   ├── input.rs      # Input handling
│   │   └── widgets/      # Custom widgets
│   ├── persistence/
│   │   ├── mod.rs
│   │   ├── scores.rs     # High scores
│   │   ├── config.rs     # Configuration
│   │   └── state.rs      # Game state save
│   └── utils/
│       ├── colors.rs     # Color palette
│       └── words.rs      # Word utilities
├── data/
│   └── words.txt         # Embedded word list
├── docs/
│   ├── spec.md           # Game specification
│   └── ROADMAP.md        # Development roadmap
├── tests/
│   └── integration.rs
├── benches/
│   └── word_chain_bench.rs
├── Cargo.toml
├── README.md
└── AGENTS.md
```

## Word Lists

The game includes a curated list of ~50,000 English words (3-15 letters, no proper nouns). Additional lists:
- `default`: Balanced common/uncommon words
- `extended`: 100k+ words including archaic/technical
- `minimal`: 10k most common words only

Custom word lists supported via config.

## Accessibility

- **Colorblind modes**: Protanopia, Deuteranopia, Tritanopia
- **High contrast**: WCAG AAA compliant
- **No-color**: Full Unicode/ASCII fallback
- **Screen readers**: Semantic structure, live regions
- **Reduced motion**: Disables animations

## License

MIT License - see [LICENSE](LICENSE) for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and linting
5. Submit a PR

See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## Acknowledgments

- [Ratatui](https://ratatui.rs/) - Terminal UI framework
- [Crossterm](https://github.com/crossterm-rs/crossterm) - Cross-platform terminal
- Word lists from [SCOWL](http://wordlist.aspell.net/) and [EOWL](http://dreamsteep.com/projects/the-english-open-word-list.html)