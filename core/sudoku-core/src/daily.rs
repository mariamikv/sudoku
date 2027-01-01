//! Daily puzzles: the same Easy, Medium and Hard puzzle on every phone.
//!
//! Spec: `openspec/changes/add-daily-puzzle/specs/daily-puzzle/spec.md`.

use crate::day::Day;
use crate::generator::{generate, givens_range, Puzzle};
use crate::grader::{grade, Difficulty};
use crate::Board;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// The puzzle of `day` at `level`, always exactly at that level and in its
/// clue range. Takes as long as New Game.
///
/// **The result for a released date must never change.** It depends on the
/// seed below, on [`generate`], on the grader and on the solver;
/// `tests/daily_puzzles.rs` holds fingerprints that catch a change in any of
/// them.
pub fn daily_puzzle(day: Day, level: Difficulty) -> Puzzle {
    let attempt = |n| attempt(day, level, n);
    // About 1 Hard puzzle in 200 misses its level. Of those from 2027 to 2036
    // none needs a third attempt, so the last one is never reached.
    (0..u8::MAX)
        .map(attempt)
        .find(is_exact)
        .unwrap_or_else(|| attempt(u8::MAX))
}

fn attempt(day: Day, level: Difficulty, attempt: u8) -> Puzzle {
    generate(level, &mut ChaCha8Rng::from_seed(seed(day, level, attempt)))
}

fn is_exact(puzzle: &Puzzle) -> bool {
    let level = puzzle.difficulty;
    givens_range(level).contains(&puzzle.given_count())
        && Board::from_cells(&puzzle.givens).is_ok_and(|b| grade(&b).difficulty == Some(level))
}

/// Seed for one attempt at one puzzle. `ChaCha8Rng` gives the same values for
/// it on every processor and in every version.
fn seed(day: Day, level: Difficulty, attempt: u8) -> [u8; 32] {
    let level = match level {
        Difficulty::Easy => 0,
        Difficulty::Medium => 1,
        Difficulty::Hard => 2,
    };
    let [year_high, year_low] = day.year().to_be_bytes();
    let mut seed = [0; 32];
    seed[..14].copy_from_slice(b"sudoku-daily-1");
    seed[14..20].copy_from_slice(&[year_high, year_low, day.month(), day.day(), level, attempt]);
    seed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: u16, month: u8, day: u8) -> Day {
        Day::new(year, month, day).expect("a real date")
    }

    // ---- Task 2.2: puzzles from the date ----

    #[test]
    fn a_missed_level_is_made_again_from_the_next_attempt() {
        let (day, level) = (day(2027, 7, 23), Difficulty::Hard);
        assert!(!is_exact(&attempt(day, level, 0)));
        let puzzle = daily_puzzle(day, level);
        assert!(is_exact(&puzzle));
        assert_eq!(puzzle, attempt(day, level, 1));
    }

    /// The seed is part of the promise: changing any byte changes every puzzle.
    #[test]
    fn seed_holds_the_date_the_level_and_the_attempt() {
        let mut expected = [0u8; 32];
        expected[..14].copy_from_slice(b"sudoku-daily-1");
        expected[14..20].copy_from_slice(&[0x07, 0xEB, 1, 13, 2, 1]); // 2027 = 0x07EB
        assert_eq!(seed(day(2027, 1, 13), Difficulty::Hard, 1), expected);
        expected[18..20].copy_from_slice(&[0, 0]);
        assert_eq!(seed(day(2027, 1, 13), Difficulty::Easy, 0), expected);
    }
}
