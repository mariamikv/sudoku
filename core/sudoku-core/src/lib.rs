//! Shared Sudoku core: board model, solver, generator, game rules and persistence.
//!
//! The Android (Jetpack Compose) and iOS (SwiftUI) apps contain no game rules.
//! They call [`Game`] and render the [`GameSnapshot`] it returns.
//!
//! Spec: `openspec/changes/add-mvp-sudoku-game/`.

pub mod board;
pub mod game;
pub mod generator;
pub mod grader;
pub mod play_counts;
pub mod session;
pub mod solver;
pub mod store;

pub use board::{Board, BoardError};
pub use game::Game;
pub use generator::{generate, generate_seeded, Puzzle};
pub use grader::{grade, Difficulty, Grade, Step, Technique};
pub use play_counts::{Message, Platform, PlayCounts, PlayEvent};
pub use session::{
    EnterOutcome, GameAction, GameSnapshot, GameStatus, Session, WrongEntry, MAX_MISTAKES,
};
pub use solver::{count_solutions, has_unique_solution, solve};
pub use store::{Store, StoreError};
