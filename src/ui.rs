use std::io::{self, Write};
use crate::board::Board;
use crate::player::Player;

pub fn display_board(board: &Board) {
    println!("\n");
    for row in 0..3 {
        print!(" ");
        for col in 0..3 {
            let idx = row * 3 + col;
            let symbol = match board.squares[idx] {
                Player::Human => "X",
                Player::AI => "O",
                Player::Empty => &(idx + 1).to_string(),
            };
            print!(" {} ", symbol);
            if col < 2 {
                print!("|");
            }
        }
        println!();
        if row < 2 {
            println!(" -----------");
        }
    }
    println!();
}

pub fn get_player_move() -> usize {
    loop {
        print!("Your move (1-9): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        if let Ok(pos) = input.trim().parse::<usize>() {
            if pos >= 1 && pos <= 9 {
                return pos - 1;
            }
        }
        println!("Invalid move. Try again.");
    }
}

pub fn display_welcome() {
    println!("Welcome to Tic Tac Toe!");
    println!("You are X, AI is O");
    println!("Enter a number 1-9 to make your move\n");
}

pub fn display_result(winner: Option<Player>, is_full: bool) {
    match winner {
        Some(Player::Human) => println!("You win! 🎉"),
        Some(Player::AI) => println!("AI wins!"),
        Some(Player::Empty) => unreachable!(),
        None => {
            if is_full {
                println!("It's a draw!");
            }
        }
    }
}
