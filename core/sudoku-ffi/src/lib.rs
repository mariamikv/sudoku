//! UniFFI surface for the mobile apps.
//!
//! The FFI surface is small on purpose: one `GameController` object, whose
//! intents each return an immutable `GameSnapshot` for the UI to render. All
//! game rules stay in `sudoku-core`.
//!
//! Kotlin: `io.github.mariamikv.sudoku.core.GameController`
//! Swift:  `GameController` (module `SudokuCore`)

use std::sync::{Arc, Mutex, MutexGuard};
use sudoku_core as core;

uniffi::setup_scaffolding!();

/// Overall game status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum GameStatus {
    /// No game yet (first launch or unreadable save): only NewGame is offered.
    NoGame,
    Playing,
    Lost,
    Won,
}

/// A button the UI may show. NoGame → NewGame; Playing → Restart + NewGame;
/// Lost → Restart + NewGame; Won → NewGame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum GameAction {
    Restart,
    NewGame,
}

/// The most recent wrong entry: the UI shows `digit` in red at `index`.
/// Puzzle level, graded by the solving techniques it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct WrongEntry {
    pub index: u8,
    pub digit: u8,
}

/// Everything the screen needs. Never contains the solution.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct GameSnapshot {
    /// 81 values, row-major, 0 = empty. Includes wrong digits (see `wrong`).
    pub cells: Vec<u8>,
    /// 81 flags, true = clue cell.
    pub givens: Vec<bool>,
    /// 81 flags, true = the cell holds a wrong digit (stays until erased or replaced).
    pub wrong: Vec<bool>,
    pub selected: Option<u8>,
    pub mistakes: u8,
    pub max_mistakes: u8,
    pub status: GameStatus,
    pub actions: Vec<GameAction>,
    pub last_error: Option<WrongEntry>,
    /// Increments on every wrong entry. Trigger vibration + red digit when it changes.
    pub error_seq: u32,
    /// Remaining count for digits 1..=9 (index 0 = digit 1).
    pub remaining: Vec<u8>,
    /// Level of the current game.
    pub difficulty: Difficulty,
    /// Level to preselect for the next New Game (the last one picked).
    pub last_difficulty: Difficulty,
}

/// The app that sends play counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Platform {
    Android,
    Ios,
}

/// Play counts ready to send: POST `body` (JSON) to the counter, then pass
/// `last_id` to `play_counts_delivered` once it has answered.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PlayCountsMessage {
    pub body: String,
    pub last_id: u64,
}

impl From<core::Difficulty> for Difficulty {
    fn from(d: core::Difficulty) -> Self {
        match d {
            core::Difficulty::Easy => Self::Easy,
            core::Difficulty::Medium => Self::Medium,
            core::Difficulty::Hard => Self::Hard,
        }
    }
}

impl From<Difficulty> for core::Difficulty {
    fn from(d: Difficulty) -> Self {
        match d {
            Difficulty::Easy => Self::Easy,
            Difficulty::Medium => Self::Medium,
            Difficulty::Hard => Self::Hard,
        }
    }
}

impl From<Platform> for core::Platform {
    fn from(p: Platform) -> Self {
        match p {
            Platform::Android => Self::Android,
            Platform::Ios => Self::Ios,
        }
    }
}

impl From<core::GameStatus> for GameStatus {
    fn from(s: core::GameStatus) -> Self {
        match s {
            core::GameStatus::NoGame => Self::NoGame,
            core::GameStatus::Playing => Self::Playing,
            core::GameStatus::Lost => Self::Lost,
            core::GameStatus::Won => Self::Won,
        }
    }
}

impl From<core::GameAction> for GameAction {
    fn from(a: core::GameAction) -> Self {
        match a {
            core::GameAction::Restart => Self::Restart,
            core::GameAction::NewGame => Self::NewGame,
        }
    }
}

impl From<core::GameSnapshot> for GameSnapshot {
    fn from(s: core::GameSnapshot) -> Self {
        Self {
            cells: s.cells,
            givens: s.givens,
            wrong: s.wrong,
            selected: s.selected,
            mistakes: s.mistakes,
            max_mistakes: s.max_mistakes,
            status: s.status.into(),
            actions: s.actions.into_iter().map(Into::into).collect(),
            last_error: s.last_error.map(|e| WrongEntry {
                index: e.index,
                digit: e.digit,
            }),
            error_seq: s.error_seq,
            remaining: s.remaining,
            difficulty: s.difficulty.into(),
            last_difficulty: s.last_difficulty.into(),
        }
    }
}

/// Thread-safe handle to the game. Create one per app process.
///
/// Every method is cheap (microseconds) except `new_game`, which generates a
/// puzzle (well under a millisecond on desktop, a few ms on a phone). Call it
/// from a background thread anyway, as the spec requires.
#[derive(uniffi::Object)]
pub struct GameController {
    game: Mutex<core::Game>,
}

