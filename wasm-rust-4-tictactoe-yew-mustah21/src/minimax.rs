#[derive(PartialEq, Clone, Copy)]
pub enum GameResult {
    X,
    O,
    Draw,
}

pub fn check_winner(board: &[Option<char>; 9]) -> Option<GameResult> {
    let lines = [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ];

    for [a, b, c] in lines {
        if board[a].is_some() && board[a] == board[b] && board[a] == board[c] {
            return match board[a] {
                Some('X') => Some(GameResult::X),
                Some('O') => Some(GameResult::O),
                _ => None,
            };
        }
    }

    if board.contains(&None) {
        None
    } else {
        Some(GameResult::Draw)
    }
}

pub fn minimax(board: &mut [Option<char>; 9], depth: i32, is_maximizing: bool) -> i32 {
    if let Some(result) = check_winner(board) {
        return match result {
            GameResult::O => 10 - depth,
            GameResult::X => depth - 10,
            GameResult::Draw => 0,
        };
    }

    if is_maximizing {
        let mut best_score = i32::MIN;

        for i in 0..9 {
            if board[i].is_none() {
                board[i] = Some('O');
                let score = minimax(board, depth + 1, false);
                board[i] = None;
                best_score = best_score.max(score);
            }
        }

        best_score
    } else {
        let mut best_score = i32::MAX;

        for i in 0..9 {
            if board[i].is_none() {
                board[i] = Some('X');
                let score = minimax(board, depth + 1, true);
                board[i] = None;
                best_score = best_score.min(score);
            }
        }

        best_score
    }
}

pub fn get_best_move(board: &mut [Option<char>; 9]) -> Option<usize> {
    let mut best_score = i32::MIN;
    let mut player_move = None;

    for i in 0..9 {
        if board[i].is_none() {
            board[i] = Some('O');
            let score = minimax(board, 0, false);
            board[i] = None;

            if score > best_score {
                best_score = score;
                player_move = Some(i);
            }
        }
    }

    player_move
}
