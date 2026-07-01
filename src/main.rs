mod player;
mod board;
mod ai;
mod ui;
mod game;

use game::Game;

fn main() {
    let mut game = Game::new();
    game.play();
}
