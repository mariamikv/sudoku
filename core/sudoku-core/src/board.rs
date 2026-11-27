//! 9x9 board with constant-time constraint checks.
//!
//! Each row, column and 3x3 box keeps a `u16` bitmask of the digits already
//! used in it (bit `d` set means digit `d` is present). A placement check is
//! three bit tests, where the reference article scans all 27 peer cells.

use std::fmt;

/// Number of cells on the board.
pub const CELLS: usize = 81;
/// Bits 1..=9 set: every digit allowed.
pub const ALL_DIGITS: u16 = 0b11_1111_1110;

/// Row (0..9) of cell index `i` (0..81, row-major).
#[inline]
pub const fn row_of(i: usize) -> usize {
    i / 9
}

/// Column (0..9) of cell index `i`.
#[inline]
pub const fn col_of(i: usize) -> usize {
    i % 9
}

/// 3x3 box (0..9, row-major) of cell index `i`.
#[inline]
pub const fn box_of(i: usize) -> usize {
    (i / 27) * 3 + (i % 9) / 3
}

/// Why a board could not be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardError {
    /// Input did not contain exactly 81 cells.
    InvalidLength(usize),
    /// A character other than `0`-`9` or `.` was found.
    InvalidChar { index: usize, ch: char },
    /// A cell value was greater than 9.
    InvalidDigit { index: usize, value: u8 },
    /// A digit repeats in a row, column or box.
    Conflict { index: usize, digit: u8 },
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength(n) => write!(f, "expected 81 cells, got {n}"),
            Self::InvalidChar { index, ch } => write!(f, "invalid character {ch:?} at {index}"),
            Self::InvalidDigit { index, value } => write!(f, "invalid digit {value} at {index}"),
            Self::Conflict { index, digit } => write!(f, "digit {digit} at {index} repeats"),
        }
    }
}

impl std::error::Error for BoardError {}

/// A Sudoku grid. `0` is an empty cell.
///
/// The type is `Copy` (~135 bytes), so the solver can branch by copying it
/// instead of undoing moves.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Board {
    cells: [u8; CELLS],
    rows: [u16; 9],
    cols: [u16; 9],
    boxes: [u16; 9],
}

impl Default for Board {
    fn default() -> Self {
        Self::empty()
    }
}

impl Board {
    /// A board with every cell empty.
    pub const fn empty() -> Self {
        Self {
            cells: [0; CELLS],
            rows: [0; 9],
            cols: [0; 9],
            boxes: [0; 9],
        }
    }

    /// Builds a board from 81 values (0 = empty), rejecting out-of-range
    /// values and repeated digits.
    pub fn from_cells(cells: &[u8]) -> Result<Self, BoardError> {
        if cells.len() != CELLS {
            return Err(BoardError::InvalidLength(cells.len()));
        }
        let mut board = Self::empty();
        for (index, &value) in cells.iter().enumerate() {
            match value {
                0 => {}
                1..=9 if board.can_place(index, value) => board.place(index, value),
                1..=9 => {
                    return Err(BoardError::Conflict {
                        index,
                        digit: value,
                    })
                }
                _ => return Err(BoardError::InvalidDigit { index, value }),
            }
        }
        Ok(board)
    }

    /// Parses 81 characters: `1`-`9` for digits, `0` or `.` for empty cells.
    /// ASCII whitespace is ignored, so grids may be written one row per line.
    pub fn parse(s: &str) -> Result<Self, BoardError> {
        let mut cells = Vec::with_capacity(CELLS);
        for (index, ch) in s.chars().filter(|c| !c.is_ascii_whitespace()).enumerate() {
            let value = match ch {
                '.' | '0' => 0,
                '1'..='9' => ch as u8 - b'0',
                _ => return Err(BoardError::InvalidChar { index, ch }),
            };
            cells.push(value);
        }
        Self::from_cells(&cells)
    }

    /// The 81 cell values, row-major.
    #[inline]
    pub fn cells(&self) -> &[u8; CELLS] {
        &self.cells
    }

    /// Value at cell `i` (0 = empty).
    #[inline]
    pub fn get(&self, i: usize) -> u8 {
        self.cells[i]
    }

    /// Bitmask of digits that can go into cell `i`; 0 if the cell is filled.
    #[inline]
    pub fn candidates(&self, i: usize) -> u16 {
        if self.cells[i] != 0 {
            return 0;
        }
        !(self.rows[row_of(i)] | self.cols[col_of(i)] | self.boxes[box_of(i)]) & ALL_DIGITS
    }

