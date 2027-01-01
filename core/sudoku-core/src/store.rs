//! Save file: one versioned JSON document, written atomically.
//!
//! Spec: `openspec/changes/add-mvp-sudoku-game/specs/game-persistence/spec.md`,
//! with format v2 from `openspec/changes/add-difficulty-levels/`, v3 from
//! `openspec/changes/redesign-paper-and-ink/` and v4 from
//! `openspec/changes/add-notes/`.
//!
//! Format (version 4):
//! ```json
//! {"version":4,"difficulty":"hard","last_difficulty":"hard",
//!  "puzzle":"5300700…","solution":"534678912…",
//!  "entries":"0040000…","wrong":"0000200…","notes":[0,0,10,…],"notes_mode":false,
//!  "mistakes":1,"status":"playing"}
//! ```
//!
//! `wrong` holds the wrong digits still on the board (0 = none). `notes` holds
//! 81 sets of notes: bit `d - 1` stands for digit `d`. Version 3 is the same
//! without the two notes fields; version 2 also lacks `wrong`; version 1 also
//! lacks the two level fields. All still load (v1 as a Medium game), with
//! nothing in the fields they lack, and are rewritten as version 4 on the next
//! save.

use crate::board::CELLS;
use crate::grader::Difficulty;
use crate::session::{GameStatus, Session};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Current save format version.
pub const SAVE_VERSION: u32 = 4;
/// Save file name inside the platform's storage directory.
pub const FILE_NAME: &str = "game.json";
const TMP_FILE_NAME: &str = "game.json.tmp";

#[derive(Serialize, Deserialize, Debug)]
struct SaveFile {
    version: u32,
    /// Level of the saved game (v2 and later).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    difficulty: Option<Difficulty>,
    /// Last level the player picked (v2 and later).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_difficulty: Option<Difficulty>,
    puzzle: String,
    solution: String,
    entries: String,
    /// Wrong digits still on the board (v3 and later).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wrong: Option<String>,
    /// The player's notes, also those hidden under a wrong digit (v4 and later).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    notes: Option<Vec<u16>>,
    /// Whether notes mode is on (v4 and later).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    notes_mode: Option<bool>,
    mistakes: u8,
    status: SavedStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum SavedStatus {
    Playing,
    Lost,
    Won,
}

impl From<GameStatus> for SavedStatus {
    fn from(s: GameStatus) -> Self {
        match s {
            GameStatus::NoGame => unreachable!("Store::save never writes NoGame"),
            GameStatus::Playing => Self::Playing,
            GameStatus::Lost => Self::Lost,
            GameStatus::Won => Self::Won,
        }
    }
}

impl From<SavedStatus> for GameStatus {
    fn from(s: SavedStatus) -> Self {
        match s {
            SavedStatus::Playing => Self::Playing,
            SavedStatus::Lost => Self::Lost,
            SavedStatus::Won => Self::Won,
        }
    }
}

/// Why loading or saving failed.
#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    /// The file exists but is unreadable as a valid game.
    Corrupt(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "save file I/O error: {e}"),
            Self::Corrupt(m) => write!(f, "corrupt save file: {m}"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Corrupt(_) => None,
        }
    }
}

impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Reads and writes `game.json` in one directory.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// `dir` is Android `Context.filesDir` or iOS Application Support.
    /// It is created on first save if missing.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn file_path(&self) -> PathBuf {
        self.dir.join(FILE_NAME)
    }

    fn tmp_path(&self) -> PathBuf {
        self.dir.join(TMP_FILE_NAME)
    }

    /// Loads the saved game. `Ok(None)` means there is no save yet.
    pub fn load(&self) -> Result<Option<Session>, StoreError> {
        // A leftover temp file means a save was interrupted. The real file is
        // still the last good save, so the temp file can be discarded.
        let _ = fs::remove_file(self.tmp_path());

        let bytes = match fs::read(self.file_path()) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let file: SaveFile =
            serde_json::from_slice(&bytes).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        decode(file).map(Some)
    }

    /// The `last_difficulty` field of the save file, read on its own. Used
    /// when [`Store::load`] fails, so a fresh game can start at the level
    /// the player last picked. `None` if the file is missing, is not JSON,
    /// or has no valid `last_difficulty`.
    pub fn last_difficulty_hint(&self) -> Option<Difficulty> {
        let bytes = fs::read(self.file_path()).ok()?;
        let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        serde_json::from_value(value.get("last_difficulty")?.clone()).ok()
    }

    /// Deletes the save file (used when it is unreadable). A missing file is
    /// not an error.
    pub fn remove(&self) -> Result<(), StoreError> {
        match fs::remove_file(self.file_path()) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// Writes the session atomically: temp file → flush to disk → rename over
    /// `game.json`. A crash mid-write leaves the previous save intact.
    /// With no game yet there is nothing to save, so this does nothing.
    pub fn save(&self, session: &Session) -> Result<(), StoreError> {
        if session.status() == GameStatus::NoGame {
            return Ok(());
        }
        fs::create_dir_all(&self.dir)?;
        let json =
            serde_json::to_vec(&encode(session)).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        let tmp = self.tmp_path();
        {
            let mut f = File::create(&tmp)?;
            f.write_all(&json)?;
            f.sync_all()?;
        }
        fs::rename(&tmp, self.file_path())?;
        #[cfg(unix)]
        if let Ok(d) = File::open(&self.dir) {
            let _ = d.sync_all(); // persist the rename itself
        }
        Ok(())
    }
}

