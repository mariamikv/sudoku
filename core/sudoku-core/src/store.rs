//! Save file: one versioned JSON document, written atomically.
//!
//! Spec: `openspec/changes/add-mvp-sudoku-game/specs/game-persistence/spec.md`,
//! with format v2 from `openspec/changes/add-difficulty-levels/`.
//!
//! Format (version 2):
//! ```json
//! {"version":2,"difficulty":"hard","last_difficulty":"hard",
//!  "puzzle":"5300700…","solution":"534678912…",
//!  "entries":"0040000…","mistakes":1,"status":"playing"}
//! ```
//!
//! Version 1 is the same without the two level fields. It still loads, as a
//! Medium game, and is rewritten as version 2 on the next save.

use crate::board::CELLS;
use crate::grader::Difficulty;
use crate::session::{GameStatus, Session};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Current save format version.
pub const SAVE_VERSION: u32 = 2;
/// Save file name inside the platform's storage directory.
pub const FILE_NAME: &str = "game.json";
const TMP_FILE_NAME: &str = "game.json.tmp";

#[derive(Serialize, Deserialize, Debug)]
struct SaveFile {
    version: u32,
    /// Level of the saved game (v2 only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    difficulty: Option<Difficulty>,
    /// Last level the player picked (v2 only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_difficulty: Option<Difficulty>,
    puzzle: String,
    solution: String,
    entries: String,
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
        mistakes: s.mistakes(),
        status: s.status().into(),
    }
}

fn decode(f: SaveFile) -> Result<Session, StoreError> {
    let (difficulty, last_difficulty) = match (f.version, f.difficulty, f.last_difficulty) {
        // Version 1 has no level fields: every v1 game is Medium.
        (1, _, _) => (Difficulty::Medium, Difficulty::Medium),
        (2, Some(d), Some(last)) => (d, last),
        (2, _, _) => return Err(StoreError::Corrupt("missing difficulty".into())),
        (v, _, _) => return Err(StoreError::Corrupt(format!("unknown version {v}"))),
    };
    let puzzle = string_to_digits(&f.puzzle, "puzzle")?;
    let solution = string_to_digits(&f.solution, "solution")?;
    let entries = string_to_digits(&f.entries, "entries")?;
    Session::restore(
        puzzle,
        solution,
        entries,
        f.mistakes,
        f.status.into(),
        difficulty,
        last_difficulty,
    )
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
        assert_eq!(v["version"], 2);
        assert_eq!(v["difficulty"], "medium");
        assert_eq!(v["last_difficulty"], "medium");
        assert_eq!(v["status"], "playing");
        for k in ["puzzle", "solution", "entries"] {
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
            good.replace("\"version\":2", "\"version\":99"),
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
    fn v1_save_is_rewritten_as_v2() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        fs::write(store.file_path(), v1_file()).unwrap();
        let s = store.load().unwrap().unwrap();
        store.save(&s).unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&fs::read(store.file_path()).unwrap()).unwrap();
        assert_eq!(v["version"], 2);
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