    /// Whether digit `d` (1..=9) can be placed in empty cell `i` without
    /// repeating in its row, column or box.
    #[inline]
    pub fn can_place(&self, i: usize, d: u8) -> bool {
        (1..=9).contains(&d) && self.candidates(i) & (1 << d) != 0
    }

    /// Places `d` in empty cell `i`. The caller guarantees the move is legal
    /// (checked in debug builds).
    #[inline]
    pub fn place(&mut self, i: usize, d: u8) {
        debug_assert!(self.can_place(i, d), "illegal placement of {d} at {i}");
        let bit = 1u16 << d;
        self.cells[i] = d;
        self.rows[row_of(i)] |= bit;
        self.cols[col_of(i)] |= bit;
        self.boxes[box_of(i)] |= bit;
    }

    /// Empties cell `i` (no-op if already empty).
    #[inline]
    pub fn clear(&mut self, i: usize) {
        let d = self.cells[i];
        if d == 0 {
            return;
        }
        let mask = !(1u16 << d);
        self.cells[i] = 0;
        self.rows[row_of(i)] &= mask;
        self.cols[col_of(i)] &= mask;
        self.boxes[box_of(i)] &= mask;
    }

    /// Number of filled cells.
    pub fn filled_count(&self) -> usize {
        self.cells.iter().filter(|&&v| v != 0).count()
    }

    /// Whether every cell is filled. Because placements are always legal,
    /// a full board is a solved board.
    pub fn is_full(&self) -> bool {
        self.cells.iter().all(|&v| v != 0)
    }

    /// 81-character string, `0` for empty cells (the save-file format).
    pub fn to_digit_string(&self) -> String {
        self.cells.iter().map(|&v| char::from(b'0' + v)).collect()
    }
}

impl fmt::Debug for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f)?;
        for r in 0..9 {
            for c in 0..9 {
                let v = self.cells[r * 9 + c];
                let ch = if v == 0 { '.' } else { char::from(b'0' + v) };
                write!(f, "{ch}{}", if c == 2 || c == 5 { " | " } else { " " })?;
            }
            writeln!(f)?;
            if r == 2 || r == 5 {
                writeln!(f, "------+-------+------")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_mapping() {
        // Row 4, column 7 -> index 43, box 5.
        assert_eq!(row_of(43), 4);
        assert_eq!(col_of(43), 7);
        assert_eq!(box_of(43), 5);
        assert_eq!(box_of(0), 0);
        assert_eq!(box_of(80), 8);
        assert_eq!(box_of(30), 4); // row 3, col 3
    }

    #[test]
    fn conflict_in_box_is_detected() {
        let mut b = Board::empty();
        b.place(30, 5); // row 3, col 3 -> box 4
        assert!(!b.can_place(50, 5)); // row 5, col 5 -> box 4
        assert!(b.can_place(50, 6));
        assert!(b.can_place(80, 5)); // box 8
    }

    #[test]
    fn conflict_in_row_and_column() {
        let mut b = Board::empty();
        b.place(0, 9);
        assert!(!b.can_place(8, 9)); // same row
        assert!(!b.can_place(72, 9)); // same column
    }

    #[test]
    fn place_and_clear_restore_masks() {
        let mut b = Board::empty();
        b.place(10, 4);
        assert_eq!(b.candidates(10), 0);
        assert_eq!(b.candidates(11) & (1 << 4), 0);
        b.clear(10);
        assert_eq!(b, Board::empty());
    }

    #[test]
    fn from_cells_rejects_bad_input() {
        assert_eq!(
            Board::from_cells(&[0; 80]),
            Err(BoardError::InvalidLength(80))
        );
        let mut cells = [0u8; 81];
        cells[5] = 10;
        assert_eq!(
            Board::from_cells(&cells),
            Err(BoardError::InvalidDigit {
                index: 5,
                value: 10
            })
        );
        cells[5] = 3;
        cells[6] = 3;
        assert_eq!(
            Board::from_cells(&cells),
            Err(BoardError::Conflict { index: 6, digit: 3 })
        );
    }

    #[test]
    fn parse_round_trip() {
        let s = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
        let b = Board::parse(s).unwrap();
        assert_eq!(b.filled_count(), 30);
        assert_eq!(b.to_digit_string(), s.replace('.', "0"));
        assert!(matches!(
            Board::parse("x"),
            Err(BoardError::InvalidChar { .. })
        ));
    }
}