fn encode(s: &Session) -> SaveFile {
    SaveFile {
        version: SAVE_VERSION,
        difficulty: Some(s.difficulty()),
        last_difficulty: Some(s.last_difficulty()),
        puzzle: digits_to_string(s.puzzle()),
        solution: digits_to_string(s.solution()),
        entries: digits_to_string(s.entries()),
        wrong: Some(digits_to_string(s.wrong())),
        notes: Some(s.notes().to_vec()),
        notes_mode: Some(s.notes_mode()),
        mistakes: s.mistakes(),
        status: s.status().into(),
    }
}

fn decode(f: SaveFile) -> Result<Session, StoreError> {
    let (difficulty, last_difficulty) = match (f.version, f.difficulty, f.last_difficulty) {
        // Version 1 has no level fields: every v1 game is Medium.
        (1, _, _) => (Difficulty::Medium, Difficulty::Medium),
        (2..=SAVE_VERSION, Some(d), Some(last)) => (d, last),
        (2..=SAVE_VERSION, _, _) => return Err(StoreError::Corrupt("missing difficulty".into())),
        (v, _, _) => return Err(StoreError::Corrupt(format!("unknown version {v}"))),
    };
    let puzzle = string_to_digits(&f.puzzle, "puzzle")?;
    let solution = string_to_digits(&f.solution, "solution")?;
    let entries = string_to_digits(&f.entries, "entries")?;
    // Versions 1 and 2 had no wrong digits on the board; later ones must say.
    let wrong = match (f.version, &f.wrong) {
        (1 | 2, _) => [0; CELLS],
        (_, Some(w)) => string_to_digits(w, "wrong")?,
        (_, None) => return Err(StoreError::Corrupt("missing wrong digits".into())),
    };
    // Versions 1 to 3 had no notes; later ones must say.
    let (notes, notes_mode) = match (f.version, f.notes, f.notes_mode) {
        (1..=3, _, _) => ([0; CELLS], false),
        (_, Some(n), Some(mode)) => match n.try_into() {
            Ok(notes) => (notes, mode),
            Err(_) => return Err(StoreError::Corrupt("notes: expected 81 numbers".into())),
        },
        _ => return Err(StoreError::Corrupt("missing notes".into())),
    };
    Session::restore(
        puzzle,
        solution,
        entries,
        wrong,
        f.mistakes,
        f.status.into(),
        difficulty,
        last_difficulty,
    )
    .and_then(|s| s.with_notes(notes, notes_mode))
    .map_err(|e| StoreError::Corrupt(e.to_string()))
}

fn digits_to_string(d: &[u8; CELLS]) -> String {
    d.iter().map(|&v| char::from(b'0' + v)).collect()
}

