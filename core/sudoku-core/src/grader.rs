//! Human-style technique grader.
//!
//! The backtracking solver in [`crate::solver`] proves a puzzle has exactly one
//! solution, but it says nothing about how hard the puzzle is for a person.
//! The grader solves the puzzle with human techniques on per-cell candidate
//! masks. It always applies the easiest technique that makes progress, and
//! grades the puzzle by the hardest technique tier it needed.
//!
//! Spec: `openspec/changes/add-difficulty-levels/` (Technique Grader).

use crate::board::{box_of, col_of, row_of, Board, ALL_DIGITS, CELLS};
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CandidateGrid {
    board: Board,
    masks: [u16; CELLS],
}

impl CandidateGrid {
    pub(crate) fn new(board: &Board) -> Self {
        Self {
            board: *board,
            masks: std::array::from_fn(|i| board.candidates(i)),
        }
    }

    #[cfg(test)]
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

/// The 27 units: rows 0..9, columns 9..18, boxes 18..27. Each lists its 9 cells.
const UNITS: [[u8; 9]; 27] = build_units();

const fn build_units() -> [[u8; 9]; 27] {
    let mut units = [[0u8; 9]; 27];
    let mut n = 0;
    while n < 9 {
        let mut k = 0;
        while k < 9 {
            units[n][k] = (n * 9 + k) as u8; // row n
            units[9 + n][k] = (k * 9 + n) as u8; // column n
            let (r0, c0) = ((n / 3) * 3, (n % 3) * 3);
            units[18 + n][k] = ((r0 + k / 3) * 9 + c0 + k % 3) as u8; // box n
            k += 1;
        }
        n += 1;
    }
    units
}

/// A technique looks at the grid and returns the step it would take, if any.
type TechniqueFn = fn(&CandidateGrid) -> Option<Step>;

/// Techniques from easiest to hardest. The grader always uses the first one
/// that applies.
const TECHNIQUES: &[TechniqueFn] = &[naked_single, hidden_single, pointing, claiming];

/// Grades a puzzle by the hardest technique tier needed to solve it.
///
/// The grader never guesses. It assumes the puzzle has a unique solution (the
/// generator checks this first); a board it cannot finish is Unrated.
pub fn grade(board: &Board) -> Grade {
    let mut grid = CandidateGrid::new(board);
    let mut steps = Vec::new();
    let mut hardest = Difficulty::Easy;
    loop {
        if grid.is_solved() {
            return Grade {
                difficulty: Some(hardest),
                steps,
            };
        }
        if grid.is_broken() {
            break;
        }
        let Some(step) = TECHNIQUES.iter().find_map(|technique| technique(&grid)) else {
            break;
        };
        hardest = hardest.max(step.technique.tier());
        grid.apply(&step);
        steps.push(step);
    }
    Grade {
        difficulty: None,
        steps,
    }
}

impl CandidateGrid {
    /// Applies a step's placements and eliminations.
    fn apply(&mut self, step: &Step) {
        let before = *self;
        for &(i, d) in &step.placements {
            self.place(usize::from(i), d);
        }
        for &(i, d) in &step.eliminations {
            self.eliminate(usize::from(i), d);
        }
        debug_assert_ne!(before, *self, "step made no progress: {step:?}");
    }

