use anyhow::Result;
use crossterm::event::KeyEvent;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

use crate::challenges::{Challenge, ChallengeProgress, ChallengeType};

mod player;
mod save;

pub use player::Player;

/// Main game state machine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub screen: GameScreen,
    pub player: Player,
    #[serde(skip)]
    pub should_quit_flag: bool,

    // Animation state
    #[serde(skip)]
    pub animation_frame: usize,
    #[serde(skip)]
    pub animation_timer: Duration,

    // UI state
    pub menu_selected: usize,
    pub challenge_selected: usize,
    #[serde(skip)]
    pub challenge_scroll_offset: usize,

    // Challenge state
    pub current_challenge_id: Option<usize>,
    pub challenge_progress: HashMap<usize, ChallengeProgress>,
    pub player_x: usize,
    pub player_y: usize,
    pub moves_made: usize,
    pub challenge_completed: bool,

    // Victory delay timer to show cursor at goal before victory screen
    #[serde(skip)]
    pub victory_delay: Option<Duration>,

    // Vim command state
    #[serde(skip)]
    pub count_buffer: String,

    // Character find state for f/F/t/T and ; ,
    #[serde(skip)]
    pub waiting_for_char: Option<char>, // Waiting for char after f/F/t/T
    #[serde(skip)]
    pub last_find: Option<(char, char, bool)>, // (motion_type, target_char, forward)

    // Search state for /, ?, *, #, n, N
    #[serde(skip)]
    pub search_mode: Option<char>, // '/' for forward, '?' for backward
    #[serde(skip)]
    pub search_buffer: String, // The search pattern being typed
    #[serde(skip)]
    pub search_matches: Vec<(usize, usize)>, // (line, col) positions of all matches
    #[serde(skip)]
    pub current_match_index: Option<usize>, // Which match we're currently at
    #[serde(skip)]
    pub last_search_pattern: Option<String>, // Last search pattern for n/N
    #[serde(skip)]
    pub last_search_forward: bool, // Direction of last search (true = forward)

    // Marks state for m{a-z} and `{a-z}
    #[serde(skip)]
    pub marks: std::collections::HashMap<char, (usize, usize)>, // mark -> (line, col)
    #[serde(skip)]
    pub previous_position: Option<(usize, usize)>, // For '' jump
    #[serde(skip)]
    pub waiting_for_mark_char: Option<char>, // 'm' or '`' waiting for a-z
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameScreen {
    Splash,
    MainMenu,
    ChallengeSelect,
    Challenge,
    Victory,
}

impl GameState {
    /// Create new game or load from save
    pub fn new() -> Result<Self> {
        // Try to load save, otherwise create new game
        match save::load_game() {
            Ok(game) => Ok(game),
            Err(_) => Ok(Self::new_game()),
        }
    }

    /// Create a fresh new game
    fn new_game() -> Self {
        Self {
            screen: GameScreen::Splash,
            player: Player::new(),
            should_quit_flag: false,
            animation_frame: 0,
            animation_timer: Duration::ZERO,
            menu_selected: 0,
            challenge_selected: 0,
            challenge_scroll_offset: 0,
            current_challenge_id: None,
            challenge_progress: HashMap::new(),
            player_x: 1,
            player_y: 1,
            moves_made: 0,
            challenge_completed: false,
            victory_delay: None,
            count_buffer: String::new(),
            waiting_for_char: None,
            last_find: None,
            search_mode: None,
            search_buffer: String::new(),
            search_matches: Vec::new(),
            current_match_index: None,
            last_search_pattern: None,
            last_search_forward: true,
            marks: HashMap::new(),
            previous_position: None,
            waiting_for_mark_char: None,
        }
    }

    /// Save game to disk
    pub fn save(&self) -> Result<()> {
        save::save_game(self)
    }

    /// Check if should quit
    pub fn should_quit(&self) -> bool {
        self.should_quit_flag
    }

    /// Check if player reached goal and handle victory
    fn check_victory(&mut self, challenge: &Challenge, goal_x: usize, goal_y: usize) {
        if self.challenge_completed || self.player_x != goal_x || self.player_y != goal_y {
            return;
        }

        self.challenge_completed = true;

        // Award XP and record completion
        let (xp_earned, _rating) = challenge.calculate_xp(self.moves_made);
        self.player.gain_xp(xp_earned);
        self.player.challenges_completed += 1;
        if xp_earned == 100 {
            self.player.perfect_runs += 1;
        }

        // Update challenge progress
        let progress = self.challenge_progress
            .entry(challenge.id)
            .or_insert_with(|| ChallengeProgress::new(challenge.id));
        progress.complete(self.moves_made, challenge.optimal_moves);

        // Start victory delay to show cursor at goal before victory screen
        self.victory_delay = Some(Duration::from_millis(800));
    }

    /// Update animations and timed effects
    pub fn update(&mut self, delta: Duration) -> Result<()> {
        self.animation_timer += delta;

        // Update animation frame every 100ms
        if self.animation_timer >= Duration::from_millis(100) {
            self.animation_frame = (self.animation_frame + 1) % 8;
            self.animation_timer = Duration::ZERO;
        }

        // Handle victory delay - show cursor at goal before transitioning to victory screen
        if let Some(remaining) = self.victory_delay {
            if remaining <= delta {
                // Timer expired - transition to victory screen
                self.screen = GameScreen::Victory;
                self.victory_delay = None;
            } else {
                // Count down
                self.victory_delay = Some(remaining - delta);
            }
        }

        Ok(())
    }

