//! Play counts: how many games are started, solved, lost, restarted and
//! abandoned per level, for players who choose to share them.
//!
//! Spec: `openspec/changes/add-play-counts/specs/play-counts/spec.md`.
//!
//! The choice and the waiting events live in one file, `play_counts.json`, next
//! to the save. The file exists only while sharing is on, so turning sharing
//! off removes both. Problems with this file never reach the game.

use crate::grader::Difficulty;
use crate::store::{sync_dir, write_atomic};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

/// File name, next to the save. It exists only while sharing is on.
pub const FILE_NAME: &str = "play_counts.json";
const TMP_FILE_NAME: &str = "play_counts.json.tmp";
/// Most events that wait to be sent. The oldest are dropped first.
pub const MAX_WAITING: usize = 100;
/// Most events in one message.
pub const MAX_PER_MESSAGE: usize = 25;
const FILE_VERSION: u32 = 1;

/// Something that happened to a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayEvent {
    /// New Game gave a new puzzle.
    Started,
    Solved,
    Lost,
    /// Restart, during play or after losing.
    Restarted,
    /// New Game replaced a game that was still in play.
    Abandoned,
}

/// An event that waits to be sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    /// Running number. It stays on the phone.
    pub id: u64,
    pub level: Difficulty,
    pub event: PlayEvent,
    /// Mistakes in the try the event is about.
    pub mistakes: u8,
    /// Whether that try came after a Restart of the same puzzle.
    pub retry: bool,
}

/// The app that sends a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Android,
    Ios,
}

/// A message for the counter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The request body, JSON.
    pub body: String,
    /// Pass this to [`PlayCounts::delivered`] once the counter has answered.
    pub last_id: u64,
}

/// What is sent. Everything in here is named in the Privacy Policy, so a new
/// field means a new policy text first.
#[derive(Serialize)]
struct MessageBody<'a> {
    app: &'a str,
    platform: Platform,
    debug: bool,
    counts: Vec<Count>,
}

/// An event as it is sent: without its running number.
#[derive(Serialize)]
struct Count {
    level: Difficulty,
    event: PlayEvent,
    mistakes: u8,
    retry: bool,
}

impl From<&Waiting> for Count {
    fn from(w: &Waiting) -> Self {
        Self {
            level: w.level,
            event: w.event,
            mistakes: w.mistakes,
            retry: w.retry,
        }
    }
}

/// Which try of its puzzle the current game is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Try {
    First,
    Retry,
}

#[derive(Debug, Serialize, Deserialize)]
struct CountsFile {
    version: u32,
    /// `None` while the game on the board began before sharing was turned on.
    /// That game is not counted.
    current: Option<Try>,
    waiting: Vec<Waiting>,
}

/// The player's choice and the events that wait to be sent.
#[derive(Debug)]
pub struct PlayCounts {
    dir: PathBuf,
    /// `None` = sharing is off.
    sharing: Option<CountsFile>,
    /// Never goes back while the app runs, also when sharing is turned off
    /// and on, so a late answer can't remove newer events.
    next_id: u64,
}

impl PlayCounts {
    /// Reads the choice from `dir`. An unreadable file is deleted and leaves
    /// sharing off.
    pub fn open(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        let _ = fs::remove_file(dir.join(TMP_FILE_NAME));
        let sharing = fs::read(dir.join(FILE_NAME)).ok().and_then(|bytes| {
            serde_json::from_slice(&bytes)
                .ok()
                .filter(|file: &CountsFile| file.version == FILE_VERSION)
        });
        if sharing.is_none() {
            let _ = fs::remove_file(dir.join(FILE_NAME));
        }
        let last_id = sharing.as_ref().and_then(|s| s.waiting.last());
        let next_id = last_id.map_or(1, |w| w.id + 1);
        Self {
            dir,
            sharing,
            next_id,
        }
    }

    pub fn is_on(&self) -> bool {
        self.sharing.is_some()
    }

    /// Turns sharing on or off and returns the state now in effect. Off deletes
    /// the file with everything that waits. On stays off if the choice can't
    /// be stored.
    pub fn set_on(&mut self, on: bool) -> bool {
        if !on {
            self.sharing = None;
            self.delete_files();
        } else if self.sharing.is_none() {
            self.sharing = Some(CountsFile {
                version: FILE_VERSION,
                current: None,
                waiting: Vec::new(),
            });
            if self.save().is_err() {
                self.sharing = None;
                self.delete_files();
            }
        }
        self.is_on()
    }

    /// Counts `event` for a game at `level`. Does nothing while sharing is off,
    /// or for a game that began before sharing was turned on.
    pub fn count(&mut self, event: PlayEvent, level: Difficulty, mistakes: u8) {
        let Some(sharing) = &mut self.sharing else {
            return;
        };
        if event == PlayEvent::Started {
            sharing.current = Some(Try::First);
        }
        let Some(current) = sharing.current else {
            return;
        };
        if sharing.waiting.len() >= MAX_WAITING {
            sharing.waiting.remove(0);
        }
        sharing.waiting.push(Waiting {
            id: self.next_id,
            level,
            event,
            mistakes,
            retry: current == Try::Retry,
        });
        self.next_id += 1;
        if event == PlayEvent::Restarted {
            sharing.current = Some(Try::Retry);
        }
        let _ = self.save();
    }

