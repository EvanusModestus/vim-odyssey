use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::game::GameState;

pub fn render(f: &mut Frame, game: &GameState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(10),
            Constraint::Min(10),
            Constraint::Length(5),
        ])
        .split(f.area());

    // Title
    let title = vec![
        Line::from(""),
        Line::from(Span::styled(
            "╔══════════════════════════════╗",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "║   VIM ODYSSEY - Main Menu   ║",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "╚══════════════════════════════╝",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
    ];

    let title_widget = Paragraph::new(title).alignment(Alignment::Center);
    f.render_widget(title_widget, chunks[0]);

    // Menu items
    let menu_items = vec![
        "Select Challenge",
        "New Game",
        "Quit",
    ];

    let items: Vec<ListItem> = menu_items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let style = if i == game.menu_selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let prefix = if i == game.menu_selected { "⮞ " } else { "  " };
            ListItem::new(format!("{}{}", prefix, item)).style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green))
            .title(" Menu ")
            .title_style(Style::default().fg(Color::Green)),
    );

    f.render_widget(list, chunks[1]);

    // Player stats
    let xp_bar = super::xp_bar(game, 30);
    let stats = vec![
        Line::from(vec![
            Span::styled("Level: ", Style::default().fg(Color::Yellow)),
            Span::styled(
                format!("{}", game.player.level),
                Style::default()
                    .fg(super::level_color(game.player.level))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  |  "),
            Span::styled("XP: ", Style::default().fg(Color::Cyan)),
            Span::raw(&xp_bar),
        ]),
        Line::from(vec![
            Span::styled("hjkl to navigate | Enter to select | q to quit", Style::default().fg(Color::Gray)),
        ]),
    ];

    let stats_widget = Paragraph::new(stats)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Blue)));

    f.render_widget(stats_widget, chunks[2]);
}