fn string_to_digits(s: &str, field: &str) -> Result<[u8; CELLS], StoreError> {
    let bytes = s.as_bytes();
    if bytes.len() != CELLS {
        return Err(StoreError::Corrupt(format!("{field}: expected 81 digits")));
    }
    let mut out = [0u8; CELLS];
    for (o, &b) in out.iter_mut().zip(bytes) {
        if !b.is_ascii_digit() {
            return Err(StoreError::Corrupt(format!("{field}: non-digit character")));
        }
        *o = b - b'0';
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::generate_seeded;
    use crate::grader::Difficulty;

    fn sample() -> Session {
        let mut s = Session::new(generate_seeded(Difficulty::Medium, 3));
        // One correct entry and one mistake.
        let i = (0..CELLS).find(|&i| s.value(i) == 0).unwrap();
        let right = s.solution()[i];
        s.enter_at(i as u8, if right == 9 { 1 } else { right + 1 });
        s.enter_at(i as u8, right);
        s
    }

    #[test]
    fn missing_file_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Store::new(dir.path()).load().unwrap().is_none());
    }

    #[test]
    fn no_game_is_never_saved() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        store.save(&Session::no_game(Difficulty::Medium)).unwrap();
        assert!(!store.file_path().exists());
    }

    #[test]
    fn round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("nested"));
        let s = sample();
        store.save(&s).unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.puzzle(), s.puzzle());
        assert_eq!(loaded.entries(), s.entries());
        assert_eq!(loaded.mistakes(), 1);
        assert_eq!(loaded.status(), GameStatus::Playing);
    }

    #[test]
    fn file_format_is_versioned_with_digit_strings() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        store.save(&sample()).unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&fs::read(store.file_path()).unwrap()).unwrap();
        assert_eq!(v["version"], 4);
        assert_eq!(v["difficulty"], "medium");
        assert_eq!(v["last_difficulty"], "medium");
        assert_eq!(v["status"], "playing");
        assert_eq!(v["notes"].as_array().unwrap().len(), 81);
        assert_eq!(v["notes_mode"], false);
        for k in ["puzzle", "solution", "entries", "wrong"] {
            assert_eq!(v[k].as_str().unwrap().len(), 81, "{k}");
        }
        assert!(!dir.path().join(TMP_FILE_NAME).exists());
    }

    #[test]
    fn corrupt_json_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        fs::write(store.file_path(), b"{not json").unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt(_))));
    }

    #[test]
    fn invalid_contents_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        store.save(&sample()).unwrap();
        let good = fs::read_to_string(store.file_path()).unwrap();

        let cases = [
            good.replace("\"version\":4", "\"version\":99"),
            good.replace("\"status\":\"playing\"", "\"status\":\"won\""),
            good.replace("\"mistakes\":1", "\"mistakes\":7"),
        ];
        for bad in cases {
            assert_ne!(bad, good);
            fs::write(store.file_path(), &bad).unwrap();
            assert!(matches!(store.load(), Err(StoreError::Corrupt(_))), "{bad}");
        }

        // Wrong length.
        let mut v: serde_json::Value = serde_json::from_str(&good).unwrap();
        v["entries"] = "000".into();
        fs::write(store.file_path(), v.to_string()).unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt(_))));

        // Given that disagrees with the solution.
        let mut v: serde_json::Value = serde_json::from_str(&good).unwrap();
        let mut sol: Vec<u8> = v["solution"].as_str().unwrap().bytes().collect();
        let puz: Vec<u8> = v["puzzle"].as_str().unwrap().bytes().collect();
        let i = puz.iter().position(|&b| b != b'0').unwrap();
        sol[i] = if sol[i] == b'9' { b'1' } else { sol[i] + 1 };
        v["solution"] = String::from_utf8(sol).unwrap().into();
        fs::write(store.file_path(), v.to_string()).unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt(_))));
    }

    #[test]
    fn leftover_tmp_file_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let s = sample();
        store.save(&s).unwrap();
        // Simulate a crash halfway through the next save.
        fs::write(dir.path().join(TMP_FILE_NAME), b"{\"version\":1,\"puz").unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.entries(), s.entries());
        assert!(!dir.path().join(TMP_FILE_NAME).exists());
    }

    // ---- add-difficulty-levels task 3.3: save format v2 ----

    const PUZZLE: &str =
        "530070000600195000098000060800060003400803001700020006060000280000419005000080079";
    const SOLUTION: &str =
        "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

    /// A v1 save: one correct entry (4 at cell 2) and one mistake.
    fn v1_file() -> String {
        let entries = format!("004{}", "0".repeat(78));
        format!(
            r#"{{"version":1,"puzzle":"{PUZZLE}","solution":"{SOLUTION}","entries":"{entries}","mistakes":1,"status":"playing"}}"#
        )
    }

    #[test]
    fn round_trip_keeps_both_levels() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let s = sample();
        let s = Session::restore(
            *s.puzzle(),
            *s.solution(),
            *s.entries(),
            *s.wrong(),
            s.mistakes(),
            s.status(),
            Difficulty::Easy,
            Difficulty::Hard,
        )
        .unwrap();
        store.save(&s).unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.difficulty(), Difficulty::Easy);
        assert_eq!(loaded.last_difficulty(), Difficulty::Hard);
    }

    #[test]
    fn v1_save_loads_as_medium_with_progress_kept() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        fs::write(store.file_path(), v1_file()).unwrap();
        let s = store.load().unwrap().unwrap();
        assert_eq!(s.difficulty(), Difficulty::Medium);
        assert_eq!(s.last_difficulty(), Difficulty::Medium);
        assert_eq!(s.entries()[2], 4);
        assert_eq!(s.mistakes(), 1);
        assert_eq!(s.status(), GameStatus::Playing);
    }

    #[test]
    fn v1_save_is_rewritten_as_v4() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        fs::write(store.file_path(), v1_file()).unwrap();
        let s = store.load().unwrap().unwrap();
        store.save(&s).unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&fs::read(store.file_path()).unwrap()).unwrap();
        assert_eq!(v["version"], 4);
        assert_eq!(v["wrong"], "0".repeat(81));
        assert_eq!(v["notes"], serde_json::json!(vec![0; 81]));
        assert_eq!(v["notes_mode"], false);
        assert_eq!(v["difficulty"], "medium");
        assert_eq!(v["last_difficulty"], "medium");
    }

    #[test]
    fn unknown_or_missing_level_is_corrupt() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        store.save(&sample()).unwrap();
        let good = fs::read_to_string(store.file_path()).unwrap();

        let unknown = good.replace("\"difficulty\":\"medium\"", "\"difficulty\":\"expert\"");
        assert_ne!(unknown, good);
        fs::write(store.file_path(), &unknown).unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt(_))));

        let mut v: serde_json::Value = serde_json::from_str(&good).unwrap();
        v.as_object_mut().unwrap().remove("last_difficulty");
        fs::write(store.file_path(), v.to_string()).unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt(_))));
    }

    // ---- redesign-paper-and-ink task 1.5: save format v3 ----

    /// The sample game plus a wrong digit left in the next empty cell.
    fn sample_with_wrong() -> (Session, usize, u8) {
        let mut s = sample();
        let i = (0..CELLS).find(|&i| s.value(i) == 0).unwrap();
        let d = s.solution()[i] % 9 + 1;
        assert_eq!(s.enter_at(i as u8, d), crate::session::EnterOutcome::Wrong);
        (s, i, d)
    }

    #[test]
    fn wrong_digits_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let (s, i, d) = sample_with_wrong();
        store.save(&s).unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.wrong()[i], d);
        assert_eq!(loaded.wrong(), s.wrong());
        assert_eq!(loaded.mistakes(), 2);
        assert!(loaded.snapshot().wrong[i]);
    }

    #[test]
    fn v2_save_loads_with_no_wrong_digits() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let entries = format!("004{}", "0".repeat(78));
        let v2 = format!(
            r#"{{"version":2,"difficulty":"hard","last_difficulty":"easy","puzzle":"{PUZZLE}","solution":"{SOLUTION}","entries":"{entries}","mistakes":1,"status":"playing"}}"#
        );
        fs::write(store.file_path(), v2).unwrap();
        let s = store.load().unwrap().unwrap();
        assert_eq!(s.wrong(), &[0; CELLS]);
        assert_eq!(s.difficulty(), Difficulty::Hard);
        assert_eq!(s.last_difficulty(), Difficulty::Easy);
        assert_eq!(s.mistakes(), 1);
    }

    #[test]
    fn invalid_wrong_digits_are_corrupt() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let (s, i, _) = sample_with_wrong();
        store.save(&s).unwrap();
        let good: serde_json::Value =
            serde_json::from_slice(&fs::read(store.file_path()).unwrap()).unwrap();
        let wrong_with = |cell: usize, digit: u8| {
            let mut w: Vec<u8> = good["wrong"].as_str().unwrap().bytes().collect();
            w[cell] = b'0' + digit;
            String::from_utf8(w).unwrap()
        };
        let given = (0..CELLS).find(|&c| s.puzzle()[c] != 0).unwrap();
        let correct = (0..CELLS).find(|&c| s.entries()[c] != 0).unwrap();
        let cases = [
            ("wrong length", "000".to_owned()),
            ("on a given", wrong_with(given, s.solution()[given] % 9 + 1)),
            (
                "on a correct digit",
                wrong_with(correct, s.solution()[correct] % 9 + 1),
            ),
            ("equals the solution", wrong_with(i, s.solution()[i])),
        ];
        for (name, bad) in cases {
            let mut v = good.clone();
            v["wrong"] = bad.into();
            fs::write(store.file_path(), v.to_string()).unwrap();
            assert!(
                matches!(store.load(), Err(StoreError::Corrupt(_))),
                "{name}"
            );
        }

        // Without the field.
        let mut v = good.clone();
        v.as_object_mut().unwrap().remove("wrong");
        fs::write(store.file_path(), v.to_string()).unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt(_))));
    }

    // ---- add-notes task 2.4: save format v4 ----

    /// The sample game with notes 2 and 4 in an empty cell, 1 and 9 hidden under
    /// a wrong digit, and notes mode on. Returns both cells.
    fn sample_with_notes() -> (Session, usize, usize) {
        let mut s = sample();
        let mut empty = (0..CELLS).filter(|&i| s.value(i) == 0);
        let (a, b) = (empty.next().unwrap(), empty.next().unwrap());
        s.toggle_notes_mode();
        for (cell, digits) in [(a, [2, 4]), (b, [1, 9])] {
            s.select(cell as u8);
            for d in digits {
                assert_eq!(s.enter(d), crate::session::EnterOutcome::Noted);
            }
        }
        let wrong = s.solution()[b] % 9 + 1;
        assert_eq!(
            s.enter_at(b as u8, wrong),
            crate::session::EnterOutcome::Wrong
        );
        (s, a, b)
    }

    #[test]
    fn notes_round_trip_also_under_a_wrong_digit() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let (s, a, b) = sample_with_notes();
        store.save(&s).unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.notes()[a], 0b0_0000_1010);
        assert_eq!(loaded.notes()[b], 0b1_0000_0001);
        assert_eq!(loaded.notes(), s.notes());
        assert!(loaded.notes_mode());
    }

    #[test]
    fn a_board_full_of_notes_stays_under_4_kb() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let mut s = Session::new(generate_seeded(Difficulty::Hard, 5));
        s.toggle_notes_mode();
        for i in 0..CELLS as u8 {
            s.select(i);
            for d in 1..=9 {
                s.enter(d);
            }
        }
        store.save(&s).unwrap();
        let size = fs::metadata(store.file_path()).unwrap().len();
        assert!(size < 4096, "{size} bytes");
    }

    #[test]
    fn invalid_notes_are_corrupt() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let (s, a, _) = sample_with_notes();
        store.save(&s).unwrap();
        let good: serde_json::Value =
            serde_json::from_slice(&fs::read(store.file_path()).unwrap()).unwrap();
        let given = (0..CELLS).find(|&c| s.puzzle()[c] != 0).unwrap();
        let correct = (0..CELLS).find(|&c| s.entries()[c] != 0).unwrap();
        let with = |change: &dyn Fn(&mut serde_json::Value)| {
            let mut v = good.clone();
            change(&mut v);
            assert_ne!(v, good);
            v
        };
        let cases = [
            (
                "wrong length",
                with(&|v| v["notes"] = serde_json::json!([0, 0])),
            ),
            (
                "more than nine digits",
                with(&|v| v["notes"][a] = 512.into()),
            ),
            ("on a given", with(&|v| v["notes"][given] = 1.into())),
            (
                "on a correct digit",
                with(&|v| v["notes"][correct] = 1.into()),
            ),
            (
                "no notes field",
                with(&|v| drop(v.as_object_mut().unwrap().remove("notes"))),
            ),
            (
                "no notes_mode field",
                with(&|v| drop(v.as_object_mut().unwrap().remove("notes_mode"))),
            ),
        ];
        for (name, bad) in cases {
            fs::write(store.file_path(), bad.to_string()).unwrap();
            assert!(
                matches!(store.load(), Err(StoreError::Corrupt(_))),
                "{name}"
            );
        }
        fs::write(store.file_path(), good.to_string()).unwrap();
        assert!(store.load().is_ok());
    }

    #[test]
    fn last_difficulty_hint_survives_other_damage() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        assert_eq!(store.last_difficulty_hint(), None); // no file

        let damaged = r#"{"version":2,"last_difficulty":"hard","puzzle":"broken"}"#;
        fs::write(store.file_path(), damaged).unwrap();
        assert!(store.load().is_err());
        assert_eq!(store.last_difficulty_hint(), Some(Difficulty::Hard));

        fs::write(store.file_path(), b"garbage").unwrap();
        assert_eq!(store.last_difficulty_hint(), None);

        let unknown = r#"{"version":2,"last_difficulty":"expert"}"#;
        fs::write(store.file_path(), unknown).unwrap();
        assert_eq!(store.last_difficulty_hint(), None);
    }
}
