# Agent Configuration for Word Chain

This file defines the agent configurations for working on the Word Chain project.

## Available Agents

### `word-chain-developer`
Primary development agent for implementing game features.

**Capabilities:**
- Full read/write access to `src/`, `tests/`, `benches/`
- Can run `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt`
- Can create/modify documentation in `docs/`
- Cannot modify `Cargo.toml` dependencies without approval
- Cannot modify `AGENTS.md` or `.kilo/` configuration

**Default Model:** Claude 3.5 Sonnet
**Tools:** bash, read, write, edit, glob, grep, task

---

### `word-chain-reviewer`
Code review agent for pull requests and quality assurance.

**Capabilities:**
- Read-only access to all source files
- Can run tests and benchmarks
- Can create review comments
- Cannot modify source code

**Default Model:** Claude 3.5 Sonnet
**Tools:** read, glob, grep, bash (read-only commands)

---

### `word-chain-docs`
Documentation specialist for specs, README, and user guides.

**Capabilities:**
- Read/write access to `docs/`, `README.md`, `CHANGELOG.md`
- Can read source code for accuracy
- Cannot modify Rust source files

**Default Model:** Claude 3.5 Haiku
**Tools:** read, write, edit, glob, grep

---

### `word-chain-tester`
Testing agent for writing and running tests.

**Capabilities:**
- Read/write access to `tests/`, `benches/`
- Read access to `src/`
- Can run `cargo test`, `cargo bench`
- Can add test dependencies to `Cargo.toml` (dev-dependencies only)

**Default Model:** Claude 3.5 Sonnet
**Tools:** read, write, edit, bash, glob, grep

---

## Agent Permissions Matrix

| Action | Developer | Reviewer | Docs | Tester |
|--------|-----------|----------|------|--------|
| Read source | ✅ | ✅ | ✅ | ✅ |
| Write source | ✅ | ❌ | ❌ | ❌ (tests only) |
| Modify Cargo.toml | ⚠️ | ❌ | ❌ | ⚠️ (dev-deps) |
| Run cargo build | ✅ | ✅ | ❌ | ✅ |
| Run cargo test | ✅ | ✅ | ❌ | ✅ |
| Run cargo bench | ✅ | ✅ | ❌ | ✅ |
| Modify docs/ | ✅ | ❌ | ✅ | ❌ |
| Modify README | ✅ | ❌ | ✅ | ❌ |

⚠️ = Requires approval

---

## Workflow Guidelines

### Feature Development
1. Developer creates feature branch
2. Implements feature with tests
3. Runs full test suite: `cargo test --all-features`
4. Runs lints: `cargo clippy -- -D warnings && cargo fmt --check`
5. Requests review from Reviewer agent

### Code Review
1. Reviewer checks:
   - Code follows Rust idioms and project conventions
   - Tests cover new functionality
   - No clippy warnings
   - Documentation updated
   - Performance considerations addressed
2. Approves or requests changes

### Documentation Updates
1. Docs agent updates relevant documentation
2. Verifies against implementation
3. Checks for consistency

### Testing
1. Tester adds integration/property tests
2. Runs benchmarks for performance-critical code
3. Validates edge cases

---

## Project-Specific Instructions

### For All Agents

**Code Style:**
- Use `rustfmt` default style
- Follow `clippy` recommendations
- Prefer `anyhow::Result` for error handling
- Use `tracing` for logging (not `println!`)
- Document public APIs with `///` comments

**Testing:**
- Unit tests in `src/` modules (`#[cfg(test)]`)
- Integration tests in `tests/`
- Property tests for game logic (proptest)
- Benchmarks in `benches/` for hot paths

**Git:**
- Conventional commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`
- Branch naming: `feat/description`, `fix/description`
- PR titles match commit conventions

**Dependencies:**
- Minimize external dependencies
- Prefer stdlib when possible
- Audit new dependencies for maintenance burden
- Lock file committed

---

## Environment Setup

```bash
# Install Rust toolchain
rustup install stable
rustup component add clippy rustfmt

# Install development tools
cargo install cargo-nextest cargo-audit cargo-outdated

# Verify setup
cargo --version
rustc --version
```

---

## Common Tasks

### Run All Checks
```bash
cargo fmt --check && cargo clippy -- -D warnings && cargo test --all-features
```

### Generate Documentation
```bash
cargo doc --no-deps --open
```

### Profile Performance
```bash
cargo bench --bench word_chain_bench
```

### Audit Dependencies
```bash
cargo audit
cargo outdated
```

---

## Contact

For questions about agent configuration, refer to the Kilo documentation or project maintainers.