use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Challenge {
    pub id: usize,
    pub name: String,
    pub temple: String,
    pub description: String,
    pub vim_skills: Vec<String>,
    pub optimal_moves: usize,
    pub challenge_type: ChallengeType,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChallengeType {
    Movement {
        width: usize,
        height: usize,
        goal_x: usize,
        goal_y: usize,
        obstacles: Vec<(usize, usize)>,
        decorations: Vec<(usize, usize, char)>,
    },
    TextNavigation {
        text: Vec<String>,
        goal_line: usize,
        goal_col: usize,
        goal_description: String,
    },
}

impl Challenge {
    pub fn all_challenges() -> Vec<Challenge> {
        vec![
            // Challenge 1: Find a specific character in React JSX
            Challenge {
                id: 1,
                name: "JSX Bracket Hunt".to_string(),
                temple: "React Component Arena".to_string(),
                description: "Jump to the closing bracket of the className attribute".to_string(),
                vim_skills: vec!["f}".to_string()],
                optimal_moves: 1,
                hint: "Use f} to find the closing brace of className".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "<div className={styles.container} onClick={handleClick}>".to_string(),
                        "".to_string(),
                        "Task: Jump to the } after 'container' using f}".to_string(),
                        "This is WAY faster than counting words or using $!".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 32,  // Position of } after container
                    goal_description: "Closing brace".to_string(),
                },
            },

            // Challenge 2: Navigate to matching bracket
            Challenge {
                id: 2,
                name: "Bracket Matching Master".to_string(),
                temple: "Nested Code Temple".to_string(),
                description: "Jump to the closing parenthesis in this if statement".to_string(),
                vim_skills: vec!["f(".to_string(), "%".to_string()],
                optimal_moves: 2,
                hint: "Use f( to find the opening (, then % to jump to its matching )".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "if (user.isAuthenticated() && user.hasPermission('admin') && !user.isBlocked()) {".to_string(),
                        "  return true;".to_string(),
                        "}".to_string(),
                        "".to_string(),
                        "Task: Use f( to find the opening (, then % to jump to the matching )".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 78,  // Position of ) before {
                    goal_description: "Matching closing paren".to_string(),
                },
            },

            // Challenge 3: Find 'const' in TypeScript
            Challenge {
                id: 3,
                name: "TypeScript Type Hunt".to_string(),
                temple: "Type Safety Dojo".to_string(),
                description: "Jump to 'const' using character find".to_string(),
                vim_skills: vec!["fc".to_string()],
                optimal_moves: 1,
                hint: "Use fc to find the 'c' in 'const' - WAY faster than counting words!".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "type User = { id: string; name: string; }; const user: User = { id: '1', name: 'Alice' };".to_string(),
                        "".to_string(),
                        "Task: Use fc to jump to 'const'. This is much faster than counting!".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 43,  // 'c' in 'const'
                    goal_description: "The 'const' keyword".to_string(),
                },
            },

            // Challenge 4: Word search with *
            Challenge {
                id: 4,
                name: "Word Search Master".to_string(),
                temple: "Search Dojo".to_string(),
                description: "Use * to search for the word under cursor".to_string(),
                vim_skills: vec!["*".to_string()],
                optimal_moves: 1,
                hint: "Your cursor is on 'item'. Press * to jump to the NEXT 'item'!".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "const item = getById(id); if (item.active) { return item.name; }".to_string(),
                        "".to_string(),
                        "Task: Cursor starts on first 'item'. Press * to find the NEXT 'item'".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 30,  // Second 'item' in 'if (item.active)'
                    goal_description: "Second occurrence of 'item'".to_string(),
                },
            },

            // Challenge 5: Backward till motion
            Challenge {
                id: 5,
                name: "Backward Till Master".to_string(),
                temple: "Reverse Navigation Dojo".to_string(),
                description: "Use T to go backward TILL a character".to_string(),
                vim_skills: vec!["T".to_string()],
                optimal_moves: 1,
                hint: "Use T= to jump backward TILL the = sign (lands one after it)".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "let result = calculateTotal(items, tax, shipping);".to_string(),
                        "".to_string(),
                        "Task: Start at end of line. Use T= to jump backward till =".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 12,  // Position right after '=' (before the space)
                    goal_description: "After the equals sign".to_string(),
                },
            },

            // Challenge 6: Backward word search with #
            Challenge {
                id: 6,
                name: "Reverse Word Hunt".to_string(),
                temple: "Backward Search Temple".to_string(),
                description: "Use # to search backward for word under cursor".to_string(),
                vim_skills: vec!["#".to_string()],
                optimal_moves: 1,
                hint: "Cursor is on 'count'. Press # to find the PREVIOUS 'count'!".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "let count = 0; while (count < max) { count++; process(count); }".to_string(),
                        "".to_string(),
                        "Task: Cursor starts on third 'count'. Press # to find PREVIOUS 'count'".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 22,  // Second 'count' in 'while (count < max)'
                    goal_description: "Second occurrence of 'count'".to_string(),
                },
            },

            // Challenge 7: Finding capital letters
            Challenge {
                id: 7,
                name: "CamelCase Navigator".to_string(),
                temple: "Capital Letter Dojo".to_string(),
                description: "Use fP to find capital letters in function names".to_string(),
                vim_skills: vec!["fP".to_string()],
                optimal_moves: 1,
                hint: "Use fP to jump to the 'P' in 'ProfileData' - capitals are easy targets!".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "const data = await getUserProfileData(userId, includeMetadata);".to_string(),
                        "".to_string(),
                        "Task: Use fP to find the capital 'P' in 'ProfileData'".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 26,  // 'P' in 'ProfileData'
                    goal_description: "Capital P in ProfileData".to_string(),
                },
            },

            // Challenge 8: Search with / and n
            Challenge {
                id: 8,
                name: "Pattern Search Expert".to_string(),
                temple: "Advanced Search Arena".to_string(),
                description: "Use / to search for a pattern, then n to find next match".to_string(),
                vim_skills: vec!["/".to_string(), "n".to_string()],
                optimal_moves: 3,  // /, type "req", Enter, n
                hint: "Type /req then Enter to search, then press n to jump to NEXT match!".to_string(),
                challenge_type: ChallengeType::TextNavigation {
                    text: vec![
                        "const request = await fetch(url); if (!request.ok) throw new Error(request.statusText);".to_string(),
                        "".to_string(),
                        "Task: Search for 'req' with /req, then use n to find the SECOND match".to_string(),
                    ],
                    goal_line: 0,
                    goal_col: 39,  // 'r' in second 'request' (request.ok)
                    goal_description: "Second 'request'".to_string(),
                },
            },
        ]
    }

    pub fn get_challenge(id: usize) -> Option<Challenge> {
        Self::all_challenges().into_iter().find(|c| c.id == id)
    }

    pub fn calculate_xp(&self, moves_made: usize) -> (u64, &'static str) {
        let optimal = self.optimal_moves;

        if moves_made <= optimal {
            (100, "PERFECT!")
        } else if moves_made <= optimal + 5 {
            (75, "GREAT!")
        } else if moves_made <= optimal + 10 {
            (50, "GOOD")
        } else {
            (25, "Complete")
        }
    }

    pub fn has_obstacle(&self, x: usize, y: usize) -> bool {
        match &self.challenge_type {
            ChallengeType::Movement { obstacles, .. } => {
                obstacles.contains(&(x, y))
            }
            _ => false,
        }
    }

    pub fn get_decoration(&self, x: usize, y: usize) -> Option<char> {
        match &self.challenge_type {
            ChallengeType::Movement { decorations, .. } => {
                decorations.iter()
                    .find(|(dx, dy, _)| *dx == x && *dy == y)
                    .map(|(_, _, c)| *c)
            }
            _ => None,
        }
    }

    pub fn is_text_based(&self) -> bool {
        matches!(self.challenge_type, ChallengeType::TextNavigation { .. })
    }

    pub fn get_text_lines(&self) -> Option<&Vec<String>> {
        match &self.challenge_type {
            ChallengeType::TextNavigation { text, .. } => Some(text),
            _ => None,
        }
    }

    pub fn get_text_goal(&self) -> Option<(usize, usize)> {
        match &self.challenge_type {
            ChallengeType::TextNavigation { goal_line, goal_col, .. } => Some((*goal_line, *goal_col)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChallengeProgress {
    pub challenge_id: usize,
    pub completed: bool,
    pub best_moves: Option<usize>,
    pub times_completed: u32,
    pub perfect_runs: u32,
}

impl ChallengeProgress {
    pub fn new(challenge_id: usize) -> Self {
        Self {
            challenge_id,
            completed: false,
            best_moves: None,
            times_completed: 0,
            perfect_runs: 0,
        }
    }

    pub fn complete(&mut self, moves: usize, optimal: usize) {
        self.completed = true;
        self.times_completed += 1;

        if moves <= optimal {
            self.perfect_runs += 1;
        }

        if let Some(best) = self.best_moves {
            if moves < best {
                self.best_moves = Some(moves);
            }
        } else {
            self.best_moves = Some(moves);
        }
    }
}