    /// Whether some empty cell has no candidates, or some unit has a missing
    /// digit that fits nowhere. Such a board cannot be solved.
    fn is_broken(&self) -> bool {
        if (0..CELLS).any(|i| self.board.get(i) == 0 && self.masks[i] == 0) {
            return true;
        }
        UNITS.iter().any(|unit| {
            let mut placed = 0u16;
            let mut possible = 0u16;
            for &i in unit {
                let i = usize::from(i);
                placed |= 1 << self.board.get(i);
                possible |= self.masks[i];
            }
            (placed | possible) & ALL_DIGITS != ALL_DIGITS
        })
    }
}

/// A cell with exactly one candidate: place it.
fn naked_single(grid: &CandidateGrid) -> Option<Step> {
    (0..CELLS).find_map(|i| {
        let mask = grid.candidates(i);
        (mask.count_ones() == 1).then(|| Step {
            technique: Technique::NakedSingle,
            placements: vec![(i as u8, mask.trailing_zeros() as u8)],
            eliminations: Vec::new(),
        })
    })
}

/// A digit that fits in only one cell of a row, column or box: place it.
fn hidden_single(grid: &CandidateGrid) -> Option<Step> {
    for unit in &UNITS {
        for d in 1..=9u8 {
            let bit = 1u16 << d;
            let mut homes = unit
                .iter()
                .filter(|&&i| grid.candidates(usize::from(i)) & bit != 0);
            if let (Some(&i), None) = (homes.next(), homes.next()) {
                return Some(Step {
                    technique: Technique::HiddenSingle,
                    placements: vec![(i, d)],
                    eliminations: Vec::new(),
                });
            }
        }
    }
    None
}

/// Pointing: inside a box, all candidates for a digit lie in one row or
/// column. The digit can be removed from the rest of that row or column.
fn pointing(grid: &CandidateGrid) -> Option<Step> {
    for (b, unit) in UNITS[18..].iter().enumerate() {
        for d in 1..=9u8 {
            let Some((first, mut rest)) = split_homes(grid, unit, d) else {
                continue;
            };
            let line = if rest.all(|i| row_of(i) == row_of(first)) {
                &UNITS[row_of(first)]
            } else if homes(grid, unit, d).all(|i| col_of(i) == col_of(first)) {
                &UNITS[9 + col_of(first)]
            } else {
                continue;
            };
            let step = eliminate_outside(grid, line, d, Technique::Pointing, |i| box_of(i) == b);
            if step.is_some() {
                return step;
            }
        }
    }
    None
}

/// Claiming (box/line reduction): inside a row or column, all candidates for
/// a digit lie in one box. The digit can be removed from the rest of that box.
fn claiming(grid: &CandidateGrid) -> Option<Step> {
    for (n, unit) in UNITS[..18].iter().enumerate() {
        let on_line = |i: usize| {
            if n < 9 {
                row_of(i) == n
            } else {
                col_of(i) == n - 9
            }
        };
        for d in 1..=9u8 {
            let Some((first, mut rest)) = split_homes(grid, unit, d) else {
                continue;
            };
            if !rest.all(|i| box_of(i) == box_of(first)) {
                continue;
            }
            let bx = &UNITS[18 + box_of(first)];
            let step = eliminate_outside(grid, bx, d, Technique::Claiming, on_line);
            if step.is_some() {
                return step;
            }
        }
    }
    None
}

/// Cells of `unit` where digit `d` is still a candidate.
fn homes<'a>(
    grid: &'a CandidateGrid,
    unit: &'a [u8; 9],
    d: u8,
) -> impl Iterator<Item = usize> + 'a {
    unit.iter()
        .map(|&i| usize::from(i))
        .filter(move |&i| grid.candidates(i) & (1 << d) != 0)
}

/// The first home of `d` in `unit` and an iterator over the others, or `None`
/// if `d` has no home there.
fn split_homes<'a>(
    grid: &'a CandidateGrid,
    unit: &'a [u8; 9],
    d: u8,
) -> Option<(usize, impl Iterator<Item = usize> + 'a)> {
    let mut it = homes(grid, unit, d);
    it.next().map(|first| (first, it))
}