    /// Handle keyboard input
    pub fn handle_key(&mut self, key: KeyEvent) -> Result<()> {
        

        match self.screen {
            GameScreen::Splash => {
                // Any key skips splash
                self.screen = GameScreen::MainMenu;
            }
            GameScreen::MainMenu => self.handle_main_menu(key)?,
            GameScreen::ChallengeSelect => self.handle_challenge_select(key)?,
            GameScreen::Challenge => self.handle_challenge(key)?,
            GameScreen::Victory => self.handle_victory(key)?,
        }

        Ok(())
    }

    fn handle_main_menu(&mut self, key: KeyEvent) -> Result<()> {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.menu_selected > 0 {
                    self.menu_selected -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.menu_selected < 2 {
                    self.menu_selected += 1;
                }
            }
            KeyCode::Enter => {
                match self.menu_selected {
                    0 => {
                        // Select Challenge
                        self.screen = GameScreen::ChallengeSelect;
                    }
                    1 => {
                        // New Game
                        *self = Self::new_game();
                        self.screen = GameScreen::MainMenu;
                    }
                    2 => {
                        // Quit
                        self.should_quit_flag = true;
                    }
                    _ => {}
                }
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit_flag = true;
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_challenge_select(&mut self, key: KeyEvent) -> Result<()> {
        use crossterm::event::KeyCode;

        let num_challenges = Challenge::all_challenges().len();
        // Approximate visible items (will be adjusted by UI based on actual height)
        let visible_items = 8;

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.challenge_selected > 0 {
                    self.challenge_selected -= 1;
                    // Scroll up if selection goes above visible area
                    if self.challenge_selected < self.challenge_scroll_offset {
                        self.challenge_scroll_offset = self.challenge_selected;
                    }
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.challenge_selected < num_challenges - 1 {
                    self.challenge_selected += 1;
                    // Scroll down if selection goes below visible area
                    if self.challenge_selected >= self.challenge_scroll_offset + visible_items {
                        self.challenge_scroll_offset = self.challenge_selected - visible_items + 1;
                    }
                }
            }
            KeyCode::Char('g') => {
                // gg - go to top
                self.challenge_selected = 0;
                self.challenge_scroll_offset = 0;
            }
            KeyCode::Char('G') => {
                // G - go to bottom
                self.challenge_selected = num_challenges - 1;
                self.challenge_scroll_offset = num_challenges.saturating_sub(visible_items);
            }
            KeyCode::Enter => {
                // Start selected challenge
                let challenge_id = self.challenge_selected + 1;
                if let Some(challenge) = Challenge::get_challenge(challenge_id) {
                    self.start_challenge(challenge);
                }
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                self.screen = GameScreen::MainMenu;
            }
            _ => {}
        }

        Ok(())
    }

    fn start_challenge(&mut self, challenge: Challenge) {
        self.current_challenge_id = Some(challenge.id);
        self.screen = GameScreen::Challenge;

        // Set starting position based on challenge type and ID
        if matches!(challenge.challenge_type, ChallengeType::TextNavigation { .. }) {
            match challenge.id {
                4 => {
                    // Challenge 4: Word search with * - start on first 'item' at position 6
                    self.player_x = 6;
                    self.player_y = 0;
                }
                5 => {
                    // Challenge 5: Backward till - start at end of line
                    self.player_x = 49;
                    self.player_y = 0;
                }
                6 => {
                    // Challenge 6: Backward word search with # - start on third 'count' at position 37
                    self.player_x = 37;
                    self.player_y = 0;
                }
                10 => {
                    // Challenge 10: { backward paragraph - start at last line
                    if let ChallengeType::TextNavigation { text, .. } = &challenge.challenge_type {
                        self.player_x = 0;
                        self.player_y = text.len().saturating_sub(1);
                    } else {
                        self.player_x = 0;
                        self.player_y = 0;
                    }
                }
                11 => {
                    // Challenge 11: H to top - start in middle
                    self.player_x = 0;
                    self.player_y = 4;
                }
                12 => {
                    // Challenge 12: M to middle - start at bottom
                    if let ChallengeType::TextNavigation { text, .. } = &challenge.challenge_type {
                        self.player_x = 0;
                        self.player_y = text.len().saturating_sub(1);
                    } else {
                        self.player_x = 0;
                        self.player_y = 0;
                    }
                }
                13 => {
                    // Challenge 13: L to bottom - start at top
                    self.player_x = 0;
                    self.player_y = 0;
                }
                19 => {
                    // Challenge 19: Backward word - start at 'return'
                    self.player_x = 40;
                    self.player_y = 0;
                }
                20 => {
                    // Challenge 20: ^ motion - start at end of line
                    self.player_x = 25;
                    self.player_y = 0;
                }
                21 => {
                    // Challenge 21: 0 motion - start in middle of line
                    self.player_x = 20;
                    self.player_y = 0;
                }
                24 => {
                    // Challenge 24: Reverse find - start at end of line
                    self.player_x = 37;
                    self.player_y = 0;
                }
                27 => {
                    // Challenge 27: Nested brackets - start at first (
                    self.player_x = 22;
                    self.player_y = 0;
                }
                _ => {
                    // All other text challenges start at (0,0)
                    self.player_x = 0;
                    self.player_y = 0;
                }
            }
        } else {
            // Grid challenges start at (1,1)
            self.player_x = 1;
            self.player_y = 1;
        }

        self.moves_made = 0;
        self.challenge_completed = false;

        // Clear marks and previous position for fresh start
        self.marks.clear();
        self.previous_position = None;
    }

    fn handle_challenge(&mut self, key: KeyEvent) -> Result<()> {
        use crossterm::event::KeyCode;
        use crate::challenges::ChallengeType;

        if self.challenge_completed {
            return Ok(());
        }

        // Get current challenge
        let challenge_id = self.current_challenge_id.unwrap_or(1);
        let challenge = Challenge::get_challenge(challenge_id).unwrap();

        // Get bounds from challenge
        let (max_x, max_y, goal_x, goal_y) = match &challenge.challenge_type {
            ChallengeType::Movement { width, height, goal_x, goal_y, .. } => {
                (*width - 1, *height - 1, *goal_x, *goal_y)
            }
            ChallengeType::TextNavigation { text, goal_line, goal_col, .. } => {
                // For text challenges, bounds are based on text content
                let max_line_len = text.iter().map(|l| l.len()).max().unwrap_or(80);
                (max_line_len.saturating_sub(1), text.len().saturating_sub(1), *goal_col, *goal_line)
            }
        };

        // Check if we're in search input mode for / or ?
        if let Some(search_char) = self.search_mode {
            match key.code {
                KeyCode::Char(c) => {
                    self.search_buffer.push(c);
                }
                KeyCode::Backspace => {
                    self.search_buffer.pop();
                }
                KeyCode::Enter => {
                    // Execute the search
                    if !self.search_buffer.is_empty() {
                        let forward = search_char == '/';
                        self.execute_search(&challenge, forward);
                        self.last_search_pattern = Some(self.search_buffer.clone());
                        self.last_search_forward = forward;
                    }
                    self.search_mode = None;
                    self.search_buffer.clear();
                }
                KeyCode::Esc => {
                    // Cancel search
                    self.search_mode = None;
                    self.search_buffer.clear();
                    self.search_matches.clear();
                    self.current_match_index = None;
                }
                _ => {}
            }
            return Ok(());
        }

        // Check if we're waiting for a mark character (m or `)
        if let Some(mark_cmd) = self.waiting_for_mark_char {
            if let KeyCode::Char(mark_char) = key.code {
                if mark_char >= 'a' && mark_char <= 'z' {
                    if mark_cmd == 'm' {
                        // Set mark
                        self.marks.insert(mark_char, (self.player_y, self.player_x));
                    } else if mark_cmd == '`' {
                        // Jump to mark
                        if let Some(&(mark_y, mark_x)) = self.marks.get(&mark_char) {
                            self.previous_position = Some((self.player_y, self.player_x));
                            self.player_y = mark_y;
                            self.player_x = mark_x;
                            self.moves_made += 1;
                        }
                    }
                } else if mark_cmd == '`' && mark_char == '\'' {
                    // `` - jump to previous position (same as '')
                    if let Some((prev_y, prev_x)) = self.previous_position {
                        let current_pos = (self.player_y, self.player_x);
                        self.player_y = prev_y;
                        self.player_x = prev_x;
                        self.previous_position = Some(current_pos);
                        self.moves_made += 1;
                    }
                }
                self.waiting_for_mark_char = None;
            } else if key.code == KeyCode::Esc {
                self.waiting_for_mark_char = None;
            }
            return Ok(());
        }

        // Check if we're waiting for a character for f/F/t/T
        if let Some(motion_char) = self.waiting_for_char {
            if let KeyCode::Char(target_char) = key.code {
                // Perform the find motion
                let count = if self.count_buffer.is_empty() {
                    1
                } else {
                    self.count_buffer.parse().unwrap_or(1)
                };
                self.count_buffer.clear();

                self.perform_find_motion(motion_char, target_char, count, &challenge);
                self.waiting_for_char = None;

                // Save this find for ; and ,
                let forward = motion_char == 'f' || motion_char == 't';
                self.last_find = Some((motion_char, target_char, forward));

                // Check if reached goal after the find motion
                self.check_victory(&challenge, goal_x, goal_y);
            } else if key.code == KeyCode::Esc {
                // Cancel the find
                self.waiting_for_char = None;
                self.count_buffer.clear();
            }
            return Ok(());
        }

        match key.code {
            // Capture digits for count (1-9, not 0 at start)
            KeyCode::Char(c) if c.is_ascii_digit() => {
                // Don't allow leading 0
                if c != '0' || !self.count_buffer.is_empty() {
                    self.count_buffer.push(c);
                }
            }
            // Basic movement commands with count
            KeyCode::Char('h') | KeyCode::Left => {
                let count = self.get_count();
                self.move_player(-1, 0, count, max_x, max_y, &challenge);
            }
            KeyCode::Char('j') | KeyCode::Down => {
                let count = self.get_count();
                self.move_player(0, 1, count, max_x, max_y, &challenge);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                let count = self.get_count();
                self.move_player(0, -1, count, max_x, max_y, &challenge);
            }
            KeyCode::Char('l') | KeyCode::Right => {
                let count = self.get_count();
                self.move_player(1, 0, count, max_x, max_y, &challenge);
            }

            // Line motions
            KeyCode::Char('$') => {
                // Go to end of line
                self.count_buffer.clear();
                let start_x = self.player_x;

                // For text challenges, go to last character of current line
                if let Some(text_lines) = challenge.get_text_lines() {
                    if self.player_y < text_lines.len() {
                        let line = &text_lines[self.player_y];
                        let line_len = line.chars().count();
                        if line_len > 0 {
                            self.player_x = line_len - 1;
                        }
                    }
                } else {
                    // Grid challenges - move right respecting obstacles
                    for new_x in (self.player_x + 1)..=max_x {
                        if challenge.has_obstacle(new_x, self.player_y) {
                            break;
                        }
                        self.player_x = new_x;
                    }
                }

                if start_x != self.player_x {
                    self.moves_made += 1;
                }
            }
            KeyCode::Char('^') | KeyCode::Char('_') => {
                // Go to first non-blank character on current line
                self.count_buffer.clear();
                let start_x = self.player_x;

                // For text challenges, find first non-whitespace
                if let Some(text_lines) = challenge.get_text_lines() {
                    if self.player_y < text_lines.len() {
                        let line = &text_lines[self.player_y];
                        let chars: Vec<char> = line.chars().collect();

                        // Find first non-whitespace character
                        for (i, &ch) in chars.iter().enumerate() {
                            if !ch.is_whitespace() {
                                self.player_x = i;
                                break;
                            }
                        }
                    }
                } else {
                    // Fallback for grid challenges - go to position 1
                    for new_x in (1..self.player_x).rev() {
                        if challenge.has_obstacle(new_x, self.player_y) {
                            break;
                        }
                        self.player_x = new_x;
                    }
                }

                if start_x != self.player_x {
                    self.moves_made += 1;
                }
            }
            KeyCode::Char('0') => {
                // Go to column 0 (if count buffer is empty)
                if self.count_buffer.is_empty() {
                    let start_x = self.player_x;

                    // Always go to position 0 (beginning of line)
                    self.player_x = 0;

                    if start_x != self.player_x {
                        self.moves_made += 1;
                    }
                } else {
                    self.count_buffer.push('0');
                }
            }

            // Vertical motions
            KeyCode::Char('G') => {
                // Go to line (with count) or last line
                let line = if self.count_buffer.is_empty() {
                    max_y
                } else {
                    let count = self.get_count();
                    count.saturating_sub(1).min(max_y)
                };
                self.player_y = line;
                self.count_buffer.clear();
                self.moves_made += 1;
            }
            KeyCode::Char('g') => {
                // Check for gg (go to top)
                if self.count_buffer == "g" {
                    self.player_y = 0;
                    self.count_buffer.clear();
                    self.moves_made += 1;
                } else {
                    self.count_buffer = "g".to_string();
                }
            }

            // Word motions - text-aware
            KeyCode::Char('w') | KeyCode::Char('W') => {
                let count = self.get_count();
                if let Some(text_lines) = challenge.get_text_lines() {
                    self.word_forward(count, text_lines);
                } else {
                    // Fallback for grid challenges
                    self.move_player(5, 0, count, max_x, max_y, &challenge);
                }
            }
            KeyCode::Char('b') | KeyCode::Char('B') => {
                let count = self.get_count();
                if let Some(text_lines) = challenge.get_text_lines() {
                    self.word_backward(count, text_lines);
                } else {
                    // Fallback for grid challenges
                    self.move_player(-5, 0, count, max_x, max_y, &challenge);
                }
            }
            KeyCode::Char('e') | KeyCode::Char('E') => {
                let count = self.get_count();
                if let Some(text_lines) = challenge.get_text_lines() {
                    self.word_end(count, text_lines);
                } else {
                    // Fallback for grid challenges
                    self.move_player(4, 0, count, max_x, max_y, &challenge);
                }
            }

            // Character find motions - f, F, t, T
            KeyCode::Char('f') => {
                // Find character forward on line
                self.waiting_for_char = Some('f');
            }
            KeyCode::Char('F') => {
                // Find character backward on line
                self.waiting_for_char = Some('F');
            }
            KeyCode::Char('t') => {
                // Till character forward (one before)
                self.waiting_for_char = Some('t');
            }
            KeyCode::Char('T') => {
                // Till character backward (one before)
                self.waiting_for_char = Some('T');
            }

            // Repeat last find motion
            KeyCode::Char(';') => {
                if let Some((motion_char, target_char, _forward)) = self.last_find {
                    let count = self.get_count();
                    self.perform_find_motion(motion_char, target_char, count, &challenge);
                }
            }
            KeyCode::Char(',') => {
                // Repeat last find in opposite direction
                if let Some((motion_char, target_char, forward)) = self.last_find {
                    let count = self.get_count();
                    // Reverse the motion
                    let reversed_char = if forward {
                        if motion_char == 'f' { 'F' } else { 'T' }
                    } else {
                        if motion_char == 'F' { 'f' } else { 't' }
                    };
                    self.perform_find_motion(reversed_char, target_char, count, &challenge);
                }
            }

            // Bracket matching
            KeyCode::Char('%') => {
                self.count_buffer.clear();
                if let Some(text_lines) = challenge.get_text_lines() {
                    self.jump_to_matching_bracket(text_lines);
                }
            }

            // Search motions
            KeyCode::Char('/') => {
                // Start forward search
                self.count_buffer.clear();
                self.search_mode = Some('/');
                self.search_buffer.clear();
            }
            KeyCode::Char('?') => {
                // Start backward search
                self.count_buffer.clear();
                self.search_mode = Some('?');
                self.search_buffer.clear();
            }
            KeyCode::Char('*') => {
                // Search for word under cursor (forward)
                self.count_buffer.clear();
                if let Some(text_lines) = challenge.get_text_lines() {
                    if let Some(word) = self.get_word_under_cursor(text_lines) {
                        self.last_search_pattern = Some(word.clone());
                        self.last_search_forward = true;
                        self.search_word(&challenge, &word, true);
                    }
                }
            }
            KeyCode::Char('#') => {
                // Search for word under cursor (backward)
                self.count_buffer.clear();
                if let Some(text_lines) = challenge.get_text_lines() {
                    if let Some(word) = self.get_word_under_cursor(text_lines) {
                        self.last_search_pattern = Some(word.clone());
                        self.last_search_forward = false;
                        self.search_word(&challenge, &word, false);
                    }
                }
            }
            KeyCode::Char('n') => {
                // Repeat last search in same direction
                self.count_buffer.clear();
                if let Some(ref pattern) = self.last_search_pattern.clone() {
                    self.search_word(&challenge, pattern, self.last_search_forward);
                }
            }
            KeyCode::Char('N') => {
                // Repeat last search in opposite direction
                self.count_buffer.clear();
                if let Some(ref pattern) = self.last_search_pattern.clone() {
                    self.search_word(&challenge, pattern, !self.last_search_forward);
                }
            }

            // Paragraph navigation
            KeyCode::Char('{') => {
                // Jump to previous paragraph (previous blank line)
                self.count_buffer.clear();
                if let Some(text_lines) = challenge.get_text_lines() {
                    self.jump_to_paragraph(text_lines, false);
                }
            }
            KeyCode::Char('}') => {
                // Jump to next paragraph (next blank line)
                self.count_buffer.clear();
                if let Some(text_lines) = challenge.get_text_lines() {
                    self.jump_to_paragraph(text_lines, true);
                }
            }

            // Screen position motions
            KeyCode::Char('H') => {
                // Jump to top of visible area (line 0)
                self.count_buffer.clear();
                self.player_y = 0;
                self.moves_made += 1;
            }
            KeyCode::Char('M') => {
                // Jump to middle of visible area
                self.count_buffer.clear();
                self.player_y = max_y / 2;
                self.moves_made += 1;
            }
            KeyCode::Char('L') => {
                // Jump to bottom of visible area
                self.count_buffer.clear();
                self.player_y = max_y;
                self.moves_made += 1;
            }

            // Marks
            KeyCode::Char('m') => {
                // Set mark - wait for a-z
                self.waiting_for_mark_char = Some('m');
            }
            KeyCode::Char('`') => {
                // Jump to mark - wait for a-z or '
                self.waiting_for_mark_char = Some('`');
            }
            KeyCode::Char('\'') if self.count_buffer.is_empty() => {
                // '' - jump to previous position
                if let Some((prev_y, prev_x)) = self.previous_position {
                    let current_pos = (self.player_y, self.player_x);
                    self.player_y = prev_y;
                    self.player_x = prev_x;
                    self.previous_position = Some(current_pos);
                    self.moves_made += 1;
                }
            }

            // Half page motions
            KeyCode::Char('d') if self.count_buffer.ends_with("Ctrl+") => {
                // Ctrl+d - half page down
                self.count_buffer.clear();
                let jump = (max_y / 2).max(1);
                self.move_player(0, jump as i32, 1, max_x, max_y, &challenge);
            }
            KeyCode::Char('u') if self.count_buffer.ends_with("Ctrl+") => {
                // Ctrl+u - half page up
                self.count_buffer.clear();
                let jump = (max_y / 2).max(1);
                self.move_player(0, -(jump as i32), 1, max_x, max_y, &challenge);
            }

            KeyCode::Char('q') => {
                self.screen = GameScreen::ChallengeSelect;
                self.count_buffer.clear();
            }
            KeyCode::Esc => {
                // ESC clears count buffer (like vim!)
                self.count_buffer.clear();
            }
            _ => {
                // Unknown key - might be typo, clear buffer
                if !self.count_buffer.is_empty() && !key.code.to_string().chars().next().unwrap_or(' ').is_ascii_digit() {
                    self.count_buffer.clear();
                }
            }
        }

        // Check if reached goal
        self.check_victory(&challenge, goal_x, goal_y);

        Ok(())
    }

    fn handle_victory(&mut self, key: KeyEvent) -> Result<()> {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Enter => {
                self.screen = GameScreen::ChallengeSelect;
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                self.screen = GameScreen::ChallengeSelect;
            }
            _ => {}
        }

        Ok(())
    }

