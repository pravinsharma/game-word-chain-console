//! UI rendering with Ratatui

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Cell, Clear, Paragraph, Row, Table, Wrap,
    },
    Frame,
};

use crate::game::{GameMode, GameState};
use crate::persistence::Scores;
use crate::utils::colors::link_color_style;
use ratatui::widgets::TableState;
use std::time::{Duration, Instant};

pub struct RenderParams<'a> {
    pub game_state: &'a GameState,
    pub show_help: bool,
    pub show_stats: bool,
    pub scores: &'a Scores,
    pub input_buffer: &'a str,
    pub score_animation: Option<&'a ScoreAnimation>,
    pub chain_table_state: &'a mut TableState,
    pub scorer: &'a crate::game::Scorer,
}

pub struct ScoreAnimation {
    pub points: i32,
    pub start_time: Instant,
    pub duration: Duration,
}

pub fn render(f: &mut Frame, params: RenderParams) {
    let size = f.size();
    let game_state = params.game_state;
    let show_help = params.show_help;
    let show_stats = params.show_stats;
    let scores = params.scores;
    let input_buffer = params.input_buffer;
    let chain_table_state = params.chain_table_state;
    let scorer = params.scorer;

    // Main layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(10),   // Chain display
            Constraint::Length(3), // Status
            Constraint::Length(3), // Input
            Constraint::Length(3), // Error messages
            Constraint::Length(3), // Footer
        ])
        .split(size);

    render_header(f, game_state, chunks[0]);
    render_chain(f, game_state, chunks[1], chain_table_state, scorer);
    render_status(f, game_state, scores, chunks[2]);
    render_input(f, game_state, input_buffer, chunks[3]);
    render_errors(f, game_state, chunks[4]);
    render_footer(f, game_state, chunks[5]);

    if show_help {
        render_help(f, size);
    }

    if show_stats {
        render_stats(f, game_state, scores, size);
    }

    // Render score animation overlay
    if let Some(anim) = params.score_animation {
        let elapsed = anim.start_time.elapsed();
        if elapsed < anim.duration {
            render_score_animation(f, size, anim, elapsed);
        }
    }
}

fn render_header(f: &mut Frame, game_state: &GameState, area: Rect) {
    let mode_str = match game_state.mode {
        GameMode::Classic => "CLASSIC",
        GameMode::Timed => "TIMED",
        GameMode::Challenge => "CHALLENGE",
    };

    let time_remaining = game_state
        .time_remaining()
        .map_or(String::new(), |t| format!(" ⏱ {t}s"));

    let header = Paragraph::new(format!(" WORD CHAIN - {mode_str} {time_remaining}"))
        .style(Style::default().fg(Color::White).bg(Color::DarkGray))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        );

    f.render_widget(header, area);
}

fn render_chain(f: &mut Frame, game_state: &GameState, area: Rect, table_state: &mut TableState, scorer: &crate::game::Scorer) {
    let chain = &game_state.chain;
    let links = chain.links();

    if links.is_empty() {
        let empty = Paragraph::new("No words yet")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title(" Chain "));
        f.render_widget(empty, area);
        return;
    }

    // Build table rows - each word is a row with columns: Word | Link | Side | Score | Calculation
    let rows: Vec<Row> = links
        .iter()
        .enumerate()
        .map(|(i, link)| {
            let color_style = link_color_style(link.link_color);
            
            // Determine link indicator
            let link_text = if i == 0 {
                format!("{} {}", link.left_letter, link.right_letter)
            } else {
                match link.placement {
                    crate::game::Placement::Left => link.right_letter.to_string(),
                    crate::game::Placement::Right => link.left_letter.to_string(),
                }
            };

            // Score display
            let score_text = if link.score != 0 {
                format!("+{}", link.score)
            } else {
                String::new()
            };

            // Placement indicator
            let placement_text = if i == 0 {
                "START".to_string()
            } else {
                match link.placement {
                    crate::game::Placement::Left => "← LEFT".to_string(),
                    crate::game::Placement::Right => "RIGHT →".to_string(),
                }
            };

            // Calculate score breakdown
            let calc_text = if i > 0 {
                scorer.score_breakdown(&link.word, chain, link.placement)
            } else {
                "START".to_string()
            };

            // Banded row style - alternate background
            let row_style = if i % 2 == 0 {
                Style::default().bg(Color::Rgb(30, 30, 40))
            } else {
                Style::default().bg(Color::Rgb(20, 20, 30))
            };

            Row::new(vec![
                Cell::from(link.word.as_str())
                    .style(Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
                Cell::from(link_text)
                    .style(color_style.add_modifier(Modifier::BOLD)),
                Cell::from(placement_text)
                    .style(Style::default().fg(Color::DarkGray)),
                Cell::from(score_text)
                    .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                Cell::from(calc_text)
                    .style(Style::default().fg(Color::DarkGray)),
            ])
            .height(1)
            .style(row_style)
        })
        .collect();

    // Create table with columns: Word | Link Letter | Placement | Score | Calculation
    let widths = [
        Constraint::Min(10),     // Word
        Constraint::Length(4),   // Link letter
        Constraint::Length(10),  // Placement
        Constraint::Length(8),   // Score
        Constraint::Min(30),     // Calculation
    ];

    let table = Table::new(rows, widths)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Chain ")
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .column_spacing(2)
        .header(
            Row::new(vec![
                Cell::from("WORD").style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Cell::from("LINK").style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Cell::from("SIDE").style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Cell::from("SCORE").style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Cell::from("CALCULATION").style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            ])
            .style(Style::default().fg(Color::White).bg(Color::Rgb(40, 40, 50)))
        )
        .highlight_style(Style::default().bg(Color::Rgb(60, 60, 80)).add_modifier(Modifier::BOLD));

    f.render_stateful_widget(table, area, table_state);
}

