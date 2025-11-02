use serde::{Deserialize, Serialize};

/// Player progression and stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub level: u32,
    pub xp: u64,
    pub total_xp: u64,
    pub challenges_completed: u32,
    pub perfect_runs: u32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            name: "Adventurer".to_string(),
            level: 1,
            xp: 0,
            total_xp: 0,
            challenges_completed: 0,
            perfect_runs: 0,
        }
    }

    /// Calculate XP needed for next level (exponential curve)
    pub fn xp_for_next_level(&self) -> u64 {
        100 * (self.level as u64) + (self.level as u64 * self.level as u64 * 10)
    }

    /// Add XP and check for level up
    pub fn gain_xp(&mut self, amount: u64) -> bool {
        self.xp += amount;
        self.total_xp += amount;

        // Check for level up
        let xp_needed = self.xp_for_next_level();
        if self.xp >= xp_needed {
            self.xp -= xp_needed;
            self.level += 1;
            true // Leveled up!
        } else {
            false
        }
    }

    /// Get percentage to next level (0.0 to 1.0)
    pub fn xp_progress(&self) -> f64 {
        let xp_needed = self.xp_for_next_level();
        (self.xp as f64) / (xp_needed as f64)
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}