    /// Get current challenge
    pub fn get_current_challenge(&self) -> Option<Challenge> {
        self.current_challenge_id.and_then(|id| Challenge::get_challenge(id))
    }

    /// Get count from buffer, default to 1
    fn get_count(&mut self) -> usize {
        let count = if self.count_buffer.is_empty() {
            1
        } else {
            self.count_buffer.parse().unwrap_or(1)
        };
        self.count_buffer.clear();
        count
    }

    /// Move player in a direction with count, respecting obstacles
    fn move_player(&mut self, dx: i32, dy: i32, count: usize, max_x: usize, max_y: usize, challenge: &Challenge) {
        let start_x = self.player_x;
        let start_y = self.player_y;

        // Apply movement count times, stop at obstacles
        for _ in 0..count {
            let new_x = (self.player_x as i32 + dx).max(0).min(max_x as i32) as usize;
            let new_y = (self.player_y as i32 + dy).max(0).min(max_y as i32) as usize;

            // Check if new position is valid (not an obstacle)
            if challenge.has_obstacle(new_x, new_y) {
                // Hit a wall, stop here
                break;
            }

            self.player_x = new_x;
            self.player_y = new_y;
        }

        // Only count this as ONE move, not count moves (like vim)
        if start_x != self.player_x || start_y != self.player_y {
            self.moves_made += 1;
        }
    }

