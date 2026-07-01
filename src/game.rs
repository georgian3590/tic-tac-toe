use crate::board::Board;
use crate::player::Player;
use crate::ai::get_ai_move;
use crate::ui::{display_board, get_player_move, display_welcome, display_result};

pub struct Game {
    board: Board,
}

impl Game {
    pub fn new() -> Self {
        Game {
            board: Board::new(),
        }
    }

    pub fn play(&mut self) {
        display_welcome();

        loop {
            display_board(&self.board);

            // Player's turn
            let pos = get_player_move();
            self.board.make_move(pos, Player::Human);

            if let Some(winner) = self.board.check_winner() {
                display_board(&self.board);
                display_result(Some(winner), false);
                break;
            }

            if self.board.is_full() {
                display_board(&self.board);
                display_result(None, true);
                break;
            }

            // AI's turn
            println!("AI is thinking...");
            let ai_pos = get_ai_move(&self.board);
            self.board.make_move(ai_pos, Player::AI);

            if let Some(winner) = self.board.check_winner() {
                display_board(&self.board);
                display_result(Some(winner), false);
                break;
            }

            if self.board.is_full() {
                display_board(&self.board);
                display_result(None, true);
                break;
            }
        }
    }
}