fn render_status(f: &mut Frame, game_state: &GameState, _scores: &Scores, area: Rect) {
    let left = game_state.left_letter();
    let right = game_state.right_letter();
    let chain_len = game_state.chain_len();
    let hints_left = 3; // Simplified for now

    let status = format!(
        " Score: {}  |  Best: {}  |  Chain: {}  |  Left: {}  |  Right: {}  |  Hints: {} ",
        game_state.score, game_state.high_score, chain_len, left, right, hints_left
    );

    let status_para = Paragraph::new(status)
        .style(Style::default().fg(Color::Yellow).bg(Color::DarkGray))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        );

    f.render_widget(status_para, area);
}

fn render_input(f: &mut Frame, game_state: &GameState, input_buffer: &str, area: Rect) {
    let errors = &game_state.errors;

    let left_letter = game_state.left_letter();
    let right_letter = game_state.right_letter();

    let input_style = if !errors.is_empty() {
        Style::default().fg(Color::Red)
    } else {
        Style::default().fg(Color::Green)
    };

    // Build highlighted input - highlight matching letter based on placement rules
    // Left placement: word's LAST letter matches chain's LEFT letter
    // Right placement: word's FIRST letter matches chain's RIGHT letter
    let mut spans = Vec::new();
    spans.push(Span::raw(" "));

    if !input_buffer.is_empty() {
        let first_char = input_buffer.chars().next().unwrap().to_ascii_uppercase();
        let last_char = input_buffer.chars().last().unwrap().to_ascii_uppercase();
        let matches_left = last_char == left_letter; // Last letter matches left
        let matches_right = first_char == right_letter; // First letter matches right

        if matches_left || matches_right {
            let match_color = if matches_left && matches_right {
                Color::Yellow // Both match (same letter on both ends)
            } else if matches_left {
                Color::Cyan // Matches left
            } else {
                Color::Magenta // Matches right
            };

            // Highlight the relevant character
            if matches_left && matches_right {
                // Both match - highlight first and last
                if input_buffer.len() == 1 {
                    spans.push(Span::styled(
                        first_char.to_string(),
                        Style::default()
                            .fg(match_color)
                            .add_modifier(Modifier::BOLD),
                    ));
                } else {
                    spans.push(Span::styled(
                        first_char.to_string(),
                        Style::default()
                            .fg(match_color)
                            .add_modifier(Modifier::BOLD),
                    ));
                    spans.push(Span::styled(
                        &input_buffer[1..input_buffer.len() - 1],
                        input_style,
                    ));
                    spans.push(Span::styled(
                        last_char.to_string(),
                        Style::default()
                            .fg(match_color)
                            .add_modifier(Modifier::BOLD),
                    ));
                }
            } else if matches_left {
                // Highlight last character for left match
                if input_buffer.len() == 1 {
                    spans.push(Span::styled(
                        first_char.to_string(),
                        Style::default()
                            .fg(match_color)
                            .add_modifier(Modifier::BOLD),
                    ));
                } else {
                    spans.push(Span::styled(
                        &input_buffer[..input_buffer.len() - 1],
                        input_style,
                    ));
                    spans.push(Span::styled(
                        last_char.to_string(),
                        Style::default()
                            .fg(match_color)
                            .add_modifier(Modifier::BOLD),
                    ));
                }
            } else {
                // Highlight first character for right match
                spans.push(Span::styled(
                    first_char.to_string(),
                    Style::default()
                        .fg(match_color)
                        .add_modifier(Modifier::BOLD),
                ));
                if input_buffer.len() > 1 {
                    spans.push(Span::styled(&input_buffer[1..], input_style));
                }
            }
        } else {
            spans.push(Span::styled(input_buffer, input_style));
        }
    }

    spans.push(Span::styled("_", Style::default().fg(Color::DarkGray)));

    let input_para = Paragraph::new(Line::from(spans)).style(input_style).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Input ")
            .border_style(input_style),
    );

    f.render_widget(input_para, area);
}