    /// Helper to check if character is a word character (alphanumeric or underscore)
    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    /// Move forward to start of next word (w motion)
    fn word_forward(&mut self, count: usize, text_lines: &[String]) {
        let start_x = self.player_x;
        let start_y = self.player_y;

        for _ in 0..count {
            if self.player_y >= text_lines.len() {
                break;
            }

            let current_line = &text_lines[self.player_y];
            let chars: Vec<char> = current_line.chars().collect();

            // If we're at end of line, go to start of next line
            if self.player_x >= chars.len() {
                if self.player_y + 1 < text_lines.len() {
                    self.player_y += 1;
                    self.player_x = 0;

                    // Skip leading whitespace on new line
                    let next_line = &text_lines[self.player_y];
                    let next_chars: Vec<char> = next_line.chars().collect();
                    while self.player_x < next_chars.len() && next_chars[self.player_x].is_whitespace() {
                        self.player_x += 1;
                    }
                }
                continue;
            }

            // Skip current word if we're on one
            while self.player_x < chars.len() && Self::is_word_char(chars[self.player_x]) {
                self.player_x += 1;
            }

            // Skip whitespace
            while self.player_x < chars.len() && chars[self.player_x].is_whitespace() {
                self.player_x += 1;
            }

            // If we hit end of line, go to next line
            if self.player_x >= chars.len() && self.player_y + 1 < text_lines.len() {
                self.player_y += 1;
                self.player_x = 0;

                // Skip leading whitespace on new line
                let next_line = &text_lines[self.player_y];
                let next_chars: Vec<char> = next_line.chars().collect();
                while self.player_x < next_chars.len() && next_chars[self.player_x].is_whitespace() {
                    self.player_x += 1;
                }
            }
        }

        if start_x != self.player_x || start_y != self.player_y {
            self.moves_made += 1;
        }
    }

