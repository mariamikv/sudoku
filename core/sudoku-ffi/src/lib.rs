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
    Playing,
    Lost,
    Won,
}

/// A button the UI may show. Playing → Restart; Lost → Restart + NewGame; Won → NewGame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum GameAction {
    Restart,
    NewGame,
}

/// The most recent wrong entry: the UI shows `digit` in red at `index`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct WrongEntry {
    pub index: u8,
    pub digit: u8,
}

/// Everything the screen needs. Never contains the solution.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct GameSnapshot {
    /// 81 values, row-major, 0 = empty.
    pub cells: Vec<u8>,
    /// 81 flags, true = clue cell.
    pub givens: Vec<bool>,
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
}

impl From<core::GameStatus> for GameStatus {
    fn from(s: core::GameStatus) -> Self {
        match s {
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
    /// Application Support), or starts a new Medium game.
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

    /// Resets the same puzzle. Available while playing and after losing.
    pub fn restart(&self) -> GameSnapshot {
        self.lock().restart().into()
    }

    /// Starts a fresh puzzle. Available only after the game ends (lost or won).
    pub fn new_game(&self) -> GameSnapshot {
        // Until the level picker reaches the FFI (task 4.1), repeat the last
        // level picked.
        let mut game = self.lock();
        let level = game.session().last_difficulty();
        game.new_game(level).into()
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
        let s = controller(dir.path()).snapshot();
        assert_eq!(s.cells.len(), 81);
        assert_eq!(s.givens.len(), 81);
        assert_eq!(s.remaining.len(), 9);
        assert_eq!(s.max_mistakes, 3);
        assert_eq!(s.status, GameStatus::Playing);
        assert_eq!(s.actions, vec![GameAction::Restart]);
    }

    #[test]
    fn wrong_entries_lose_and_reopen_keeps_state() {
        let dir = tempfile::tempdir().unwrap();
        let c = controller(dir.path());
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

        let fresh = controller(dir.path()).new_game();
        assert_eq!(fresh.status, GameStatus::Playing);
        assert_eq!(fresh.mistakes, 0);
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
}