impl GameController {
    fn lock(&self) -> MutexGuard<'_, core::Game> {
        // A poisoned lock can only come from a panic in a previous call. The
        // game state is still consistent, because each intent is a single
        // in-memory update.
        self.game.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[uniffi::export]
impl GameController {
    /// Opens the saved game in `storage_dir` (Android `filesDir`, iOS
    /// Application Support). With no readable save the status is `NoGame`
    /// until `new_game` is called.
    #[uniffi::constructor]
    pub fn new(storage_dir: String) -> Arc<Self> {
        Arc::new(Self {
            game: Mutex::new(core::Game::open(storage_dir)),
        })
    }

    pub fn snapshot(&self) -> GameSnapshot {
        self.lock().snapshot().into()
    }

    /// Selects cell `index` (0..81, row-major). Out-of-range values are ignored.
    pub fn select(&self, index: u8) -> GameSnapshot {
        self.lock().select(index).into()
    }

    /// Enters `digit` (1..=9) into the selected cell.
    pub fn enter(&self, digit: u8) -> GameSnapshot {
        self.lock().enter(digit).into()
    }

    /// Clears the wrong digit in the selected cell. Never removes a given or a
    /// correct digit, and never gives a mistake back.
    pub fn erase(&self) -> GameSnapshot {
        self.lock().erase().into()
    }

    /// Resets the same puzzle. Available while playing and after losing.
    pub fn restart(&self) -> GameSnapshot {
        self.lock().restart().into()
    }

    /// Starts a fresh puzzle at `difficulty`, replacing the current game in
    /// every status (the apps confirm a replacement during play themselves).
    /// Takes a few ms (Hard: up to ~300 ms on a slow phone), so call it off
    /// the main thread.
    pub fn new_game(&self, difficulty: Difficulty) -> GameSnapshot {
        self.lock().new_game(difficulty.into()).into()
    }

    /// Whether the player shares play counts. Off until they turn it on.
    pub fn sharing_play_counts(&self) -> bool {
        self.lock().play_counts().is_on()
    }

    /// Turns sharing on or off and returns the state now in effect. Off also
    /// deletes everything that waits to be sent.
    pub fn set_sharing_play_counts(&self, on: bool) -> bool {
        self.lock().play_counts_mut().set_on(on)
    }

    /// The next play counts to send, or `None` while sharing is off or nothing
    /// waits. `app_version` has the form 1.2.3.
    pub fn next_play_counts(
        &self,
        app_version: String,
        platform: Platform,
        debug: bool,
    ) -> Option<PlayCountsMessage> {
        self.lock()
            .play_counts()
            .next_message(&app_version, platform.into(), debug)
            .map(|m| PlayCountsMessage {
                body: m.body,
                last_id: m.last_id,
            })
    }

    /// The counter has answered for the events up to `last_id`: remove them.
    pub fn play_counts_delivered(&self, last_id: u64) {
        self.lock().play_counts_mut().delivered(last_id);
    }

