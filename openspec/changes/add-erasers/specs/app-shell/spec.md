## MODIFIED Requirements

### Requirement: Home Actions
When the ordinary game's status is `Playing`, Home SHALL show **Resume**, with the level and progress
under it (filled = 81 − the sum of `remaining`), and **New Game**. When it is `Lost`, Home SHALL show
**Back to game**, with the level and "out of mistakes" under it, and New Game. In every other status it
SHALL show only New Game. Home SHALL decide this from the ordinary game's snapshot status alone. While the
Today card shows its primary button, these SHALL all be secondary buttons. Otherwise Resume, or New Game
when there is no Resume, SHALL be the primary button.

#### Scenario: Saved game in progress, today solved
- **WHEN** today is marked and the ordinary game is `Playing` at Medium with 38 cells filled
- **THEN** Home shows Resume as the primary button with "Medium · 38 of 81 filled" and a secondary New Game, and Resume reads "Resume Medium game, 38 of 81 cells filled"

#### Scenario: Saved game in progress, today not solved
- **WHEN** today is not marked and the ordinary game is `Playing`
- **THEN** Today's puzzle is the only primary button, and Resume and New Game are secondary

#### Scenario: No game yet
- **WHEN** Home opens, the ordinary game's status is `NoGame` and today is not marked
- **THEN** Home shows Today's puzzle and a secondary New Game button, and no Resume

#### Scenario: Solved game
- **WHEN** Home opens and the ordinary game is `Won`
- **THEN** Home shows no Resume and no Back to game

#### Scenario: Rescue a lost game
- **WHEN** a Hard ordinary game is lost without an eraser, the player goes Home, solves today's puzzle, and taps Back to game "Hard · out of mistakes"
- **THEN** the lost board opens with its sheet, which now offers Use an eraser

#### Scenario: Resume
- **WHEN** the player taps Resume
- **THEN** the game screen opens with the saved ordinary board, mistakes and level