    /// Move backward to start of previous word (b motion)
    fn word_backward(&mut self, count: usize, text_lines: &[String]) {
        let start_x = self.player_x;
        let start_y = self.player_y;

        for _ in 0..count {
            if self.player_y >= text_lines.len() {
                break;
            }

            let current_line = &text_lines[self.player_y];
            let chars: Vec<char> = current_line.chars().collect();

            // If we're at start of line, go to end of previous line
            if self.player_x == 0 {
                if self.player_y > 0 {
                    self.player_y -= 1;
                    let prev_line = &text_lines[self.player_y];
                    let prev_chars: Vec<char> = prev_line.chars().collect();
                    self.player_x = prev_chars.len().saturating_sub(1);
                }
                continue;
            }

            // Move back one position
            self.player_x = self.player_x.saturating_sub(1);

            // Skip whitespace backwards
            while self.player_x > 0 && chars[self.player_x].is_whitespace() {
                self.player_x -= 1;
            }

            // Skip word backwards to find start
            while self.player_x > 0 && Self::is_word_char(chars[self.player_x.saturating_sub(1)]) {
                self.player_x -= 1;
            }
        }

        if start_x != self.player_x || start_y != self.player_y {
            self.moves_made += 1;
        }
    }

    /// Move to end of current/next word (e motion)
    fn word_end(&mut self, count: usize, text_lines: &[String]) {
        let start_x = self.player_x;
        let start_y = self.player_y;

        for _ in 0..count {
            if self.player_y >= text_lines.len() {
                break;
            }

            let current_line = &text_lines[self.player_y];
            let chars: Vec<char> = current_line.chars().collect();

            // If we're at end of line, go to next line
            if self.player_x >= chars.len() {
                if self.player_y + 1 < text_lines.len() {
                    self.player_y += 1;
                    self.player_x = 0;
                }
                continue;
            }

            // Move forward one if we're at end of a word
            if self.player_x < chars.len() && Self::is_word_char(chars[self.player_x]) {
                self.player_x += 1;
            }

            // Skip whitespace
            while self.player_x < chars.len() && chars[self.player_x].is_whitespace() {
                self.player_x += 1;
            }

            // Move to end of word
            while self.player_x < chars.len() && Self::is_word_char(chars[self.player_x]) {
                self.player_x += 1;
            }

            // Position at last character of word (e motion lands ON the last char)
            if self.player_x > 0 {
                self.player_x -= 1;
            }
        }

        if start_x != self.player_x || start_y != self.player_y {
            self.moves_made += 1;
        }
    }

