//! Daily puzzles never change: the same date and level give the same puzzle on
//! every phone and in every version of the app.
//!
//! **If a fingerprint here no longer matches, don't record the new one.** Keep
//! the old way of making puzzles for the dates it was released for, and start
//! the new one on a future date (`openspec/changes/add-daily-puzzle/design.md`
//! §1).
//!
//! Spec: `openspec/changes/add-daily-puzzle/specs/daily-puzzle/spec.md` (Daily
//! Puzzles). CI also runs this file on a 32-bit processor.

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use sudoku_core::generator::givens_range;
use sudoku_core::{count_solutions, daily_puzzle, grade, Board, Day, Difficulty, Puzzle};

const LEVELS: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

/// Makes the puzzles of `days` days from `first`, in order, and checks each one.
fn puzzles(first: Day, days: usize) -> Vec<Puzzle> {
    let wanted: Vec<(Day, Difficulty)> = std::iter::successors(Some(first), |d| d.next())
        .take(days)
        .flat_map(|day| LEVELS.map(|level| (day, level)))
        .collect();
    let made = Mutex::new(vec![None; wanted.len()]);
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(day, level)) = wanted.get(i) else {
                    break;
                };
                let puzzle = daily_puzzle(day, level);
                check(&puzzle, day, level);
                made.lock().unwrap()[i] = Some(puzzle);
            });
        }
    });
    made.into_inner().unwrap().into_iter().flatten().collect()
}

fn check(puzzle: &Puzzle, day: Day, level: Difficulty) {
    let board = Board::from_cells(&puzzle.givens).unwrap();
    assert_eq!(puzzle.difficulty, level, "{day} {level:?}");
    assert_eq!(grade(&board).difficulty, Some(level), "{day} {level:?}");
    assert!(
        givens_range(level).contains(&puzzle.given_count()),
        "{day} {level:?}"
    );
    assert_eq!(count_solutions(&board, 2), 1, "{day} {level:?}");
}

/// FNV-1a, 64 bits, over every clue and every solution.
fn fingerprint(puzzles: &[Puzzle]) -> u64 {
    puzzles
        .iter()
        .flat_map(|p| p.givens.iter().chain(&p.solution))
        .fold(0xcbf2_9ce4_8422_2325, |hash, &digit| {
            (hash ^ u64::from(digit)).wrapping_mul(0x0100_0000_01b3)
        })
}

#[test]
fn january_2027_never_changes() {
    let made = puzzles(Day::new(2027, 1, 1).unwrap(), 31);
    assert_eq!(made.len(), 93);
    assert_eq!(fingerprint(&made), 0xcfdf_0f7d_2f46_bf17);
}

#[test]
#[ignore = "slow in debug; run with --release -- --ignored"]
fn ten_years_never_change() {
    let made = puzzles(Day::new(2027, 1, 1).unwrap(), 3653);
    assert_eq!(made.len(), 10_959);
    for level in LEVELS {
        let of_level = made.iter().filter(|p| p.difficulty == level);
        let different: HashSet<_> = of_level.map(|p| p.givens).collect();
        assert_eq!(different.len(), 3653, "two {level:?} puzzles are the same");
    }
    assert_eq!(fingerprint(&made), 0xa336_74e1_c325_3205);
}
