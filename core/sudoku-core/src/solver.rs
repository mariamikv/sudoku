//! Depth-first backtracking solver.
//!
//! The reference article's solver takes the first empty cell, tries 1..=9,
//! scans the row, column and box for each try, and backtracks on failure.
//! This solver uses the same depth-first search, with three standard upgrades:
//!
//! 1. **Bitmask candidates.** Checking a digit is O(1) (see [`Board`]).
//! 2. **MRV.** It branches on the empty cell with the fewest candidates, which
//!    keeps the search tree small.
//! 3. **Naked singles.** A cell with exactly one candidate is filled without
//!    branching. A cell with zero candidates is a dead end and triggers an
//!    immediate backtrack.
//!
//! The search stops early after `limit` solutions. The generator uses
//! `limit = 2` to test for a unique solution.

use crate::board::{Board, CELLS};
use crate::generator::shuffle;
use rand::RngCore;

/// Returns the first solution found, or `None` if the board is unsolvable.
pub fn solve(board: &Board) -> Option<Board> {
    let mut search = Search::new(1, None);
    search.run(*board);
    search.first
}

/// Counts solutions, stopping once `limit` is reached.
pub fn count_solutions(board: &Board, limit: usize) -> usize {
    if limit == 0 {
        return 0;
    }
    let mut search = Search::new(limit, None);
    search.run(*board);
    search.count
}

/// Whether the board has exactly one solution.
pub fn has_unique_solution(board: &Board) -> bool {
    count_solutions(board, 2) == 1
}

/// Like [`solve`], but tries candidates in random order. Used to build random
/// complete grids.
pub(crate) fn solve_randomized(board: &Board, rng: &mut dyn RngCore) -> Option<Board> {
    let mut search = Search::new(1, Some(rng));
    search.run(*board);
    search.first
}

struct Search<'r> {
    limit: usize,
    count: usize,
    first: Option<Board>,
    rng: Option<&'r mut dyn RngCore>,
}

impl<'r> Search<'r> {
    fn new(limit: usize, rng: Option<&'r mut dyn RngCore>) -> Self {
        Self {
            limit,
            count: 0,
            first: None,
            rng,
        }
    }

    fn run(&mut self, mut board: Board) {
        loop {
            // MRV: find the empty cell with the fewest candidates.
            let mut best_cell = usize::MAX;
            let mut best_mask = 0u16;
            let mut best_count = u32::MAX;
            for i in 0..CELLS {
                if board.get(i) != 0 {
                    continue;
                }
                let mask = board.candidates(i);
                let n = mask.count_ones();
                if n < best_count {
                    best_cell = i;
                    best_mask = mask;
                    best_count = n;
                    if n <= 1 {
                        break; // can't do better than a single or a dead end
                    }
                }
            }

            if best_cell == usize::MAX {
                // No empty cells: solved.
                self.count += 1;
                if self.first.is_none() {
                    self.first = Some(board);
                }
                return;
            }

            match best_count {
                0 => return, // dead end, backtrack
                1 => {
                    // Naked single: forced move, no branching needed.
                    board.place(best_cell, best_mask.trailing_zeros() as u8);
                    continue;
                }
                _ => {}
            }

            let mut digits = [0u8; 9];
            let mut len = 0;
            let mut mask = best_mask;
            while mask != 0 {
                digits[len] = mask.trailing_zeros() as u8;
                len += 1;
                mask &= mask - 1;
            }
            if let Some(rng) = self.rng.as_deref_mut() {
                shuffle(&mut digits[..len], rng);
            }

            for &d in &digits[..len] {
                let mut next = board;
                next.place(best_cell, d);
                self.run(next);
                if self.count >= self.limit {
                    return;
                }
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::SmallRng;
    use rand::SeedableRng;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
    const SOLUTION: &str =
        "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

    #[test]
    fn solves_known_puzzle() {
        let solved = solve(&Board::parse(PUZZLE).unwrap()).unwrap();
        assert_eq!(solved.to_digit_string(), SOLUTION);
        assert!(solved.is_full());
    }

    #[test]
    fn known_puzzle_is_unique() {
        assert_eq!(count_solutions(&Board::parse(PUZZLE).unwrap(), 2), 1);
    }

    #[test]
    fn empty_board_stops_at_limit() {
        assert_eq!(count_solutions(&Board::empty(), 2), 2);
        assert_eq!(count_solutions(&Board::empty(), 5), 5);
        assert_eq!(count_solutions(&Board::empty(), 0), 0);
    }

    #[test]
    fn contradictory_board_has_no_solution() {
        // Row 0 holds 1..=8 and column 8 already holds 9, so cell (0, 8) has
        // no candidates. There is no direct conflict, so the board is
        // constructible but unsolvable.
        let mut cells = [0u8; 81];
        for (c, cell) in cells.iter_mut().take(8).enumerate() {
            *cell = c as u8 + 1;
        }
        cells[9 * 4 + 8] = 9;
        let board = Board::from_cells(&cells).unwrap();
        assert_eq!(count_solutions(&board, 2), 0);
        assert!(solve(&board).is_none());
    }

    #[test]
    fn solved_board_counts_once() {
        let b = Board::parse(SOLUTION).unwrap();
        assert_eq!(count_solutions(&b, 2), 1);
    }

    #[test]
    fn randomized_fill_produces_valid_full_grids() {
        let mut rng = SmallRng::seed_from_u64(7);
        let a = solve_randomized(&Board::empty(), &mut rng).unwrap();
        let b = solve_randomized(&Board::empty(), &mut rng).unwrap();
        assert!(a.is_full() && b.is_full());
        // from_cells re-validates every row/col/box constraint.
        assert!(Board::from_cells(a.cells()).is_ok());
        assert_ne!(a, b);
    }
}
