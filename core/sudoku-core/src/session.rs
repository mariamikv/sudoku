//! Game rules: the `NoGame / Playing / Lost / Won` state machine, the 3-mistake limit,
//! and Restart / New Game availability.
//!
//! Spec: `openspec/changes/add-mvp-sudoku-game/specs/game-session/spec.md`,
//! with levels from `openspec/changes/add-difficulty-levels/` and wrong digits
//! that stay on the board from `openspec/changes/redesign-paper-and-ink/`.

use crate::board::{Board, CELLS};
use crate::generator::Puzzle;
use crate::grader::Difficulty;
use std::fmt;

/// Wrong entries allowed before the game is lost.
pub const MAX_MISTAKES: u8 = 3;

/// Overall game status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameStatus {
    /// No game exists yet (first launch, or the save was unreadable).
    NoGame,
    Playing,
    Lost,
    Won,
}

/// A button the UI may offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameAction {
    Restart,
    NewGame,
}

impl GameStatus {
    /// Actions available in this status: NoGame → New Game;
    /// Playing → Restart + New Game; Lost → Restart + New Game; Won → New Game.
    /// The apps confirm a New Game during play themselves (level sheet warning).
    pub fn actions(self) -> &'static [GameAction] {
        match self {
            Self::NoGame => &[GameAction::NewGame],
            Self::Playing => &[GameAction::Restart, GameAction::NewGame],
            Self::Lost => &[GameAction::Restart, GameAction::NewGame],
            Self::Won => &[GameAction::NewGame],
        }
    }
}

/// The most recent wrong entry, so the UI can show the digit in red.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WrongEntry {
    pub index: u8,
    pub digit: u8,
}

/// Result of [`Session::enter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterOutcome {
    /// Nothing changed: no selection, given or filled cell, bad digit, or game over.
    Ignored,
    /// The digit matched the solution and is now locked in.
    Correct,
    /// The digit was wrong. The mistake counter went up.
    Wrong,
    /// Notes mode is on: the digit was added to or removed from the cell's notes.
    Noted,
}

/// Immutable view of the game handed to the UI. It never contains the solution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameSnapshot {
    /// 81 values, 0 = empty.
    pub cells: Vec<u8>,
    /// 81 flags, true = clue cell.
    pub givens: Vec<bool>,
    /// 81 flags, true = the cell's digit is a wrong entry.
    pub wrong: Vec<bool>,
    /// 81 sets of notes: bit `d - 1` is set when digit `d` is noted. Always 0
    /// for a cell that shows a digit, also where a wrong digit hides notes.
    pub notes: Vec<u16>,
    /// Whether a digit key writes a note instead of a digit.
    pub notes_mode: bool,
    pub selected: Option<u8>,
    pub mistakes: u8,
    pub max_mistakes: u8,
    pub status: GameStatus,
    pub actions: Vec<GameAction>,
    pub last_error: Option<WrongEntry>,
    /// Goes up on every wrong entry. The UI fires vibration + red digit once per change.
    pub error_seq: u32,
    /// For digits 1..=9 (index 0 = digit 1): how many are still missing.
    pub remaining: Vec<u8>,
    /// The level of the current game.
    pub difficulty: Difficulty,
    /// The level to preselect for the next New Game (the last one picked).
    pub last_difficulty: Difficulty,
}

/// Why saved data could not be turned back into a session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreError(pub String);

impl fmt::Display for RestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid saved game: {}", self.0)
    }
}

impl std::error::Error for RestoreError {}

/// One game in progress.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    puzzle: [u8; CELLS],
    solution: [u8; CELLS],
    /// Correct player entries (0 where no entry or where a given is).
    entries: [u8; CELLS],
    /// Wrong player digits still on the board (0 = none). A cell never holds
    /// both an entry and a wrong digit.
    wrong: [u8; CELLS],
    /// The player's notes: bit `d - 1` is set when digit `d` is noted. Zero on
    /// givens and correct entries. Under a wrong digit they are kept, hidden.
    notes: [u16; CELLS],
    /// Whether [`Session::enter`] writes notes instead of digits.
    notes_mode: bool,
    mistakes: u8,
    status: GameStatus,
    selected: Option<u8>,
    last_error: Option<WrongEntry>,
    error_seq: u32,
    empty_left: u8,
    difficulty: Difficulty,
    last_difficulty: Difficulty,
}

impl Session {
    /// Starts a fresh game for `puzzle`.
    pub fn new(puzzle: Puzzle) -> Self {
        Self::fresh(puzzle.givens, puzzle.solution, puzzle.difficulty)
    }

    /// No game yet: an empty board where only New Game does anything.
    /// `last_difficulty` is the level the apps report until a game starts.
    pub fn no_game(last_difficulty: Difficulty) -> Self {
        Self {
            puzzle: [0; CELLS],
            solution: [0; CELLS],
            entries: [0; CELLS],
            wrong: [0; CELLS],
            notes: [0; CELLS],
            notes_mode: false,
            mistakes: 0,
            status: GameStatus::NoGame,
            selected: None,
            last_error: None,
            error_seq: 0,
            empty_left: 0,
            difficulty: last_difficulty,
            last_difficulty,
        }
    }

    /// A fresh game (no entries, no mistakes) for these givens and solution,
    /// at `difficulty` (which also becomes the remembered last level).
    fn fresh(givens: [u8; CELLS], solution: [u8; CELLS], difficulty: Difficulty) -> Self {
        let empty_left = givens.iter().filter(|&&v| v == 0).count() as u8;
        Self {
            puzzle: givens,
            solution,
            entries: [0; CELLS],
            wrong: [0; CELLS],
            notes: [0; CELLS],
            notes_mode: false,
            mistakes: 0,
            status: if empty_left == 0 {
                GameStatus::Won
            } else {
                GameStatus::Playing
            },
            selected: None,
            last_error: None,
            error_seq: 0,
            empty_left,
            difficulty,
            last_difficulty: difficulty,
        }
    }

