//! Application state and main loop

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::{Duration, Instant};

use crate::game::{Dictionary, GameMode, GameState, Scorer};
use crate::persistence::{Config, Scores};
use crate::ui::render::render;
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
        })
    }

    pub fn run(&mut self) -> Result<()> {
        loop {
            // Extract data needed for rendering to avoid borrow conflicts
            let game_state = &self.game_state;
            let show_help = self.show_help;
            let show_stats = self.show_stats;
            let scores = &self.scores;

            self.terminal.draw(|f| {
                render(
                    f,
                    game_state,
                    show_help,
                    show_stats,
                    scores,
                    &self.input_buffer,
                )
            })?;

            let timeout = self.tick_rate.saturating_sub(self.last_tick.elapsed());
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press && self.handle_key(key.code)? {
                        break;
                    }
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

    fn handle_key(&mut self, key: KeyCode) -> Result<bool> {
        if self.show_help {
            match key {
                KeyCode::Char('h') | KeyCode::Char('?') | KeyCode::Esc => {
                    self.show_help = false;
                }
                _ => {}
            }
            return Ok(false);
        }

        if self.show_stats {
            match key {
                KeyCode::Char('s') | KeyCode::Esc => {
                    self.show_stats = false;
                }
                _ => {}
            }
            return Ok(false);
        }

        match key {
            KeyCode::Enter => {
                self.submit_word()?;
            }
            KeyCode::Tab => {
                self.use_hint()?;
            }
            KeyCode::Char('h') | KeyCode::Char('?') => {
                self.show_help = true;
            }
            KeyCode::Char('q') => {
                return Ok(true);
            }
            KeyCode::Char('r') => {
                self.restart()?;
            }
            KeyCode::Char('s') => {
                self.show_stats = true;
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            KeyCode::Char(c) => {
                if c.is_ascii_alphabetic() {
                    self.input_buffer.push(c.to_ascii_uppercase());
                }
            }
            KeyCode::Left => {
                // Browse history left
            }
            KeyCode::Right => {
                // Browse history right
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
            Ok(placement) => {
                let points = self.scorer.score(&word, &self.game_state.chain, placement);
                self.game_state.add_score(points);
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
