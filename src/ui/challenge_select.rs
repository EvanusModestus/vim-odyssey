use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::challenges::Challenge;
use crate::game::GameState;

pub fn render(f: &mut Frame, game: &GameState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(f.area());

    // Title
    let title = vec![
        Line::from(""),
        Line::from(Span::styled(
            "╔═══════════════════════════════════╗",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "║     SELECT YOUR CHALLENGE     ║",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "╚═══════════════════════════════════╝",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
    ];

    let title_widget = Paragraph::new(title).alignment(Alignment::Center);
    f.render_widget(title_widget, chunks[0]);

    // Calculate visible items based on available height
    // Each item takes 2 lines, plus borders (2 lines)
    let available_height = chunks[1].height as usize;
    let visible_items = (available_height.saturating_sub(2)) / 2;

    // Challenge list with scrolling
    let challenges = Challenge::all_challenges();
    let total_challenges = challenges.len();
    let scroll_offset = game.challenge_scroll_offset.min(total_challenges.saturating_sub(visible_items));

    // Determine visible range
    let start_idx = scroll_offset;
    let end_idx = (scroll_offset + visible_items).min(total_challenges);

    let items: Vec<ListItem> = challenges
        .iter()
        .enumerate()
        .skip(start_idx)
        .take(end_idx - start_idx)
        .map(|(i, challenge)| {
            let is_selected = i == game.challenge_selected;

            // Check if completed
            let progress = game.challenge_progress.get(&challenge.id);
            let completed_marker = if progress.map(|p| p.completed).unwrap_or(false) {
                "✓ "
            } else {
                "  "
            };

            // Get best score if available
            let best_score = if let Some(prog) = progress {
                if let Some(best) = prog.best_moves {
                    format!(" (Best: {} / Optimal: {})", best, challenge.optimal_moves)
                } else {
                    String::new()
                }
            } else {
                String::new()
            };

            let style = if is_selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let prefix = if is_selected { "▶ " } else { "  " };

            let text = vec![
                Line::from(vec![
                    Span::raw(prefix),
                    Span::styled(completed_marker, Style::default().fg(Color::Green)),
                    Span::styled(
                        format!("{}. {}", challenge.id, challenge.name),
                        style,
                    ),
                ]),
                Line::from(vec![
                    Span::raw("     "),
                    Span::styled(
                        format!("{}", challenge.description),
                        Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    ),
                    Span::styled(
                        best_score,
                        Style::default().fg(Color::Yellow),
                    ),
                ]),
            ];

            ListItem::new(text)
        })
        .collect();

    // Build title with scroll indicator
    let scroll_indicator = if total_challenges > visible_items {
        let current_pos = game.challenge_selected + 1;
        format!(" {} Challenges ({}/{}) ", total_challenges, current_pos, total_challenges)
    } else {
        format!(" {} Challenges ", total_challenges)
    };

    // Add scroll arrows to title
    let has_more_above = scroll_offset > 0;
    let has_more_below = end_idx < total_challenges;

    let scroll_hint = match (has_more_above, has_more_below) {
        (true, true) => " [↑↓ scroll] ",
        (true, false) => " [↑ scroll] ",
        (false, true) => " [↓ scroll] ",
        (false, false) => "",
    };

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green))
            .title(scroll_indicator)
            .title_style(Style::default().fg(Color::Green))
            .title_bottom(Line::from(scroll_hint).style(Style::default().fg(Color::DarkGray))),
    );

    f.render_widget(list, chunks[1]);

    // Instructions
    let instructions = Line::from(vec![
        Span::styled("j/k", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" navigate | "),
        Span::styled("gg/G", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" top/bottom | "),
        Span::styled("Enter", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        Span::raw(" start | "),
        Span::styled("q", Style::default().fg(Color::Red)),
        Span::raw(" back"),
    ]);

    let instructions_widget = Paragraph::new(instructions)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Blue)));

    f.render_widget(instructions_widget, chunks[2]);
}
