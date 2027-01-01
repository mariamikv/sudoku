## ADDED Requirements

### Requirement: Today Card
From 1 January 2027 Home SHALL show a card with today's date and the seven days of the current week with
their marks. The date and week SHALL be one button that opens the Calendar. The card SHALL follow the
phone's date when Home appears, when the app comes to the front and at midnight.

#### Scenario: Open the Calendar
- **WHEN** the player taps the date or the week on 13 January 2027
- **THEN** the Calendar opens on January 2027

#### Scenario: Next morning
- **WHEN** the app was left open on Home and comes to the front the next day
- **THEN** the card shows the new date and a new puzzle

#### Scenario: Clock set before the first day
- **WHEN** the phone's date is 1 January 2020
- **THEN** Home has no Today card and its other buttons work as usual

### Requirement: Today's Puzzle
Until today is marked, the Today card SHALL have a primary button that opens today's puzzle at the daily
level, naming the level and, for a game in progress, how many cells are filled. Once today is marked the
card SHALL show a check mark and "Solved today" instead. A text action SHALL open today's day sheet:
**Change level** before today is marked, **Play another level** after.

#### Scenario: Not started
- **WHEN** Home opens on 13 January 2027 with daily level Medium and nothing played today
- **THEN** the card shows "Wednesday 13 January", the week's marks, "Today's puzzle" with "Medium", and Change level

#### Scenario: One tap
- **WHEN** the player taps Today's puzzle
- **THEN** today's Medium puzzle opens without another choice

#### Scenario: In progress
- **WHEN** today's Medium puzzle has 38 cells filled
- **THEN** the button shows "Continue today's puzzle" with "Medium · 38 of 81 filled"

#### Scenario: Out of mistakes
- **WHEN** today's Medium puzzle is lost and today has no mark
- **THEN** the button shows "Today's puzzle" with "Medium · out of mistakes" and opens that board

#### Scenario: Solved
- **WHEN** the player solves today's puzzle and goes Home
- **THEN** today's place in the week is filled, and the card shows "Solved today" and Play another level, without a primary button

## MODIFIED Requirements

### Requirement: Home Screen
The app SHALL open on a Home screen with a Settings button (gear, top end), the app mark and the
"Sudoku" wordmark, and below them the Today card and then the game buttons. On a 360 × 640 dp Android
phone and on an iPhone SE (375 × 667 pt), at normal text size, all of it SHALL fit without scrolling.

#### Scenario: Home layout
- **WHEN** Home is shown
- **THEN** the gear button reads "Settings", the mark and wordmark are centred, and the Today card and the game buttons sit at the bottom

#### Scenario: Small phone
- **WHEN** Home is shown on a 360 × 640 dp phone with an ordinary game in progress and today not solved
- **THEN** the mark, the wordmark, the whole card, Resume and New Game are visible without scrolling

### Requirement: Home Actions
When the ordinary game's status is `Playing`, Home SHALL show **Resume**, with the level and progress
under it (filled = 81 − the sum of `remaining`), and **New Game**. In every other status it SHALL show
only New Game. Home SHALL decide this from the ordinary game's snapshot status alone. While the Today
card shows its primary button, Resume and New Game SHALL both be secondary buttons. Otherwise Resume, or
New Game when it is alone, SHALL be the primary button.

#### Scenario: Saved game in progress, today solved
- **WHEN** today is marked and the ordinary game is `Playing` at Medium with 38 cells filled
- **THEN** Home shows Resume as the primary button with "Medium · 38 of 81 filled" and a secondary New Game, and Resume reads "Resume Medium game, 38 of 81 cells filled"

#### Scenario: Saved game in progress, today not solved
- **WHEN** today is not marked and the ordinary game is `Playing`
- **THEN** Today's puzzle is the only primary button, and Resume and New Game are secondary

#### Scenario: No game yet
- **WHEN** Home opens, the ordinary game's status is `NoGame` and today is not marked
- **THEN** Home shows Today's puzzle and a secondary New Game button, and no Resume

#### Scenario: Finished game
- **WHEN** Home opens and the ordinary game is `Won` or `Lost`
- **THEN** Home shows no Resume

#### Scenario: Resume
- **WHEN** the player taps Resume
- **THEN** the game screen opens with the saved ordinary board, mistakes and level

