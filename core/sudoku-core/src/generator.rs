//! Puzzle generator: randomized fill, dig down while keeping a unique
//! solution, then fill back until the technique grade matches the level.
//!
//! The reference article also fills a grid with DFS and then removes cells
//! up to a per-level quota, but it never checks uniqueness and sets the level
//! by blank count alone. Here every removal keeps exactly one solution, so
//! "the correct digit" is always well defined, and the level comes from the
//! techniques a person needs (see [`crate::grader`]).
//!
//! Spec: `openspec/changes/add-difficulty-levels/` (Difficulty Levels).

use crate::board::{Board, CELLS};
use crate::grader::{grade, Difficulty};
use crate::solver::{count_solutions, solve_randomized};
use rand::rngs::SmallRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use std::ops::RangeInclusive;

/// A generated puzzle and its unique solution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Puzzle {
    /// Clue cells (0 = blank for the player to fill).
    pub givens: [u8; CELLS],
    /// The unique complete solution.
    pub solution: [u8; CELLS],
    /// The level this puzzle was generated for.
    pub difficulty: Difficulty,
}

/// Clue-count range for a level (inclusive). The technique grade decides the
/// level; the range is a second guard on how full the board looks.
pub fn givens_range(difficulty: Difficulty) -> RangeInclusive<usize> {
    match difficulty {
        Difficulty::Easy => 36..=45,
        Difficulty::Medium => 30..=35,
        Difficulty::Hard => 25..=31,
    }
}

/// How many fresh grids the generator tries for a level before accepting
/// the best attempt.
pub fn max_attempts(difficulty: Difficulty) -> usize {
    match difficulty {
        Difficulty::Easy => 5,
        Difficulty::Medium => 30,
        Difficulty::Hard => 40,
    }
}

/// Generates a puzzle for `difficulty`: unique solution, technique grade
/// equal to `difficulty`, and a clue count in [`givens_range`].
///
/// Each attempt fills a fresh grid and digs it while grading (see
/// [`dig_graded`]). The first attempt that hits the exact grade inside the
/// range wins. If none does, the best attempt is returned: highest grade
/// (never above `difficulty`), then in range, then fewest givens.
pub fn generate(difficulty: Difficulty, rng: &mut SmallRng) -> Puzzle {
    let range = givens_range(difficulty);
    let mut best: Option<(Puzzle, (Difficulty, bool, usize))> = None;
    for _ in 0..max_attempts(difficulty) {
        let target = rng.gen_range(range.clone());
        let solution = random_full_grid(rng);
        let (givens, grade) = dig_graded(&solution, difficulty, target, rng);
        let puzzle = Puzzle {
            givens,
            solution,
            difficulty,
        };
        let n = puzzle.given_count();
        if grade == difficulty && range.contains(&n) {
            return puzzle;
        }
        // Higher is better: grade, then in range, then fewer givens.
        let rank = (grade, range.contains(&n), CELLS - n);
        if best.as_ref().map_or(true, |(_, r)| rank > *r) {
            best = Some((puzzle, rank));
        }
    }
    best.expect("max_attempts > 0").0
}

/// Fewest givens the first dig phase may leave (17 is the known minimum for
/// a unique 9x9 puzzle).
const DIG_FLOOR: usize = 17;

/// Digs a grid to a graded puzzle for `level`, in two phases:
///
/// 1. **Dig down:** remove clues (symmetric pairs where possible) while the
///    solution stays unique, as far as [`DIG_FLOOR`]. The result is usually
///    harder than `level`, or Unrated.
/// 2. **Fill back:** if it is harder, try putting back each empty cell's
///    solution digit, one at a time, and keep the first one that lands the
///    grade exactly on `level`. Then keep adding clues that leave the grade
///    at `level`, until there are at least `target` givens.
///
/// Adding clues never breaks uniqueness. If no single clue lands on `level`,
/// clues are added until the grade is at most `level`, so the result is
/// never harder than requested; [`generate`] then tries a fresh grid.
/// Returns the givens and their grade.
fn dig_graded(
    solution: &[u8; CELLS],
    level: Difficulty,
    target: usize,
    rng: &mut SmallRng,
) -> ([u8; CELLS], Difficulty) {
    let mut board = Board::from_cells(&dig(solution, DIG_FLOOR, rng)).expect("dug grid is valid");
    let mut current = grade(&board).difficulty;

    let mut order: [u8; CELLS] = std::array::from_fn(|i| i as u8);
    order.shuffle(rng);
    let empty_cells = |board: &Board| -> Vec<usize> {
        order
            .iter()
            .map(|&i| usize::from(i))
            .filter(|&i| board.get(i) == 0)
            .collect()
    };
    let with_clue = |board: &Board, i: usize| {
        let mut next = *board;
        next.place(i, solution[i]);
        next
    };

    // Harder than `level`: look for one clue that lands exactly on it.
    if current.map_or(true, |g| g > level) {
        for i in empty_cells(&board) {
            let next = with_clue(&board, i);
            if grade(&next).difficulty == Some(level) {
                (board, current) = (next, Some(level));
                break;
            }
        }
    }

    // At `level`: add clues that keep it there, up to `target` givens.
    if current == Some(level) {
        for i in empty_cells(&board) {
            if board.filled_count() >= target {
                break;
            }
            let next = with_clue(&board, i);
            if grade(&next).difficulty == Some(level) {
                board = next;
            }
        }
    }

    // Safety net: never return a puzzle harder than `level` or Unrated.
    for i in empty_cells(&board) {
        if current.is_some_and(|g| g <= level) {
            break;
        }
        board.place(i, solution[i]);
        current = grade(&board).difficulty;
    }
    let current = current.expect("a full board grades Easy");
    (*board.cells(), current)
}

