//! `Game`: a session plus write-through persistence. The FFI layer wraps this
//! type, adding a `Mutex` for thread safety.

use crate::generator::generate;
use crate::grader::Difficulty;
use crate::session::{EnterOutcome, GameAction, GameSnapshot, Session};
use crate::store::Store;
use rand::rngs::SmallRng;
use rand::SeedableRng;
use std::path::PathBuf;

/// The game as the apps see it. Every state change is saved before the
/// method returns.
pub struct Game {
    session: Session,
    store: Store,
    rng: SmallRng,
    last_save_error: Option<String>,
}

impl Game {
    /// Opens the saved game in `storage_dir`, or starts a new one if there is
    /// no save or it is unreadable. In both of those cases the new game is
    /// written immediately, so a bad file is replaced.
    pub fn open(storage_dir: impl Into<PathBuf>) -> Self {
        Self::open_with_rng(storage_dir, SmallRng::from_entropy())
    }

    /// Same as [`Game::open`], with a fixed generator seed (for tests).
    pub fn open_seeded(storage_dir: impl Into<PathBuf>, seed: u64) -> Self {
        Self::open_with_rng(storage_dir, SmallRng::seed_from_u64(seed))
    }

    fn open_with_rng(storage_dir: impl Into<PathBuf>, mut rng: SmallRng) -> Self {
        let store = Store::new(storage_dir);
        let (session, needs_save) = match store.load() {
            Ok(Some(s)) => (s, false),
            Ok(None) => (Session::new(generate(Difficulty::Medium, &mut rng)), true),
            // Unreadable save: start over at the last level picked, if the
            // file still says which one it was.
            Err(_) => {
                let level = store.last_difficulty_hint().unwrap_or(Difficulty::Medium);
                (Session::new(generate(level, &mut rng)), true)
            }
        };
        let mut game = Self {
            session,
            store,
            rng,
            last_save_error: None,
        };
        if needs_save {
            game.persist();
        }
        game
    }

    pub fn snapshot(&self) -> GameSnapshot {
        self.session.snapshot()
    }

    /// Selection is UI-only state, so it is not saved.
    pub fn select(&mut self, index: u8) -> GameSnapshot {
        self.session.select(index);
        self.snapshot()
    }

    pub fn enter(&mut self, digit: u8) -> GameSnapshot {
        if self.session.enter(digit) != EnterOutcome::Ignored {
            self.persist();
        }
        self.snapshot()
    }

    /// Clears the wrong digit in the selected cell. Saved like any other move.
    pub fn erase(&mut self) -> GameSnapshot {
        if self.session.erase() {
            self.persist();
        }
        self.snapshot()
    }

    pub fn restart(&mut self) -> GameSnapshot {
        if self.session.restart() {
            self.persist();
        }
        self.snapshot()
    }

    /// Generates a new puzzle at `difficulty` (a few ms; Hard may take up to
    /// ~300 ms on a slow phone, so call off the UI thread). Replaces the current
    /// game in every status, including a game in progress.
    pub fn new_game(&mut self, difficulty: Difficulty) -> GameSnapshot {
        if self.session.can(GameAction::NewGame) {
            let puzzle = generate(difficulty, &mut self.rng);
            if self.session.start_new(puzzle) {
                self.persist();
            }
        }
        self.snapshot()
    }

    /// The most recent save failure, if the last save failed. The game keeps
    /// running in memory either way.
    pub fn last_save_error(&self) -> Option<&str> {
        self.last_save_error.as_deref()
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    fn persist(&mut self) {
        self.last_save_error = self.store.save(&self.session).err().map(|e| e.to_string());
    }
}
