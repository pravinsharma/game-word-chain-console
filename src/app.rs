//! Application state and main loop

use anyhow::Result;
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
        MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    widgets::TableState,
    Terminal,
};
use std::io;
use std::time::{Duration, Instant};

use crate::game::{Dictionary, GameMode, GameState, Scorer};
use crate::persistence::{Config, Scores};
use crate::ui::render::{render, ScoreAnimation};
use crate::AppConfig;

pub struct App {
    pub terminal: Terminal<CrosstermBackend<io::Stdout>>,
    pub game_state: GameState,
    pub dictionary: Dictionary,
    pub scorer: Scorer,
    pub scores: Scores,
    pub config: Config,
    pub last_tick: Instant,
    pub tick_rate: Duration,
    pub show_help: bool,
    pub show_stats: bool,
    pub input_buffer: String,
    pub hints_used: usize,
    pub max_hints: usize,
    pub chain_scroll_x: u16,
    // Animation state
    pub last_added_index: Option<usize>,
    pub score_animation: Option<ScoreAnimation>,
    // Table state for mouse hover highlighting
    pub chain_table_state: TableState,
}

impl App {
    pub fn new(app_config: AppConfig) -> Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;

        let config = Config::load()?;
        let dictionary = Dictionary::load(app_config.word_list.as_deref())?;
        let scores = Scores::load()?;
        let scorer = Scorer::new(&config.scoring);

        let game_state = GameState::new(GameMode::parse(&app_config.mode), &dictionary)?;
        let max_hints = config.game.hints_per_game;

