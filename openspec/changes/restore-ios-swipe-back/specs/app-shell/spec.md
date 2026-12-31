## ADDED Requirements

### Requirement: Swipe Back on iOS
On iOS the system's swipe back from the leading screen edge SHALL work on the game screen while the
navigation bar stays hidden. The game screen SHALL follow the finger, and SHALL return to its place
when the player lets go early. A finished swipe SHALL do the same as the back button. The swipe SHALL
do nothing on Home. The VoiceOver escape gesture on the game screen SHALL go Home.

#### Scenario: Swipe back
- **WHEN** the player swipes from the left edge across the game screen
- **THEN** Home is shown, and Resume opens the same board

#### Scenario: Swipe back let go early
- **WHEN** the player starts a swipe back and lets go near the edge
- **THEN** the game screen returns to its place with the same board and selected cell, and a later
  swipe back still works

#### Scenario: Swipe on Home
- **WHEN** the player swipes from the left edge on Home
- **THEN** nothing happens, and Resume still opens the game

#### Scenario: Right-to-left
- **WHEN** the phone's language is written right to left and the player swipes from the right edge of
  the game screen
- **THEN** Home is shown

#### Scenario: VoiceOver escape
- **WHEN** VoiceOver is on and the player makes the escape gesture on the game screen
- **THEN** Home is shown, as after the back button