    /// Rebuilds a session from saved parts, checking that they are consistent.
    /// `status` must equal the status the data implies. `difficulty` is the
    /// level of this game; `last_difficulty` is the last level the player picked.
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        puzzle: [u8; CELLS],
        solution: [u8; CELLS],
        entries: [u8; CELLS],
        wrong: [u8; CELLS],
        mistakes: u8,
        status: GameStatus,
        difficulty: Difficulty,
        last_difficulty: Difficulty,
    ) -> Result<Self, RestoreError> {
        let err = |m: &str| Err(RestoreError(m.to_owned()));

        let solved = Board::from_cells(&solution).map_err(|e| RestoreError(e.to_string()))?;
        if !solved.is_full() {
            return err("solution is not complete");
        }
        Board::from_cells(&puzzle).map_err(|e| RestoreError(e.to_string()))?;
        let mut empty_left = 0u8;
        for i in 0..CELLS {
            if puzzle[i] != 0 && puzzle[i] != solution[i] {
                return err("given does not match solution");
            }
            if entries[i] != 0 && (puzzle[i] != 0 || entries[i] != solution[i]) {
                return err("entry is on a given or does not match solution");
            }
            if wrong[i] != 0
                && (wrong[i] > 9 || puzzle[i] != 0 || entries[i] != 0 || wrong[i] == solution[i])
            {
                return err("wrong digit is on a filled cell or matches the solution");
            }
            if puzzle[i] == 0 && entries[i] == 0 {
                empty_left += 1;
            }
        }
        if mistakes > MAX_MISTAKES {
            return err("too many mistakes");
        }
        let implied = match (empty_left == 0, mistakes >= MAX_MISTAKES) {
            (true, true) => return err("board is full but mistakes reached the limit"),
            (true, false) => GameStatus::Won,
            (false, true) => GameStatus::Lost,
            (false, false) => GameStatus::Playing,
        };
        if implied != status {
            return err("status does not match board");
        }
        Ok(Self {
            puzzle,
            solution,
            entries,
            wrong,
            notes: [0; CELLS],
            notes_mode: false,
            mistakes,
            status,
            selected: None,
            last_error: None,
            error_seq: 0,
            empty_left,
            difficulty,
            last_difficulty,
        })
    }

    /// Adds saved notes to a restored session, checking that only cells without
    /// a given or correct digit have any.
    pub fn with_notes(
        mut self,
        notes: [u16; CELLS],
        notes_mode: bool,
    ) -> Result<Self, RestoreError> {
        for (i, &mask) in notes.iter().enumerate() {
            if mask > ALL_NOTES || (mask != 0 && self.is_locked(i)) {
                return Err(RestoreError(
                    "notes are invalid or on a given or correct digit".to_owned(),
                ));
            }
        }
        self.notes = notes;
        self.notes_mode = notes_mode;
        Ok(self)
    }

    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    pub fn last_difficulty(&self) -> Difficulty {
        self.last_difficulty
    }

    pub fn status(&self) -> GameStatus {
        self.status
    }

    pub fn mistakes(&self) -> u8 {
        self.mistakes
    }

    pub fn selected(&self) -> Option<u8> {
        self.selected
    }

    pub fn puzzle(&self) -> &[u8; CELLS] {
        &self.puzzle
    }

    pub fn solution(&self) -> &[u8; CELLS] {
        &self.solution
    }

    pub fn entries(&self) -> &[u8; CELLS] {
        &self.entries
    }

    /// Whether `action` is available right now.
    pub fn can(&self, action: GameAction) -> bool {
        self.status.actions().contains(&action)
    }

    /// Wrong digits still on the board (0 = none).
    pub fn wrong(&self) -> &[u8; CELLS] {
        &self.wrong
    }

    /// The player's notes, also those hidden under a wrong digit (see
    /// [`GameSnapshot::notes`] for the bits).
    pub fn notes(&self) -> &[u16; CELLS] {
        &self.notes
    }

    /// Whether [`Session::enter`] writes notes instead of digits.
    pub fn notes_mode(&self) -> bool {
        self.notes_mode
    }

    /// Switches notes mode. Returns false (and does nothing) unless the game is
    /// being played.
    pub fn toggle_notes_mode(&mut self) -> bool {
        if self.status != GameStatus::Playing {
            return false;
        }
        self.notes_mode = !self.notes_mode;
        true
    }

    /// Value shown at cell `i` (given, correct entry or wrong digit), 0 if empty.
    pub fn value(&self, i: usize) -> u8 {
        if self.puzzle[i] != 0 {
            self.puzzle[i]
        } else if self.entries[i] != 0 {
            self.entries[i]
        } else {
            self.wrong[i]
        }
    }

    /// Whether cell `i` holds a given or a correct entry, so it can't change.
    fn is_locked(&self, i: usize) -> bool {
        self.puzzle[i] != 0 || self.entries[i] != 0
    }

    /// Selects a cell. Returns false (and does nothing) if `index` >= 81 or
    /// there is no game yet.
    pub fn select(&mut self, index: u8) -> bool {
        if usize::from(index) >= CELLS || self.status == GameStatus::NoGame {
            return false;
        }
        self.selected = Some(index);
        true
    }

    /// Enters `digit` into the selected cell: as a note in notes mode, otherwise
    /// as the cell's digit.
    pub fn enter(&mut self, digit: u8) -> EnterOutcome {
        match self.selected {
            Some(i) if self.notes_mode => self.note_at(i, digit),
            Some(i) => self.enter_at(i, digit),
            None => EnterOutcome::Ignored,
        }
    }

    /// Adds `digit` to the notes of cell `index`, or removes it if it is there.
    /// Only an empty cell takes notes, and only of digits still to be placed.
    fn note_at(&mut self, index: u8, digit: u8) -> EnterOutcome {
        let i = usize::from(index);
        if self.status != GameStatus::Playing
            || !(1..=9).contains(&digit)
            || self.value(i) != 0
            || self.is_complete(digit)
        {
            return EnterOutcome::Ignored;
        }
        self.notes[i] ^= note_bit(digit);
        EnterOutcome::Noted
    }

    /// Whether all nine of `digit` are on the board as givens or correct entries.
    fn is_complete(&self, digit: u8) -> bool {
        (0..CELLS)
            .filter(|&i| self.puzzle[i].max(self.entries[i]) == digit)
            .count()
            == 9
    }

    /// Removes the notes that the correct `digit` just placed in cell `i` rules
    /// out: all of that cell's, and `digit` in its row, column and box, or
    /// everywhere once the digit is complete.
    fn tidy_notes(&mut self, i: usize, digit: u8) {
        self.notes[i] = 0;
        let everywhere = self.is_complete(digit);
        for (k, notes) in self.notes.iter_mut().enumerate() {
            if everywhere || is_peer(i, k) {
                *notes &= !note_bit(digit);
            }
        }
    }

    /// Enters `digit` into cell `index`. The cell may be empty or hold a wrong
    /// digit; entering that same wrong digit again is ignored.
    pub fn enter_at(&mut self, index: u8, digit: u8) -> EnterOutcome {
        let i = usize::from(index);
        if self.status != GameStatus::Playing
            || i >= CELLS
            || !(1..=9).contains(&digit)
            || self.is_locked(i)
            || self.wrong[i] == digit
        {
            return EnterOutcome::Ignored;
        }

        if self.solution[i] == digit {
            self.entries[i] = digit;
            self.wrong[i] = 0;
            self.empty_left -= 1;
            self.tidy_notes(i, digit);
            self.last_error = None;
            if self.empty_left == 0 {
                self.status = GameStatus::Won;
            }
            EnterOutcome::Correct
        } else {
            self.wrong[i] = digit;
            self.mistakes += 1;
            self.last_error = Some(WrongEntry { index, digit });
            self.error_seq = self.error_seq.wrapping_add(1);
            if self.mistakes >= MAX_MISTAKES {
                self.status = GameStatus::Lost;
            }
            EnterOutcome::Wrong
        }
    }

    /// Clears the wrong digit in the selected cell, which brings back the notes
    /// under it. In an empty cell, clears its notes. Returns false (and does
    /// nothing) if there is no selection, the cell holds neither, or the game is
    /// not being played. Mistakes and error feedback are unchanged.
    pub fn erase(&mut self) -> bool {
        let Some(i) = self.selected.map(usize::from) else {
            return false;
        };
        if self.status != GameStatus::Playing {
            return false;
        }
        if self.wrong[i] != 0 {
            self.wrong[i] = 0;
            return true;
        }
        // Locked cells never have notes, so this leaves them alone.
        std::mem::take(&mut self.notes[i]) != 0
    }

    /// Resets the same puzzle (entries, notes and mistakes cleared, notes mode off). Returns false if
    /// Restart is not available (i.e. the game is won).
    pub fn restart(&mut self) -> bool {
        if !self.can(GameAction::Restart) {
            return false;
        }
        let seq = self.error_seq;
        let last = self.last_difficulty;
        *self = Self::fresh(self.puzzle, self.solution, self.difficulty);
        self.last_difficulty = last;
        self.error_seq = seq;
        true
    }

    /// Replaces this game with `puzzle`. Available in every status, so this
    /// returns true; the check stays so a future status without New Game is
    /// covered.
    pub fn start_new(&mut self, puzzle: Puzzle) -> bool {
        if !self.can(GameAction::NewGame) {
            return false;
        }
        let seq = self.error_seq;
        *self = Self::new(puzzle);
        self.error_seq = seq;
        true
    }

    /// Builds the UI snapshot.
    pub fn snapshot(&self) -> GameSnapshot {
        let cells: Vec<u8> = (0..CELLS).map(|i| self.value(i)).collect();
        // Only givens and correct entries count as placed.
        let mut remaining = vec![9u8; 9];
        for i in 0..CELLS {
            let v = self.puzzle[i].max(self.entries[i]);
            if v != 0 {
                remaining[usize::from(v) - 1] -= 1;
            }
        }
        GameSnapshot {
            givens: self.puzzle.iter().map(|&v| v != 0).collect(),
            wrong: self.wrong.iter().map(|&v| v != 0).collect(),
            notes: (0..CELLS)
                .map(|i| if cells[i] == 0 { self.notes[i] } else { 0 })
                .collect(),
            notes_mode: self.notes_mode,
            cells,
            selected: self.selected,
            mistakes: self.mistakes,
            max_mistakes: MAX_MISTAKES,
            status: self.status,
            actions: self.status.actions().to_vec(),
            last_error: self.last_error,
            error_seq: self.error_seq,
            remaining,
            difficulty: self.difficulty,
            last_difficulty: self.last_difficulty,
        }
    }
}