    /// The events that wait to be sent, oldest first.
    pub fn waiting(&self) -> &[Waiting] {
        self.sharing.as_ref().map_or(&[], |s| &s.waiting)
    }

    /// The next message for the counter: the oldest waiting events, at most
    /// [`MAX_PER_MESSAGE`]. `None` if nothing waits. The events keep waiting until
    /// [`PlayCounts::delivered`]. `app` is the app's version.
    pub fn next_message(&self, app: &str, platform: Platform, debug: bool) -> Option<Message> {
        let waiting = self.waiting();
        let batch = &waiting[..waiting.len().min(MAX_PER_MESSAGE)];
        let last_id = batch.last()?.id;
        let body = serde_json::to_string(&MessageBody {
            app,
            platform,
            debug,
            counts: batch.iter().map(Count::from).collect(),
        })
        .ok()?;
        Some(Message { body, last_id })
    }

    /// Removes the events up to `last_id`: the counter has answered for them.
    pub fn delivered(&mut self, last_id: u64) {
        if let Some(sharing) = &mut self.sharing {
            sharing.waiting.retain(|w| w.id > last_id);
            let _ = self.save();
        }
    }

    /// Also the temp file, which a failed write can leave with events in it.
    fn delete_files(&self) {
        let _ = fs::remove_file(self.dir.join(FILE_NAME));
        let _ = fs::remove_file(self.dir.join(TMP_FILE_NAME));
        sync_dir(&self.dir);
    }

    fn save(&self) -> io::Result<()> {
        let Some(sharing) = &self.sharing else {
            return Ok(());
        };
        let json = serde_json::to_vec(sharing)?;
        write_atomic(&self.dir, FILE_NAME, TMP_FILE_NAME, &json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use Difficulty::{Easy, Hard, Medium};
    use PlayEvent::{Abandoned, Lost, Restarted, Solved, Started};

    fn on(dir: &Path) -> PlayCounts {
        let mut counts = PlayCounts::open(dir);
        assert!(counts.set_on(true), "sharing turns on");
        counts
    }

    /// (level, event, mistakes, retry) of every waiting event.
    fn events(counts: &PlayCounts) -> Vec<(Difficulty, PlayEvent, u8, bool)> {
        counts
            .waiting()
            .iter()
            .map(|w| (w.level, w.event, w.mistakes, w.retry))
            .collect()
    }

    #[test]
    fn off_at_first_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = PlayCounts::open(dir.path());
        assert!(!counts.is_on());
        counts.count(Started, Easy, 0);
        counts.count(Solved, Easy, 0);
        assert!(counts.waiting().is_empty());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn the_choice_survives_a_relaunch() {
        let dir = tempfile::tempdir().unwrap();
        drop(on(dir.path()));
        assert!(PlayCounts::open(dir.path()).is_on());
    }

    #[test]
    fn stays_off_when_the_choice_cannot_be_stored() {
        let dir = tempfile::tempdir().unwrap();
        // A file where the storage directory should be: nothing can be written.
        let blocked = dir.path().join("blocked");
        fs::write(&blocked, b"").unwrap();
        let mut counts = PlayCounts::open(&blocked);
        assert!(!counts.set_on(true));
        assert!(!counts.is_on());
    }

    #[test]
    fn waiting_events_survive_a_relaunch() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Hard, 0);
        counts.count(Solved, Hard, 1);
        drop(counts);
        assert_eq!(
            events(&PlayCounts::open(dir.path())),
            vec![(Hard, Started, 0, false), (Hard, Solved, 1, false)]
        );
    }

