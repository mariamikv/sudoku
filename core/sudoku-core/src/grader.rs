//! Human-style technique grader.
//!
//! The backtracking solver in [`crate::solver`] proves a puzzle has exactly one
//! solution, but it says nothing about how hard the puzzle is for a person.
//! The grader solves the puzzle with human techniques on per-cell candidate
//! masks. It always applies the easiest technique that makes progress, and
//! grades the puzzle by the hardest technique tier it needed.
//!
//! Spec: `openspec/changes/add-difficulty-levels/` (Technique Grader).

use crate::board::{box_of, col_of, row_of, Board, CELLS};
use serde::{Deserialize, Serialize};

/// Player-facing difficulty level. Each level matches one technique tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

/// A solving technique the grader knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Technique {
    NakedSingle,
    HiddenSingle,
    Pointing,
    Claiming,
    NakedPair,
    HiddenPair,
    NakedTriple,
    HiddenTriple,
    XWing,
    Swordfish,
    XyWing,
}

impl Technique {
    /// The difficulty tier this technique belongs to.
    pub fn tier(self) -> Difficulty {
        use Technique::*;
        match self {
            NakedSingle | HiddenSingle => Difficulty::Easy,
            Pointing | Claiming | NakedPair | HiddenPair => Difficulty::Medium,
            NakedTriple | HiddenTriple | XWing | Swordfish | XyWing => Difficulty::Hard,
        }
    }
}

/// One grader step: the technique used and what it changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub technique: Technique,
    /// Digits placed, as `(cell, digit)`.
    pub placements: Vec<(u8, u8)>,
    /// Candidates removed, as `(cell, digit)`.
    pub eliminations: Vec<(u8, u8)>,
}

/// Result of grading a puzzle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grade {
    /// Hardest tier used, or `None` (Unrated) if the techniques could not
    /// finish the puzzle.
    pub difficulty: Option<Difficulty>,
    /// Steps in the order they were applied.
    pub steps: Vec<Step>,
}

/// Board plus explicit candidate masks.
///
/// Masks start as the board's candidates. Placements remove the digit from
/// every peer. Eliminations by techniques such as pairs are kept here; they
/// cannot be derived from the board.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CandidateGrid {
    board: Board,
    masks: [u16; CELLS],
}

// TODO(task 1.2): remove once grade() uses the grid outside tests.
#[cfg_attr(not(test), allow(dead_code))]
impl CandidateGrid {
    pub(crate) fn new(board: &Board) -> Self {
        Self {
            board: *board,
            masks: std::array::from_fn(|i| board.candidates(i)),
        }
    }

    pub(crate) fn board(&self) -> &Board {
        &self.board
    }

    /// Candidate bitmask of cell `i` (bit `d` = digit `d`); 0 if filled.
    pub(crate) fn candidates(&self, i: usize) -> u16 {
        self.masks[i]
    }

    /// Places `d` in cell `i` and removes `d` from the candidates of every peer.
    pub(crate) fn place(&mut self, i: usize, d: u8) {
        self.board.place(i, d);
        self.masks[i] = 0;
        let bit = !(1u16 << d);
        let (r, c, b) = (row_of(i), col_of(i), box_of(i));
        for (j, mask) in self.masks.iter_mut().enumerate() {
            if row_of(j) == r || col_of(j) == c || box_of(j) == b {
                *mask &= bit;
            }
        }
    }

    /// Removes candidate `d` from cell `i`. Returns whether it was present.
    pub(crate) fn eliminate(&mut self, i: usize, d: u8) -> bool {
        let bit = 1u16 << d;
        let present = self.masks[i] & bit != 0;
        self.masks[i] &= !bit;
        present
    }

    pub(crate) fn is_solved(&self) -> bool {
        self.board.is_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    fn peers(i: usize, j: usize) -> bool {
        i != j && (row_of(i) == row_of(j) || col_of(i) == col_of(j) || box_of(i) == box_of(j))
    }

    #[test]
    fn difficulty_is_ordered() {
        assert!(Difficulty::Easy < Difficulty::Medium);
        assert!(Difficulty::Medium < Difficulty::Hard);
    }

    #[test]
    fn difficulty_serializes_lowercase() {
        assert_eq!(
            serde_json::to_string(&Difficulty::Medium).unwrap(),
            "\"medium\""
        );
        let d: Difficulty = serde_json::from_str("\"hard\"").unwrap();
        assert_eq!(d, Difficulty::Hard);
        assert!(serde_json::from_str::<Difficulty>("\"expert\"").is_err());
    }

    #[test]
    fn techniques_map_to_tiers() {
        use Technique::*;
        for t in [NakedSingle, HiddenSingle] {
            assert_eq!(t.tier(), Difficulty::Easy, "{t:?}");
        }
        for t in [Pointing, Claiming, NakedPair, HiddenPair] {
            assert_eq!(t.tier(), Difficulty::Medium, "{t:?}");
        }
        for t in [NakedTriple, HiddenTriple, XWing, Swordfish, XyWing] {
            assert_eq!(t.tier(), Difficulty::Hard, "{t:?}");
        }
    }

    #[test]
    fn grid_starts_with_board_candidates() {
        let board = Board::parse(PUZZLE).unwrap();
        let grid = CandidateGrid::new(&board);
        assert_eq!(grid.board(), &board);
        for i in 0..CELLS {
            assert_eq!(grid.candidates(i), board.candidates(i), "cell {i}");
        }
    }

    #[test]
    fn place_clears_cell_and_removes_digit_from_peers() {
        let board = Board::parse(PUZZLE).unwrap();
        let mut grid = CandidateGrid::new(&board);
        // Cell 2 (row 0, col 2) can hold 4 in the reference solution.
        assert!(grid.candidates(2) & (1 << 4) != 0);
        grid.place(2, 4);
        assert_eq!(grid.board().get(2), 4);
        assert_eq!(grid.candidates(2), 0);
        for j in 0..CELLS {
            if peers(2, j) {
                assert_eq!(grid.candidates(j) & (1 << 4), 0, "peer {j}");
            } else if j != 2 {
                assert_eq!(grid.candidates(j), board.candidates(j), "non-peer {j}");
            }
        }
    }

    #[test]
    fn eliminate_reports_whether_candidate_was_present() {
        let board = Board::parse(PUZZLE).unwrap();
        let mut grid = CandidateGrid::new(&board);
        let before = grid.candidates(2);
        assert!(before & (1 << 4) != 0);
        assert!(grid.eliminate(2, 4));
        assert_eq!(grid.candidates(2), before & !(1 << 4));
        assert!(!grid.eliminate(2, 4));
        // The board itself is untouched by eliminations.
        assert_eq!(grid.board(), &board);
    }

    #[test]
    fn is_solved_only_when_full() {
        let board = Board::parse(PUZZLE).unwrap();
        assert!(!CandidateGrid::new(&board).is_solved());
        let solved = crate::solver::solve(&board).unwrap();
        assert!(CandidateGrid::new(&solved).is_solved());
    }
}