/// A set of notes with all nine digits.
const ALL_NOTES: u16 = 0b1_1111_1111;

/// The bit that stands for `digit` (1 to 9) in a set of notes.
fn note_bit(digit: u8) -> u16 {
    1 << (digit - 1)
}

/// Whether two different cells share a row, column or box.
fn is_peer(a: usize, b: usize) -> bool {
    let ((ra, ca), (rb, cb)) = ((a / 9, a % 9), (b / 9, b % 9));
    a != b && (ra == rb || ca == cb || (ra / 3 == rb / 3 && ca / 3 == cb / 3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grader::Difficulty;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
    const SOLUTION: &str =
        "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

    fn puzzle() -> Puzzle {
        Puzzle {
            givens: *Board::parse(PUZZLE).unwrap().cells(),
            solution: *Board::parse(SOLUTION).unwrap().cells(),
            // This puzzle is solvable with singles only.
            difficulty: crate::grader::Difficulty::Easy,
        }
    }

    fn session() -> Session {
        Session::new(puzzle())
    }

    /// First empty cell and a wrong digit for it.
    fn wrong_move(s: &Session) -> (u8, u8) {
        let i = (0..CELLS).find(|&i| s.value(i) == 0).unwrap();
        let wrong = if s.solution[i] == 9 {
            1
        } else {
            s.solution[i] + 1
        };
        (i as u8, wrong)
    }

    fn fill_all(s: &mut Session) {
        for i in 0..CELLS {
            if s.value(i) == 0 {
                assert_eq!(s.enter_at(i as u8, s.solution[i]), EnterOutcome::Correct);
            }
        }
    }

    #[test]
    fn fresh_game() {
        let s = session();
        assert_eq!(s.status(), GameStatus::Playing);
        assert_eq!(s.mistakes(), 0);
        let snap = s.snapshot();
        assert_eq!(snap.cells.iter().filter(|&&v| v != 0).count(), 30);
        assert_eq!(snap.actions, vec![GameAction::Restart, GameAction::NewGame]);
    }

    #[test]
    fn select_given_then_enter_is_ignored() {
        let mut s = session();
        assert!(s.select(0)); // '5' given
        assert_eq!(s.enter(5), EnterOutcome::Ignored);
        assert_eq!(s.enter(1), EnterOutcome::Ignored);
        assert_eq!(s.mistakes(), 0);
        assert!(!s.select(81));
    }

    #[test]
    fn enter_without_selection_is_ignored() {
        let mut s = session();
        assert_eq!(s.enter(4), EnterOutcome::Ignored);
    }

    #[test]
    fn correct_entry_locks() {
        let mut s = session();
        s.select(2); // solution 4
        assert_eq!(s.enter(4), EnterOutcome::Correct);
        assert_eq!(s.value(2), 4);
        assert_eq!(s.enter(4), EnterOutcome::Ignored);
        assert_eq!(s.enter(7), EnterOutcome::Ignored);
        assert_eq!(s.mistakes(), 0);
    }

    /// The `k`-th wrong digit (k = 1..=8) for cell `i`.
    fn nth_wrong(s: &Session, i: u8, k: u8) -> u8 {
        (s.solution[usize::from(i)] - 1 + k) % 9 + 1
    }

    #[test]
    fn wrong_entry_stays_in_the_cell_marked_wrong() {
        let mut s = session();
        let (i, d) = wrong_move(&s);
        s.select(i);
        assert_eq!(s.enter(d), EnterOutcome::Wrong);
        assert_eq!(s.value(usize::from(i)), d);
        let snap = s.snapshot();
        assert_eq!(snap.cells[usize::from(i)], d);
        assert!(snap.wrong[usize::from(i)]);
        assert_eq!(snap.wrong.iter().filter(|&&w| w).count(), 1);
        assert_eq!(snap.mistakes, 1);
        assert_eq!(snap.last_error, Some(WrongEntry { index: i, digit: d }));
        assert_eq!(snap.error_seq, 1);
    }

    #[test]
    fn same_wrong_digit_again_is_ignored() {
        let mut s = session();
        let (i, d) = wrong_move(&s);
        s.select(i);
        s.enter(d);
        let before = s.clone();
        assert_eq!(s.enter(d), EnterOutcome::Ignored);
        assert_eq!(s, before);
        assert_eq!(s.snapshot().mistakes, 1);
        assert_eq!(s.snapshot().error_seq, 1);
    }

    #[test]
    fn another_wrong_digit_replaces_the_wrong_one() {
        let mut s = session();
        let (i, _) = wrong_move(&s);
        s.select(i);
        s.enter(nth_wrong(&s, i, 1));
        let d2 = nth_wrong(&s, i, 2);
        assert_eq!(s.enter(d2), EnterOutcome::Wrong);
        let snap = s.snapshot();
        assert_eq!(snap.cells[usize::from(i)], d2);
        assert!(snap.wrong[usize::from(i)]);
        assert_eq!(snap.mistakes, 2);
        assert_eq!(snap.error_seq, 2, "one feedback per mistake");
        assert_eq!(
            snap.last_error,
            Some(WrongEntry {
                index: i,
                digit: d2
            })
        );
    }

    #[test]
    fn correct_digit_over_a_wrong_one() {
        let mut s = session();
        let (i, d) = wrong_move(&s);
        s.select(i);
        s.enter(d);
        let right = s.solution[usize::from(i)];
        assert_eq!(s.enter(right), EnterOutcome::Correct);
        let snap = s.snapshot();
        assert_eq!(snap.cells[usize::from(i)], right);
        assert!(!snap.wrong[usize::from(i)]);
        assert_eq!(snap.mistakes, 1);
        // Locked now.
        assert_eq!(s.enter(d), EnterOutcome::Ignored);
    }

    #[test]
    fn third_mistake_loses() {
        let mut s = session();
        let (i, _) = wrong_move(&s);
        s.select(i);
        s.enter(nth_wrong(&s, i, 1));
        s.enter(nth_wrong(&s, i, 2));
        assert_eq!(s.status(), GameStatus::Playing);
        let d3 = nth_wrong(&s, i, 3);
        s.enter(d3);
        assert_eq!(s.status(), GameStatus::Lost);
        assert_eq!(s.mistakes(), 3);
        assert_eq!(
            s.snapshot().actions,
            vec![GameAction::Restart, GameAction::NewGame]
        );
        // The wrong digit stays visible.
        let snap = s.snapshot();
        assert_eq!(snap.cells[usize::from(i)], d3);
        assert!(snap.wrong[usize::from(i)]);
        // Board is locked.
        assert_eq!(s.enter_at(2, 4), EnterOutcome::Ignored);
    }

    #[test]
    fn wrong_digit_blocks_the_win() {
        let mut s = session();
        let (last, d) = wrong_move(&s);
        for i in 0..CELLS {
            if s.value(i) == 0 && i != usize::from(last) {
                assert_eq!(s.enter_at(i as u8, s.solution[i]), EnterOutcome::Correct);
            }
        }
        assert_eq!(s.enter_at(last, d), EnterOutcome::Wrong);
        assert!(s.snapshot().cells.iter().all(|&v| v != 0));
        assert_eq!(s.status(), GameStatus::Playing);
        let right = s.solution[usize::from(last)];
        assert_eq!(s.enter_at(last, right), EnterOutcome::Correct);
        assert_eq!(s.status(), GameStatus::Won);
    }

    #[test]
    fn wrong_digits_do_not_count_as_placed() {
        let mut s = session();
        let (i, d) = wrong_move(&s);
        let before = s.snapshot().remaining[usize::from(d) - 1];
        s.enter_at(i, d);
        assert_eq!(s.snapshot().remaining[usize::from(d) - 1], before);
    }

    // ---- redesign-paper-and-ink task 1.2: Erase ----

    #[test]
    fn erase_clears_a_wrong_digit_and_keeps_the_mistake() {
        let mut s = session();
        let (i, d) = wrong_move(&s);
        s.select(i);
        s.enter(d);
        assert!(s.erase());
        let snap = s.snapshot();
        assert_eq!(snap.cells[usize::from(i)], 0);
        assert!(!snap.wrong[usize::from(i)]);
        assert_eq!(snap.mistakes, 1);
        assert_eq!(snap.last_error, Some(WrongEntry { index: i, digit: d }));
        assert_eq!(snap.error_seq, 1);
        // The same digit can be tried again, and counts again.
        assert_eq!(s.enter(d), EnterOutcome::Wrong);
        assert_eq!(s.mistakes(), 2);
    }

    #[test]
    fn erase_never_removes_a_given_or_correct_digit() {
        let mut s = session();
        s.select(0); // '5' given
        let before = s.clone();
        assert!(!s.erase());
        assert_eq!(s, before);

        s.select(2); // solution 4
        s.enter(4);
        let before = s.clone();
        assert!(!s.erase());
        assert_eq!(s, before);
        assert_eq!(s.value(2), 4);
    }

    #[test]
    fn erase_ignored_without_selection_or_on_an_empty_cell() {
        let mut s = session();
        let before = s.clone();
        assert!(!s.erase());
        assert_eq!(s, before);
        let (i, _) = wrong_move(&s);
        s.select(i);
        let before = s.clone();
        assert!(!s.erase());
        assert_eq!(s, before);
    }

    #[test]
    fn erase_ignored_after_losing() {
        let mut s = session();
        let (i, _) = wrong_move(&s);
        s.select(i);
        for k in 1..=3 {
            s.enter(nth_wrong(&s, i, k));
        }
        assert_eq!(s.status(), GameStatus::Lost);
        let before = s.clone();
        assert!(!s.erase());
        assert_eq!(s, before);
        assert!(s.snapshot().wrong[usize::from(i)]);
    }

    #[test]
    fn restart_after_losing_resets_same_puzzle() {
        let mut s = session();
        s.enter_at(2, 4);
        let (i, _) = wrong_move(&s);
        for k in 1..=3 {
            s.enter_at(i, nth_wrong(&s, i, k));
        }
        assert_eq!(s.status(), GameStatus::Lost);
        assert!(s.restart());
        assert_eq!(s.status(), GameStatus::Playing);
        assert_eq!(s.snapshot().wrong, vec![false; CELLS]);
        assert_eq!(s.value(usize::from(i)), 0);
        assert_eq!(s.mistakes(), 0);
        assert_eq!(s.entries, [0; CELLS]);
        assert_eq!(s.puzzle, puzzle().givens);
        assert_eq!(s.selected(), None);
        assert_eq!(s.snapshot().error_seq, 3, "sequence stays monotonic");
    }

    #[test]
    fn restart_during_play() {
        let mut s = session();
        s.enter_at(2, 4);
        let (i, _) = wrong_move(&s);
        s.enter_at(i, nth_wrong(&s, i, 1));
        s.enter_at(i, nth_wrong(&s, i, 2));
        assert_eq!(s.mistakes(), 2);
        assert!(s.restart());
        assert_eq!(s.mistakes(), 0);
        assert_eq!(s.value(2), 0);
        assert_eq!(s.value(usize::from(i)), 0);
        assert_eq!(s.snapshot().wrong, vec![false; CELLS]);
    }

    #[test]
    fn new_game_replaces_a_game_in_progress() {
        let mut s = session();
        s.enter_at(2, 4);
        let (i, d) = wrong_move(&s);
        s.select(i);
        s.enter(d);
        assert_eq!(s.status(), GameStatus::Playing);
        assert!(s.can(GameAction::NewGame));
        let next = crate::generator::generate_seeded(crate::grader::Difficulty::Medium, 1);
        assert!(s.start_new(next));
        assert_eq!(s.puzzle, next.givens);
        assert_eq!(s.entries, [0; CELLS]);
        assert_eq!(s.snapshot().wrong, vec![false; CELLS]);
        assert_eq!(s.mistakes(), 0);
        assert_eq!(s.status(), GameStatus::Playing);
        assert_eq!(s.selected(), None);
        assert_eq!(s.snapshot().error_seq, 1, "sequence stays monotonic");
    }

    #[test]
    fn actions_per_status() {
        assert_eq!(
            GameStatus::Playing.actions(),
            &[GameAction::Restart, GameAction::NewGame]
        );
        assert_eq!(
            GameStatus::Lost.actions(),
            &[GameAction::Restart, GameAction::NewGame]
        );
        assert_eq!(GameStatus::Won.actions(), &[GameAction::NewGame]);
        assert_eq!(GameStatus::NoGame.actions(), &[GameAction::NewGame]);
    }

    // ---- redesign-paper-and-ink task 1.4: no game yet ----

    #[test]
    fn no_game_snapshot_is_an_empty_board() {
        let s = Session::no_game(Difficulty::Hard);
        assert_eq!(s.status(), GameStatus::NoGame);
        let snap = s.snapshot();
        assert_eq!(snap.status, GameStatus::NoGame);
        assert_eq!(snap.cells, vec![0; CELLS]);
        assert_eq!(snap.givens, vec![false; CELLS]);
        assert_eq!(snap.wrong, vec![false; CELLS]);
        assert_eq!(snap.selected, None);
        assert_eq!(snap.mistakes, 0);
        assert_eq!(snap.actions, vec![GameAction::NewGame]);
        assert_eq!(snap.remaining, vec![9; 9]);
        assert_eq!(snap.last_error, None);
        assert_eq!(snap.difficulty, Difficulty::Hard);
        assert_eq!(snap.last_difficulty, Difficulty::Hard);
    }

    #[test]
    fn no_game_ignores_every_intent_but_new_game() {
        let mut s = Session::no_game(Difficulty::Medium);
        let before = s.clone();
        assert!(!s.select(3));
        assert_eq!(s.enter(4), EnterOutcome::Ignored);
        assert_eq!(s.enter_at(3, 4), EnterOutcome::Ignored);
        assert!(!s.erase());
        assert!(!s.restart());
        assert_eq!(s, before);

        assert!(s.start_new(puzzle_at(Difficulty::Easy)));
        assert_eq!(s.status(), GameStatus::Playing);
        assert_eq!(s.snapshot().difficulty, Difficulty::Easy);
        assert_eq!(s.puzzle, puzzle().givens);
    }

    #[test]
    fn restart_is_blocked_after_winning() {
        let mut s = session();
        fill_all(&mut s);
        let before = s.clone();
        assert!(!s.restart());
        assert_eq!(s, before);
    }

    #[test]
    fn filling_last_cell_wins() {
        let mut s = session();
        fill_all(&mut s);
        assert_eq!(s.status(), GameStatus::Won);
        assert_eq!(s.snapshot().actions, vec![GameAction::NewGame]);
        assert!(!s.restart(), "Restart is not offered after winning");
        assert_eq!(s.snapshot().remaining, vec![0; 9]);
    }

    #[test]
    fn new_game_after_win_and_after_loss() {
        let mut s = session();
        fill_all(&mut s);
        let next = crate::generator::generate_seeded(crate::grader::Difficulty::Medium, 9);
        assert!(s.start_new(next));
        assert_eq!(s.status(), GameStatus::Playing);
        assert_eq!(s.mistakes(), 0);
        assert_eq!(s.puzzle, next.givens);

        let (i, _) = wrong_move(&s);
        for k in 1..=3 {
            s.enter_at(i, nth_wrong(&s, i, k));
        }
        assert_eq!(s.status(), GameStatus::Lost);
        assert!(s.start_new(crate::generator::generate_seeded(
            crate::grader::Difficulty::Medium,
            10
        )));
        assert_eq!(s.status(), GameStatus::Playing);
    }

    #[test]
    fn snapshot_hides_solution() {
        let s = session();
        let snap = s.snapshot();
        for i in 0..CELLS {
            if !snap.givens[i] {
                assert_eq!(snap.cells[i], 0);
            }
        }
    }

    #[test]
    fn remaining_counts() {
        let mut s = session();
        let before = s.snapshot().remaining[3]; // digit 4
        s.enter_at(2, 4);
        assert_eq!(s.snapshot().remaining[3], before - 1);
    }

    #[test]
    fn restore_round_trip_and_validation() {
        use crate::grader::Difficulty::Medium as M;
        let mut s = session();
        s.enter_at(2, 4);
        let (i, d) = wrong_move(&s);
        s.enter_at(i, d);
        let restore = |entries, wrong, mistakes, status| {
            Session::restore(s.puzzle, s.solution, entries, wrong, mistakes, status, M, M)
        };
        let r = restore(s.entries, s.wrong, 1, GameStatus::Playing).unwrap();
        assert_eq!(r.entries, s.entries);
        assert_eq!(r.wrong, s.wrong);
        assert_eq!(r.wrong[usize::from(i)], d);
        assert_eq!(r.mistakes(), 1);

        // Wrong status.
        assert!(restore(s.entries, s.wrong, 1, GameStatus::Won).is_err());
        // Entry that disagrees with the solution.
        let mut bad = s.entries;
        bad[3] = 9;
        assert!(restore(bad, s.wrong, 1, GameStatus::Playing).is_err());
        // Too many mistakes.
        assert!(restore(s.entries, s.wrong, 4, GameStatus::Lost).is_err());
        // Lost status restores, wrong digits included.
        assert!(restore(s.entries, s.wrong, 3, GameStatus::Lost).is_ok());

        // Wrong digits on a given, on a correct entry, or equal to the solution.
        let mut on_given = s.wrong;
        on_given[0] = 1; // cell 0 is a given 5
        assert!(restore(s.entries, on_given, 1, GameStatus::Playing).is_err());
        let mut on_entry = s.wrong;
        on_entry[2] = 1; // cell 2 holds the correct 4
        assert!(restore(s.entries, on_entry, 1, GameStatus::Playing).is_err());
        let mut equals_solution = s.wrong;
        equals_solution[usize::from(i)] = s.solution[usize::from(i)];
        assert!(restore(s.entries, equals_solution, 1, GameStatus::Playing).is_err());
    }

    // ---- add-difficulty-levels task 3.1: levels in the session ----

    fn puzzle_at(d: Difficulty) -> Puzzle {
        Puzzle {
            difficulty: d,
            ..puzzle()
        }
    }

    #[test]
    fn new_session_takes_the_puzzle_level() {
        let s = Session::new(puzzle_at(Difficulty::Hard));
        assert_eq!(s.difficulty(), Difficulty::Hard);
        assert_eq!(s.last_difficulty(), Difficulty::Hard);
        let snap = s.snapshot();
        assert_eq!(snap.difficulty, Difficulty::Hard);
        assert_eq!(snap.last_difficulty, Difficulty::Hard);
    }

    #[test]
    fn restart_keeps_the_level() {
        let mut s = Session::new(puzzle_at(Difficulty::Hard));
        s.enter_at(2, 4);
        assert!(s.restart());
        assert_eq!(s.snapshot().difficulty, Difficulty::Hard);
        assert_eq!(s.snapshot().last_difficulty, Difficulty::Hard);
    }

    #[test]
    fn new_game_switches_and_remembers_the_level() {
        let mut s = Session::new(puzzle_at(Difficulty::Medium));
        fill_all(&mut s);
        assert_eq!(s.status(), GameStatus::Won);
        assert!(s.start_new(puzzle_at(Difficulty::Hard)));
        let snap = s.snapshot();
        assert_eq!(snap.difficulty, Difficulty::Hard);
        assert_eq!(snap.last_difficulty, Difficulty::Hard);
    }

    #[test]
    fn new_game_while_playing_switches_the_level() {
        let mut s = Session::new(puzzle_at(Difficulty::Easy));
        assert!(s.start_new(puzzle_at(Difficulty::Hard)));
        assert_eq!(s.snapshot().difficulty, Difficulty::Hard);
        assert_eq!(s.snapshot().last_difficulty, Difficulty::Hard);
    }

    #[test]
    fn restore_carries_both_levels() {
        let s = session();
        let r = Session::restore(
            s.puzzle,
            s.solution,
            s.entries,
            s.wrong,
            0,
            GameStatus::Playing,
            Difficulty::Easy,
            Difficulty::Hard,
        )
        .unwrap();
        assert_eq!(r.snapshot().difficulty, Difficulty::Easy);
        assert_eq!(r.snapshot().last_difficulty, Difficulty::Hard);
    }

    // ---- add-notes tasks 2.1 to 2.3: notes ----

    /// Writes `digits` as notes in cell `i`, and leaves notes mode as it was.
    fn note(s: &mut Session, i: u8, digits: &[u8]) {
        let was_on = s.notes_mode();
        if !was_on {
            assert!(s.toggle_notes_mode());
        }
        s.select(i);
        for &d in digits {
            assert_eq!(s.enter(d), EnterOutcome::Noted, "note {d} in cell {i}");
        }
        if !was_on {
            assert!(s.toggle_notes_mode());
        }
    }

    /// The notes the apps see in cell `i`.
    fn notes_at(s: &Session, i: u8) -> Vec<u8> {
        let mask = s.snapshot().notes[usize::from(i)];
        (1..=9).filter(|d| mask & (1 << (d - 1)) != 0).collect()
    }

    #[test]
    fn notes_mode_starts_off_and_switches() {
        let mut s = session();
        assert!(!s.snapshot().notes_mode);
        assert!(s.toggle_notes_mode());
        assert!(s.snapshot().notes_mode);
        assert!(s.toggle_notes_mode());
        assert!(!s.snapshot().notes_mode);
    }

    #[test]
    fn notes_mode_switches_only_while_playing() {
        let mut none = Session::no_game(Difficulty::Easy);
        assert!(!none.toggle_notes_mode());
        assert!(!none.notes_mode());

        let mut won = session();
        fill_all(&mut won);
        assert!(!won.toggle_notes_mode());
        assert!(!won.notes_mode());

        let mut lost = session();
        for k in 1..=3 {
            lost.enter_at(2, nth_wrong(&lost, 2, k));
        }
        assert!(!lost.toggle_notes_mode());
        assert!(!lost.notes_mode());
    }

    #[test]
    fn a_digit_entered_in_notes_mode_is_a_note_and_never_a_mistake() {
        let mut s = session();
        let before = s.snapshot();
        s.toggle_notes_mode();
        s.select(2); // solution 4
        assert_eq!(s.enter(9), EnterOutcome::Noted);
        let snap = s.snapshot();
        assert_eq!(notes_at(&s, 2), [9]);
        assert_eq!(snap.cells, before.cells);
        assert_eq!(snap.mistakes, 0);
        assert_eq!(snap.last_error, None);
        assert_eq!(snap.error_seq, 0);
        assert_eq!(snap.remaining, before.remaining);
        assert_eq!(snap.status, GameStatus::Playing);
    }

    #[test]
    fn entering_a_note_again_removes_it() {
        let mut s = session();
        note(&mut s, 2, &[4, 7, 4]);
        assert_eq!(notes_at(&s, 2), [7]);
    }

    #[test]
    fn notes_are_not_judged() {
        let mut s = session();
        note(&mut s, 2, &[5]); // row 1 already has a 5
        assert_eq!(notes_at(&s, 2), [5]);
    }

    #[test]
    fn notes_mode_ignores_filled_cells() {
        let mut s = session();
        s.enter_at(2, 4); // correct
        let d = nth_wrong(&s, 3, 1);
        s.enter_at(3, d); // wrong
        s.toggle_notes_mode();
        for i in [0, 2, 3] {
            s.select(i);
            let before = s.clone();
            for digit in 1..=9 {
                assert_eq!(s.enter(digit), EnterOutcome::Ignored, "{digit} in cell {i}");
            }
            assert_eq!(s, before);
        }
    }

    #[test]
    fn notes_mode_ignores_bad_digits_and_no_selection() {
        let mut s = session();
        s.toggle_notes_mode();
        assert_eq!(s.enter(4), EnterOutcome::Ignored);
        s.select(2);
        assert_eq!(s.enter(0), EnterOutcome::Ignored);
        assert_eq!(s.enter(10), EnterOutcome::Ignored);
        assert_eq!(s.notes(), &[0; CELLS]);
    }

    #[test]
    fn a_completed_digit_cannot_be_noted() {
        let mut s = session();
        for i in 0..CELLS {
            if s.solution[i] == 6 && s.value(i) == 0 {
                s.enter_at(i as u8, 6);
            }
        }
        assert_eq!(s.snapshot().remaining[5], 0);
        s.toggle_notes_mode();
        s.select(2);
        assert_eq!(s.enter(6), EnterOutcome::Ignored);
        assert_eq!(notes_at(&s, 2), [0u8; 0]);
    }

    #[test]
    fn notes_stay_visible_but_fixed_after_losing() {
        let mut s = session();
        note(&mut s, 2, &[1, 4]);
        // On, so the 4 below would be a note. `enter_at` writes digits in either mode.
        s.toggle_notes_mode();
        for k in 1..=3 {
            s.enter_at(3, nth_wrong(&s, 3, k));
        }
        assert_eq!(s.status(), GameStatus::Lost);
        assert!(s.notes_mode());
        s.select(2);
        let before = s.clone();
        assert_eq!(s.enter(4), EnterOutcome::Ignored);
        assert!(!s.erase());
        assert_eq!(s, before);
        assert_eq!(notes_at(&s, 2), [1, 4]);
    }

    #[test]
    fn a_correct_digit_tidies_its_row_column_and_box_only() {
        let mut s = session();
        note(&mut s, 3, &[2, 6]); // the cell itself (solution 6)
        note(&mut s, 7, &[1, 6]); // same row
        note(&mut s, 57, &[5, 6]); // same column
        note(&mut s, 23, &[2, 6]); // same box
        note(&mut s, 40, &[5, 6]); // none of them
        s.enter_at(3, 6);
        assert_eq!(s.notes()[3], 0);
        assert_eq!(notes_at(&s, 7), [1]);
        assert_eq!(notes_at(&s, 57), [5]);
        assert_eq!(notes_at(&s, 23), [2]);
        assert_eq!(notes_at(&s, 40), [5, 6]);
    }

    #[test]
    fn a_wrong_digit_hides_notes_and_erase_brings_them_back() {
        let mut s = session();
        note(&mut s, 2, &[1, 4]);
        note(&mut s, 7, &[1, 2]);
        s.select(2);
        assert_eq!(s.enter(1), EnterOutcome::Wrong);
        assert_eq!(
            s.snapshot().notes[2],
            0,
            "a cell with a digit shows no notes"
        );
        assert_eq!(notes_at(&s, 7), [1, 2], "a wrong digit tidies nothing");
        assert!(s.erase());
        assert_eq!(s.value(2), 0);
        assert_eq!(notes_at(&s, 2), [1, 4]);
        assert_eq!(s.mistakes(), 1);
    }

    #[test]
    fn hidden_notes_are_tidied_too() {
        let mut s = session();
        note(&mut s, 2, &[2, 6]);
        s.enter_at(2, 2); // wrong
        s.enter_at(3, 6); // correct, same row
        s.select(2);
        assert!(s.erase());
        assert_eq!(notes_at(&s, 2), [2]);
    }

    #[test]
    fn the_last_of_a_digit_removes_it_from_every_cell() {
        let mut s = session();
        let sixes: Vec<usize> = (0..CELLS)
            .filter(|&i| s.solution[i] == 6 && s.value(i) == 0)
            .collect();
        let (&last, rest) = sixes.split_last().unwrap();
        for &i in rest {
            s.enter_at(i as u8, 6);
        }
        // Noted after its own row, column and box had their 6.
        let far = (0..CELLS)
            .find(|&i| s.value(i) == 0 && !is_peer(i, last) && i != last)
            .unwrap() as u8;
        note(&mut s, far, &[2, 6]);
        assert_eq!(s.enter_at(last as u8, 6), EnterOutcome::Correct);
        assert_eq!(notes_at(&s, far), [2]);
    }

    #[test]
    fn erase_clears_all_notes_of_an_empty_cell() {
        let mut s = session();
        note(&mut s, 2, &[1, 2, 4]);
        note(&mut s, 7, &[1]);
        s.select(2);
        assert!(s.erase());
        assert_eq!(notes_at(&s, 2), [0u8; 0]);
        assert_eq!(notes_at(&s, 7), [1]);
        assert_eq!(s.mistakes(), 0);
    }

    #[test]
    fn restart_and_new_game_clear_notes_and_turn_the_mode_off() {
        let mut s = session();
        note(&mut s, 2, &[1, 4]);
        s.toggle_notes_mode();
        assert!(s.restart());
        assert_eq!(s.notes(), &[0; CELLS]);
        assert!(!s.notes_mode());

        note(&mut s, 2, &[1, 4]);
        s.toggle_notes_mode();
        assert!(s.start_new(puzzle()));
        assert_eq!(s.notes(), &[0; CELLS]);
        assert!(!s.notes_mode());
    }
}