/// Same as [`generate`], from a fixed seed. Repeatable, for tests.
pub fn generate_seeded(difficulty: Difficulty, seed: u64) -> Puzzle {
    generate(difficulty, &mut SmallRng::seed_from_u64(seed))
}

impl Puzzle {
    /// Number of clue cells.
    pub fn given_count(&self) -> usize {
        self.givens.iter().filter(|&&v| v != 0).count()
    }
}

/// Builds a random complete valid grid.
///
/// Boxes 0, 4 and 8 share no row, column or box, so each is filled with an
/// independent random permutation first. The solver then completes the grid
/// with candidates tried in random order.
fn random_full_grid(rng: &mut SmallRng) -> [u8; CELLS] {
    loop {
        let mut board = Board::empty();
        for bx in [0usize, 4, 8] {
            let mut digits: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
            digits.shuffle(rng);
            let (r0, c0) = ((bx / 3) * 3, (bx % 3) * 3);
            for (k, &d) in digits.iter().enumerate() {
                board.place((r0 + k / 3) * 9 + c0 + k % 3, d);
            }
        }
        if let Some(full) = solve_randomized(&board, rng) {
            return *full.cells();
        }
    }
}

/// Removes clues in random order (in 180°-symmetric pairs where possible),
/// keeping each removal only if the solution stays unique. Never goes below
/// `min_givens`.
fn dig(solution: &[u8; CELLS], min_givens: usize, rng: &mut SmallRng) -> [u8; CELLS] {
    let mut board = Board::from_cells(solution).expect("solution grid is valid");
    let mut givens = CELLS;

    let mut order: [u8; CELLS] = std::array::from_fn(|i| i as u8);
    order.shuffle(rng);

    for &i in &order {
        if givens <= min_givens {
            break;
        }
        let i = usize::from(i);
        if board.get(i) == 0 {
            continue; // already removed as the mirror of an earlier cell
        }
        let j = CELLS - 1 - i;
        let pair = j != i && board.get(j) != 0 && givens >= min_givens + 2;
        let (di, dj) = (board.get(i), board.get(j));

        board.clear(i);
        if pair {
            board.clear(j);
        }
        if count_solutions(&board, 2) == 1 {
            givens -= if pair { 2 } else { 1 };
        } else {
            board.place(i, di);
            if pair {
                board.place(j, dj);
            }
        }
    }
    *board.cells()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::solve;

    const LEVELS: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

    // ---- Task 2.1: per-level API ----

    #[test]
    fn level_constants_match_the_design() {
        assert_eq!(givens_range(Difficulty::Easy), 36..=45);
        assert_eq!(givens_range(Difficulty::Medium), 30..=35);
        assert_eq!(givens_range(Difficulty::Hard), 25..=31);
        assert_eq!(max_attempts(Difficulty::Easy), 5);
        assert_eq!(max_attempts(Difficulty::Medium), 30);
        assert_eq!(max_attempts(Difficulty::Hard), 40);
    }

    #[test]
    fn generate_tags_the_requested_level() {
        for d in LEVELS {
            assert_eq!(generate_seeded(d, 7).difficulty, d);
        }
    }

    #[test]
    fn generate_gives_unique_consistent_puzzles_for_every_level() {
        for d in LEVELS {
            for seed in 0..10 {
                let p = generate_seeded(d, seed);
                let board = Board::from_cells(&p.givens).unwrap();
                assert_eq!(count_solutions(&board, 2), 1, "{d:?} seed {seed}");
                assert_eq!(solve(&board).unwrap().cells(), &p.solution);
                for i in 0..CELLS {
                    assert!(p.givens[i] == 0 || p.givens[i] == p.solution[i]);
                }
            }
        }
    }

    #[test]
    fn generate_never_goes_below_the_level_range() {
        for d in LEVELS {
            let range = givens_range(d);
            for seed in 0..10 {
                let n = generate_seeded(d, seed).given_count();
                assert!(n >= *range.start(), "{d:?} seed {seed}: {n} givens");
            }
        }
    }

    #[test]
    fn easy_and_medium_land_in_their_clue_range() {
        for d in [Difficulty::Easy, Difficulty::Medium] {
            let range = givens_range(d);
            for seed in 0..20 {
                let n = generate_seeded(d, seed).given_count();
                assert!(range.contains(&n), "{d:?} seed {seed}: {n} givens");
            }
        }
    }

    // ---- Task 2.2: grading while digging ----

    fn grade_of(p: &Puzzle) -> Option<Difficulty> {
        crate::grader::grade(&Board::from_cells(&p.givens).unwrap()).difficulty
    }

    #[test]
    fn easy_and_medium_puzzles_grade_exactly_at_their_level() {
        for d in [Difficulty::Easy, Difficulty::Medium] {
            for seed in 0..10 {
                let p = generate_seeded(d, seed);
                assert_eq!(grade_of(&p), Some(d), "{d:?} seed {seed}");
            }
        }
    }

    #[test]
    fn hard_puzzles_grade_hard() {
        for seed in 0..5 {
            let p = generate_seeded(Difficulty::Hard, seed);
            assert_eq!(grade_of(&p), Some(Difficulty::Hard), "seed {seed}");
        }
    }

    #[test]
    fn puzzles_are_never_harder_than_requested_or_unrated() {
        for d in LEVELS {
            for seed in 10..20 {
                let g = grade_of(&generate_seeded(d, seed));
                assert!(g.is_some_and(|g| g <= d), "{d:?} seed {seed}: {g:?}");
            }
        }
    }

    #[test]
    fn generate_is_deterministic_per_level() {
        for d in LEVELS {
            assert_eq!(generate_seeded(d, 42), generate_seeded(d, 42));
            assert_ne!(generate_seeded(d, 1), generate_seeded(d, 2));
        }
    }
}
