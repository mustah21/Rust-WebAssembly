# Assignment: Tic Tac Toe with Yew and Minimax AI

Reimplement the Tic Tac Toe game in [Yew](https://yew.rs/) and implement the AI using the minimax algorithm in Rust. Use the existing CSS and HTML structure.

⚠️ **Do not modify files in the `.github/` folder. This will result in 0 points.**

All game and UI logic must be in Rust (perhaps `src/main.rs` and `src/minimax.rs`). No JavaScript anywhere.

## Grading Breakdown

| Requirement                  | Points |
| ---------------------------- | ------ |
| Code formatting (cargo fmt)  | 1      |
| Linting (cargo clippy)       | 1      |
| WASM build (trunk release)   | 2      |
| No JS files in src directory | 2      |
| Browser integration tests    | 4      |
| **Total**                    | **10** |

## Implementation Notes

- The minimax algorithm should evaluate all possible game states recursively
- Use the `minimax` function to calculate the best score for a given board state
- The `get_best_move` function should return the index (0-8) of the optimal move
- The `check_winner` function should determine if the game has ended (win or draw)
- All game logic should be pure Rust—no JavaScript implementations of game rules or AI
