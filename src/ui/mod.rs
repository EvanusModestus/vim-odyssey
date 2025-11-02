use ratatui::{
    style::Color,
    Frame,
};

use crate::game::{GameScreen, GameState};

mod splash;
mod menu;
mod challenge_select;
mod challenge;
mod victory;

pub fn render(f: &mut Frame, game: &GameState) {
    match game.screen {
        GameScreen::Splash => splash::render(f, game),
        GameScreen::MainMenu => menu::render(f, game),
        GameScreen::ChallengeSelect => challenge_select::render(f, game),
        GameScreen::Challenge => challenge::render(f, game),
        GameScreen::Victory => victory::render(f, game),
    }
}

/// Create beautiful XP bar
pub fn xp_bar(game: &GameState, width: usize) -> String {
    let progress = game.player.xp_progress();
    let filled = (progress * width as f64) as usize;
    let empty = width - filled;

    format!(
        "[{}{}] {}%",
        "█".repeat(filled),
        "░".repeat(empty),
        (progress * 100.0) as u8
    )
}

/// Get color for level
pub fn level_color(level: u32) -> Color {
    match level {
        1..=5 => Color::Green,
        6..=10 => Color::Cyan,
        11..=20 => Color::Blue,
        21..=30 => Color::Magenta,
        _ => Color::Yellow,
    }
}