    /// The last save failure, if the last save failed (for logging only).
    pub fn last_save_error(&self) -> Option<String> {
        self.lock().last_save_error().map(str::to_owned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controller(dir: &std::path::Path) -> Arc<GameController> {
        GameController::new(dir.to_string_lossy().into_owned())
    }

    #[test]
    fn snapshot_shape() {
        let dir = tempfile::tempdir().unwrap();
        let c = controller(dir.path());
        // First launch: no game yet, only New Game.
        let s = c.snapshot();
        assert_eq!(s.status, GameStatus::NoGame);
        assert_eq!(s.actions, vec![GameAction::NewGame]);
        assert_eq!(s.cells, vec![0; 81]);
        assert_eq!(s.last_difficulty, Difficulty::Medium);

        let s = c.new_game(Difficulty::Medium);
        assert_eq!(s.cells.len(), 81);
        assert_eq!(s.givens.len(), 81);
        assert_eq!(s.remaining.len(), 9);
        assert_eq!(s.max_mistakes, 3);
        assert_eq!(s.status, GameStatus::Playing);
        assert_eq!(s.actions, vec![GameAction::Restart, GameAction::NewGame]);
        assert_eq!(s.difficulty, Difficulty::Medium);
        assert_eq!(s.last_difficulty, Difficulty::Medium);
    }

    #[test]
    fn wrong_digit_is_flagged_and_erased() {
        let dir = tempfile::tempdir().unwrap();
        let c = controller(dir.path());
        let mut s = c.new_game(Difficulty::Easy);
        assert_eq!(s.wrong, vec![false; 81]);
        // Try digits on empty cells until one is wrong. A correct digit locks
        // its cell, so move on to the next empty cell when that happens.
        let mut i = 0;
        while s.mistakes == 0 {
            i = s.cells.iter().position(|&v| v == 0).unwrap();
            c.select(i as u8);
            for d in 1..=9 {
                s = c.enter(d);
                if s.mistakes == 1 || s.cells[i] != 0 {
                    break;
                }
            }
        }
        assert!(s.wrong[i]);
        assert_ne!(s.cells[i], 0);
        let s = c.erase();
        assert!(!s.wrong[i]);
        assert_eq!(s.cells[i], 0);
        assert_eq!(s.mistakes, 1);
    }

    #[test]
    fn wrong_entries_lose_and_reopen_keeps_state() {
        let dir = tempfile::tempdir().unwrap();
        let c = controller(dir.path());
        c.new_game(Difficulty::Medium);
        let i = c.snapshot().cells.iter().position(|&v| v == 0).unwrap() as u8;
        c.select(i);
        // Try digits until three of them are wrong. At most one digit is correct,
        // and a correct entry locks the cell, so move to the next empty cell when that happens.
        let mut wrong = 0;
        let mut seq = 0;
        while wrong < 3 {
            let s = c.snapshot();
            let cell = s.selected.unwrap();
            if s.cells[usize::from(cell)] != 0 {
                let next = s.cells.iter().position(|&v| v == 0).unwrap() as u8;
                c.select(next);
                continue;
            }
            for d in 1..=9 {
                let s = c.enter(d);
                if s.error_seq != seq {
                    seq = s.error_seq;
                    wrong += 1;
                    assert_eq!(s.last_error.unwrap().digit, d);
                    if wrong == 3 {
                        break;
                    }
                }
                if s.cells[usize::from(cell)] != 0 {
                    break;
                }
            }
        }
        let s = c.snapshot();
        assert_eq!(s.status, GameStatus::Lost);
        assert_eq!(s.actions, vec![GameAction::Restart, GameAction::NewGame]);
        drop(c);

        let reopened = controller(dir.path()).snapshot();
        assert_eq!(reopened.status, GameStatus::Lost);
        assert_eq!(reopened.mistakes, 3);

        let fresh = controller(dir.path()).new_game(Difficulty::Hard);
        assert_eq!(fresh.status, GameStatus::Playing);
        assert_eq!(fresh.mistakes, 0);
        assert_eq!(fresh.difficulty, Difficulty::Hard);
        assert_eq!(fresh.last_difficulty, Difficulty::Hard);
    }

    #[test]
    fn play_counts_from_the_switch_to_delivery() {
        let dir = tempfile::tempdir().unwrap();
        let c = controller(dir.path());
        let next = |c: &GameController| c.next_play_counts("1.0".into(), Platform::Ios, true);
        assert!(!c.sharing_play_counts());
        c.new_game(Difficulty::Hard);
        assert_eq!(next(&c), None, "nothing while off");

        assert!(c.set_sharing_play_counts(true));
        assert!(c.sharing_play_counts());
        c.new_game(Difficulty::Easy);
        let message = next(&c).expect("a started game waits");
        assert_eq!(
            message.body,
            concat!(
                r#"{"app":"1.0","platform":"ios","debug":true,"#,
                r#""counts":[{"level":"easy","event":"started","mistakes":0,"retry":false}]}"#
            )
        );
        c.play_counts_delivered(message.last_id);
        assert_eq!(next(&c), None, "delivered");

        c.new_game(Difficulty::Easy);
        assert!(!c.set_sharing_play_counts(false));
        assert!(!c.sharing_play_counts());
        assert_eq!(next(&c), None, "off removes what waited");
    }

    #[test]
    fn platforms_have_their_own_names() {
        let dir = tempfile::tempdir().unwrap();
        let c = controller(dir.path());
        c.set_sharing_play_counts(true);
        c.new_game(Difficulty::Easy);
        let android = c.next_play_counts("0.3.0".into(), Platform::Android, false);
        assert!(android.unwrap().body.contains(r#""platform":"android""#));
    }

    #[test]
    fn usable_from_many_threads() {
        let dir = tempfile::tempdir().unwrap();
        let c = controller(dir.path());
        let handles: Vec<_> = (0..8u8)
            .map(|t| {
                let c = Arc::clone(&c);
                std::thread::spawn(move || {
                    for k in 0..50u8 {
                        c.select((t * 10 + k) % 81);
                        c.snapshot();
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        assert!(c.last_save_error().is_none());
    }

    #[test]
    fn difficulty_maps_both_ways() {
        for (ffi, core) in [
            (Difficulty::Easy, core::Difficulty::Easy),
            (Difficulty::Medium, core::Difficulty::Medium),
            (Difficulty::Hard, core::Difficulty::Hard),
        ] {
            assert_eq!(core::Difficulty::from(ffi), core);
            assert_eq!(Difficulty::from(core), ffi);
        }
    }
}
