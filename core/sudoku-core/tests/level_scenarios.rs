//! Spec scenarios from `openspec/changes/add-difficulty-levels/` for the
//! game-session and game-persistence capabilities.
//!
//! Where each scenario is tested:
//!
//! | Spec / scenario | Test |
//! |---|---|
//! | game-session / New game after winning | `new_game_after_winning_at_hard` (here) |
//! | game-session / New game after losing | `new_game_at_each_level_after_losing` (game_flow.rs) |
//! | game-session / Level remembered | `level_remembered_after_winning` (here) |
//! | game-session / Solution stays hidden | `snapshot_hides_solution` (session.rs) |
//! | game-session / Difficulty reported | `difficulty_reported_in_every_snapshot` (here) |
//! | game-persistence / Update mid-game | `v1_save_from_fixture_keeps_progress_as_medium` (here) |
//! | game-persistence / Rewritten as v2 (now v4, see notes_scenarios.rs) | `v1_save_is_rewritten_in_the_current_format_after_a_move` (here) |
//! | game-persistence / Corrupt file | `unreadable_save_restarts_at_medium`, `corrupt_save_starts_new_game_and_overwrites` (game_flow.rs) |
//! | game-persistence / First launch | `first_launch_is_medium` (game_flow.rs) |
//! | game-persistence / Version present | `file_format_is_versioned_with_digit_strings` (store.rs) |
//!
//! Also covered: a corrupt file restarts at its readable `last_difficulty`
//! (`corrupt_save_restarts_at_the_last_level_when_readable`, game_flow.rs).

use std::fs;
use std::path::Path;
mod common;
use common::open_game;
use sudoku_core::{Difficulty, Game, GameStatus};

/// A save written by the MVP app (format v1): 20 cells filled, 1 mistake.
const V1_FIXTURE: &str = include_str!("fixtures/save_v1.json");

fn first_empty(game: &Game) -> u8 {
    game.snapshot().cells.iter().position(|&v| v == 0).unwrap() as u8
}

fn correct_digit(game: &Game, i: u8) -> u8 {
    game.session().solution()[usize::from(i)]
}

fn win(game: &mut Game) {
    while game.snapshot().status == GameStatus::Playing {
        let i = first_empty(game);
        game.select(i);
        game.enter(correct_digit(game, i));
    }
    assert_eq!(game.snapshot().status, GameStatus::Won);
}

fn filled_entries(game: &Game) -> usize {
    game.session().entries().iter().filter(|&&v| v != 0).count()
}

fn write_fixture(dir: &Path) {
    fs::write(dir.join("game.json"), V1_FIXTURE).unwrap();
}

#[test]
fn new_game_after_winning_at_hard() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 21);
    let first = *game.session().puzzle();
    win(&mut game);
    let s = game.new_game(Difficulty::Hard);
    assert_ne!(game.session().puzzle(), &first);
    assert_eq!(s.mistakes, 0);
    assert_eq!(s.status, GameStatus::Playing);
    assert_eq!(s.difficulty, Difficulty::Hard);
}

#[test]
fn level_remembered_after_winning() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 22);
    win(&mut game);
    game.new_game(Difficulty::Hard);
    win(&mut game);
    assert_eq!(game.snapshot().last_difficulty, Difficulty::Hard);
}

#[test]
fn difficulty_reported_in_every_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open_game(dir.path(), 23);
    assert_eq!(game.snapshot().difficulty, Difficulty::Medium);
    let i = first_empty(&game);
    assert_eq!(game.select(i).difficulty, Difficulty::Medium);
    let d = correct_digit(&game, i);
    assert_eq!(game.enter(d).difficulty, Difficulty::Medium);
    assert_eq!(game.restart().difficulty, Difficulty::Medium);
}

#[test]
fn v1_save_from_fixture_keeps_progress_as_medium() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(dir.path());
    let game = open_game(dir.path(), 24);
    let s = game.snapshot();
    assert_eq!(filled_entries(&game), 20);
    assert_eq!(s.mistakes, 1);
    assert_eq!(s.status, GameStatus::Playing);
    assert_eq!(s.difficulty, Difficulty::Medium);
    assert_eq!(s.last_difficulty, Difficulty::Medium);
}

#[test]
fn v1_save_is_rewritten_in_the_current_format_after_a_move() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(dir.path());
    let mut game = open_game(dir.path(), 25);
    // Loading alone does not rewrite the file.
    assert!(fs::read_to_string(dir.path().join("game.json"))
        .unwrap()
        .contains("\"version\":1"));

    let i = first_empty(&game);
    game.select(i);
    game.enter(correct_digit(&game, i));

    let v: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.path().join("game.json")).unwrap()).unwrap();
    assert_eq!(v["version"], 4);
    assert_eq!(v["difficulty"], "medium");
    assert_eq!(v["last_difficulty"], "medium");

    // And it loads back with the move and the old progress.
    let reopened = open_game(dir.path(), 26);
    assert_eq!(filled_entries(&reopened), 21);
    assert_eq!(reopened.snapshot().mistakes, 1);
}
