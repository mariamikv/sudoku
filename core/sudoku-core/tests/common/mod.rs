//! Helpers shared by the integration tests.

use std::path::Path;
use sudoku_core::{Difficulty, Game, GameStatus};

/// Opens the game in `dir` like the apps do, and starts a Medium game when
/// there is none yet (first launch or an unreadable save), the way Home's
/// New Game would. Tests of the "no game yet" state use `Game::open_seeded`.
pub fn open_game(dir: &Path, seed: u64) -> Game {
    let mut game = Game::open_seeded(dir, seed);
    if game.snapshot().status == GameStatus::NoGame {
        game.new_game(Difficulty::Medium);
    }
    game
}