fn render_errors(f: &mut Frame, game_state: &GameState, area: Rect) {
    let errors = &game_state.errors;
    if errors.is_empty() {
        return;
    }
    
    let error_text = errors.last().unwrap_or(&String::new()).clone();
    let error_para = Paragraph::new(error_text)
        .style(Style::default().fg(Color::Red))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title(" Message ").border_style(Style::default().fg(Color::Red)));
    
    f.render_widget(error_para, area);
}

fn render_footer(f: &mut Frame, game_state: &GameState, area: Rect) {
    let shift_cost = game_state.chain.left_shift_cost();
    let can_shift = game_state.chain.can_shift_left();
    let shift_text = if can_shift {
        format!("Ctrl+L: Left Shift (cost: {shift_cost})")
    } else {
        "Ctrl+L: Left Shift (max reached)".to_string()
    };
    
    let footer = Paragraph::new(
        format!(" Enter: Submit  |  Tab: Hint  |  {shift_text}  |  Ctrl+H: Help  |  Ctrl+S: Stats  |  Ctrl+R: Restart  |  ESC: Quit ")
    )
    .style(Style::default().fg(Color::DarkGray))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL));

    f.render_widget(footer, area);
}

fn render_help(f: &mut Frame, area: Rect) {
    let popup_area = centered_rect(80, 70, area);
    f.render_widget(Clear, popup_area);

    let help_text = vec![
        Line::from(""),
        Line::from(" WORD CHAIN - HELP ").style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Line::from(""),
        Line::from(" CONTROLS"),
        Line::from("  Enter         Submit your word"),
        Line::from("  Tab           Show hint (3 per game)"),
        Line::from("  Ctrl+H        Show this help"),
        Line::from("  Ctrl+L        Left shift (use subsequent letter)"),
        Line::from("  Ctrl+Q        Quit game"),
        Line::from("  Ctrl+R        Restart current game"),
        Line::from("  Ctrl+S        Show statistics"),
        Line::from("  ← / →         Browse word history"),
        Line::from(""),
        Line::from(" SCORING"),
        Line::from("  Length 3-4:    10 pts    Uncommon letters: +5 each"),
        Line::from("  Length 5-6:    20 pts    Rare combos:      +10"),
        Line::from("  Length 7-8:    35 pts    Chain 5+:         +25/word"),
        Line::from("  Length 9-10:   55 pts    Chain 10+:        +50/word"),
        Line::from("  Length 11+:    80 pts    Alternating:      +10/switch"),
        Line::from(""),
        Line::from(" RULES"),
        Line::from("  • Word must start with LEFT or RIGHT end letter"),
        Line::from("  • Left match → placed on LEFT side"),
        Line::from("  • Right match → placed on RIGHT side"),
        Line::from("  • Same letter on both ends → random placement"),
        Line::from("  • No repeated words"),
        Line::from("  • Valid English words only (3-7 letters)"),
        Line::from(""),
        Line::from(" Press Ctrl+H or Esc to close").style(Style::default().fg(Color::DarkGray)),
    ];

    let help_para = Paragraph::new(help_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Help ")
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(help_para, popup_area);
}

fn render_stats(f: &mut Frame, game_state: &GameState, scores: &Scores, area: Rect) {
    let popup_area = centered_rect(60, 50, area);
    f.render_widget(Clear, popup_area);

    let stats_text = vec![
        Line::from(""),
        Line::from(" STATISTICS ").style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Line::from(""),
        Line::from(format!(" Games Played:  {}", scores.entries.len())),
        Line::from(format!(" High Score:    {}", game_state.high_score)),
        Line::from(format!(" Current Score: {}", game_state.score)),
        Line::from(format!(" Chain Length:  {}", game_state.chain_len())),
        Line::from(format!(" Words Used:    {}", game_state.used_words.len())),
        Line::from(""),
        Line::from(" Top Scores:").style(Style::default().add_modifier(Modifier::BOLD)),
        Line::from(""),
    ];

    let mut lines = stats_text;
    for (i, entry) in scores.top(5).iter().enumerate() {
        lines.push(Line::from(format!(
            "  {}. {} pts - {} words - {} - {}",
            i + 1,
            entry.score,
            entry.chain_length,
            entry.mode,
            entry.date
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(" Press S or Esc to close").style(Style::default().fg(Color::DarkGray)));

    let stats_para = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Statistics ")
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(stats_para, popup_area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn render_score_animation(f: &mut Frame, area: Rect, anim: &ScoreAnimation, elapsed: Duration) {
    let progress = elapsed.as_secs_f32() / anim.duration.as_secs_f32();
    let _y_offset = (progress * 3.0) as u16; // Move up 3 lines
    let alpha = 1.0 - progress;
    let color = if alpha > 0.5 {
        Color::Green
    } else {
        Color::Yellow
    };

    // Position near the chain area (middle-top of screen)
    let anim_area = Rect {
        x: area.width.saturating_sub(20) / 2,
        y: area.height / 3,
        width: 20,
        height: 3,
    };

    let anim_text = format!("+{} pts!", anim.points);
    let anim_para = Paragraph::new(anim_text)
        .style(Style::default().fg(color).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);

    f.render_widget(anim_para, anim_area);
}
