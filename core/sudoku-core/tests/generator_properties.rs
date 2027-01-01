//! Property tests for the generator, plus release-mode gates for clue range
//! and speed.
//!
//! The ignored tests are meant for release builds:
//! `cargo test --release -- --ignored`

use proptest::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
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

/// The two release gates take turns, so nothing else runs while one is timed.
static ONE_GATE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Spec (Difficulty Levels, "Exact grade"): across 1,000 seeds per level, at
/// least 99% grade exactly at the level with a clue count in its range, and
/// 100% grade at or below it (never Unrated). Every puzzle is unique and
/// agrees with its solution.
///
/// Hard gets 4,000: about 1 in 200 misses its level, so 1,000 seeds can land
/// on either side of the limit by chance.
#[test]
#[ignore = "slow in debug; run with --release -- --ignored"]
fn levels_over_many_seeds() {
    let _turn = ONE_GATE_AT_A_TIME.lock();
    for (d, seeds) in [
        (Difficulty::Easy, 1000u64),
        (Difficulty::Medium, 1000),
        (Difficulty::Hard, 4000),
    ] {
        let counts = Mutex::new(std::collections::BTreeMap::new());
        let exact = AtomicU64::new(0);
        let next = AtomicU64::new(0);
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= seeds {
                        break;
                    }
                    let (n, is_exact) = check_puzzle(d, seed);
                    *counts.lock().unwrap().entry(n).or_insert(0) += 1;
                    exact.fetch_add(is_exact.into(), Ordering::Relaxed);
                });
            }
        });
        let (exact, counts) = (exact.into_inner(), counts.into_inner().unwrap());
        println!("{d:?}: {exact}/{seeds} exact; givens histogram {counts:?}");
        assert!(
            exact * 100 >= seeds * 99,
            "{d:?}: only {exact}/{seeds} exact"
        );
    }
}

/// Checks what must hold for every puzzle. Returns its number of givens and
/// whether it is exactly at its level, in its clue range.
fn check_puzzle(d: Difficulty, seed: u64) -> (usize, bool) {
    let p = generate_seeded(d, seed);
    let board = Board::from_cells(&p.givens).unwrap();
    assert_eq!(count_solutions(&board, 2), 1, "{d:?} seed {seed}");
    assert!((0..CELLS).all(|i| p.givens[i] == 0 || p.givens[i] == p.solution[i]));
    let g = grade(&board).difficulty;
    assert!(g.is_some_and(|g| g <= d), "{d:?} seed {seed}: {g:?}");
    let n = p.given_count();
    (n, g == Some(d) && givens_range(d).contains(&n))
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
    let _turn = ONE_GATE_AT_A_TIME.lock();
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
