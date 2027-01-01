//! Spec scenarios from `openspec/changes/redesign-paper-and-ink/` for the
//! game-persistence capability (save format v3 and wrong digits).
//!
//! | Spec / scenario | Test |
//! |---|---|
//! | Write-Through Save / Wrong digit survives a restart of the app | `wrong_digit_survives_relaunch` |
//! | Save Format Migration / Update from v2 | `v2_save_from_fixture_loads_with_no_wrong_digits` |
//! | Save Format Migration / Rewritten in the current format | `v1_and_v2_saves_keep_wrong_digits_when_rewritten_after_a_move` |
//! | Versioned Format / Version present | `file_format_is_versioned_with_digit_strings` (store.rs) |

use std::fs;
use std::path::Path;
mod common;
use common::open_game;
use sudoku_core::{Difficulty, Game, GameStatus};

/// A save written by the difficulty-levels app (format v2): a Hard game with
/// 20 cells filled and 1 mistake.
const V2_FIXTURE: &str = include_str!("fixtures/save_v2.json");
const V1_FIXTURE: &str = include_str!("fixtures/save_v1.json");

fn write_save(dir: &Path, text: &str) {
    fs::write(dir.join("game.json"), text).unwrap();
}

fn first_empty(game: &Game) -> u8 {
    game.snapshot().cells.iter().position(|&v| v == 0).unwrap() as u8
}

fn wrong_digit(game: &Game, i: u8) -> u8 {
    game.session().solution()[usize::from(i)] % 9 + 1
}

#[test]
fn wrong_digit_survives_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let (i, d) = {
        let mut game = open_game(dir.path(), 31);
        let i = first_empty(&game);
        let d = wrong_digit(&game, i);
        game.select(i);
        game.enter(d);
        (i, d)
    }; // "app killed"

    let game = open_game(dir.path(), 32);
    let s = game.snapshot();
    assert_eq!(s.cells[usize::from(i)], d);
    assert!(s.wrong[usize::from(i)]);
    assert_eq!(s.mistakes, 1);
}

#[test]
fn erase_is_saved() {
    let dir = tempfile::tempdir().unwrap();
    let i = {
        let mut game = open_game(dir.path(), 33);
        let i = first_empty(&game);
        game.select(i);
        game.enter(wrong_digit(&game, i));
        game.erase();
        i
    };
    let s = open_game(dir.path(), 34).snapshot();
    assert_eq!(s.cells[usize::from(i)], 0);
    assert!(!s.wrong[usize::from(i)]);
    assert_eq!(s.mistakes, 1);
}

#[test]
fn v2_save_from_fixture_loads_with_no_wrong_digits() {
    let dir = tempfile::tempdir().unwrap();
    write_save(dir.path(), V2_FIXTURE);
    let game = open_game(dir.path(), 35);
    let s = game.snapshot();
    assert_eq!(s.status, GameStatus::Playing);
    assert_eq!(s.difficulty, Difficulty::Hard);
    assert_eq!(s.last_difficulty, Difficulty::Hard);
    assert_eq!(s.mistakes, 1);
    assert!(s.wrong.iter().all(|&w| !w));
    let filled = game.session().entries().iter().filter(|&&v| v != 0).count();
    assert_eq!(filled, 20);
}

#[test]
fn v1_and_v2_saves_keep_wrong_digits_when_rewritten_after_a_move() {
    for fixture in [V1_FIXTURE, V2_FIXTURE] {
        let dir = tempfile::tempdir().unwrap();
        write_save(dir.path(), fixture);
        let mut game = open_game(dir.path(), 36);
        let i = first_empty(&game);
        game.select(i);
        game.enter(wrong_digit(&game, i));
        let v: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.path().join("game.json")).unwrap()).unwrap();
        assert_eq!(v["version"], 4);
        let wrong = v["wrong"].as_str().unwrap();
        assert_eq!(wrong.len(), 81);
        assert_eq!(
            wrong.as_bytes()[usize::from(i)] - b'0',
            wrong_digit(&game, i)
        );
    }
}
