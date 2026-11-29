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
const TECHNIQUES: &[TechniqueFn] = &[
    naked_single,
    hidden_single,
    pointing,
    claiming,
    naked_pair,
    hidden_pair,
    naked_triple,
    hidden_triple,
    x_wing,
    swordfish,
    xy_wing,
];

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
        let Some(step) = next_step(&grid) else {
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

/// The step the easiest applicable technique would take, or `None` if no
/// technique applies (the grader is stuck).
fn next_step(grid: &CandidateGrid) -> Option<Step> {
    TECHNIQUES.iter().find_map(|technique| technique(grid))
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

/// Naked pair: two cells of a unit share the same two candidates. Those
/// digits can be removed from the rest of the unit.
fn naked_pair(grid: &CandidateGrid) -> Option<Step> {
    naked_subset(grid, 2, Technique::NakedPair)
}

/// Hidden pair: two digits of a unit fit only in the same two cells. Every
/// other candidate can be removed from those cells.
fn hidden_pair(grid: &CandidateGrid) -> Option<Step> {
    hidden_subset(grid, 2, Technique::HiddenPair)
}

/// Naked triple: three cells of a unit whose candidates together are three
/// digits (no cell needs all three). Those digits leave the rest of the unit.
fn naked_triple(grid: &CandidateGrid) -> Option<Step> {
    naked_subset(grid, 3, Technique::NakedTriple)
}

/// Hidden triple: three digits of a unit that fit only in the same three
/// cells. Every other candidate leaves those cells.
fn hidden_triple(grid: &CandidateGrid) -> Option<Step> {
    hidden_subset(grid, 3, Technique::HiddenTriple)
}

/// X-Wing: in two rows, a digit fits only in the same two columns (or the
/// same with rows and columns swapped). The digit leaves the rest of those
/// two columns.
fn x_wing(grid: &CandidateGrid) -> Option<Step> {
    fish(grid, 2, Technique::XWing)
}

/// Swordfish: the three-line version of an X-Wing.
fn swordfish(grid: &CandidateGrid) -> Option<Step> {
    fish(grid, 3, Technique::Swordfish)
}

/// Fish of size `n`: `n` base lines (rows, or columns) in which digit `d`
/// fits only within the same `n` cross lines. `d` must go in those
/// intersections, so it leaves the rest of the cross lines.
fn fish(grid: &CandidateGrid, n: usize, technique: Technique) -> Option<Step> {
    for d in 1..=9u8 {
        // `base` = 0 for rows (cross lines are columns), 9 for columns.
        for base in [0usize, 9] {
            let cross = 9 - base;
            // For each base line, the positions along it where `d` fits.
            let positions: [u16; 9] = std::array::from_fn(|line| {
                UNITS[base + line].iter().enumerate().fold(0, |m, (k, &i)| {
                    if grid.candidates(usize::from(i)) & (1 << d) != 0 {
                        m | 1 << k
                    } else {
                        m
                    }
                })
            });
            let lines: Vec<usize> = (0..9)
                .filter(|&l| (2..=n as u32).contains(&positions[l].count_ones()))
                .collect();
            let step = find_combination(&lines, n, &mut |chosen: &[usize]| {
                let covered = chosen.iter().fold(0u16, |m, &l| m | positions[l]);
                if covered.count_ones() as usize != n {
                    return None;
                }
                let mut cells: Vec<usize> = (0..9)
                    .filter(|&k| covered & (1 << k) != 0)
                    .flat_map(|k| UNITS[cross + k].iter().enumerate())
                    .filter(|&(line, _)| !chosen.contains(&line))
                    .map(|(_, &i)| usize::from(i))
                    .filter(|&i| grid.candidates(i) & (1 << d) != 0)
                    .collect();
                cells.sort_unstable();
                (!cells.is_empty()).then(|| Step {
                    technique,
                    placements: Vec::new(),
                    eliminations: cells.into_iter().map(|i| (i as u8, d)).collect(),
                })
            });
            if step.is_some() {
                return step;
            }
        }
    }
    None
}

/// XY-Wing: a pivot cell {x,y} sees two pincer cells {x,z} and {y,z}.
/// Whatever the pivot holds, one pincer is z, so z leaves every cell that
/// sees both pincers.
fn xy_wing(grid: &CandidateGrid) -> Option<Step> {
    let bivalue = |i: usize| grid.candidates(i).count_ones() == 2;
    for pivot in (0..CELLS).filter(|&i| bivalue(i)) {
        let xy = grid.candidates(pivot);
        let wings: Vec<usize> = (0..CELLS)
            .filter(|&i| sees(pivot, i) && bivalue(i))
            .filter(|&i| (grid.candidates(i) & xy).count_ones() == 1)
            .collect();
        for &a in &wings {
            let xz = grid.candidates(a);
            let z = xz & !xy;
            let yz = (xy & !xz) | z;
            for &b in wings
                .iter()
                .filter(|&&b| b != a && grid.candidates(b) == yz)
            {
                let eliminations: Vec<(u8, u8)> = (0..CELLS)
                    .filter(|&j| j != a && j != b && sees(a, j) && sees(b, j))
                    .filter(|&j| grid.candidates(j) & z != 0)
                    .map(|j| (j as u8, z.trailing_zeros() as u8))
                    .collect();
                if !eliminations.is_empty() {
                    return Some(Step {
                        technique: Technique::XyWing,
                        placements: Vec::new(),
                        eliminations,
                    });
                }
            }
        }
    }
    None
}

/// Whether distinct cells `i` and `j` share a row, column or box.
fn sees(i: usize, j: usize) -> bool {
    i != j && (row_of(i) == row_of(j) || col_of(i) == col_of(j) || box_of(i) == box_of(j))
}

/// Naked subset of size `n`: `n` cells of a unit whose candidates together
/// are exactly `n` digits. Those digits leave every other cell of the unit.
fn naked_subset(grid: &CandidateGrid, n: usize, technique: Technique) -> Option<Step> {
    for unit in &UNITS {
        let cells: Vec<usize> = unit
            .iter()
            .map(|&i| usize::from(i))
            .filter(|&i| (2..=n as u32).contains(&grid.candidates(i).count_ones()))
            .collect();
        let step = find_combination(&cells, n, &mut |subset: &[usize]| {
            let digits = subset.iter().fold(0u16, |m, &i| m | grid.candidates(i));
            if digits.count_ones() as usize != n {
                return None;
            }
            let eliminations: Vec<(u8, u8)> = unit
                .iter()
                .map(|&i| usize::from(i))
                .filter(|i| !subset.contains(i))
                .flat_map(|i| digits_of(grid.candidates(i) & digits).map(move |d| (i as u8, d)))
                .collect();
            (!eliminations.is_empty()).then(|| Step {
                technique,
                placements: Vec::new(),
                eliminations,
            })
        });
        if step.is_some() {
            return step;
        }
    }
    None
}

/// Hidden subset of size `n`: `n` digits of a unit that together fit in
/// exactly `n` cells. Every other candidate leaves those cells.
fn hidden_subset(grid: &CandidateGrid, n: usize, technique: Technique) -> Option<Step> {
    for unit in &UNITS {
        // For each digit, the positions (0..9 within the unit) where it fits.
        let positions = |d: u8| -> u16 {
            unit.iter().enumerate().fold(0, |m, (k, &i)| {
                if grid.candidates(usize::from(i)) & (1 << d) != 0 {
                    m | 1 << k
                } else {
                    m
                }
            })
        };
        let digits: Vec<u8> = (1..=9)
            .filter(|&d| (2..=n as u32).contains(&positions(d).count_ones()))
            .collect();
        let step = find_combination(&digits, n, &mut |subset: &[u8]| {
            let cells = subset.iter().fold(0u16, |m, &d| m | positions(d));
            if cells.count_ones() as usize != n {
                return None;
            }
            let keep = subset.iter().fold(0u16, |m, &d| m | 1 << d);
            let eliminations: Vec<(u8, u8)> = unit
                .iter()
                .enumerate()
                .filter(|&(k, _)| cells & (1 << k) != 0)
                .flat_map(|(_, &i)| {
                    digits_of(grid.candidates(usize::from(i)) & !keep).map(move |d| (i, d))
                })
                .collect();
            (!eliminations.is_empty()).then(|| Step {
                technique,
                placements: Vec::new(),
                eliminations,
            })
        });
        if step.is_some() {
            return step;
        }
    }
    None
}

/// Digits whose bits are set in `mask`, ascending.
fn digits_of(mask: u16) -> impl Iterator<Item = u8> {
    (1..=9u8).filter(move |&d| mask & (1 << d) != 0)
}

/// Calls `f` on each `n`-element combination of `items` (in order) and
/// returns the first `Some` it gives.
fn find_combination<T: Copy, R>(
    items: &[T],
    n: usize,
    f: &mut dyn FnMut(&[T]) -> Option<R>,
) -> Option<R> {
    fn go<T: Copy, R>(
        items: &[T],
        n: usize,
        start: usize,
        chosen: &mut Vec<T>,
        f: &mut dyn FnMut(&[T]) -> Option<R>,
    ) -> Option<R> {
        if chosen.len() == n {
            return f(chosen);
        }
        for k in start..items.len() {
            chosen.push(items[k]);
            let found = go(items, n, k + 1, chosen, f);
            chosen.pop();
            if found.is_some() {
                return found;
            }
        }
        None
    }
    go(items, n, 0, &mut Vec::with_capacity(n), f)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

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
            if sees(2, j) {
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
    fn techniques_run_easiest_first() {
        let order: Vec<TechniqueFn> = vec![
            naked_single,
            hidden_single,
            pointing,
            claiming,
            naked_pair,
            hidden_pair,
            naked_triple,
            hidden_triple,
            x_wing,
            swordfish,
            xy_wing,
        ];
        assert_eq!(TECHNIQUES.len(), order.len());
        // Compare addresses (`std::ptr::fn_addr_eq` needs Rust 1.85; MSRV is 1.75).
        for (a, b) in TECHNIQUES.iter().zip(&order) {
            assert_eq!(*a as usize, *b as usize);
        }
    }

    // ---- Task 1.4: pairs ----

    /// An empty-board grid where each listed cell keeps only `digits`.
    fn grid_with_only(cells: &[usize], digits: &[u8]) -> CandidateGrid {
        let mut grid = CandidateGrid::new(&Board::empty());
        for &i in cells {
            for d in 1..=9 {
                if !digits.contains(&d) {
                    grid.eliminate(i, d);
                }
            }
        }
        grid
    }

    /// An empty-board grid with each of `digits` removed from `cells`.
    fn grid_without_many(digits: &[u8], cells: &[usize]) -> CandidateGrid {
        let mut grid = CandidateGrid::new(&Board::empty());
        for &d in digits {
            for &i in cells {
                grid.eliminate(i, d);
            }
        }
        grid
    }

    /// `(cell, digit)` for every cell in `cells` and digit in `digits`.
    fn cross(cells: &[usize], digits: &[u8]) -> Vec<(u8, u8)> {
        cells
            .iter()
            .flat_map(|&i| digits.iter().map(move |&d| (i as u8, d)))
            .collect()
    }

    #[test]
    fn naked_pair_clears_its_digits_from_the_unit() {
        // Cells 0 and 1 can only hold 1 or 2, so 1 and 2 leave the rest of row 0.
        let grid = grid_with_only(&[0, 1], &[1, 2]);
        let step = naked_pair(&grid).expect("naked pair in row 0");
        assert_eq!(step.technique, Technique::NakedPair);
        assert!(step.placements.is_empty());
        assert_eq!(step.eliminations, cross(&[2, 3, 4, 5, 6, 7, 8], &[1, 2]));
    }

    #[test]
    fn naked_pair_in_a_column() {
        // Cells 4 and 76 (column 4, different boxes) can only hold 6 or 9.
        // No row or box holds both, so only column 4 qualifies.
        let grid = grid_with_only(&[4, 76], &[6, 9]);
        let step = naked_pair(&grid).expect("naked pair in column 4");
        assert_eq!(
            step.eliminations,
            cross(&[13, 22, 31, 40, 49, 58, 67], &[6, 9])
        );
    }

    #[test]
    fn hidden_pair_clears_other_candidates_from_its_cells() {
        // In row 0, digits 1 and 2 fit only in cells 0 and 1. Those cells
        // lose every other candidate.
        let grid = grid_without_many(&[1, 2], &[2, 3, 4, 5, 6, 7, 8]);
        assert!(naked_pair(&grid).is_none());
        let step = hidden_pair(&grid).expect("hidden pair in row 0");
        assert_eq!(step.technique, Technique::HiddenPair);
        assert!(step.placements.is_empty());
        assert_eq!(step.eliminations, cross(&[0, 1], &[3, 4, 5, 6, 7, 8, 9]));
    }

    #[test]
    fn pairs_need_something_to_remove() {
        let empty = CandidateGrid::new(&Board::empty());
        assert!(naked_pair(&empty).is_none());
        assert!(hidden_pair(&empty).is_none());

        // Cells 0 and 1 are a naked pair in row 0 and in box 0. Once both
        // eliminations are applied, they also form a hidden pair, but there
        // is nothing left to remove.
        let mut grid = grid_with_only(&[0, 1], &[1, 2]);
        grid.apply(&naked_pair(&grid).unwrap()); // row 0
        let in_box = naked_pair(&grid).expect("same pair in box 0");
        // Cell 2 is in row 0 too, so it already lost 1 and 2.
        assert_eq!(
            in_box.eliminations,
            cross(&[9, 10, 11, 18, 19, 20], &[1, 2])
        );
        grid.apply(&in_box);
        assert!(naked_pair(&grid).is_none());
        assert!(hidden_pair(&grid).is_none());
    }

    /// Grades `puzzle`, checks the replayed placements give the solver's
    /// solution, and returns the grade.
    fn grade_and_check(puzzle: &str) -> Grade {
        let board = Board::parse(puzzle).unwrap();
        let g = grade(&board);
        let solution = crate::solver::solve(&board).unwrap();
        let mut replay = board;
        for s in &g.steps {
            for &(i, d) in &s.placements {
                replay.place(usize::from(i), d);
            }
        }
        assert_eq!(replay, solution);
        g
    }

    // Reference puzzles from the current Medium generator (seeds 528 and
    // 1495). Singles get stuck on both; one pair step unlocks the rest.
    const NAKED_PAIR_PUZZLE: &str =
        "..32.....7..4.96..9.27.5.41...1..8...3..9..6...9..3...19.8.42.6..69.2..5.....19..";
    const HIDDEN_PAIR_PUZZLE: &str =
        "125.8....94.3...81.8...4...8.9..6.5..5..9..3..1.8..9.6...5...6.37...8.15....2.397";

    #[test]
    fn naked_pair_reference_puzzle_grades_medium() {
        let g = grade_and_check(NAKED_PAIR_PUZZLE);
        assert_eq!(g.difficulty, Some(Difficulty::Medium));
        let hard: Vec<_> = g
            .steps
            .iter()
            .filter(|s| s.technique.tier() > Difficulty::Easy)
            .collect();
        assert_eq!(hard.len(), 1);
        assert_eq!(hard[0].technique, Technique::NakedPair);
        assert_eq!(hard[0].eliminations, vec![(51, 4), (52, 2)]);
    }

    #[test]
    fn hidden_pair_reference_puzzle_grades_medium() {
        let g = grade_and_check(HIDDEN_PAIR_PUZZLE);
        assert_eq!(g.difficulty, Some(Difficulty::Medium));
        let hard: Vec<_> = g
            .steps
            .iter()
            .filter(|s| s.technique.tier() > Difficulty::Easy)
            .collect();
        assert_eq!(hard.len(), 1);
        assert_eq!(hard[0].technique, Technique::HiddenPair);
        assert_eq!(
            hard[0].eliminations,
            vec![(49, 4), (49, 7), (50, 2), (50, 7)]
        );
    }

    // ---- Task 1.5: triples ----

    /// An empty-board grid where each `(cell, digits)` cell keeps only `digits`.
    fn grid_with_each(cells: &[(usize, &[u8])]) -> CandidateGrid {
        let mut grid = CandidateGrid::new(&Board::empty());
        for &(i, keep) in cells {
            for d in 1..=9 {
                if !keep.contains(&d) {
                    grid.eliminate(i, d);
                }
            }
        }
        grid
    }

    #[test]
    fn naked_triple_without_any_cell_holding_all_three() {
        // Cells 0, 1, 2 hold {1,2}, {2,3}, {1,3}: three cells, three digits,
        // and no pair among them.
        let grid = grid_with_each(&[(0, &[1, 2]), (1, &[2, 3]), (2, &[1, 3])]);
        assert!(naked_pair(&grid).is_none());
        let step = naked_triple(&grid).expect("naked triple in row 0");
        assert_eq!(step.technique, Technique::NakedTriple);
        assert!(step.placements.is_empty());
        assert_eq!(step.eliminations, cross(&[3, 4, 5, 6, 7, 8], &[1, 2, 3]));
    }

    #[test]
    fn naked_triple_in_a_column() {
        // Cells 0, 36, 72 (column 0, three different boxes).
        let grid = grid_with_each(&[(0, &[4, 5]), (36, &[5, 6]), (72, &[4, 5, 6])]);
        let step = naked_triple(&grid).expect("naked triple in column 0");
        assert_eq!(
            step.eliminations,
            cross(&[9, 18, 27, 45, 54, 63], &[4, 5, 6])
        );
    }

    #[test]
    fn hidden_triple_clears_other_candidates_from_its_cells() {
        // In row 0, digits 1, 2, 3 fit only in cells 0, 1, 2.
        let grid = grid_without_many(&[1, 2, 3], &[3, 4, 5, 6, 7, 8]);
        assert!(naked_triple(&grid).is_none());
        assert!(hidden_pair(&grid).is_none());
        let step = hidden_triple(&grid).expect("hidden triple in row 0");
        assert_eq!(step.technique, Technique::HiddenTriple);
        assert!(step.placements.is_empty());
        assert_eq!(step.eliminations, cross(&[0, 1, 2], &[4, 5, 6, 7, 8, 9]));
    }

    #[test]
    fn triples_need_something_to_remove() {
        let empty = CandidateGrid::new(&Board::empty());
        assert!(naked_triple(&empty).is_none());
        assert!(hidden_triple(&empty).is_none());
    }

    // ---- Task 1.6: X-Wing and Swordfish ----

    /// An empty-board grid where, in each listed line, digit `d` keeps only
    /// the given positions. `rows = true` means lines are rows and positions
    /// are columns; otherwise lines are columns and positions are rows.
    fn fish_grid(d: u8, rows: bool, lines: &[(usize, &[usize])]) -> CandidateGrid {
        let mut grid = CandidateGrid::new(&Board::empty());
        for &(line, keep) in lines {
            for k in (0..9).filter(|k| !keep.contains(k)) {
                let cell = if rows { line * 9 + k } else { k * 9 + line };
                grid.eliminate(cell, d);
            }
        }
        grid
    }

    /// Cells of `cover` lines (columns if `columns`, else rows) outside `skip`.
    fn cover_cells(columns: bool, cover: &[usize], skip: &[usize]) -> Vec<usize> {
        let mut cells: Vec<usize> = cover
            .iter()
            .flat_map(|&c| {
                (0..9).filter(|k| !skip.contains(k)).map(move |k| {
                    if columns {
                        k * 9 + c
                    } else {
                        c * 9 + k
                    }
                })
            })
            .collect();
        cells.sort_unstable();
        cells
    }

    #[test]
    fn x_wing_on_rows() {
        // In rows 0 and 4, digit 4 fits only in columns 1 and 7, so 4 leaves
        // the rest of columns 1 and 7.
        let grid = fish_grid(4, true, &[(0, &[1, 7]), (4, &[1, 7])]);
        let step = x_wing(&grid).expect("x-wing on rows 0 and 4");
        assert_eq!(step.technique, Technique::XWing);
        assert!(step.placements.is_empty());
        assert_eq!(
            step.eliminations,
            elims(4, &cover_cells(true, &[1, 7], &[0, 4]))
        );
    }

    #[test]
    fn x_wing_on_columns() {
        // In columns 2 and 6, digit 8 fits only in rows 3 and 5.
        let grid = fish_grid(8, false, &[(2, &[3, 5]), (6, &[3, 5])]);
        let step = x_wing(&grid).expect("x-wing on columns 2 and 6");
        assert_eq!(
            step.eliminations,
            elims(8, &cover_cells(false, &[3, 5], &[2, 6]))
        );
    }

    #[test]
    fn swordfish_on_rows() {
        // Rows 0, 3, 6 hold digit 2 only in columns {0,4}, {4,8}, {0,8}.
        let grid = fish_grid(2, true, &[(0, &[0, 4]), (3, &[4, 8]), (6, &[0, 8])]);
        assert!(x_wing(&grid).is_none());
        let step = swordfish(&grid).expect("swordfish on rows 0, 3, 6");
        assert_eq!(step.technique, Technique::Swordfish);
        assert_eq!(
            step.eliminations,
            elims(2, &cover_cells(true, &[0, 4, 8], &[0, 3, 6]))
        );
    }

    #[test]
    fn swordfish_on_columns() {
        // Columns 1, 4, 7 hold digit 9 only in rows {1,5}, {5,7}, {1,7}.
        let grid = fish_grid(9, false, &[(1, &[1, 5]), (4, &[5, 7]), (7, &[1, 7])]);
        assert!(x_wing(&grid).is_none());
        let step = swordfish(&grid).expect("swordfish on columns 1, 4, 7");
        assert_eq!(
            step.eliminations,
            elims(9, &cover_cells(false, &[1, 5, 7], &[1, 4, 7]))
        );
    }

    #[test]
    fn fish_need_something_to_remove() {
        let empty = CandidateGrid::new(&Board::empty());
        assert!(x_wing(&empty).is_none());
        assert!(swordfish(&empty).is_none());

        let mut grid = fish_grid(4, true, &[(0, &[1, 7]), (4, &[1, 7])]);
        grid.apply(&x_wing(&grid).unwrap());
        assert!(x_wing(&grid).is_none());
    }

    // Reference puzzle from the current Medium generator (seed 4345). Its only
    // Hard step is one X-Wing on digit 7.
    const X_WING_PUZZLE: &str =
        "....2.416..2.3....91..5......63....23.96421.82....96......6..24....7.3..731......";

    #[test]
    fn x_wing_reference_puzzle_grades_hard() {
        let g = grade_and_check(X_WING_PUZZLE);
        assert_eq!(g.difficulty, Some(Difficulty::Hard));
        let hard: Vec<_> = g
            .steps
            .iter()
            .filter(|s| s.technique.tier() == Difficulty::Hard)
            .collect();
        assert_eq!(hard.len(), 1);
        assert_eq!(hard[0].technique, Technique::XWing);
        assert_eq!(
            hard[0].eliminations,
            vec![(25, 7), (46, 7), (48, 7), (52, 7)]
        );
    }

    // ---- Task 1.7: XY-Wing ----

    #[test]
    fn xy_wing_with_pincers_in_row_and_column() {
        // Pivot 0 = {1,2}; pincers 4 = {1,3} (row 0) and 36 = {2,3}
        // (column 0). Whichever digit the pivot takes, one pincer is 3, so 3
        // leaves cell 40, the only cell that sees both pincers.
        let grid = grid_with_each(&[(0, &[1, 2]), (4, &[1, 3]), (36, &[2, 3])]);
        let step = xy_wing(&grid).expect("xy-wing on pivot 0");
        assert_eq!(step.technique, Technique::XyWing);
        assert!(step.placements.is_empty());
        assert_eq!(step.eliminations, vec![(40, 3)]);
    }

    #[test]
    fn xy_wing_with_a_pincer_in_the_pivot_box() {
        // Pivot 0 = {1,2}; pincers 10 = {1,3} (box 0) and 6 = {2,3} (row 0).
        // Cells 1, 2 (row 0 in box 0) and 15, 16, 17 (row 1 in box 2) see
        // both pincers.
        let grid = grid_with_each(&[(0, &[1, 2]), (10, &[1, 3]), (6, &[2, 3])]);
        let step = xy_wing(&grid).expect("xy-wing on pivot 0");
        assert_eq!(step.eliminations, elims(3, &[1, 2, 15, 16, 17]));
    }

    #[test]
    fn xy_wing_needs_the_full_pattern() {
        let empty = CandidateGrid::new(&Board::empty());
        assert!(xy_wing(&empty).is_none());

        // Both pincers are {1,3}: the pivot's 2 is not covered, so no wing.
        let grid = grid_with_each(&[(0, &[1, 2]), (4, &[1, 3]), (36, &[1, 3])]);
        assert!(xy_wing(&grid).is_none());

        // Once applied, the same wing has nothing left to remove.
        let mut grid = grid_with_each(&[(0, &[1, 2]), (4, &[1, 3]), (36, &[2, 3])]);
        grid.apply(&xy_wing(&grid).unwrap());
        assert!(xy_wing(&grid).is_none());
    }

    // ---- Task 1.8: Unrated detection and step order ----

    /// A widely published "hardest" puzzle (Arto Inkala, 2012). It has a
    /// unique solution but needs chains or guessing, beyond the Hard tier.
    const BEYOND_HARD_PUZZLE: &str =
        "8..........36......7..9.2...5...7.......457.....1...3...1....68..85...1..9....4..";

    #[test]
    fn puzzle_needing_chains_is_unrated() {
        let board = Board::parse(BEYOND_HARD_PUZZLE).unwrap();
        assert!(crate::solver::has_unique_solution(&board));
        let g = grade(&board);
        assert_eq!(g.difficulty, None);
        // Every step the grader did take is still correct.
        let solution = crate::solver::solve(&board).unwrap();
        for s in &g.steps {
            for &(i, d) in &s.placements {
                assert_eq!(solution.get(usize::from(i)), d);
            }
            for &(i, d) in &s.eliminations {
                assert_ne!(solution.get(usize::from(i)), d);
            }
        }
    }

    #[test]
    fn easiest_step_wins_when_several_apply() {
        // An X-Wing on digit 4 (rows 0 and 4, columns 1 and 7) plus a hidden
        // single: in row 2, digit 5 fits only in cell 18.
        let mut grid = fish_grid(4, true, &[(0, &[1, 7]), (4, &[1, 7])]);
        for i in 19..27 {
            grid.eliminate(i, 5);
        }
        assert!(x_wing(&grid).is_some());
        let step = next_step(&grid).expect("a step applies");
        assert_eq!(step.technique, Technique::HiddenSingle);
        assert_eq!(step.placements, vec![(18, 5)]);
    }

    #[test]
    fn next_step_is_none_when_stuck() {
        assert!(next_step(&CandidateGrid::new(&Board::empty())).is_none());
    }
}
