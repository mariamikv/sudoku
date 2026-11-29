//! Save file: one versioned JSON document, written atomically.
//!
//! Spec: `openspec/changes/add-mvp-sudoku-game/specs/game-persistence/spec.md`.
//!
//! Format (version 1):
//! ```json
//! {"version":1,"puzzle":"5300700…","solution":"534678912…",
//!  "entries":"0040000…","mistakes":1,"status":"playing"}
//! ```

use crate::board::CELLS;
use crate::grader::Difficulty;
use crate::session::{GameStatus, Session};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Current save format version.
pub const SAVE_VERSION: u32 = 1;
/// Save file name inside the platform's storage directory.
pub const FILE_NAME: &str = "game.json";
const TMP_FILE_NAME: &str = "game.json.tmp";

#[derive(Serialize, Deserialize, Debug)]
struct SaveFile {
    version: u32,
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

    /// Writes the session atomically: temp file → flush to disk → rename over
    /// `game.json`. A crash mid-write leaves the previous save intact.
    pub fn save(&self, session: &Session) -> Result<(), StoreError> {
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
        puzzle: digits_to_string(s.puzzle()),
        solution: digits_to_string(s.solution()),
        entries: digits_to_string(s.entries()),
        mistakes: s.mistakes(),
        status: s.status().into(),
    }
}

fn decode(f: SaveFile) -> Result<Session, StoreError> {
    if f.version != SAVE_VERSION {
        return Err(StoreError::Corrupt(format!(
            "unknown version {}",
            f.version
        )));
    }
    let puzzle = string_to_digits(&f.puzzle, "puzzle")?;
    let solution = string_to_digits(&f.solution, "solution")?;
    let entries = string_to_digits(&f.entries, "entries")?;
    // Save format v1 has no level fields: every v1 game is Medium.
    Session::restore(
        puzzle,
        solution,
        entries,
        f.mistakes,
        f.status.into(),
        Difficulty::Medium,
        Difficulty::Medium,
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
        assert_eq!(v["version"], 1);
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
            good.replace("\"version\":1", "\"version\":99"),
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
}
