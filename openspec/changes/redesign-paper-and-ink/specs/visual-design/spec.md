## ADDED Requirements

### Requirement: Colour Tokens
Both apps SHALL draw every screen from one set of named colour tokens with a light and a dark
value, as listed in design.md §7. The palette SHALL be fixed: Android SHALL NOT use wallpaper
(dynamic) colours.

#### Scenario: Same palette everywhere
- **WHEN** the app runs on Android and iOS in light mode
- **THEN** the board background is `surface` #FFFCF5 and given digits are `textGiven` #1F1B16 on both

#### Scenario: Monochrome wallpaper
- **WHEN** an Android 12+ device uses a monochrome wallpaper
- **THEN** player digits are still drawn in `textEntry` and stay distinguishable from givens

### Requirement: Colour Contrast
Every text colour pair SHALL reach a contrast of at least 4.5:1, and board lines, icons and focus
rings at least 3:1, in both themes. A unit test on each platform SHALL check every pair.

#### Scenario: Contrast checked
- **WHEN** the token contrast test runs on either platform
- **THEN** every listed foreground/background pair meets its minimum in light and dark

### Requirement: Typography
The apps SHALL bundle the Inter and Fraunces fonts (SIL OFL 1.1, with their licence files) and
use Inter for interface text and digits and Fraunces for the wordmark, screen titles and card
titles, following the design's type ramp. Board and pad digits SHALL use tabular lining figures.

#### Scenario: Fonts available offline
- **WHEN** the app runs with no network
- **THEN** all text renders in Inter and Fraunces

### Requirement: Spacing, Shape and Elevation
Layouts SHALL use the design's 4-point spacing scale (4, 8, 12, 16, 20, 24, 32, 48) and corner
radii (4, 8 board, 14 keys and notes, 20 buttons and rows, 28 sheet tops, full pills). Every
touch target SHALL be at least 48 dp on Android and 44 pt on iOS.

#### Scenario: Small targets
- **WHEN** the game screen is laid out on a 360 dp wide phone
- **THEN** every cell, key and button is at least the minimum touch size, or its touch area is extended to it

### Requirement: Motion
Animations SHALL follow the design's motion list (sheet slide, selection fade, wrong-entry shake,
solved ink wash, theme crossfade, splash exit), none longer than 600 ms and none flashing. When
the system asks for reduced motion (Android animator duration scale 0, iOS Reduce Motion), each
SHALL use its fallback: a fade, an instant change, or no animation.

#### Scenario: Reduce Motion on
- **WHEN** Reduce Motion is on and the player enters a wrong digit
- **THEN** the cell does not shake, and the wrong mark, haptic and announcement still happen

### Requirement: Font Scaling
Text SHALL scale with the system font size up to 200%. Buttons SHALL grow in height and wrap
rather than clip, the theme control SHALL stack vertically from 150%, and sheets SHALL scroll.
Board and pad digits SHALL NOT scale; on iOS cells and keys SHALL support the Large Content
Viewer instead.

#### Scenario: 200% on Home
- **WHEN** the system font scale is 200%
- **THEN** Home, Settings and the level sheet show all their text without clipping, scrolling where needed

### Requirement: Right-to-Left Layout
In right-to-left layouts the header order, chevrons, text alignment and theme control SHALL be
mirrored. The board, the number pad order and the digits SHALL stay left-to-right.

#### Scenario: RTL game screen
- **WHEN** the device language is right-to-left
- **THEN** the back chevron points right and sits on the right, and the board and pad keep the 1→9 order from left to right
