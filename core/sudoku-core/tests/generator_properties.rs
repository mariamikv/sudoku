//! Property tests for the generator, plus release-mode gates for clue range
//! and speed.
//!
//! The ignored tests are meant for release builds:
//! `cargo test --release -- --ignored`

use proptest::prelude::*;
use std::time::{Duration, Instant};
use sudoku_core::board::CELLS;
use sudoku_core::generator::givens_range;
use sudoku_core::{count_solutions, generate_seeded, grade, solve, Board, Difficulty};

const LEVELS: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn every_puzzle_has_exactly_one_solution(seed in any::<u64>(), level in 0usize..3) {
        let d = LEVELS[level];
        let p = generate_seeded(d, seed);
        prop_assert_eq!(p.difficulty, d);
        let board = Board::from_cells(&p.givens).unwrap();
        prop_assert_eq!(count_solutions(&board, 2), 1);
        let solved = solve(&board).unwrap();
        prop_assert_eq!(solved.cells(), &p.solution);
        prop_assert!(Board::from_cells(&p.solution).unwrap().is_full());
        for i in 0..CELLS {
            prop_assert!(p.givens[i] == 0 || p.givens[i] == p.solution[i]);
        }
        prop_assert!(p.given_count() >= *givens_range(d).start());
    }
}

/// Spec (Difficulty Levels, "Exact grade"): across 1,000 seeds per level, at
/// least 99% grade exactly at the level with a clue count in its range, and
/// 100% grade at or below it (never Unrated). Every puzzle is unique and
/// agrees with its solution.
#[test]
#[ignore = "slow in debug; run with --release -- --ignored"]
fn levels_over_1000_seeds() {
    for d in LEVELS {
        let range = givens_range(d);
        let mut exact = 0;
        let mut counts = std::collections::BTreeMap::new();
        for seed in 0..1000u64 {
            let p = generate_seeded(d, seed);
            let board = Board::from_cells(&p.givens).unwrap();
            assert_eq!(count_solutions(&board, 2), 1, "{d:?} seed {seed}");
            assert!((0..CELLS).all(|i| p.givens[i] == 0 || p.givens[i] == p.solution[i]));
            let g = grade(&board).difficulty;
            assert!(g.is_some_and(|g| g <= d), "{d:?} seed {seed}: {g:?}");
            let n = p.given_count();
            *counts.entry(n).or_insert(0) += 1;
            if g == Some(d) && range.contains(&n) {
                exact += 1;
            }
        }
        println!("{d:?}: {exact}/1000 exact; givens histogram {counts:?}");
        assert!(exact >= 990, "{d:?}: only {exact}/1000 exact");
    }
}

fn p95(mut samples: Vec<Duration>) -> Duration {
    samples.sort();
    samples[samples.len() * 95 / 100]
}

/// How much to relax the limits. 1 (default) = the CI limits; 4 = the phone
/// targets, for runs on a device (`scripts/device-timing.sh` sets this).
fn budget_scale() -> u32 {
    std::env::var("SUDOKU_BUDGET_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .filter(|&n| n >= 1)
        .unwrap_or(1)
}

/// p95 limit for generating a puzzle of each level: 12 / 25 / 75 ms on CI
/// (desktop, 4x stricter than the phone targets of 50 / 100 / 300 ms).
fn generate_limit(d: Difficulty) -> Duration {
    let ci = match d {
        Difficulty::Easy => Duration::from_millis(12),
        Difficulty::Medium => Duration::from_millis(25),
        Difficulty::Hard => Duration::from_millis(75),
    };
    ci * budget_scale()
}

/// Spec CI gate (Performance): p95 generate per level under its limit, and
/// p95 solve and p95 grade under 0.25 ms.
#[test]
#[ignore = "timing gate; run with --release -- --ignored"]
fn performance_budget() {
    let (mut solve_times, mut grade_times) = (Vec::new(), Vec::new());
    for d in LEVELS {
        let mut gen_times = Vec::new();
        for seed in 0..300u64 {
            let t = Instant::now();
            let p = generate_seeded(d, seed);
            gen_times.push(t.elapsed());

            let board = Board::from_cells(&p.givens).unwrap();
            let t = Instant::now();
            let solved = solve(&board);
            solve_times.push(t.elapsed());
            assert!(solved.is_some());

            let t = Instant::now();
            let g = grade(&board);
            grade_times.push(t.elapsed());
            assert!(g.difficulty.is_some());
        }
        let g = p95(gen_times);
        println!("p95 generate {d:?} = {g:?}");
        assert!(g < generate_limit(d), "generate {d:?} p95 {g:?}");
    }
    let (s, g) = (p95(solve_times), p95(grade_times));
    println!("p95 solve = {s:?}, p95 grade = {g:?}");
    let per_puzzle = Duration::from_micros(250) * budget_scale();
    assert!(s < per_puzzle, "solve p95 {s:?}");
    assert!(g < per_puzzle, "grade p95 {g:?}");
}
