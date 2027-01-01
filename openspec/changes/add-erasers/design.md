# Design: Erasers

## Context
The owner chose erasers over coins, and the limits, on 2027-01-01. Choices marked **(call)** were made
while writing this and can still be changed.

## Goals
- Running out of mistakes near the end of a puzzle no longer has to mean starting over.
- The daily puzzle gives something a player can use.
- Three mistakes still matter.

## Non-goals
Everything under "Out of scope" in the proposal.

## What would make this a failure
- It looks like the start of a shop.
- Players stop caring about mistakes because there is always another eraser.
- A player loses an eraser without getting the game back.

## Approaches
1. **Erasers, at most three, one per game (owner's choice).** One item does one thing, and the limits keep
   the three-mistake rule alive.
2. **Coins, spent without a limit.** Flexible, but needs prices, suggests a shop, and a big balance would
   make mistakes free.
3. **The daily alone, second chances later.** Least work, but leaves the most painful moment as it is.

## Decisions

### 1. Rules (core)
| Event | Effect |
|---|---|
| A day gets its mark | One eraser more, up to three |
| A second level of that day, or a level played again | Nothing |
| Third mistake, with an eraser and none used in this game | The core offers `UseEraser` beside Restart |
| `use_eraser` | The digit of the third mistake goes, mistakes become 2, the status is `Playing`, and there is one eraser fewer |
| The next mistake after that | The game is lost again, and `UseEraser` is not offered |
| Restart, New Game | Counts as a new game, so an eraser may be used again **(call)** |

- Works the same in ordinary and daily games. A daily game saved with an eraser still earns its mark.
- Notes under the removed digit show again, and the cell stays selected. Other wrong digits stay.
- Notes mode stays as it was.
- At three erasers a new mark earns nothing. Past days can be played in one sitting, and this limit is
  what keeps that in check.

### 2. Where they are kept
`daily/daily.json` gains `erasers`, 0 to 3, and a file without it means none. It sits in the same file as
the marks, so a mark and its eraser are stored in one write.

Both handles share one lock, so both see the same number. Using one changes two files. The game is saved
first, then the number. If the app dies in between, the player keeps both the game and the eraser, never
neither.

### 3. Save format v5
Two new fields in `game.json` and in daily game files: `eraser_used`, true or false, and `last_wrong`, the
cell of the latest mistake or null. Today that cell is not saved, so a lost game reopened after a restart
of the app would not know which digit to remove.

Older saves load with no eraser used and no last wrong cell. If such a game was already lost, an eraser
still takes the mistake back, and the wrong digit stays for the player to erase. A v5 file is corrupt if
either field is missing, or if `last_wrong` is not a cell from 0 to 80.

### 4. Out of mistakes sheet
```
  (x)  Out of mistakes
       That was the third wrong digit.

  [ Level  Hard ]   [ Mistakes  3 of 3 ]

  [        Use an eraser         ]
  [            2 left            ]
  [           Restart            ]
  [     Home    ] [   New Game   ]
```
- With an eraser to use, it is the primary button and Restart is a secondary one under it. Otherwise the
  sheet is as before, with one muted line **(call)**: "Solve a daily puzzle to earn an eraser" when there
  are none, or "You've used an eraser in this game" when one was used.
- After use, the sheet closes, the number pad is back, and screen readers hear "Eraser used. 2 of 3
  mistakes."

### 5. Getting back to a lost game
Today Home offers only New Game once the ordinary game is lost, so a player who earns an eraser afterwards
could never use it on that game. Home therefore keeps a lost game within reach **(call)**: **Back to game**,
"Hard · out of mistakes", beside New Game. It opens the board with its Out of mistakes sheet. So a player can
lose a game, solve today's puzzle and come back to rescue it.

It shows for every lost game, with or without an eraser, because Restart is there too. Daily games need
nothing new: the Today card and the day sheet already reopen a lost one.

### 6. Where the number shows
- **Today card:** an eraser icon and "2 erasers", beside Change level. Hidden when there are none **(call)**.
- **Solved sheet of a daily game:** "You earned an eraser. You have 2.", or "You have 3 erasers, the most
  you can hold." when the day's mark earned none. A second level or a replay shows no line.

Nothing else mentions them: no badge, no pop-up, no reminder.

### 7. Play counts
`add-play-counts` is being redesigned at the same time (checked 2027-01-01). The rule to keep: **the third
mistake is that try's result, and nothing after an eraser is counted** until Restart or New Game starts a new
try. Ending the try that way isn't "given up" either. Otherwise one try could count as both lost and solved.
Whichever of the two merges second adds this rule and a test to `play-counts`.

## Risks
- **Mistakes feel cheaper:** one per game and three in hand. The closed-test group is the real check.
- **Save migration:** fixtures for v1 to v4.

## Left to the builder
The eraser icon, and how the sheet fits a small phone at large text sizes.
