use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

use super::GameState;

/// Get save file path
fn save_path() -> Result<PathBuf> {
    let mut path = dirs::config_dir()
        .or_else(|| dirs::home_dir())
        .context("Could not find config directory")?;

    path.push("vim-odyssey");
    fs::create_dir_all(&path)?;
    path.push("save.json");

    Ok(path)
}

/// Save game state to disk
pub fn save_game(game: &GameState) -> Result<()> {
    let path = save_path()?;
    let json = serde_json::to_string_pretty(game)?;
    fs::write(path, json)?;
    Ok(())
}

/// Load game state from disk
pub fn load_game() -> Result<GameState> {
    let path = save_path()?;
    let json = fs::read_to_string(path)?;
    let game: GameState = serde_json::from_str(&json)?;
    Ok(game)
}
