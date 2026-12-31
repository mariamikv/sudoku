## ADDED Requirements

### Requirement: Moving Between Screens
On Android the game screen SHALL slide in over Home from the end side in 300 ms, and SHALL slide
back out the same way on every way back to Home. Both screens SHALL stay opaque while they move,
so neither the other screen nor the window behind shows through. With reduced
motion the screens SHALL switch at once. iOS SHALL use the system's push.

#### Scenario: Open the game
- **WHEN** the player taps Resume on Home
- **THEN** the game screen slides in from the right over Home, and is in place after 300 ms

#### Scenario: Back to Home
- **WHEN** the player taps the back button on the game screen
- **THEN** the game screen slides out to the right and Home is underneath it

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
On Android 14 and later the system back swipe on the game screen SHALL move it in the direction of
the finger, and SHALL put it back when the player lets go early. Older versions report no swipe
progress, so there the game screen SHALL slide once the player lets go. With reduced motion the
game screen SHALL stay still until the swipe is finished.

#### Scenario: Back swipe
- **WHEN** the player swipes back from the left edge of the game screen on Android 14 or later
- **THEN** the game screen moves right with the finger, at full size, with Home underneath

#### Scenario: Back swipe finished
- **WHEN** the player lets go of a back swipe that counts
- **THEN** the game screen slides on from where the finger left it, and Home is shown

#### Scenario: Back swipe let go early
- **WHEN** the player starts a back swipe and lets go before it counts
- **THEN** the game screen returns to its place and the game goes on
