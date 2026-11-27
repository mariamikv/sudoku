//! Property tests for the generator, plus release-mode gates for clue range
//! and speed.
//!
//! The ignored tests are meant for release builds:
//! `cargo test --release -- --ignored`

use proptest::prelude::*;
use std::time::{Duration, Instant};
use sudoku_core::board::CELLS;
use sudoku_core::generator::{MEDIUM_MAX_GIVENS, MEDIUM_MIN_GIVENS};
use sudoku_core::{count_solutions, generate_medium_seeded, solve, Board};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn every_puzzle_has_exactly_one_solution(seed in any::<u64>()) {
        let p = generate_medium_seeded(seed);
        let board = Board::from_cells(&p.givens).unwrap();
        prop_assert_eq!(count_solutions(&board, 2), 1);
        let solved = solve(&board).unwrap();
        prop_assert_eq!(solved.cells(), &p.solution);
        prop_assert!(Board::from_cells(&p.solution).unwrap().is_full());
        for i in 0..CELLS {
            prop_assert!(p.givens[i] == 0 || p.givens[i] == p.solution[i]);
        }
        let n = p.given_count();
        prop_assert!(n <= 36, "{} givens", n);
    }
}

/// Spec: across 1,000 seeds, at least 99% are 30–34 givens and all are ≤ 36.
#[test]
#[ignore = "slow in debug; run with --release -- --ignored"]
fn clue_range_over_1000_seeds() {
    let mut in_range = 0;
    for seed in 0..1000u64 {
        let n = generate_medium_seeded(seed).given_count();
        assert!(n <= 36, "seed {seed}: {n} givens");
        if (MEDIUM_MIN_GIVENS..=MEDIUM_MAX_GIVENS).contains(&n) {
            in_range += 1;
        }
    }
    assert!(in_range >= 990, "only {in_range}/1000 in range");
}

fn p95(mut samples: Vec<Duration>) -> Duration {
    samples.sort();
    samples[samples.len() * 95 / 100]
}

/// Spec CI gate (desktop, 4x safety factor): p95 generate < 12 ms, p95 solve < 0.25 ms.
#[test]
#[ignore = "timing gate; run with --release -- --ignored"]
fn performance_budget() {
    let mut gen_times = Vec::new();
    let mut solve_times = Vec::new();
    for seed in 0..300u64 {
        let t = Instant::now();
        let p = generate_medium_seeded(seed);
        gen_times.push(t.elapsed());

        let board = Board::from_cells(&p.givens).unwrap();
        let t = Instant::now();
        let solved = solve(&board);
        solve_times.push(t.elapsed());
        assert!(solved.is_some());
    }
    let (g, s) = (p95(gen_times), p95(solve_times));
    println!("p95 generate = {g:?}, p95 solve = {s:?}");
    assert!(g < Duration::from_millis(12), "generate p95 {g:?}");
    assert!(s < Duration::from_micros(250), "solve p95 {s:?}");
}