    /// Perform character find motion (f/F/t/T)
    fn perform_find_motion(&mut self, motion_char: char, target_char: char, count: usize, challenge: &Challenge) {
        let text_lines = match challenge.get_text_lines() {
            Some(lines) => lines,
            None => return,
        };

        if self.player_y >= text_lines.len() {
            return;
        }

        let start_x = self.player_x;
        let line = &text_lines[self.player_y];
        let chars: Vec<char> = line.chars().collect();

        for _ in 0..count {
            match motion_char {
                'f' => {
                    // Find forward
                    for i in (self.player_x + 1)..chars.len() {
                        if chars[i] == target_char {
                            self.player_x = i;
                            break;
                        }
                    }
                }
                'F' => {
                    // Find backward
                    for i in (0..self.player_x).rev() {
                        if chars[i] == target_char {
                            self.player_x = i;
                            break;
                        }
                    }
                }
                't' => {
                    // Till forward (one before)
                    for i in (self.player_x + 1)..chars.len() {
                        if chars[i] == target_char {
                            self.player_x = i.saturating_sub(1);
                            break;
                        }
                    }
                }
                'T' => {
                    // Till backward (one after)
                    for i in (0..self.player_x).rev() {
                        if chars[i] == target_char {
                            self.player_x = (i + 1).min(chars.len().saturating_sub(1));
                            break;
                        }
                    }
                }
                _ => {}
            }
        }

        if start_x != self.player_x {
            self.moves_made += 1;
        }
    }