/// A step removing `d` from every cell of `unit` that is not `keep` and still
/// has `d` as a candidate. `None` if there is nothing to remove.
fn eliminate_outside(
    grid: &CandidateGrid,
    unit: &[u8; 9],
    d: u8,
    technique: Technique,
    keep: impl Fn(usize) -> bool,
) -> Option<Step> {
    let eliminations: Vec<(u8, u8)> = homes(grid, unit, d)
        .filter(|&i| !keep(i))
        .map(|i| (i as u8, d))
        .collect();
    (!eliminations.is_empty()).then_some(Step {
        technique,
        placements: Vec::new(),
        eliminations,
    })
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

    // ---- Task 1.2: singles and the grade loop ----

    #[test]
    fn naked_single_places_the_only_candidate() {
        let mut grid = CandidateGrid::new(&Board::empty());
        for d in 2..=9 {
            grid.eliminate(40, d);
        }
        let step = naked_single(&grid).expect("naked single at cell 40");
        assert_eq!(step.technique, Technique::NakedSingle);
        assert_eq!(step.placements, vec![(40, 1)]);
        assert!(step.eliminations.is_empty());
    }

    #[test]
    fn hidden_single_finds_digit_with_one_home_in_a_unit() {
        // Remove 5 from every cell of row 0 except cell 0. Cell 0 still has
        // nine candidates, so this is not a naked single.
        let mut grid = CandidateGrid::new(&Board::empty());
        for i in 1..9 {
            grid.eliminate(i, 5);
        }
        assert!(naked_single(&grid).is_none());
        let step = hidden_single(&grid).expect("hidden single at cell 0");
        assert_eq!(step.technique, Technique::HiddenSingle);
        assert_eq!(step.placements, vec![(0, 5)]);
    }

    #[test]
    fn no_singles_on_empty_board() {
        let grid = CandidateGrid::new(&Board::empty());
        assert!(naked_single(&grid).is_none());
        assert!(hidden_single(&grid).is_none());
    }

    #[test]
    fn singles_only_puzzle_grades_easy_and_matches_solver() {
        let board = Board::parse(PUZZLE).unwrap();
        let g = grade(&board);
        assert_eq!(g.difficulty, Some(Difficulty::Easy));
        assert!(g
            .steps
            .iter()
            .all(|s| s.technique.tier() == Difficulty::Easy));
        // Replaying the steps fills exactly the empty cells with the solution.
        let solution = crate::solver::solve(&board).unwrap();
        let mut replay = board;
        for s in &g.steps {
            for &(i, d) in &s.placements {
                assert_eq!(solution.get(usize::from(i)), d, "cell {i}");
                replay.place(usize::from(i), d);
            }
        }
        assert_eq!(replay, solution);
    }

    #[test]
    fn solved_board_grades_easy_with_no_steps() {
        let solved = crate::solver::solve(&Board::parse(PUZZLE).unwrap()).unwrap();
        let g = grade(&solved);
        assert_eq!(g.difficulty, Some(Difficulty::Easy));
        assert!(g.steps.is_empty());
    }

    #[test]
    fn stuck_board_is_unrated() {
        // An empty board has many solutions and no forced moves.
        let g = grade(&Board::empty());
        assert_eq!(g.difficulty, None);
        assert!(g.steps.is_empty());
    }

    #[test]
    fn contradictory_board_is_unrated_without_panicking() {
        // Row 0 holds 1..=8 and column 8 holds 9 lower down, so cell 8 has
        // no candidates.
        let mut cells = [0u8; CELLS];
        for (c, cell) in cells.iter_mut().take(8).enumerate() {
            *cell = c as u8 + 1;
        }
        cells[9 * 4 + 8] = 9;
        let board = Board::from_cells(&cells).unwrap();
        assert_eq!(grade(&board).difficulty, None);
    }

    // ---- Task 1.3: locked candidates ----

    /// An empty-board grid with digit `d` removed from `cells`.
    fn grid_without(d: u8, cells: &[usize]) -> CandidateGrid {
        let mut grid = CandidateGrid::new(&Board::empty());
        for &i in cells {
            grid.eliminate(i, d);
        }
        grid
    }

    fn elims(d: u8, cells: &[usize]) -> Vec<(u8, u8)> {
        cells.iter().map(|&i| (i as u8, d)).collect()
    }

    #[test]
    fn pointing_along_a_row() {
        // In box 0, 5 is only possible in row 0 (cells 0, 1, 2), so 5 leaves
        // the rest of row 0.
        let grid = grid_without(5, &[9, 10, 11, 18, 19, 20]);
        let step = pointing(&grid).expect("pointing in box 0");
        assert_eq!(step.technique, Technique::Pointing);
        assert!(step.placements.is_empty());
        assert_eq!(step.eliminations, elims(5, &[3, 4, 5, 6, 7, 8]));
    }

    #[test]
    fn pointing_along_a_column() {
        // In box 0, 7 is only possible in column 0 (cells 0, 9, 18), so 7
        // leaves the rest of column 0.
        let grid = grid_without(7, &[1, 2, 10, 11, 19, 20]);
        let step = pointing(&grid).expect("pointing in box 0");
        assert_eq!(step.eliminations, elims(7, &[27, 36, 45, 54, 63, 72]));
    }

    #[test]
    fn claiming_from_a_row() {
        // In row 0, 5 is only possible in box 0 (cells 0, 1, 2), so 5 leaves
        // the rest of box 0. No box is restricted to one line, so this is
        // not pointing.
        let grid = grid_without(5, &[3, 4, 5, 6, 7, 8]);
        assert!(pointing(&grid).is_none());
        let step = claiming(&grid).expect("claiming in row 0");
        assert_eq!(step.technique, Technique::Claiming);
        assert!(step.placements.is_empty());
        assert_eq!(step.eliminations, elims(5, &[9, 10, 11, 18, 19, 20]));
    }

    #[test]
    fn claiming_from_a_column() {
        // In column 8, 3 is only possible in box 8 (cells 62, 71, 80).
        let grid = grid_without(3, &[8, 17, 26, 35, 44, 53]);
        let step = claiming(&grid).expect("claiming in column 8");
        assert_eq!(step.eliminations, elims(3, &[60, 61, 69, 70, 78, 79]));
    }

    #[test]
    fn locked_candidates_need_something_to_remove() {
        let empty = CandidateGrid::new(&Board::empty());
        assert!(pointing(&empty).is_none());
        assert!(claiming(&empty).is_none());

        // Once the pointing step is applied, there is nothing left to remove.
        let mut grid = grid_without(5, &[9, 10, 11, 18, 19, 20]);
        let step = pointing(&grid).unwrap();
        grid.apply(&step);
        assert!(pointing(&grid).is_none());
    }

    #[test]
    fn locked_candidates_come_after_singles() {
        let order: Vec<TechniqueFn> = vec![naked_single, hidden_single, pointing, claiming];
        assert_eq!(TECHNIQUES.len(), order.len());
        // Compare addresses (`std::ptr::fn_addr_eq` needs Rust 1.85; MSRV is 1.75).
        for (a, b) in TECHNIQUES.iter().zip(&order) {
            assert_eq!(*a as usize, *b as usize);
        }
    }
}