    #[test]
    fn off_deletes_the_file_and_the_waiting_events() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        for _ in 0..5 {
            counts.count(Started, Easy, 0);
        }
        assert_eq!(counts.waiting().len(), 5);
        assert!(!counts.set_on(false));
        assert!(!counts.is_on());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(counts.set_on(true));
        assert!(counts.waiting().is_empty());
    }

    #[test]
    fn turning_on_twice_keeps_the_waiting_events() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Easy, 0);
        assert!(counts.set_on(true));
        assert_eq!(counts.waiting().len(), 1);
    }

    #[test]
    fn at_most_100_wait_and_the_oldest_go_first() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Hard, 0);
        for _ in 0..MAX_WAITING {
            counts.count(Started, Easy, 0);
        }
        assert_eq!(counts.waiting().len(), 100);
        assert!(counts.waiting().iter().all(|w| w.level == Easy));
    }

    #[test]
    fn an_unreadable_file_is_deleted_and_sharing_is_off() {
        for bad in ["not json", "{}", r#"{"version":99,"waiting":[]}"#] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join(FILE_NAME), bad).unwrap();
            assert!(!PlayCounts::open(dir.path()).is_on(), "{bad}");
            assert!(!dir.path().join(FILE_NAME).exists(), "{bad}");
        }
    }

    #[test]
    fn turning_off_leaves_no_half_written_events_behind() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        fs::write(dir.path().join(TMP_FILE_NAME), b"half").unwrap();
        counts.set_on(false);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn an_event_that_could_not_be_stored_is_stored_with_the_next() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        // A folder in the temp file's place: nothing can be written.
        let blocker = dir.path().join(TMP_FILE_NAME);
        fs::create_dir(&blocker).unwrap();
        counts.count(Started, Hard, 0);
        assert!(events(&PlayCounts::open(dir.path())).is_empty());
        fs::remove_dir(&blocker).unwrap();
        counts.count(Solved, Hard, 1);
        assert_eq!(
            events(&PlayCounts::open(dir.path())),
            [(Hard, Started, 0, false), (Hard, Solved, 1, false)]
        );
    }

    #[test]
    fn a_leftover_temp_file_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("play_counts.json.tmp"), b"half").unwrap();
        PlayCounts::open(dir.path());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn tries_after_a_restart_are_retries() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Hard, 0);
        counts.count(Lost, Hard, 3);
        counts.count(Restarted, Hard, 3);
        // The app is closed and reopened in between.
        let mut counts = PlayCounts::open(dir.path());
        counts.count(Solved, Hard, 1);
        counts.count(Started, Easy, 0);
        counts.count(Abandoned, Easy, 2);
        assert_eq!(
            events(&counts),
            vec![
                (Hard, Started, 0, false),
                (Hard, Lost, 3, false),
                (Hard, Restarted, 3, false),
                (Hard, Solved, 1, true),
                (Easy, Started, 0, false),
                (Easy, Abandoned, 2, false),
            ]
        );
    }

    #[test]
    fn the_game_already_on_the_board_is_not_counted() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Restarted, Medium, 1);
        counts.count(Solved, Medium, 0);
        assert!(counts.waiting().is_empty());
        counts.count(Started, Medium, 0);
        assert_eq!(events(&counts), vec![(Medium, Started, 0, false)]);
    }

    fn message(counts: &PlayCounts) -> Message {
        counts
            .next_message("0.3.0", Platform::Android, false)
            .expect("a message")
    }

    #[test]
    fn no_message_while_off_or_with_nothing_waiting() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = PlayCounts::open(dir.path());
        assert_eq!(counts.next_message("0.3.0", Platform::Android, false), None);
        counts.set_on(true);
        assert_eq!(counts.next_message("0.3.0", Platform::Android, false), None);
    }

    #[test]
    fn a_message_holds_exactly_the_agreed_fields() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Hard, 0);
        counts.delivered(message(&counts).last_id);
        counts.count(Solved, Hard, 1);
        assert_eq!(
            message(&counts).body,
            concat!(
                r#"{"app":"0.3.0","platform":"android","debug":false,"#,
                r#""counts":[{"level":"hard","event":"solved","mistakes":1,"retry":false}]}"#
            )
        );
        let ios = counts.next_message("1.0", Platform::Ios, true).unwrap();
        assert!(ios
            .body
            .starts_with(r#"{"app":"1.0","platform":"ios","debug":true,"#));
    }

    #[test]
    fn a_message_takes_the_25_oldest_and_delivery_removes_just_those() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        for _ in 0..25 {
            counts.count(Started, Hard, 0);
        }
        counts.count(Started, Easy, 0);
        let first = message(&counts);
        assert_eq!(first.body.matches("\"hard\"").count(), 25);
        assert!(!first.body.contains("easy"));
        // Asking again without an answer gives the same message.
        assert_eq!(message(&counts), first);
        counts.delivered(first.last_id);
        assert_eq!(events(&counts), vec![(Easy, Started, 0, false)]);
        // The delivery is stored too.
        assert_eq!(PlayCounts::open(dir.path()).waiting().len(), 1);
    }

    #[test]
    fn the_largest_message_fits_in_4_kb() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        for _ in 0..25 {
            counts.count(Started, Medium, 0);
            counts.count(Restarted, Medium, 3);
        }
        assert!(message(&counts).body.len() <= 4096);
    }

    #[test]
    fn a_late_answer_keeps_events_counted_since() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Hard, 0);
        let sent = message(&counts);
        counts.set_on(false);
        counts.set_on(true);
        counts.count(Started, Easy, 0);
        counts.delivered(sent.last_id);
        assert_eq!(events(&counts), vec![(Easy, Started, 0, false)]);
    }

    #[test]
    fn an_answer_after_turning_off_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Hard, 0);
        let sent = message(&counts);
        counts.set_on(false);
        counts.delivered(sent.last_id);
        assert!(!counts.is_on());
        assert!(!dir.path().join(FILE_NAME).exists());
    }

    #[test]
    fn events_counted_after_a_relaunch_are_not_removed_with_older_ones() {
        let dir = tempfile::tempdir().unwrap();
        let mut counts = on(dir.path());
        counts.count(Started, Hard, 0);
        let mut counts = PlayCounts::open(dir.path());
        let sent = message(&counts);
        counts.count(Started, Easy, 0);
        counts.delivered(sent.last_id);
        assert_eq!(events(&counts), vec![(Easy, Started, 0, false)]);
    }
}
