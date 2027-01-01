//! Spec scenarios from `openspec/changes/add-notes/` that need the save file.
//! The rules themselves are tested in `session.rs`.
//!
//! | Spec / scenario | Test |
//! |---|---|
//! | Write-Through Save / Notes survive a restart of the app | `notes_survive_relaunch` |
//! | Write-Through Save / Notes mode survives a restart of the app | `notes_mode_survives_relaunch` |
//! | First Launch and Corrupt Data / Invalid notes | `invalid_notes_remove_the_save` |
//! | Save Format Migration / Update from v3 | `v3_save_from_fixture_loads_with_no_notes` |
//! | Save Format Migration / Rewritten as v4 | `older_saves_are_rewritten_as_v4_after_a_note` |

use std::fs;
use std::path::Path;
mod common;
use common::open_game;
use sudoku_core::{Difficulty, Game, GameStatus};

const V1_FIXTURE: &str = include_str!("fixtures/save_v1.json");
const V2_FIXTURE: &str = include_str!("fixtures/save_v2.json");
/// A save written by the 0.2 app (format v3): a Hard game with 20 cells filled,
/// 1 mistake and a wrong 2 in cell 72.
const V3_FIXTURE: &str = include_str!("fixtures/save_v3.json");

fn write_save(dir: &Path, text: &str) {
    fs::write(dir.join("game.json"), text).unwrap();
}

fn read_save(dir: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(dir.join("game.json")).unwrap()).unwrap()
}

fn empty_cells(game: &Game) -> Vec<u8> {
    let cells = game.snapshot().cells;
    (0..81).filter(|&i| cells[usize::from(i)] == 0).collect()
}

#[test]
fn notes_survive_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = {
        let mut game = open_game(dir.path(), 41);
        let empty = empty_cells(&game);
        let (a, b) = (empty[0], empty[1]);
        game.toggle_notes_mode();
        for (cell, digits) in [(a, [2, 4]), (b, [1, 9])] {
            game.select(cell);
            for d in digits {
                game.enter(d);
            }
        }
        game.toggle_notes_mode();
        game.enter(game.session().solution()[usize::from(b)] % 9 + 1); // wrong
        (a, b)
    }; // "app killed"

    let mut game = open_game(dir.path(), 42);
    let s = game.snapshot();
    assert_eq!(s.notes[usize::from(a)], 0b0_0000_1010);
    assert!(s.wrong[usize::from(b)]);
    assert_eq!(s.notes[usize::from(b)], 0);
    game.select(b);
    assert_eq!(game.erase().notes[usize::from(b)], 0b1_0000_0001);
}

#[test]
fn notes_mode_survives_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    assert!(open_game(dir.path(), 43).toggle_notes_mode().notes_mode);
    assert!(open_game(dir.path(), 44).snapshot().notes_mode);
}

#[test]
fn invalid_notes_remove_the_save() {
    let dir = tempfile::tempdir().unwrap();
    let given = {
        let game = open_game(dir.path(), 45);
        game.snapshot().givens.iter().position(|&g| g).unwrap()
    };
    let mut v = read_save(dir.path());
    v["notes"][given] = 1.into();
    write_save(dir.path(), &v.to_string());

    let game = Game::open_seeded(dir.path(), 46);
    assert_eq!(game.snapshot().status, GameStatus::NoGame);
    assert!(!dir.path().join("game.json").exists());
}

#[test]
fn v3_save_from_fixture_loads_with_no_notes() {
    let dir = tempfile::tempdir().unwrap();
    write_save(dir.path(), V3_FIXTURE);
    let game = Game::open_seeded(dir.path(), 47);
    let s = game.snapshot();
    assert_eq!(s.status, GameStatus::Playing);
    assert_eq!(s.difficulty, Difficulty::Hard);
    assert_eq!(s.mistakes, 1);
    assert_eq!((s.cells[72], s.wrong[72]), (2, true));
    let filled = game.session().entries().iter().filter(|&&v| v != 0).count();
    assert_eq!(filled, 20);
    assert!(s.notes.iter().all(|&n| n == 0));
    assert!(!s.notes_mode);
}

#[test]
fn older_saves_are_rewritten_as_v4_after_a_note() {
    for fixture in [V1_FIXTURE, V2_FIXTURE, V3_FIXTURE] {
        let dir = tempfile::tempdir().unwrap();
        write_save(dir.path(), fixture);
        let mut game = Game::open_seeded(dir.path(), 48);
        let i = empty_cells(&game)[0];
        game.toggle_notes_mode();
        game.select(i);
        game.enter(7);
        let v = read_save(dir.path());
        assert_eq!(v["version"], 4);
        assert_eq!(v["notes"][usize::from(i)], 0b0_0100_0000);
        assert_eq!(v["notes_mode"], true);
    }
}
