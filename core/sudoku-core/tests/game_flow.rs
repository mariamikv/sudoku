//! End-to-end flows through `Game`, including "close and reopen the app".

mod common;
use common::open_game;
use sudoku_core::{grade, Board, Difficulty, Game, GameAction, GameStatus};

fn first_empty(game: &Game) -> u8 {
    game.snapshot().cells.iter().position(|&v| v == 0).unwrap() as u8
}

fn correct_digit(game: &Game, i: u8) -> u8 {
    game.session().solution()[usize::from(i)]
}

fn wrong_digit(game: &Game, i: u8) -> u8 {
    nth_wrong_digit(game, i, 1)
}

/// The `k`-th wrong digit (k = 1..=8) for cell `i`. Entering the same wrong
/// digit twice counts only once, so losing needs three different ones.
fn nth_wrong_digit(game: &Game, i: u8, k: u8) -> u8 {
    (correct_digit(game, i) - 1 + k) % 9 + 1
}

/// Makes three different mistakes in cell `i`.
fn three_mistakes(game: &mut Game, i: u8) {
    game.select(i);
    for k in 1..=3 {
        game.enter(nth_wrong_digit(game, i, k));
    }
}

#[test]
fn new_games_are_graded_medium() {
    // Until the level picker lands (task 3.x), every game is Medium, and the
    // technique grader must agree.
    for seed in 0..5 {
        let dir = tempfile::tempdir().unwrap();
        let game = open_game(dir.path(), seed);
        let board = Board::from_cells(game.session().puzzle()).unwrap();
        assert_eq!(
            grade(&board).difficulty,
            Some(Difficulty::Medium),
            "seed {seed}"
        );
    }
}

#[test]
fn first_launch_has_no_game_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let game = Game::open_seeded(dir.path(), 1);
    let s = game.snapshot();
    assert_eq!(s.status, GameStatus::NoGame);
    assert_eq!(s.actions, vec![GameAction::NewGame]);
    assert!(!dir.path().join("game.json").exists());

    // The first game is saved as soon as it starts.
    let mut game = game;
    game.new_game(Difficulty::Easy);
    assert!(dir.path().join("game.json").exists());
    assert!(game.last_save_error().is_none());
}

#[test]
fn reopen_restores_progress() {
    let dir = tempfile::tempdir().unwrap();
    let (cells, mistakes) = {
        let mut game = open_game(dir.path(), 2);
        for _ in 0..20 {
            let i = first_empty(&game);
            game.select(i);
            game.enter(correct_digit(&game, i));
        }
        let i = first_empty(&game);
        game.select(i);
        game.enter(wrong_digit(&game, i));
        let s = game.snapshot();
        (s.cells, s.mistakes)
    }; // "app closed"

    let game = open_game(dir.path(), 999);
    let s = game.snapshot();
    assert_eq!(s.cells, cells);
    assert_eq!(s.mistakes, mistakes);
    assert_eq!(s.mistakes, 1);
    assert_eq!(s.status, GameStatus::Playing);
}

#[test]
fn erase_clears_the_wrong_digit() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 11);
    let i = first_empty(&game);
    game.select(i);
    game.enter(wrong_digit(&game, i));
    let s = game.erase();
    assert_eq!(s.cells[usize::from(i)], 0);
    assert!(!s.wrong[usize::from(i)]);
    assert_eq!(s.mistakes, 1);
    assert!(game.last_save_error().is_none());
}

#[test]
fn reopen_after_losing_shows_lost() {
    let dir = tempfile::tempdir().unwrap();
    {
        let mut game = open_game(dir.path(), 3);
        let i = first_empty(&game);
        three_mistakes(&mut game, i);
        assert_eq!(game.snapshot().status, GameStatus::Lost);
    }
    let game = open_game(dir.path(), 4);
    let s = game.snapshot();
    assert_eq!(s.status, GameStatus::Lost);
    assert_eq!(s.actions, vec![GameAction::Restart, GameAction::NewGame]);
}

#[test]
fn win_then_new_game_then_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 5);
    let first_puzzle = *game.session().puzzle();

    while game.snapshot().status == GameStatus::Playing {
        let i = first_empty(&game);
        game.select(i);
        game.enter(correct_digit(&game, i));
    }
    assert_eq!(game.snapshot().status, GameStatus::Won);
    assert_eq!(open_game(dir.path(), 6).snapshot().status, GameStatus::Won);

    let s = game.new_game(Difficulty::Medium);
    assert_eq!(s.status, GameStatus::Playing);
    assert_eq!(s.mistakes, 0);
    assert_ne!(game.session().puzzle(), &first_puzzle);

    let reopened = open_game(dir.path(), 7);
    assert_eq!(reopened.session().puzzle(), game.session().puzzle());
}