    /// Jump to matching bracket (% motion)
    fn jump_to_matching_bracket(&mut self, text_lines: &[String]) {
        if self.player_y >= text_lines.len() {
            return;
        }

        let line = &text_lines[self.player_y];
        let chars: Vec<char> = line.chars().collect();

        if self.player_x >= chars.len() {
            return;
        }

        let current_char = chars[self.player_x];

        // Check if current character is a bracket
        let (is_open, bracket_type) = match current_char {
            '(' => (true, 0),
            ')' => (false, 0),
            '[' => (true, 1),
            ']' => (false, 1),
            '{' => (true, 2),
            '}' => (false, 2),
            _ => return, // Not on a bracket
        };

        let open_brackets = ['(', '[', '{'];
        let close_brackets = [')', ']', '}'];

        if is_open {
            // Search forward for matching close bracket
            let mut depth = 1;
            let mut found = false;

            // Search on current line first
            for i in (self.player_x + 1)..chars.len() {
                if chars[i] == open_brackets[bracket_type] {
                    depth += 1;
                } else if chars[i] == close_brackets[bracket_type] {
                    depth -= 1;
                    if depth == 0 {
                        self.player_x = i;
                        found = true;
                        break;
                    }
                }
            }

            // Continue to next lines if not found
            if !found {
                for line_idx in (self.player_y + 1)..text_lines.len() {
                    let next_line = &text_lines[line_idx];
                    let next_chars: Vec<char> = next_line.chars().collect();

                    for (i, &ch) in next_chars.iter().enumerate() {
                        if ch == open_brackets[bracket_type] {
                            depth += 1;
                        } else if ch == close_brackets[bracket_type] {
                            depth -= 1;
                            if depth == 0 {
                                self.player_y = line_idx;
                                self.player_x = i;
                                found = true;
                                break;
                            }
                        }
                    }

                    if found {
                        break;
                    }
                }
            }

            if found {
                self.moves_made += 1;
            }
        } else {
            // Search backward for matching open bracket
            let mut depth = 1;
            let mut found = false;

            // Search on current line first
            for i in (0..self.player_x).rev() {
                if chars[i] == close_brackets[bracket_type] {
                    depth += 1;
                } else if chars[i] == open_brackets[bracket_type] {
                    depth -= 1;
                    if depth == 0 {
                        self.player_x = i;
                        found = true;
                        break;
                    }
                }
            }

            // Continue to previous lines if not found
            if !found {
                for line_idx in (0..self.player_y).rev() {
                    let prev_line = &text_lines[line_idx];
                    let prev_chars: Vec<char> = prev_line.chars().collect();

                    for i in (0..prev_chars.len()).rev() {
                        if prev_chars[i] == close_brackets[bracket_type] {
                            depth += 1;
                        } else if prev_chars[i] == open_brackets[bracket_type] {
                            depth -= 1;
                            if depth == 0 {
                                self.player_y = line_idx;
                                self.player_x = i;
                                found = true;
                                break;
                            }
                        }
                    }

                    if found {
                        break;
                    }
                }
            }

            if found {
                self.moves_made += 1;
            }
        }
    }

    /// Get the word under the cursor for * and # searches
    fn get_word_under_cursor(&self, text_lines: &[String]) -> Option<String> {
        if self.player_y >= text_lines.len() {
            return None;
        }

        let line = &text_lines[self.player_y];
        let chars: Vec<char> = line.chars().collect();

        if self.player_x >= chars.len() {
            return None;
        }

        // Check if cursor is on a word character
        let current_char = chars[self.player_x];
        if !current_char.is_alphanumeric() && current_char != '_' {
            return None;
        }

        // Find start of word
        let mut start = self.player_x;
        while start > 0 && (chars[start - 1].is_alphanumeric() || chars[start - 1] == '_') {
            start -= 1;
        }

        // Find end of word
        let mut end = self.player_x;
        while end < chars.len() - 1 && (chars[end + 1].is_alphanumeric() || chars[end + 1] == '_') {
            end += 1;
        }

        let word: String = chars[start..=end].iter().collect();
        Some(word)
    }

