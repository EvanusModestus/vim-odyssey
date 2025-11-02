use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::challenges::ChallengeType;
use crate::game::GameState;

pub fn render(f: &mut Frame, game: &GameState) {
    // Get current challenge
    let challenge = match game.get_current_challenge() {
        Some(c) => c,
        None => return, // No challenge loaded
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(4),
        ])
        .split(f.area());

    // Title with count buffer display
    let mut title_spans = vec![
        Span::styled(
            format!("{} ", challenge.name),
            Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
        ),
        Span::styled("│ ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("Moves: {} ", game.moves_made),
            if game.moves_made <= challenge.optimal_moves {
                Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Yellow)
            },
        ),
        Span::styled(
            format!("/ {} ", challenge.optimal_moves),
            Style::default().fg(Color::Gray),
        ),
    ];

    // Show search mode, count buffer, waiting for char, or waiting for mark
    if let Some(search_char) = game.search_mode {
        title_spans.push(Span::styled("│ ", Style::default().fg(Color::DarkGray)));
        title_spans.push(Span::styled(
            format!("{}{}_", search_char, game.search_buffer),
            Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD),
        ));
    } else if let Some(mark_cmd) = game.waiting_for_mark_char {
        title_spans.push(Span::styled("│ ", Style::default().fg(Color::DarkGray)));
        title_spans.push(Span::styled(
            format!("{}_ (press a-z)", mark_cmd),
            Style::default().fg(Color::LightBlue).add_modifier(Modifier::BOLD),
        ));
    } else if let Some(motion_char) = game.waiting_for_char {
        title_spans.push(Span::styled("│ ", Style::default().fg(Color::DarkGray)));
        title_spans.push(Span::styled(
            format!("Waiting for char: {}_", motion_char),
            Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
        ));
    } else if !game.count_buffer.is_empty() {
        title_spans.push(Span::styled("│ ", Style::default().fg(Color::DarkGray)));
        title_spans.push(Span::styled(
            format!("Command: {}", game.count_buffer),
            Style::default().fg(Color::LightMagenta).add_modifier(Modifier::BOLD),
        ));
    }

    let title = Paragraph::new(Line::from(title_spans))
        .alignment(Alignment::Center)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Magenta))
            .title(format!(" {} ", challenge.temple))
            .title_style(Style::default().fg(Color::LightMagenta).add_modifier(Modifier::BOLD)));

    f.render_widget(title, chunks[0]);

    // Game board - get dimensions from challenge
    let (board_width, board_height, goal_x, goal_y) = match &challenge.challenge_type {
        ChallengeType::Movement { width, height, goal_x, goal_y, .. } => {
            (*width, *height, *goal_x, *goal_y)
        }
        ChallengeType::TextNavigation { text, goal_line, goal_col, .. } => {
            let max_line_len = text.iter().map(|l| l.len()).max().unwrap_or(80);
            (max_line_len, text.len(), *goal_col, *goal_line)
        }
    };

    let mut lines = Vec::new();

    // Check if this is a text-based challenge
    if let Some(text_lines) = challenge.get_text_lines() {
        // Get the goal position
        let (goal_x, goal_y) = match &challenge.challenge_type {
            ChallengeType::TextNavigation { goal_line, goal_col, .. } => (*goal_col, *goal_line),
            _ => (0, 0),
        };

        // Render actual text!
        for (y, text_line) in text_lines.iter().enumerate() {
            let mut spans = vec![];
            for (x, ch) in text_line.chars().enumerate() {
                let span = if x == game.player_x && y == game.player_y {
                    // Cursor position - bright green highlight
                    Span::styled(
                        ch.to_string(),
                        Style::default()
                            .fg(Color::Black)
                            .bg(Color::LightGreen)
                            .add_modifier(Modifier::BOLD),
                    )
                } else if x == goal_x && y == goal_y {
                    // Goal position - bright yellow/gold highlight to show where to go
                    Span::styled(
                        ch.to_string(),
                        Style::default()
                            .fg(Color::Black)
                            .bg(Color::LightYellow)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    // Normal text - slightly dimmed
                    Span::styled(
                        ch.to_string(),
                        Style::default().fg(Color::Gray),
                    )
                };
                spans.push(span);
            }
            lines.push(Line::from(spans));
        }
    } else {
        // Old grid-based rendering
        for y in 0..board_height {
            let mut row_chars = Vec::new();
            for x in 0..board_width {
                let ch = if x == game.player_x && y == game.player_y {
                    Span::styled(
                        "@ ",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    )
                } else if x == goal_x && y == goal_y {
                    Span::styled(
                        "⭐",
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    )
                } else if x == 0 || x == board_width - 1 || y == 0 || y == board_height - 1 {
                    Span::styled("█ ", Style::default().fg(Color::DarkGray))
                } else if let Some(deco_char) = challenge.get_decoration(x, y) {
                    Span::styled(
                        format!("{} ", deco_char),
                        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                    )
                } else if challenge.has_obstacle(x, y) {
                    Span::styled("█ ", Style::default().fg(Color::Magenta))
                } else {
                    Span::raw("  ")
                };
                row_chars.push(ch);
            }
            lines.push(Line::from(row_chars));
        }
    }

    let board = Paragraph::new(lines)
        .alignment(Alignment::Left)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title(" Playing Field ")
                .title_style(Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD)),
        );

    f.render_widget(board, chunks[1]);

    // Instructions with better formatting
    let instructions = vec![
        Line::from(vec![
            Span::styled("GOAL: ", Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
            Span::styled(
                &challenge.description,
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled("HINT: ", Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)),
            Span::styled(
                &challenge.hint,
                Style::default().fg(Color::Green).add_modifier(Modifier::ITALIC),
            ),
        ]),
        Line::from(vec![
            Span::styled("Available Motions: ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::styled("hjkl", Style::default().fg(Color::White)),
            Span::raw(" move │ "),
            Span::styled("wbe", Style::default().fg(Color::White)),
            Span::raw(" words │ "),
            Span::styled("$^0", Style::default().fg(Color::White)),
            Span::raw(" line │ "),
            Span::styled("Ggg", Style::default().fg(Color::White)),
            Span::raw(" vert │ "),
            Span::styled("{}", Style::default().fg(Color::LightGreen)),
            Span::raw(" para │ "),
            Span::styled("HML", Style::default().fg(Color::LightGreen)),
            Span::raw(" screen"),
        ]),
        Line::from(vec![
            Span::styled("Search: ", Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
            Span::styled("fFtT", Style::default().fg(Color::LightCyan)),
            Span::raw(" find │ "),
            Span::styled(";,", Style::default().fg(Color::LightCyan)),
            Span::raw(" repeat │ "),
            Span::styled("%", Style::default().fg(Color::LightCyan)),
            Span::raw(" bracket │ "),
            Span::styled("/?*#", Style::default().fg(Color::LightYellow)),
            Span::raw(" search │ "),
            Span::styled("nN", Style::default().fg(Color::LightYellow)),
            Span::raw(" next │ "),
            Span::styled("m`'", Style::default().fg(Color::LightBlue)),
            Span::raw(" marks │ "),
            Span::styled("ESC", Style::default().fg(Color::Magenta)),
            Span::raw(" clear │ "),
            Span::styled("q", Style::default().fg(Color::Red)),
            Span::raw(" quit"),
        ]),
    ];

    let instructions_widget = Paragraph::new(instructions)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Blue)));

    f.render_widget(instructions_widget, chunks[2]);
}
