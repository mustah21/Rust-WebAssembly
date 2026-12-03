use gloo_timers::callback::Timeout;
use yew::prelude::*;

use crate::minimax::{check_winner, get_best_move, GameResult};

#[derive(Clone, PartialEq, Default)]
struct Scores {
    x: i32,
    o: i32,
    draw: i32,
}

#[derive(Clone, Copy, PartialEq)]
struct LiquidPos {
    x: f64,
    y: f64,
}

impl Default for LiquidPos {
    fn default() -> Self {
        LiquidPos { x: 50.0, y: 50.0 }
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let board = use_state(|| [None::<char>; 9]);
    let is_x_next = use_state(|| true);
    let scores = use_state(Scores::default);
    let liquid_pos = use_state(LiquidPos::default);
    let announcement = use_state(String::new);

    let winner = check_winner(&board);
    let is_game_over = winner.is_some();

    // Handle AI turn
    {
        let board = board.clone();
        let is_x_next = is_x_next.clone();
        let liquid_pos = liquid_pos.clone();

        use_effect_with((*is_x_next, is_game_over, *board), move |_| {
            let mut timeout_handle = None;

            if !*is_x_next && !is_game_over {
                let board_for_ai = *board;
                let board = board.clone();
                let is_x_next = is_x_next.clone();
                let liquid_pos = liquid_pos.clone();

                let timeout = Timeout::new(600, move || {
                    let mut board_copy = board_for_ai;
                    if let Some(mv) = get_best_move(&mut board_copy) {
                        let mut new_board = *board;
                        new_board[mv] = Some('O');
                        board.set(new_board);
                        is_x_next.set(true);

                        let row = mv / 3;
                        let col = mv % 3;
                        liquid_pos.set(LiquidPos {
                            x: 20.0 + (col as f64) * 30.0,
                            y: 20.0 + (row as f64) * 30.0,
                        });
                    }
                });
                timeout_handle = Some(timeout);
            }

            move || {
                if let Some(t) = timeout_handle {
                    t.cancel();
                }
            }
        });
    }

    // Handle score updates
    {
        let scores = scores.clone();
        let announcement = announcement.clone();

        use_effect_with(winner, move |winner| {
            if let Some(result) = winner {
                let mut new_scores = (*scores).clone();
                match result {
                    GameResult::X => new_scores.x += 1,
                    GameResult::O => new_scores.o += 1,
                    GameResult::Draw => new_scores.draw += 1,
                }
                scores.set(new_scores);

                announcement.set(match result {
                    GameResult::Draw => "It's a draw!".to_string(),
                    GameResult::X => "Player X wins!".to_string(),
                    GameResult::O => "Player O wins!".to_string(),
                });
            }
            || ()
        });
    }

    let make_move = {
        let board = board.clone();
        let is_x_next = is_x_next.clone();
        let liquid_pos = liquid_pos.clone();

        Callback::from(move |i: usize| {
            if board[i].is_some() || winner.is_some() {
                return;
            }

            let mut new_board = *board;
            new_board[i] = Some(if *is_x_next { 'X' } else { 'O' });
            board.set(new_board);
            is_x_next.set(!*is_x_next);

            let row = i / 3;
            let col = i % 3;
            liquid_pos.set(LiquidPos {
                x: 20.0 + (col as f64) * 30.0,
                y: 20.0 + (row as f64) * 30.0,
            });
        })
    };

    let reset_game = {
        let board = board.clone();
        let is_x_next = is_x_next.clone();
        let announcement = announcement.clone();

        Callback::from(move |_| {
            board.set([None; 9]);
            is_x_next.set(true);
            announcement.set("New game started".to_string());
        })
    };

    let status_msg = if is_game_over {
        match winner {
            Some(GameResult::Draw) => "Draw!".to_string(),
            Some(GameResult::X) => "X Wins!".to_string(),
            Some(GameResult::O) => "O Wins!".to_string(),
            None => String::new(),
        }
    } else if *is_x_next {
        "Your Turn".to_string()
    } else {
        "AI Thinking...".to_string()
    };

    let style = format!("--x: {}%; --y: {}%", liquid_pos.x, liquid_pos.y);

    html! {
        <div class="app-container" style={style}>
            <div class="liquid-bg" aria-hidden="true" />

            <header class="score-board">
                <div class="score-item">
                    <span>{"You (X)"}</span>
                    <span class="score-value">{scores.x}</span>
                </div>
                <div class="score-item">
                    <span>{"Draws"}</span>
                    <span class="score-value">{scores.draw}</span>
                </div>
                <div class="score-item">
                    <span>{"AI (O)"}</span>
                    <span class="score-value">{scores.o}</span>
                </div>
            </header>

            <div role="status" aria-live="polite" class="sr-only">
                {(*announcement).clone()}
            </div>

            <main class="board" role="grid" aria-label="Tic Tac Toe Board">
                { for board.iter().enumerate().map(|(i, cell)| {
                    let cell_char = *cell;
                    let cell_class = match cell_char {
                        Some('X') => "cell x",
                        Some('O') => "cell o",
                        _ => "cell",
                    };
                    let label = match cell_char {
                        Some(c) => format!("Cell {}, {}", i + 1, c),
                        None => format!("Cell {}, empty", i + 1),
                    };
                    let disabled = cell_char.is_some() || !*is_x_next || is_game_over;
                    let on_click = {
                        let make_move = make_move.clone();
                        Callback::from(move |_| make_move.emit(i))
                    };

                    html! {
                        <button
                            key={i}
                            class={cell_class}
                            onclick={on_click}
                            disabled={disabled}
                            aria-label={label}
                        >
                            { cell_char.map(|c| c.to_string()).unwrap_or_default() }
                        </button>
                    }
                }) }
            </main>

            <div class="status-msg" aria-live="polite">
                { status_msg }
            </div>

            <button
                class="reset-btn"
                onclick={reset_game}
                disabled={!is_game_over}
                aria-label="Reset Game"
            >
                {"Play Again"}
            </button>
        </div>
    }
}