        Ok(Self {
            terminal,
            game_state,
            dictionary,
            scorer,
            scores,
            config,
            last_tick: Instant::now(),
            tick_rate: Duration::from_millis(100),
            show_help: false,
            show_stats: false,
            input_buffer: String::new(),
            hints_used: 0,
            max_hints,
            chain_scroll_x: 0,
            last_added_index: None,
            score_animation: None,
            chain_table_state: TableState::default(),
        })
    }

    pub fn run(&mut self) -> Result<()> {
        loop {
            // Handle animation tick
            if let Some(anim) = &self.score_animation {
                if anim.start_time.elapsed() >= anim.duration {
                    self.score_animation = None;
                }
            }

            // Auto-scroll to last added word
            if let Some(idx) = self.last_added_index {
                self.auto_scroll_to_index(idx);
                self.last_added_index = None;
            }

            self.terminal.draw(|f| {
                use crate::ui::render::RenderParams;
                render(
                    f,
                    RenderParams {
                        game_state: &self.game_state,
                        show_help: self.show_help,
                        show_stats: self.show_stats,
                        scores: &self.scores,
                        input_buffer: &self.input_buffer,
                        score_animation: self.score_animation.as_ref(),
                        chain_table_state: &mut self.chain_table_state,
                        scorer: &self.scorer,
                    },
                )
            })?;

            let timeout = self.tick_rate.saturating_sub(self.last_tick.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) => {
                        if key.kind == KeyEventKind::Press && self.handle_key(key)? {
                            break;
                        }
                    }
                    Event::Mouse(mouse) => {
                        self.handle_mouse(mouse);
                    }
                    _ => {}
                }
            }

            if self.last_tick.elapsed() >= self.tick_rate {
                self.update()?;
                self.last_tick = Instant::now();
            }
        }

        self.cleanup()?;
        Ok(())
    }

    fn handle_mouse(&mut self, mouse: crossterm::event::MouseEvent) {
        match mouse.kind {
            // Mouse wheel for scrolling the table
            MouseEventKind::ScrollUp => {
                let selected = self.chain_table_state.selected().unwrap_or(0);
                if selected > 0 {
                    self.chain_table_state.select(Some(selected - 1));
                }
            }
            MouseEventKind::ScrollDown => {
                let chain_len = self.game_state.chain.len();
                let selected = self.chain_table_state.selected().unwrap_or(0);
                if selected + 1 < chain_len {
                    self.chain_table_state.select(Some(selected + 1));
                }
            }
            // Mouse move for hover highlighting (no scrolling)
            MouseEventKind::Moved => {
                let table_start_y = 4;
                let row = mouse.row.saturating_sub(table_start_y);
                let chain_len = self.game_state.chain.len();
                
                if row > 0 && (row as usize) < chain_len {
                    self.chain_table_state.select(Some(row as usize));
                } else {
                    self.chain_table_state.select(None);
                }
            }
            _ => {}
        }
    }

    fn handle_key(&mut self, key: crossterm::event::KeyEvent) -> Result<bool> {
        if self.show_help {
            if key.code == KeyCode::Esc
                || (key.code == KeyCode::Char('h') && key.modifiers.contains(KeyModifiers::CONTROL))
            {
                self.show_help = false;
            }
            return Ok(false);
        }

        if self.show_stats {
            if key.code == KeyCode::Esc
                || (key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL))
            {
                self.show_stats = false;
            }
            return Ok(false);
        }

        match key.code {
            KeyCode::Enter => {
                self.submit_word()?;
            }
            KeyCode::Tab => {
                self.use_hint()?;
            }
            KeyCode::Esc => {
                return Ok(true);
            }
            KeyCode::Char('h') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.show_help = true;
            }
            KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Ok(true);
            }
            KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.restart()?;
            }
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.show_stats = true;
            }
            KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.shift_left()?;
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
                // Clear errors when user corrects input
                if !self.game_state.errors.is_empty() {
                    self.game_state.errors.clear();
                }
            }
            KeyCode::Char(c) => {
                if c.is_ascii_alphabetic() && !key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.input_buffer.push(c.to_ascii_uppercase());
                    // Clear errors when user starts typing new word
                    if !self.game_state.errors.is_empty() {
                        self.game_state.errors.clear();
                    }
                }
            }
            KeyCode::Left => {
                self.chain_scroll_x = self.chain_scroll_x.saturating_sub(2);
            }
            KeyCode::Right => {
                self.chain_scroll_x = self.chain_scroll_x.saturating_add(2);
            }
            KeyCode::Up => {
                let selected = self.chain_table_state.selected().unwrap_or(0);
                if selected > 0 {
                    self.chain_table_state.select(Some(selected - 1));
                }
            }
            KeyCode::Down => {
                let chain_len = self.game_state.chain.len();
                let selected = self.chain_table_state.selected().unwrap_or(0);
                if selected + 1 < chain_len {
                    self.chain_table_state.select(Some(selected + 1));
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn submit_word(&mut self) -> Result<()> {
        let word = self.input_buffer.trim().to_uppercase();
        if word.is_empty() {
            return Ok(());
        }

        let result = self.game_state.try_add_word(&word, &self.dictionary);

        match result {
            Ok((placement, word_upper, added_index)) => {
                let points = self
                    .scorer
                    .score(&word_upper, &self.game_state.chain, placement);
                self.game_state.add_score(points);
                self.game_state.chain.set_score_at(added_index, points);

                // Track the last added word index for auto-scroll
                self.last_added_index = Some(added_index);
                
                // Auto-scroll table to newly added word
                self.chain_table_state.select(Some(added_index));

                // Start score animation
                self.score_animation = Some(ScoreAnimation {
                    points,
                    start_time: Instant::now(),
                    duration: Duration::from_millis(1500),
                });

                // Clear errors on successful word submission
                self.game_state.errors.clear();

                self.input_buffer.clear();
            }
            Err(e) => {
                self.game_state.add_error(e.to_string());
                self.input_buffer.clear();
            }
        }
        Ok(())
    }

    fn use_hint(&mut self) -> Result<()> {
        if self.hints_used >= self.max_hints {
            self.game_state.add_error("No hints remaining".to_string());
            return Ok(());
        }

        if let Some(hint) = self.game_state.get_hint(&self.dictionary) {
            self.input_buffer = hint;
            self.hints_used += 1;
        } else {
            self.game_state.add_error("No hints available".to_string());
        }
        Ok(())
    }

    fn shift_left(&mut self) -> Result<()> {
        if !self.game_state.can_shift_left() {
            self.game_state
                .add_error("Cannot shift left further".to_string());
            return Ok(());
        }

        let cost = self.game_state.left_shift_cost();
        if self.game_state.score < cost {
            self.game_state
                .add_error(format!("Need {cost} points to shift left"));
            return Ok(());
        }

        match self.game_state.shift_left() {
            Ok(new_letter) => {
                self.game_state
                    .add_error(format!("Shifted left to '{new_letter}' (-{cost} pts)"));
                self.last_added_index = None; // Don't auto-scroll for shift
            }
            Err(e) => {
                self.game_state.add_error(e);
            }
        }
        Ok(())
    }

    fn restart(&mut self) -> Result<()> {
        self.game_state = GameState::new(self.game_state.mode, &self.dictionary)?;
        self.hints_used = 0;
        self.input_buffer.clear();
        Ok(())
    }

    fn update(&mut self) -> Result<()> {
        self.game_state.update();
        Ok(())
    }

    fn auto_scroll_to_index(&mut self, index: usize) {
        // Estimate character position of the word at index
        let chain = &self.game_state.chain;
        let links = chain.links();

        if index >= links.len() {
            return;
        }

        // Calculate approximate x position of the word
        let mut char_pos = 0;
        for (i, link) in links.iter().enumerate() {
            if i == index {
                break;
            }
            char_pos += link.word.len() + 3; // word + " - "
        }

        // Get actual terminal width
        let terminal_width = self.terminal.size().map(|r| r.width).unwrap_or(80) as usize;
        let target_scroll = char_pos.saturating_sub(terminal_width / 2);
        self.chain_scroll_x = target_scroll as u16;
    }

    fn cleanup(&mut self) -> Result<()> {
        disable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        self.terminal.show_cursor()?;
        Ok(())
    }
}
