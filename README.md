# Vim Odyssey

An epic terminal-based adventure game that teaches advanced vim motions through interactive challenges. Master vim navigation by guiding your cursor through progressively difficult levels that teach real-world text editing skills.

## Premise

Vim Odyssey transforms the often-intimidating task of learning vim into an engaging gaming experience. Instead of memorizing commands from documentation, you'll develop muscle memory by solving navigation puzzles in a beautiful terminal UI. Each challenge is designed around a specific vim motion or concept, with actual text-based navigation that mirrors real coding scenarios.

The game features 16 carefully crafted challenges that progress from basic movements to advanced navigation techniques including paragraph jumping, screen positioning, text search, and marks.

## Features

- **Beautiful TUI Interface**: Built with ratatui for a polished terminal experience
- **16 Progressive Challenges**: From basic motions to advanced vim wizardry
- **Real Text Navigation**: Challenges use actual code and text, not abstract grids
- **Visual Feedback**: 800ms delay shows cursor landing at goal before victory screen
- **Move Counter**: Track your efficiency against optimal solutions
- **Persistent Progress**: Game state saves automatically

## Vim Motions Covered

### Basic Navigation
- `hjkl` - Cardinal movement
- `w`, `b`, `e` - Word navigation
- `0`, `^`, `$` - Line boundaries
- `gg`, `G` - Buffer boundaries

### Advanced Navigation
- `f`, `F`, `t`, `T` - Character search on line
- `;`, `,` - Repeat last search
- `%` - Matching brackets
- `*`, `#` - Word search
- `/`, `?` - Pattern search
- `n`, `N` - Next/previous search result

### Structural Navigation
- `{`, `}` - Paragraph jumping
- `H`, `M`, `L` - Screen positioning

### Marks
- `m{a-z}` - Set mark
- `` `{a-z}`` - Jump to mark
- `''` - Previous position

## Installation & Usage

### Prerequisites
- Rust toolchain (cargo)
- A proper terminal emulator (Windows Terminal recommended for WSL)

### Build and Run
```bash
# Clone the repository
cd vim-odyssey

# Build the project
cargo build --release

# Run the game
cargo run --release
```

### Controls
- **Navigation**: Use vim motions as taught in each challenge
- **ESC**: Clear current command/search buffer
- **q**: Quit to main menu (from challenges)

## Project Structure

```
src/
├── main.rs           # Entry point, terminal setup, game loop
├── game/
│   └── mod.rs        # Core game state, input handling, vim motion logic
├── challenges/
│   └── mod.rs        # All 16 challenge definitions
└── ui/
    ├── mod.rs        # UI routing
    ├── menu.rs       # Main menu screen
    ├── challenge.rs  # Challenge screen with board and instructions
    └── victory.rs    # Victory celebration screen
```

## Technical Details

- **Framework**: ratatui 0.28 for TUI rendering
- **Terminal Control**: crossterm 0.28 for input and terminal management
- **Save System**: JSON-based persistence with serde
- **Pattern Matching**: regex crate for vim search patterns
- **Error Handling**: anyhow for ergonomic error propagation

## TODO - Future Enhancements

### Testing
- [ ] Unit tests for vim motion logic (word boundaries, search, marks)
- [ ] Integration tests for challenge completion
- [ ] Test edge cases (boundary conditions, empty lines, special characters)
- [ ] Add CI/CD pipeline for automated testing

### Game Features
- [ ] More challenges (target: 30+ challenges)
- [ ] Boss battles requiring combo motions
- [ ] Time attack mode for speedrunning
- [ ] Leaderboard/stats tracking
- [ ] Achievement system
- [ ] Daily challenges

### Advanced Vim Motions
- [ ] Text objects (`iw`, `i"`, `i(`, `ap`, etc.)
- [ ] Visual mode (`v`, `V`, `Ctrl+v`)
- [ ] Operators (`d`, `c`, `y`) with motions
- [ ] Macros (`q`, `@`)
- [ ] Registers (`"a`, `"b`, etc.)
- [ ] Jump list (`Ctrl+o`, `Ctrl+i`)
- [ ] Window navigation (`Ctrl+w`)

### Polish
- [ ] Sound effects (optional, terminal beep)
- [ ] More detailed hints/tutorials
- [ ] Practice mode for specific motions
- [ ] Customizable key bindings
- [ ] Color themes
- [ ] Accessibility improvements

### Content
- [ ] Story mode with narrative progression
- [ ] Multiple difficulty levels per challenge
- [ ] Procedurally generated challenges
- [ ] Community challenge sharing
- [ ] Level editor

### Performance
- [ ] Optimize rendering for very large text files
- [ ] Reduce memory footprint
- [ ] Profile and optimize hot paths

### Documentation
- [ ] Video walkthrough of first 5 challenges
- [ ] Vim motion reference guide in-game
- [ ] Contributing guidelines
- [ ] Challenge design documentation

## License

MIT

## Author

Evan Modestus

---

**Note**: This project is functional but considered a work-in-progress. The core mechanics are solid, but there's significant room for expansion in content, features, and polish. Contributions and feedback welcome!
