# Google Play store listing (en-US)

Copy each block into Play Console → Grow users → Store presence → Main store listing.
Limits are Play's; the counts were checked when this file was written.

## App name (max 30)

```
Sudoku: Paper & Ink
```

19 characters. Plain "Sudoku" also works but is shared by hundreds of apps.

## Short description (max 80)

```
Classic offline Sudoku puzzles: Easy, Medium and Hard. No ads, nothing to buy.
```

## Full description (max 4000)

```
Sudoku: Paper & Ink is a quiet, classic Sudoku that looks like ink on paper. Pick a level, fill the 9×9 grid and take all the time you need. There is no timer, there are no ads, and there is nothing to buy.

HOW TO PLAY
Fill every row, column and 3×3 box with the numbers 1 to 9, using each number once. Tap a cell, then tap a number. Matching numbers light up on the board, and the number pad shows how many of each are left to place. New to Sudoku? Start with Easy.

THREE FAIR LEVELS
The level is not a guess based on how many clues you get. The app solves each puzzle step by step, the way a person would, and grades it by the hardest technique it takes:
• Easy: one number at a time. A gentle warm-up or a short break.
• Medium: pairs and locked candidates. Some steps need planning.
• Hard: triples, X-Wing, Swordfish or XY-Wing. Slow, careful logic.
Every puzzle has exactly one solution, and you never have to guess.

NEW PUZZLES, ALWAYS OFFLINE
Your phone creates each Sudoku puzzle in a moment, so you never run out. Everything works offline: on a plane, on the train or anywhere without a signal.

THREE MISTAKES
A wrong number stays on the board, clearly marked, until you erase or replace it. The third mistake ends the game. Restart the same puzzle to try again, or start a new one at any level.

PICK UP WHERE YOU LEFT OFF
Every move is saved as you make it. Close the app or restart your phone, then tap Resume to carry on with the same board.

COMFORTABLE FOR LONG SESSIONS
• Light theme, dark theme, or follow your phone
• Calm paper colors with strong contrast
• Highlights for the selected row, column, box and matching numbers
• Portrait and landscape

ACCESSIBILITY
• TalkBack reads each cell: row, column, number, and whether it is wrong
• Wrong numbers are underlined and hatched as well as red, so color is never the only sign
• Menus and messages follow your phone's text size, up to 200%
• Animations turn off when you remove them in your phone's settings
• Works with a keyboard: arrow keys, 1 to 9 and Backspace

PRIVATE BY DESIGN
No account, no ads, no tracking. The app sends nothing unless you turn on "Share anonymous play counts" in Settings. That sends the level, your mistakes, how each game goes and the app version, never your name, a device ID or your moves. Your game is saved on your phone, not on a server.

TELL US WHAT YOU THINK
Have an idea or found a problem? Open Settings and tap Send feedback, or write to mariamikvant@gmail.com.

A calm brain game and a real logic puzzle, one number at a time.
```

2,544 characters. Rules for edits:

- Claim only what the app does. Puzzles are checked by a human-*style* solver in the code, not by
  people, so never write "human-checked".
- Use search words (classic Sudoku, offline, puzzle, brain game, logic puzzle) once or twice where
  they read naturally. Google Play rejects repeated or unrelated keywords, and ranking claims such
  as "best" or "#1".
- "Open Settings and tap Send feedback" needs the app version that has that row. Publish this text
  together with that release, or leave the sentence out until then.

- "PRIVATE BY DESIGN" describes 0.3.0 and later. Publish it together with that release, after the
  Privacy Policy and the Data safety form say the same.

## Data safety form (from 0.3.0)

- Collects or shares data: **yes**. Type: **App activity → Other actions**
- Collected, not shared. Optional: the player turns it on. Purpose: **Analytics**
- Encrypted in transit: **yes**

## Category and tags

- App or game: **Game**. Category: **Puzzle**
- Tags (up to 5): Sudoku (if offered), Logic / Brain games, Offline, Single player, Casual or Minimalist

## Contact details

- Email: mariamikvant@gmail.com
- Website: optional (https://github.com/mariamikv/sudoku)
- Privacy policy: https://mariamikv.github.io/sudoku-privacy-policy/

## Graphics (this folder)

| Asset | File | Play requirement |
|---|---|---|
| App icon | `icon-512.png` | 512 × 512 PNG, up to 1 MB |
| Feature graphic | `feature-graphic.png` | 1024 × 500 PNG or JPEG, no transparency |
| Phone screenshots | `phone-1.png` … `phone-4.png` | 2–8 images, 9:16, sides 320–3840 px |

Screenshots are the Pixel 10 emulator captures from `docs/screenshots`, framed on a
1080 × 1920 canvas with a caption (the raw 1080 × 2424 captures are taller than Play's 2:1
limit). Rebuild them with `store/google-play/build-graphics.ps1`.
