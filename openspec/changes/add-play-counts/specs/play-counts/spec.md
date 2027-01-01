## Purpose

How players can choose to share anonymous counts of games started and ended per level, what is counted and sent, and what is kept.

## ADDED Requirements

### Requirement: Off Until Turned On
Sharing play counts SHALL be off until the player turns it on, and the choice SHALL survive
relaunches. While it is off the app SHALL NOT count, store or send any event, and SHALL make no
network connection. The app SHALL NOT ask the player to turn it on.

#### Scenario: Fresh install
- **WHEN** the app is installed and a game is played to the end
- **THEN** sharing is off, no `play_counts.json` exists and no connection is made

#### Scenario: Remembered choice
- **WHEN** the player turns sharing on, closes the app and reopens it
- **THEN** sharing is still on

### Requirement: Counted Events
While sharing is on the core SHALL count `started`, `solved`, `lost`, `restarted` and `abandoned`
events, each with the level and mistakes of the game it is about, taken before a restart or
replacement resets them. Intents that change nothing SHALL NOT be counted.

#### Scenario: Solved
- **WHEN** the last correct digit completes a Medium game with 1 mistake
- **THEN** one `solved` event is counted with level Medium and 1 mistake

#### Scenario: Lost, then restarted
- **WHEN** the third mistake ends a Hard game and the player taps Restart
- **THEN** a `lost` and then a `restarted` event are counted, both Hard with 3 mistakes and both
  about the first try

#### Scenario: Replaced during play
- **WHEN** a Hard game with 2 mistakes is in play and the player starts an Easy game
- **THEN** `abandoned` is counted for Hard with 2 mistakes, then `started` for Easy with 0

#### Scenario: New game after the end
- **WHEN** the current game is solved or lost and the player starts a new one
- **THEN** only `started` is counted

### Requirement: First Tries and Retries
Every event SHALL say whether the try it is about came after a Restart of the same puzzle, also when
the app was closed in between. Counting SHALL begin with the first New Game after sharing is turned
on; the game already on the board SHALL NOT be counted.

#### Scenario: Solved after losing
- **WHEN** the player loses a game, taps Restart, closes and reopens the app, and solves the puzzle
- **THEN** `lost` is counted as a first try and `solved` as a retry

#### Scenario: Turned on during a game
- **WHEN** the player turns sharing on with a game in play, restarts it, solves it and then starts a new game
- **THEN** only the new game's `started` is counted

### Requirement: Message Content
A message SHALL contain only the app version, the platform, whether it is a debug build, and up to
25 events with level, event, mistakes and retry. It SHALL NOT contain a date, an identifier of the
player, phone or install, the phone model, the board, or any move. It SHALL be sent over HTTPS.

#### Scenario: One solved game
- **WHEN** a message is made for one solved Hard game with 1 mistake on Android 0.3.0
- **THEN** its body is exactly the version, platform and debug fields and that one event

#### Scenario: Request headers
- **WHEN** a message is sent from any phone
- **THEN** its `User-Agent` names only the app and its version, and no cookie is sent

### Requirement: Turning Sharing Off
Turning sharing off SHALL take effect at once, delete all waiting events and `play_counts.json`, and
cancel a message on its way.

#### Scenario: Off with events waiting
- **WHEN** 5 events are waiting and the player turns sharing off
- **THEN** `play_counts.json` is gone, and turning sharing on again starts with no waiting events

#### Scenario: Late answer
- **WHEN** sharing is turned off and on again while a message is on its way, a new event is counted, and then the old answer arrives
- **THEN** the new event is still waiting

### Requirement: Waiting Events
Events SHALL wait in `play_counts.json`, written atomically, until they are delivered. At most 100
SHALL wait, dropping the oldest first. An unreadable file SHALL be deleted and leave sharing off. A
failure to read or write this file SHALL NOT affect the game or its save.

#### Scenario: App closed while offline
- **WHEN** two events are counted offline and the app is killed and reopened
- **THEN** both events are still waiting

#### Scenario: Limit
- **WHEN** 100 events wait and another is counted
- **THEN** the oldest is dropped and 100 wait

#### Scenario: Unreadable file
- **WHEN** `play_counts.json` contains invalid JSON at launch
- **THEN** the file is deleted, sharing is off and the saved game opens as usual

### Requirement: Sending
While sharing is on the app SHALL try to send waiting events after launch, when it comes back to the
front, after a new game starts and when a game ends, one message at a time. A 2xx answer, or a 4xx
answer other than 429, SHALL remove the events in that message; any other result SHALL keep them for
the next try. Sending SHALL NOT delay a move or show anything to the player.

#### Scenario: Offline game
- **WHEN** a game is finished without a connection and the player later comes back to the app with one
- **THEN** the waiting events are sent and removed

#### Scenario: Slow network
- **WHEN** the counter does not answer
- **THEN** moves are applied as fast as with sharing off, and the try ends after 10 seconds

#### Scenario: Message refused
- **WHEN** the counter answers 400
- **THEN** the events in that message are removed and no error is shown

### Requirement: Only Totals Are Kept
The counter SHALL keep only a number per day, build type, platform, app version, level, event,
mistakes and retry. It SHALL NOT store or log IP addresses, request headers or single messages. A
message with unknown values, more than 25 events or more than 4 KB SHALL be refused and change
nothing.

#### Scenario: Two equal events
- **WHEN** two players each solve a Hard game with 1 mistake on the same day, platform and version
- **THEN** one row holds the number 2

#### Scenario: Bad message
- **WHEN** a message contains one valid event and one with the level `expert`
- **THEN** the answer is 400 and no total changes

### Requirement: Level Report
One command SHALL print, for each level and from release builds only: games started; first tries
solved, lost and given up (abandoned, or restarted before the third mistake); the solved share of
those first tries; games solved after a restart; and the average mistakes of first tries solved.

#### Scenario: Report
- **WHEN** Hard has 10 first tries solved, 20 lost, 6 abandoned and 4 restarted during play
- **THEN** its row shows 10 solved, 20 lost, 10 given up and a solved share of 25 %

#### Scenario: Restart after losing
- **WHEN** a player loses a first try, restarts and solves the puzzle
- **THEN** the report adds one to lost and one to solved after a restart, and nothing to given up

#### Scenario: No ended games
- **WHEN** a level has no ended games
- **THEN** its row shows zeros and no solved share, without an error

### Requirement: Builds Without a Counter Address
A build made without a counter address SHALL show no switch, count nothing and send nothing. It SHALL
turn sharing off at launch if an earlier build or a restored backup left it on.

#### Scenario: Built from the public repository
- **WHEN** someone builds the app without setting an address and opens Settings
- **THEN** there is no Privacy section, and no event is counted

#### Scenario: Sharing left on
- **WHEN** such a build starts and finds `play_counts.json`
- **THEN** the file is deleted and sharing is off
