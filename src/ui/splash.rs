use ratatui::{
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::game::GameState;

pub fn render(f: &mut Frame, _game: &GameState) {
    let area = f.area();

    let ascii_art = vec![
        "██╗   ██╗██╗███╗   ███╗",
        "██║   ██║██║████╗ ████║",
        "██║   ██║██║██╔████╔██║",
        "╚██╗ ██╔╝██║██║╚██╔╝██║",
        " ╚████╔╝ ██║██║ ╚═╝ ██║",
        "  ╚═══╝  ╚═╝╚═╝     ╚═╝",
        "",
        "    ╔═══════════════════╗",
        "    ║   O D Y S S E Y   ║",
        "    ╚═══════════════════╝",
        "",
        "  An Epic Vim Learning Adventure",
        "",
        "    Press ANY KEY to begin...",
    ];

    let color = Color::Cyan;
    let lines: Vec<Line> = ascii_art
        .iter()
        .map(|s| {
            Line::from(Span::styled(
                *s,
                Style::default()
                    .fg(color)
                    .add_modifier(Modifier::BOLD),
            ))
        })
        .collect();

    let paragraph = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta))
                .title(" Welcome ")
                .title_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        );

    f.render_widget(paragraph, area);
}
