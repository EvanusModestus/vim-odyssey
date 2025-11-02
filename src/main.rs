use anyhow::{Context, Result};
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::Duration;

mod game;
mod ui;
mod challenges;

use game::GameState;

fn main() -> Result<()> {
    // Check if we're in a TTY
    if !atty::is(atty::Stream::Stdout) {
        eprintln!("Error: This program must be run in an interactive terminal.");
        eprintln!("If you're running this in WSL, make sure you're using Windows Terminal or a proper terminal emulator.");
        std::process::exit(1);
    }

    // Setup terminal with detailed error messages
    if let Err(e) = enable_raw_mode() {
        eprintln!("Failed to enable raw mode: {}", e);
        eprintln!("This usually means:");
        eprintln!("  - You're not in a proper terminal");
        eprintln!("  - Your terminal doesn't support raw mode");
        eprintln!("  - You're running in WSL without a proper terminal emulator");
        eprintln!("\nTry running in Windows Terminal if you're using WSL.");
        return Err(e.into());
    }

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
        .context("Failed to enter alternate screen")?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)
        .context("Failed to create terminal")?;

    // Create game state
    let mut game = GameState::new()
        .context("Failed to create game state")?;

    // Run the game
    let res = run_game(&mut terminal, &mut game);

    // Restore terminal
    disable_raw_mode().ok();
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    ).ok();
    terminal.show_cursor().ok();

    // Save game state on exit
    if let Err(e) = game.save() {
        eprintln!("Warning: Failed to save game: {}", e);
    }

    if let Err(err) = res {
        eprintln!("Game error: {}", err);
        return Err(err);
    }

    Ok(())
}

fn run_game(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    game: &mut GameState,
) -> Result<()> {
    use crossterm::event::{self, Event};

    loop {
        // Render
        terminal.draw(|f| ui::render(f, game))?;

        // Handle input (with timeout for animations)
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                // ESC or Q on main menu = quit
                if game.should_quit() {
                    break;
                }

                // Handle input
                game.handle_key(key)?;
            }
        }

        // Update animations and timed effects
        game.update(Duration::from_millis(50))?;

        if game.should_quit() {
            break;
        }
    }

    Ok(())
}
