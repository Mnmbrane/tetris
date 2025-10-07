mod game;

use crate::game::*;

fn main() {
    let mut game: Game = Game::new();
    game.run();
}
