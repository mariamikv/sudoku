# Design: Pencil notes

## Context
The owner picked the behaviour and the layout from sketches on 2027-01-01. Choices marked **(call)**
were made while writing this and can still be changed.

## Goals
- A player can solve any Hard puzzle inside the app, without paper.
- Writing a note is as quick as entering a digit, and never costs a mistake.
- It is always clear whether the next tap writes a note or a digit.

## Non-goals
Everything under "Out of scope" in the proposal.

## What would make this a failure
- Players enter a digit when they meant a note, and lose a mistake to it.
- The app removes a note the player still needed.
- Notes are too small to read on a small phone.

## Approaches

### How much the app helps
1. **The player writes, the app tidies (owner's choice).** A correct digit removes that digit from the
   notes in its row, column and box. The game has already confirmed the digit, so this gives nothing away.
2. **Also a button that fills in every possible note.** Saves work on Hard, but does part of the
   thinking and needs another button on a full screen.
3. **Nothing automatic, like paper.** One forgotten note can mislead, and a mistake costs one of three.

### Where the Notes button goes
1. **In Restart's place (owner's choice).** Large, and the number keys keep their size. Restart takes
   two taps, which also stops it from clearing the board by accident.
2. **A sixth pad column.** Every button stays, but keys get about a fifth narrower on a 320 pt screen.
3. **Restart, Notes and New Game in one row.** Restart would need a confirmation beside Notes.

### Where notes live
1. **In the core, in the same save file (call).** The tidying rule is written and tested once, and one
   atomic write keeps notes and board in step. Costs a save format version.
2. **In each app.** No core change, but the tidying rule would exist twice, against the project rule
   that UI layers hold no game rules, and a killed app could leave notes and board out of step.
3. **In the core, in a second file.** No new save version, but two writes per move can disagree.

## Decisions

### 1. Rules (core)
`Session` gains `notes: [u16; 81]` (bit `d - 1` is set when digit `d` is noted) and `notes_mode: bool`.

| Event | Effect |
|---|---|
| `toggle_notes_mode`, `Playing` | Switches the mode. Ignored in any other status |
| `enter(d)`, mode off | Enters a digit, as today |
| `enter(d)`, mode on, selected cell empty | Adds note `d`, or removes it if it was there |
| `enter(d)`, mode on, in any other case, or no `d` left to place | Ignored |
| Correct digit `d` entered in cell `c` | `c` loses all its notes; `d` is removed from every cell in `c`'s row, column and box |
| The ninth `d` is placed | `d` is also removed from every other cell |
| Wrong digit entered in cell `c` | None. `c`'s notes stay underneath, out of sight |
| `erase`, cell holds a wrong digit | The digit goes and the notes underneath show again |
| `erase`, cell is empty with notes | All its notes go |
| Restart, New Game | All notes go and the mode turns off |
| Third mistake | Notes stay visible and can no longer change |

- "Empty" means no given, no correct digit and no wrong digit.
- Tidying also reaches notes hidden under a wrong digit, so they are right when they show again.
- **(call)** A player may note a digit that its row, column or box already holds. The app does not judge
  notes. Tidying happens once, when the digit is entered, so a note the player puts back stays until
  that digit is complete.
- A note never changes `mistakes`, `last_error`, `error_seq`, `remaining` or the status.
- `EnterOutcome` gains `Noted`, so `Game::enter` saves after it.
- Unchanged: on an Android hardware keyboard, typing a completed digit with the mode off is still a
  wrong entry. Only the on-screen keys block it. That is a separate fix.

### 2. Notes mode lives in the core
The mode is saved with the game and reported in the snapshot **(call)**. The first draft kept it in the
apps' UI state. The review found two ways that could cost a mistake, and this removes both:
- Android may close the app in the background. The mode would come back off, and the next tap would
  enter a digit. Now it comes back as the player left it.
- Moves run on a background worker. A quick tap on Notes and then on 4 could be read before the mode had
  changed. Now the core handles the taps in order.

It starts off, and stays as the player set it until Restart or New Game.

### 3. FFI
- `GameController.toggle_notes_mode() -> GameSnapshot`. `enter` keeps its signature.
- `GameSnapshot.notes_mode: bool`.
- `GameSnapshot.notes: Vec<u16>`, 81 masks. A cell that shows a digit reports 0, so the apps never
  draw notes hidden under a wrong digit.

