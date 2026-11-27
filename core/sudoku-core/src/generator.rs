//! Puzzle generator: randomized fill, then dig holes while keeping a unique
//! solution.
//!
//! The reference article also fills a grid with DFS and then removes cells
//! up to a per-level quota, but it never checks uniqueness. Here every removal
//! is kept only if the puzzle still has exactly one solution, so "the correct
//! digit" for a cell is always well defined.

use crate::board::{Board, CELLS};
use crate::solver::{count_solutions, solve_randomized};
use rand::rngs::SmallRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

/// Fewest givens a Medium puzzle may have.
pub const MEDIUM_MIN_GIVENS: usize = 30;
/// Most givens a Medium puzzle should have.
pub const MEDIUM_MAX_GIVENS: usize = 34;
/// Number of fresh grids tried before accepting the best result.
pub const MAX_ATTEMPTS: usize = 5;

/// A generated puzzle and its unique solution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Puzzle {
    /// Clue cells (0 = blank for the player to fill).
    pub givens: [u8; CELLS],
    /// The unique complete solution.
    pub solution: [u8; CELLS],
}

impl Puzzle {
    /// Number of clue cells.
    pub fn given_count(&self) -> usize {
        self.givens.iter().filter(|&&v| v != 0).count()
    }
}

/// Generates a Medium puzzle (30–34 givens, unique solution).
pub fn generate_medium(rng: &mut SmallRng) -> Puzzle {
    let mut best: Option<Puzzle> = None;
    for _ in 0..MAX_ATTEMPTS {
        let target = rng.gen_range(MEDIUM_MIN_GIVENS..=MEDIUM_MAX_GIVENS);
        let solution = random_full_grid(rng);
        let givens = dig(&solution, target, rng);
        let puzzle = Puzzle { givens, solution };
        if puzzle.given_count() <= MEDIUM_MAX_GIVENS {
            return puzzle;
        }
        if best.map_or(true, |b| puzzle.given_count() < b.given_count()) {
            best = Some(puzzle);
        }
    }
    best.expect("MAX_ATTEMPTS > 0")
}

/// Same as [`generate_medium`], from a fixed seed. Repeatable, for tests.
pub fn generate_medium_seeded(seed: u64) -> Puzzle {
    generate_medium(&mut SmallRng::seed_from_u64(seed))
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
/// keeping each removal only if the solution stays unique. Stops at `target`
/// givens. Never goes below [`MEDIUM_MIN_GIVENS`].
fn dig(solution: &[u8; CELLS], target: usize, rng: &mut SmallRng) -> [u8; CELLS] {
    let mut board = Board::from_cells(solution).expect("solution grid is valid");
    let mut givens = CELLS;

    let mut order: [u8; CELLS] = std::array::from_fn(|i| i as u8);
    order.shuffle(rng);

    for &i in &order {
        if givens <= target {
            break;
        }
        let i = usize::from(i);
        if board.get(i) == 0 {
            continue; // already removed as the mirror of an earlier cell
        }
        let j = CELLS - 1 - i;
        let pair = j != i && board.get(j) != 0 && givens >= MEDIUM_MIN_GIVENS + 2;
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

    #[test]
    fn generated_puzzle_is_unique_and_consistent() {
        for seed in 0..20 {
            let p = generate_medium_seeded(seed);
            let board = Board::from_cells(&p.givens).unwrap();
            assert_eq!(count_solutions(&board, 2), 1, "seed {seed}");
            assert_eq!(solve(&board).unwrap().cells(), &p.solution, "seed {seed}");
            for i in 0..CELLS {
                assert!(p.givens[i] == 0 || p.givens[i] == p.solution[i]);
            }
        }
    }

    #[test]
    fn clue_count_in_medium_range() {
        for seed in 0..50 {
            let n = generate_medium_seeded(seed).given_count();
            assert!(
                (MEDIUM_MIN_GIVENS..=MEDIUM_MAX_GIVENS).contains(&n),
                "seed {seed} gave {n} givens"
            );
        }
    }

    #[test]
    fn same_seed_same_puzzle() {
        assert_eq!(generate_medium_seeded(42), generate_medium_seeded(42));
        assert_ne!(generate_medium_seeded(1), generate_medium_seeded(2));
    }
}
