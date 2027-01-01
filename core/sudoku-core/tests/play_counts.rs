//! Play counts through `Game`: which moves count as which event.
//! Spec: `openspec/changes/add-play-counts/specs/play-counts/spec.md`.

use std::fs;
use std::path::Path;
use sudoku_core::Difficulty::{Easy, Hard, Medium};
use sudoku_core::PlayEvent::{Abandoned, Lost, Restarted, Solved, Started};
use sudoku_core::{Difficulty, Game, GameStatus, Platform, PlayEvent};

/// (level, event, mistakes, retry)
type Event = (Difficulty, PlayEvent, u8, bool);

fn open(dir: &Path) -> Game {
    Game::open_seeded(dir, 7)
}

/// A game that shares play counts, with nothing on the board yet.
fn sharing(dir: &Path) -> Game {
    let mut game = open(dir);
    assert!(game.play_counts_mut().set_on(true));
    game
}

fn events(game: &Game) -> Vec<Event> {
    game.play_counts()
        .waiting()
        .iter()
        .map(|w| (w.level, w.event, w.mistakes, w.retry))
        .collect()
}

fn first_empty(game: &Game) -> u8 {
    game.session()
        .entries()
        .iter()
        .enumerate()
        .position(|(i, &e)| e == 0 && game.session().puzzle()[i] == 0)
        .unwrap() as u8
}

/// Makes `n` different mistakes in the first empty cell.
fn mistakes(game: &mut Game, n: u8) {
    let i = first_empty(game);
    let right = game.session().solution()[usize::from(i)];
    game.select(i);
    for k in 1..=n {
        game.enter((right - 1 + k) % 9 + 1);
    }
}

fn solve(game: &mut Game) {
    while game.snapshot().status == GameStatus::Playing {
        let i = first_empty(game);
        game.select(i);
        game.enter(game.session().solution()[usize::from(i)]);
    }
    assert_eq!(game.snapshot().status, GameStatus::Won);
}

#[test]
fn nothing_is_counted_while_sharing_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open(dir.path());
    game.new_game(Medium);
    solve(&mut game);
    assert!(events(&game).is_empty());
    assert!(!dir.path().join("play_counts.json").exists());
}

#[test]
fn solved_with_one_mistake() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.new_game(Medium);
    mistakes(&mut game, 1);
    solve(&mut game);
    assert_eq!(
        events(&game),
        vec![(Medium, Started, 0, false), (Medium, Solved, 1, false)]
    );
}

#[test]
fn lost_then_restarted_then_solved_after_a_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.new_game(Hard);
    mistakes(&mut game, 3);
    game.restart();
    drop(game);
    let mut game = open(dir.path());
    solve(&mut game);
    assert_eq!(
        events(&game),
        vec![
            (Hard, Started, 0, false),
            (Hard, Lost, 3, false),
            (Hard, Restarted, 3, false),
            (Hard, Solved, 0, true),
        ]
    );
}

#[test]
fn restarted_during_play_keeps_the_mistakes_made_before() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.new_game(Easy);
    mistakes(&mut game, 2);
    game.restart();
    assert_eq!(events(&game)[1..], [(Easy, Restarted, 2, false)]);
}

#[test]
fn replacing_a_game_in_play_abandons_it_at_its_own_level() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.new_game(Hard);
    mistakes(&mut game, 2);
    game.new_game(Easy);
    assert_eq!(
        events(&game)[1..],
        [(Hard, Abandoned, 2, false), (Easy, Started, 0, false)]
    );
}

#[test]
fn a_new_game_after_the_end_abandons_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.new_game(Easy);
    solve(&mut game);
    game.new_game(Easy);
    mistakes(&mut game, 3);
    game.new_game(Easy);
    let kinds: Vec<_> = events(&game).iter().map(|e| e.1).collect();
    assert_eq!(kinds, vec![Started, Solved, Started, Lost, Started]);
}

#[test]
fn moves_that_change_nothing_or_do_not_end_the_game_are_not_counted() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.restart(); // no game yet
    game.enter(5); // nothing selected
    game.new_game(Easy);
    mistakes(&mut game, 1);
    game.erase();
    solve(&mut game);
    game.restart(); // not available after solving
    game.enter(5); // the game is over
    let kinds: Vec<_> = events(&game).iter().map(|e| e.1).collect();
    assert_eq!(kinds, vec![Started, Solved]);
}

#[test]
fn a_game_in_play_when_sharing_is_turned_on_is_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open(dir.path());
    game.new_game(Hard);
    game.play_counts_mut().set_on(true);
    game.restart();
    solve(&mut game);
    assert!(events(&game).is_empty());
    game.new_game(Easy);
    assert_eq!(events(&game), vec![(Easy, Started, 0, false)]);
}

#[test]
fn a_game_in_play_when_sharing_is_turned_on_is_not_abandoned_either() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = open(dir.path());
    game.new_game(Hard);
    game.play_counts_mut().set_on(true);
    game.new_game(Easy);
    assert_eq!(events(&game), vec![(Easy, Started, 0, false)]);
}

#[test]
fn a_counts_file_that_cannot_be_written_leaves_the_game_unharmed() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    // A folder in the temp file's place makes every write of the counts fail.
    fs::create_dir(dir.path().join("play_counts.json.tmp")).unwrap();
    game.new_game(Medium);
    mistakes(&mut game, 1);
    solve(&mut game);
    assert_eq!(game.last_save_error(), None);
    let saved = open(dir.path()).snapshot();
    assert_eq!((saved.status, saved.mistakes), (GameStatus::Won, 1));
}

#[test]
fn an_unreadable_counts_file_leaves_the_saved_game() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.new_game(Medium);
    mistakes(&mut game, 1);
    drop(game);
    fs::write(dir.path().join("play_counts.json"), b"not json").unwrap();
    let game = open(dir.path());
    assert!(!game.play_counts().is_on());
    let s = game.snapshot();
    assert_eq!((s.status, s.mistakes), (GameStatus::Playing, 1));
}

/// The counter's tests (`server/test/counter.test.ts`) accept this same file,
/// so the app and the counter can't drift apart.
#[test]
fn the_message_is_the_one_the_counter_accepts() {
    let dir = tempfile::tempdir().unwrap();
    let mut game = sharing(dir.path());
    game.new_game(Hard);
    mistakes(&mut game, 3);
    game.restart();
    mistakes(&mut game, 1);
    solve(&mut game);
    let message = game
        .play_counts()
        .next_message("0.3.0", Platform::Android, false)
        .unwrap();
    assert_eq!(
        message.body,
        include_str!("fixtures/play_counts_message.json").trim_end()
    );
}