### Requirement: Navigation
The app SHALL have three screens, Home, Calendar and Game, and three modal sheets, the level sheet, the
day sheet and Settings. Every launch SHALL start on Home after the splash screen. Back from Calendar
SHALL return to Home. Back from Game SHALL return to the screen it was opened from, Home or the Calendar,
with the game saved. Calendar and Game SHALL both move in and out as Moving Between Screens describes.
Closing a sheet SHALL return focus to the control that opened it. A process kill and relaunch SHALL open
Home, never a sheet or another screen.

#### Scenario: Start
- **WHEN** the app is launched cold
- **THEN** the splash screen shows, then Home

#### Scenario: System back on Game
- **WHEN** the player opens a game from Home and presses system Back (or swipes back on iOS)
- **THEN** Home is shown and the same game can be continued

#### Scenario: Back to the Calendar
- **WHEN** the player opens 5 January from the Calendar and goes back
- **THEN** the Calendar is shown on the same month

#### Scenario: New game from Home
- **WHEN** the player taps New Game on Home and picks Easy in the level sheet
- **THEN** the game screen opens with a new ordinary Easy game

### Requirement: Moving Between Screens
On Android the game screen and the Calendar SHALL slide in over the screen they were opened from, from the
end side in 300 ms, and SHALL slide back out the same way on every way back. Both screens SHALL stay opaque while they move,
so neither the other screen nor the window behind shows through. With reduced
motion the screens SHALL switch at once. iOS SHALL use the system's push.

#### Scenario: Open the game
- **WHEN** the player taps Resume on Home
- **THEN** the game screen slides in from the right over Home, and is in place after 300 ms

#### Scenario: Back to Home
- **WHEN** the player taps the back button on the game screen
- **THEN** the game screen slides out to the right and Home is underneath it

#### Scenario: Game over the Calendar
- **WHEN** the player opens a day from the Calendar and then goes back
- **THEN** the game screen slides in over the Calendar, and out again with the Calendar underneath it

#### Scenario: Dark app on a light phone
- **WHEN** the app theme is Dark, the phone's is Light, and the player moves between the screens
- **THEN** only the app's dark background shows, with no pale flash

#### Scenario: Right-to-left
- **WHEN** the phone's language is written right to left and the player taps Resume
- **THEN** the game screen slides in from the left

#### Scenario: Reduced motion
- **WHEN** animations are turned off on the phone and the player taps Resume
- **THEN** the game screen replaces Home at once

### Requirement: Back Swipe
On Android 14 and later the system back swipe on the game screen and on the Calendar SHALL move that
screen in the direction of the finger, and SHALL put it back when the player lets go early. Older versions
report no swipe progress, so there the screen SHALL slide once the player lets go. With reduced motion the
screen SHALL stay still until the swipe is finished.

#### Scenario: Back swipe
- **WHEN** the player opened a game from Home and swipes back from the left edge on Android 14 or later
- **THEN** the game screen moves right with the finger, at full size, with Home underneath

#### Scenario: Back swipe finished
- **WHEN** the player lets go of a back swipe that counts
- **THEN** the screen slides on from where the finger left it, and the screen it was opened from is shown

#### Scenario: Back swipe let go early
- **WHEN** the player starts a back swipe and lets go before it counts
- **THEN** the game screen returns to its place and the game goes on

### Requirement: Swipe Back on iOS
On iOS the system's swipe back from the leading screen edge SHALL work on the game screen and on the
Calendar while the navigation bar stays hidden. The screen SHALL follow the finger, and SHALL return to
its place when the player lets go early. A finished swipe, and the VoiceOver escape gesture, SHALL do the
same as the back button. The swipe SHALL do nothing on Home.

#### Scenario: Swipe back
- **WHEN** the player opened a game from Home and swipes from the left edge across the game screen
- **THEN** Home is shown, and Resume opens the same board

#### Scenario: Swipe back let go early
- **WHEN** the player starts a swipe back and lets go near the edge
- **THEN** the game screen returns to its place with the same board and selected cell, and a later
  swipe back still works

#### Scenario: Swipe back to the Calendar
- **WHEN** the player opened 5 January from the Calendar and swipes back
- **THEN** the Calendar is shown on the same month

#### Scenario: Swipe on Home
- **WHEN** the player swipes from the left edge on Home
- **THEN** nothing happens, and Resume still opens the game

#### Scenario: Right-to-left
- **WHEN** the phone's language is written right to left and the player swipes from the right edge of
  a game opened from Home
- **THEN** Home is shown

#### Scenario: VoiceOver escape
- **WHEN** VoiceOver is on and the player makes the escape gesture on a game opened from Home
- **THEN** Home is shown, as after the back button
