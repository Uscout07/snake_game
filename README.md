# 🐍 Snake Game

A terminal-based Snake game built in Rust using [crossterm](https://github.com/crossterm-rs/crossterm) for cross-platform terminal control.

## Demo

```
 . . . . . . . . . . . . . . . . . . . . 
                                                . . . . . . . . . . . . . . . . . . . . 
                                                . . . . . . . . . . . . . . . ■ ■ ■ ■ ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . . ■ 
                                                . . . . . . . . . . . . . . . . . . ● ■ 
                                                Score: 19  
  ╔══════════════════════╗  
  ║      GAME OVER       ║  
  ║     Score:  19       ║  
  ╚══════════════════════╝  

```

## Features

- Smooth real-time movement with arrow key controls
- Food spawns randomly across the grid
- Snake grows when it eats food
- Wall and self-collision detection
- Centered grid in the terminal
- Game over overlay showing final score

## Controls

| Key | Action |
|-----|--------|
| `↑ ↓ ← →` | Move snake |
| `q` | Quit game |

## Requirements

- Rust (stable) — install via [rustup](https://rustup.rs)

## Running the Game

```bash
git clone https://github.com/yourusername/snake_game
cd snake_game
cargo run
```

## Dependencies

```toml
[dependencies]
crossterm = "0.27"
rand = "0.10"
```

## Project Structure

```
src/
└── main.rs   # All game logic — rendering, input, movement, collision
```

## What I Learned

This project was built as a hands-on way to learn Rust fundamentals:

- **Ownership & borrowing** — managing the snake `Vec` without cloning
- **Enums & pattern matching** — `Direction` enum with exhaustive `match`
- **Error handling** — `io::Result<()>` propagated with `?`
- **Raw terminal control** — crossterm for input polling and cursor positioning
- **Structs and the standard library** — `Vec`, `Duration`, `thread::sleep`

## How It Works

The snake is stored as `Vec<(i32, i32)>` — a list of coordinates, head first.

Every frame:
1. A new head is inserted at the front based on the current direction
2. The tail is popped — giving the illusion of movement
3. If the snake eats food, the pop is skipped — growing the snake by one

```rust
snake.insert(0, new_head);

if new_head == food {
    // skip pop → snake grows
} else {
    snake.pop();
}
```
