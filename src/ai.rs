use crate::board::Board;
use crate::player::Player;

pub fn get_ai_move(board: &Board) -> usize {
    let available = board.get_available_moves();

    // Try to win
    for &pos in &available {
        let mut test_board = *board;
        test_board.make_move(pos, Player::AI);
        if test_board.check_winner() == Some(Player::AI) {
            return pos;
        }
    }

    // Block player from winning
    for &pos in &available {
        let mut test_board = *board;
        test_board.make_move(pos, Player::Human);
        if test_board.check_winner() == Some(Player::Human) {
            return pos;
        }
    }

    // Prefer center
    if available.contains(&4) {
        return 4;
    }

    // Prefer corners
    let corners = [0, 2, 6, 8];
    for &pos in &corners {
        if available.contains(&pos) {
            return pos;
        }
    }

    available[0]
}