### 4. Save format v4
`SAVE_VERSION = 4`, with two new fields: `notes`, a JSON array of 81 numbers from 0 to 511 (at most about
330 characters, so the file stays well under 4 KB), and `notes_mode`, true or false. `notes` holds the
real notes, including hidden ones. v1, v2 and v3 load with no notes and the mode off. A v4 file is
corrupt if either field is missing, or if `notes` has another length, holds a number above 511, or has
notes on a given or a correct digit. That is how the other fields are treated. Add a v3 fixture beside
the v1 and v2 ones in `tests/fixtures/`.

Every change to the notes or the mode is saved at once, like any other move.

### 5. Showing that Notes is on
Entering a digit by mistake is the main risk, so three things change together:
- The button is filled with `primary`, its label becomes "Notes on", and it has a pencil icon in both
  states. Off, it is outlined and reads "Notes".
- **(call)** The digit on each number key shrinks from 24 to 16 and turns `textEntry`, so the key looks
  like what it writes. The "n left" line and the key size do not change.
- The key's spoken label becomes "Note 5" instead of "Enter 5, 4 left".

Completed keys look, read and behave the same in both modes. On an Android hardware keyboard 1–9 follow
the mode, and **N** switches it **(call)**. iOS has no hardware keyboard input today, and this change
does not add it.

### 6. Drawing notes
- A 3 × 3 grid inside the cell, inset 3 dp so the 2.5 dp selection outline does not touch it. Digit `d`
  sits at row `(d - 1) / 3`, column `(d - 1) % 3`. Not mirrored in right-to-left layouts.
- Inter regular, tabular figures, size 0.3 × cell, in `textEntry`. That colour already passes 4.5:1 on
  `surface`, `peer`, `selection` and `sameDigit` in both themes (lowest 5.24).
- When the selected cell holds a given or a correct digit `d`, every noted `d` on the board gets a small
  `sameDigit` pill and weight 600. This uses the same rule as today's same-digit pill.
- **(call)** Android's keyboard focus ring is 6 dp wide and would cover the outer notes. In a cell with
  notes it is 3 dp (half ink, half paper) in place of the selection outline, and the notes are drawn on top.
- Notes do not scale with the system text size, like the other board digits. On iOS the cell's Large
  Content Viewer shows its notes, for example "2 4 7".

Sizes this gives:

| Screen | Cell | Note digit |
|---|---|---|
| 393 pt wide | 41 | about 12 |
| iPhone SE, 375 × 667 pt | 38 | about 11 |
| 360 × 640 dp Android | about 29 | about 9 |
| iPhone SE with Display Zoom, 320 × 568 pt | about 27 | about 8 |

The last two are small because the board gives up height to the pad. Task 5.2 checks them on screen
before release. If they cannot be read, the fix is to give the board more height there, and that
comes back to the owner first.

### 7. Restart in the level sheet
While `Playing`, the level sheet shows a row above the warning: "Restart this puzzle", with "Clears
your numbers and notes." under it. It has the same style as a level row, with a restart icon in place
of the chevron. Tapping it closes the sheet and restarts at once. From Home it also opens the game
screen, as picking a level does. In other statuses the row is not shown; the Out of mistakes sheet
keeps its own Restart. The test identifier `restart` moves to this row.

### 8. Screen readers
- Empty cell with notes: "Row 3, column 5, empty, notes 2, 4, 7".
- A note added to or removed from the selected cell is announced as "Note 4 added" or "Note 4 removed".
  Erase announces "Notes cleared" when it takes out several.
  The apps can tell by comparing that cell in the snapshots before and after. If nothing changed, nothing
  is announced. Tidying is not announced.
- The Notes button is a switch named "Notes" that reads its on or off state.

## Risks
- **Entering a digit by mistake:** see §5. The closed-test group is the real check.
- **Save migration:** covered by fixtures for v1, v2 and v3.
- **A player looks for Restart where it was:** the New Game button beside it opens the sheet that has it.

## Left to the builder
Exact icons, how notes are drawn (text or canvas), and how the announcement is triggered.
