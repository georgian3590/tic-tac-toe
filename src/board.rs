use crate::player::Player;

#[derive(Clone, Copy)]
pub struct Board {
    pub squares: [Player; 9],
}

impl Board {
    pub fn new() -> Self {
        Board {
            squares: [Player::Empty; 9],
        }
    }

    pub fn make_move(&mut self, index: usize, player: Player) -> bool {
        if index >= 9 || self.squares[index] != Player::Empty {
            return false;
        }
        self.squares[index] = player;
        true
    }

    pub fn get_available_moves(&self) -> Vec<usize> {
        (0..9)
            .filter(|&i| self.squares[i] == Player::Empty)
            .collect()
    }

    pub fn check_winner(&self) -> Option<Player> {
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

        for line in lines {
            if self.squares[line[0]] != Player::Empty
                && self.squares[line[0]] == self.squares[line[1]]
                && self.squares[line[1]] == self.squares[line[2]]
            {
                return Some(self.squares[line[0]]);
            }
        }
        None
    }

    pub fn is_full(&self) -> bool {
        self.squares.iter().all(|&s| s != Player::Empty)
    }
}
