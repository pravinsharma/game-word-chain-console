//! UI rendering with Ratatui

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use crate::game::{GameMode, GameState};
use crate::persistence::Scores;
use crate::utils::colors::link_color_style;

pub fn render(
    f: &mut Frame,
    game_state: &GameState,
    show_help: bool,
    show_stats: bool,
    scores: &Scores,
    input_buffer: &str,
) {
    let size = f.size();

    // Main layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(10),   // Chain display
            Constraint::Length(3), // Status
            Constraint::Length(3), // Input
            Constraint::Length(3), // Footer
        ])
        .split(size);

    render_header(f, game_state, chunks[0]);
    render_chain(f, game_state, chunks[1]);
    render_status(f, game_state, scores, chunks[2]);
    render_input(f, game_state, input_buffer, chunks[3]);
    render_footer(f, chunks[4]);

    if show_help {
        render_help(f, size);
    }

    if show_stats {
        render_stats(f, game_state, scores, size);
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

fn render_chain(f: &mut Frame, game_state: &GameState, area: Rect) {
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

    // Build the chain display with colored links
    let mut spans = Vec::new();
    for (i, link) in links.iter().enumerate() {
        let _color_style = link_color_style(link.link_color);

        // Add the word
        spans.push(Span::styled(
            link.word.clone(),
            Style::default()
                .fg(Color::White)
                .bg(Color::Reset)
                .add_modifier(Modifier::BOLD),
        ));

        // Add separator (except for last)
        if i < links.len() - 1 {
            spans.push(Span::styled(" - ", Style::default().fg(Color::DarkGray)));
        }
    }

    // Create two-line display: words on top, link letters below
    let word_line = Line::from(spans);

    // Build link indicator line
    let mut link_spans = Vec::new();
    for (i, link) in links.iter().enumerate() {
        let color_style = link_color_style(link.link_color);

        // Show the connecting letter
        let connecting_char = if i == 0 {
            // First word - show both ends
            format!("{} {}", link.left_letter, link.right_letter)
        } else {
            match link.placement {
                crate::game::Placement::Left => link.right_letter.to_string(),
                crate::game::Placement::Right => link.left_letter.to_string(),
            }
        };

        link_spans.push(Span::styled(
            format!("  {connecting_char}  "),
            color_style.add_modifier(Modifier::BOLD),
        ));

        if i < links.len() - 1 {
            link_spans.push(Span::styled("     ", Style::default()));
        }
    }

    let link_line = Line::from(link_spans);

    let chain_text = Text::from(vec![word_line, Line::from(""), link_line]);

    let chain_para = Paragraph::new(chain_text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title(" Chain "))
        .wrap(Wrap { trim: false });

    f.render_widget(chain_para, area);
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

    let input_style = if !errors.is_empty() {
        Style::default().fg(Color::Red)
    } else {
        Style::default().fg(Color::Green)
    };

    let input_para = Paragraph::new(format!(" {input_buffer}_"))
        .style(input_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Input ")
                .border_style(input_style),
        );

    f.render_widget(input_para, area);
}

fn render_footer(f: &mut Frame, area: Rect) {
    let footer = Paragraph::new(
        " Enter: Submit  |  Tab: Hint  |  H: Help  |  S: Stats  |  R: Restart  |  Q: Quit ",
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
        Line::from("  Enter     Submit your word"),
        Line::from("  Tab       Show hint (3 per game)"),
        Line::from("  H / ?     Show this help"),
        Line::from("  Q         Quit game"),
        Line::from("  R         Restart current game"),
        Line::from("  S         Show statistics"),
        Line::from("  ← / →     Browse word history"),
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
        Line::from("  • Valid English words only (3-15 letters)"),
        Line::from(""),
        Line::from(" Press H, ?, or Esc to close").style(Style::default().fg(Color::DarkGray)),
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
