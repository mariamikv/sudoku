//! Property tests for the technique grader.
//!
//! The ignored test is meant for release builds:
//! `cargo test --release -- --ignored`

use proptest::prelude::*;
use sudoku_core::{generate_seeded, grade, Board, Difficulty, Grade};

const LEVELS: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

/// Checks one generated puzzle against the grader's contract.
fn check_grade(seed: u64) -> Result<(), TestCaseError> {
    let p = generate_seeded(LEVELS[(seed % 3) as usize], seed);
    let board = Board::from_cells(&p.givens).unwrap();
    let Grade { difficulty, steps } = grade(&board);

    // Sound: every step agrees with the unique solution, whatever the grade.
    for s in &steps {
        for &(i, d) in &s.placements {
            prop_assert_eq!(
                p.solution[usize::from(i)],
                d,
                "{:?} placed wrong digit",
                s.technique
            );
        }
        for &(i, d) in &s.eliminations {
            prop_assert_ne!(
                p.solution[usize::from(i)],
                d,
                "{:?} removed the answer",
                s.technique
            );
        }
    }

    if let Some(level) = difficulty {
        // Complete: replaying the placements gives the solver's solution.
        let mut replay = board;
        for s in &steps {
            for &(i, d) in &s.placements {
                replay.place(usize::from(i), d);
            }
        }
        prop_assert_eq!(replay.cells(), &p.solution);

        // The grade is the hardest tier used (Easy when no step was needed).
        let hardest = steps
            .iter()
            .map(|s| s.technique.tier())
            .max()
            .unwrap_or(Difficulty::Easy);
        prop_assert_eq!(level, hardest);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn graded_puzzles_match_the_solver(seed in any::<u64>()) {
        check_grade(seed)?;
    }
}

/// The same contract over 1,000 fixed seeds.
#[test]
#[ignore = "slow in debug; run with --release -- --ignored"]
fn grader_contract_over_1000_seeds() {
    for seed in 0..1000u64 {
        if let Err(e) = check_grade(seed) {
            panic!("seed {seed}: {e}");
        }
    }
}
