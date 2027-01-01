//! `Game`: a session plus write-through persistence. The FFI layer wraps this
//! type, adding a `Mutex` for thread safety.

use crate::generator::generate;
use crate::grader::Difficulty;
use crate::play_counts::{PlayCounts, PlayEvent};
use crate::session::{EnterOutcome, GameAction, GameSnapshot, GameStatus, Session};
use crate::store::Store;
use rand::rngs::SmallRng;
use rand::SeedableRng;
use std::path::PathBuf;

/// The game as the apps see it. Every state change is saved before the
/// method returns.
pub struct Game {
    session: Session,
    store: Store,
    counts: PlayCounts,
    rng: SmallRng,
    last_save_error: Option<String>,
}

impl Game {
    /// Opens the saved game in `storage_dir`. With no save, or an unreadable
    /// one (which is deleted), there is no game yet
    /// ([`GameStatus::NoGame`](crate::session::GameStatus::NoGame))
    /// until the player picks a level for New Game.
    pub fn open(storage_dir: impl Into<PathBuf>) -> Self {
        Self::open_with_rng(storage_dir, SmallRng::from_entropy())
    }

    /// Same as [`Game::open`], with a fixed generator seed (for tests).
    pub fn open_seeded(storage_dir: impl Into<PathBuf>, seed: u64) -> Self {
        Self::open_with_rng(storage_dir, SmallRng::seed_from_u64(seed))
    }

    fn open_with_rng(storage_dir: impl Into<PathBuf>, rng: SmallRng) -> Self {
        let store = Store::new(storage_dir);
        let counts = PlayCounts::open(store.dir());
        let mut last_save_error = None;
        let session = match store.load() {
            Ok(Some(s)) => s,
            Ok(None) => Session::no_game(Difficulty::Medium),
            // Unreadable save: remove it, but keep the last level picked if
            // the file still says which one it was.
            Err(_) => {
                let level = store.last_difficulty_hint().unwrap_or(Difficulty::Medium);
                if let Err(e) = store.remove() {
                    last_save_error = Some(e.to_string());
                }
                Session::no_game(level)
            }
        };
        Self {
            session,
            store,
            counts,
            rng,
            last_save_error,
        }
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
            match self.session.status() {
                GameStatus::Won => self.count(PlayEvent::Solved),
                GameStatus::Lost => self.count(PlayEvent::Lost),
                GameStatus::NoGame | GameStatus::Playing => {}
            }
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
        let (level, mistakes) = (self.session.difficulty(), self.session.mistakes());
        if self.session.restart() {
            self.persist();
            self.counts.count(PlayEvent::Restarted, level, mistakes);
        }
        self.snapshot()
    }

    /// Generates a new puzzle at `difficulty` (a few ms; Hard may take up to
    /// ~300 ms on a slow phone, so call off the UI thread). Replaces the current
    /// game in every status, including a game in progress.
    pub fn new_game(&mut self, difficulty: Difficulty) -> GameSnapshot {
        if self.session.can(GameAction::NewGame) {
            let puzzle = generate(difficulty, &mut self.rng);
            let (level, mistakes) = (self.session.difficulty(), self.session.mistakes());
            let was_playing = self.session.status() == GameStatus::Playing;
            if self.session.start_new(puzzle) {
                self.persist();
                if was_playing {
                    self.counts.count(PlayEvent::Abandoned, level, mistakes);
                }
                self.count(PlayEvent::Started);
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

    /// The player's choice about sharing play counts, and what waits to be sent.
    pub fn play_counts(&self) -> &PlayCounts {
        &self.counts
    }

    pub fn play_counts_mut(&mut self) -> &mut PlayCounts {
        &mut self.counts
    }

    /// Counts `event` for the game on the board. Always after `persist`: the
    /// save comes first.
    fn count(&mut self, event: PlayEvent) {
        self.counts
            .count(event, self.session.difficulty(), self.session.mistakes());
    }

    fn persist(&mut self) {
        self.last_save_error = self.store.save(&self.session).err().map(|e| e.to_string());
    }
}