#[test]
fn new_game_during_play_replaces_the_game_and_is_saved() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 12);
    let first_puzzle = *game.session().puzzle();
    for _ in 0..20 {
        let i = first_empty(&game);
        game.select(i);
        game.enter(correct_digit(&game, i));
    }
    let i = first_empty(&game);
    game.select(i);
    game.enter(wrong_digit(&game, i));
    assert_eq!(game.snapshot().status, GameStatus::Playing);

    let s = game.new_game(Difficulty::Hard);
    assert_eq!(s.status, GameStatus::Playing);
    assert_eq!(s.mistakes, 0);
    assert_eq!(s.difficulty, Difficulty::Hard);
    assert!(s.wrong.iter().all(|&w| !w));
    assert_eq!(
        s.cells
            .iter()
            .zip(&s.givens)
            .filter(|(&v, &g)| v != 0 && !g)
            .count(),
        0
    );
    assert_ne!(game.session().puzzle(), &first_puzzle);

    let reopened = open_game(dir.path(), 13);
    assert_eq!(reopened.session().puzzle(), game.session().puzzle());
    assert_eq!(reopened.snapshot().difficulty, Difficulty::Hard);
}

#[test]
fn restart_is_persisted() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 8);
    let i = first_empty(&game);
    game.select(i);
    game.enter(correct_digit(&game, i));
    let j = first_empty(&game);
    game.select(j);
    game.enter(wrong_digit(&game, j));
    game.restart();

    let s = open_game(dir.path(), 9).snapshot();
    assert_eq!(s.mistakes, 0);
    assert_eq!(s.cells[usize::from(i)], 0);
}

#[test]
fn corrupt_save_is_deleted_and_no_game_is_open() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("game.json"), b"garbage").unwrap();
    let game = Game::open_seeded(dir.path(), 10);
    assert_eq!(game.snapshot().status, GameStatus::NoGame);
    assert!(!dir.path().join("game.json").exists());
}

// ---- add-difficulty-levels task 3.2: picking the level for a new game ----

fn lose(game: &mut Game) {
    let i = first_empty(game);
    three_mistakes(game, i);
    assert_eq!(game.snapshot().status, GameStatus::Lost);
}

fn level_of(game: &Game) -> Option<Difficulty> {
    grade(&Board::from_cells(game.session().puzzle()).unwrap()).difficulty
}

#[test]
fn first_launch_reports_medium() {
    let dir = tempfile::tempdir().unwrap();
    let s = Game::open_seeded(dir.path(), 11).snapshot();
    assert_eq!(s.status, GameStatus::NoGame);
    assert_eq!(s.difficulty, Difficulty::Medium);
    assert_eq!(s.last_difficulty, Difficulty::Medium);
}

#[test]
fn new_game_at_each_level_after_losing() {
    for d in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
        let dir = tempfile::tempdir().unwrap();
        let mut game = open_game(dir.path(), 12);
        lose(&mut game);
        let s = game.new_game(d);
        assert_eq!(s.status, GameStatus::Playing);
        assert_eq!(s.difficulty, d);
        assert_eq!(s.last_difficulty, d);
        assert_eq!(level_of(&game), Some(d), "{d:?}");
    }
}

// ---- add-difficulty-levels task 3.3: levels survive relaunch ----

#[test]
fn chosen_level_survives_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let puzzle = {
        let mut game = open_game(dir.path(), 14);
        lose(&mut game);
        game.new_game(Difficulty::Hard);
        *game.session().puzzle()
    };
    let reopened = open_game(dir.path(), 15);
    assert_eq!(reopened.session().puzzle(), &puzzle);
    let s = reopened.snapshot();
    assert_eq!(s.difficulty, Difficulty::Hard);
    assert_eq!(s.last_difficulty, Difficulty::Hard);
}

#[test]
fn corrupt_save_keeps_the_last_level_when_readable() {
    let dir = tempfile::tempdir().unwrap();
    let damaged = r#"{"version":2,"last_difficulty":"hard","puzzle":"broken"}"#;
    std::fs::write(dir.path().join("game.json"), damaged).unwrap();
    let game = Game::open_seeded(dir.path(), 16);
    let s = game.snapshot();
    assert_eq!(s.status, GameStatus::NoGame);
    assert_eq!(s.last_difficulty, Difficulty::Hard);
    assert!(!dir.path().join("game.json").exists());
}

#[test]
fn unreadable_save_reports_medium() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("game.json"), b"garbage").unwrap();
    let s = Game::open_seeded(dir.path(), 17).snapshot();
    assert_eq!(s.status, GameStatus::NoGame);
    assert_eq!(s.last_difficulty, Difficulty::Medium);
}

#[test]
fn reopen_after_winning_keeps_the_finished_game() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 18);
    while game.snapshot().status == GameStatus::Playing {
        let i = first_empty(&game);
        game.select(i);
        game.enter(correct_digit(&game, i));
    }
    let s = Game::open_seeded(dir.path(), 19).snapshot();
    assert_eq!(s.status, GameStatus::Won);
    assert_eq!(s.actions, vec![GameAction::NewGame]);
}