    /// Execute search for / and ? with typed pattern
    fn execute_search(&mut self, challenge: &Challenge, forward: bool) {
        let text_lines = match challenge.get_text_lines() {
            Some(lines) => lines,
            None => return,
        };

        // Find all matches of the search pattern
        self.search_matches.clear();
        for (line_idx, line) in text_lines.iter().enumerate() {
            let line_lower = line.to_lowercase();
            let pattern_lower = self.search_buffer.to_lowercase();

            // Simple substring search
            let mut start = 0;
            while let Some(pos) = line_lower[start..].find(&pattern_lower) {
                let actual_pos = start + pos;
                self.search_matches.push((line_idx, actual_pos));
                start = actual_pos + 1;
            }
        }

        if self.search_matches.is_empty() {
            return;
        }

        // Find the next match from current position
        let current_pos = (self.player_y, self.player_x);

        if forward {
            // Find first match after current position
            for (i, &(y, x)) in self.search_matches.iter().enumerate() {
                if (y, x) > current_pos {
                    self.current_match_index = Some(i);
                    self.player_y = y;
                    self.player_x = x;
                    self.moves_made += 1;
                    return;
                }
            }
            // Wrap to first match
            if let Some(&(y, x)) = self.search_matches.first() {
                self.current_match_index = Some(0);
                self.player_y = y;
                self.player_x = x;
                self.moves_made += 1;
            }
        } else {
            // Find first match before current position
            for (i, &(y, x)) in self.search_matches.iter().enumerate().rev() {
                if (y, x) < current_pos {
                    self.current_match_index = Some(i);
                    self.player_y = y;
                    self.player_x = x;
                    self.moves_made += 1;
                    return;
                }
            }
            // Wrap to last match
            if let Some(&(y, x)) = self.search_matches.last() {
                self.current_match_index = Some(self.search_matches.len() - 1);
                self.player_y = y;
                self.player_x = x;
                self.moves_made += 1;
            }
        }
    }

    /// Search for a word/pattern (used by *, #, n, N)
    fn search_word(&mut self, challenge: &Challenge, pattern: &str, forward: bool) {
        let text_lines = match challenge.get_text_lines() {
            Some(lines) => lines,
            None => return,
        };

        // Find all matches of the pattern
        self.search_matches.clear();
        for (line_idx, line) in text_lines.iter().enumerate() {
            let line_lower = line.to_lowercase();
            let pattern_lower = pattern.to_lowercase();

            let mut start = 0;
            while let Some(pos) = line_lower[start..].find(&pattern_lower) {
                let actual_pos = start + pos;
                self.search_matches.push((line_idx, actual_pos));
                start = actual_pos + 1;
            }
        }

        if self.search_matches.is_empty() {
            return;
        }

        // Find the next match from current position
        let current_pos = (self.player_y, self.player_x);

        if forward {
            // Find first match after current position
            for (i, &(y, x)) in self.search_matches.iter().enumerate() {
                if (y, x) > current_pos {
                    self.current_match_index = Some(i);
                    self.player_y = y;
                    self.player_x = x;
                    self.moves_made += 1;
                    return;
                }
            }
            // Wrap to first match
            if let Some(&(y, x)) = self.search_matches.first() {
                self.current_match_index = Some(0);
                self.player_y = y;
                self.player_x = x;
                self.moves_made += 1;
            }
        } else {
            // Find first match before current position
            for (i, &(y, x)) in self.search_matches.iter().enumerate().rev() {
                if (y, x) < current_pos {
                    self.current_match_index = Some(i);
                    self.player_y = y;
                    self.player_x = x;
                    self.moves_made += 1;
                    return;
                }
            }
            // Wrap to last match
            if let Some(&(y, x)) = self.search_matches.last() {
                self.current_match_index = Some(self.search_matches.len() - 1);
                self.player_y = y;
                self.player_x = x;
                self.moves_made += 1;
            }
        }
    }

    /// Jump to paragraph (blank line) - forward or backward
    fn jump_to_paragraph(&mut self, text_lines: &[String], forward: bool) {
        let current_line = self.player_y;

        if forward {
            // Search forward for next blank line
            for i in (current_line + 1)..text_lines.len() {
                if text_lines[i].trim().is_empty() {
                    self.player_y = i;
                    self.player_x = 0;
                    self.moves_made += 1;
                    return;
                }
            }
            // If no blank line found, go to end
            if current_line < text_lines.len() - 1 {
                self.player_y = text_lines.len() - 1;
                self.player_x = 0;
                self.moves_made += 1;
            }
        } else {
            // Search backward for previous blank line
            for i in (0..current_line).rev() {
                if text_lines[i].trim().is_empty() {
                    self.player_y = i;
                    self.player_x = 0;
                    self.moves_made += 1;
                    return;
                }
            }
            // If no blank line found, go to beginning
            if current_line > 0 {
                self.player_y = 0;
                self.player_x = 0;
                self.moves_made += 1;
            }
        }
    }
}
