use ratatui::{
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::game::GameState;

pub fn render(f: &mut Frame, game: &GameState) {
    let area = f.area();

    // Get current challenge
    let challenge = match game.get_current_challenge() {
        Some(c) => c,
        None => return, // No challenge loaded
    };

    let (xp_earned, rating_text) = challenge.calculate_xp(game.moves_made);
    let rating = if xp_earned == 100 {
        (rating_text, Color::Yellow, xp_earned)
    } else if xp_earned == 75 {
        (rating_text, Color::Cyan, xp_earned)
    } else if xp_earned == 50 {
        (rating_text, Color::Green, xp_earned)
    } else {
        (rating_text, Color::White, xp_earned)
    };

    let victory_text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "╔════════════════════════════════╗",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "║     CHALLENGE COMPLETED!       ║",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "╚════════════════════════════════╝",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            rating.0,
            Style::default().fg(rating.1).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("Moves: ", Style::default().fg(Color::Cyan)),
            Span::styled(
                format!("{}", game.moves_made),
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" (Optimal: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{})", challenge.optimal_moves),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("XP Earned: ", Style::default().fg(Color::Magenta)),
            Span::styled(
                format!("+{}", rating.2),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Level: ", Style::default().fg(Color::Cyan)),
            Span::styled(
                format!("{}", game.player.level),
                Style::default()
                    .fg(super::level_color(game.player.level))
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(super::xp_bar(game, 40)),
        Line::from(""),
        Line::from(""),
        Line::from(Span::styled(
            "Press ENTER to continue",
            Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
        )),
    ];

    let paragraph = Paragraph::new(victory_text)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(rating.1))
                .title(" Victory! ")
                .title_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        );

    f.render_widget(paragraph, area);
}
