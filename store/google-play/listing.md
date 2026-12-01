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
Calm, offline Sudoku. Three fair levels, no ads, no tracking, progress saved.
```

## Full description (max 4000)

```
A quiet Sudoku that looks like ink on paper. No ads, no accounts, no internet needed. Just you and the puzzle.

THREE FAIR LEVELS
Easy, Medium and Hard are graded by how a person solves them, not by counting clues. Every puzzle is checked by a human-style solver, so its level is the hardest technique you actually need:
• Easy: singles only. A gentle warm-up.
• Medium: pairs and locked candidates. Some steps need planning.
• Hard: triples, X-Wing, Swordfish or XY-Wing. Slow, careful logic.
No puzzle ever needs guessing, and every puzzle has exactly one solution.

THREE MISTAKES
A wrong digit stays on the board, marked in red, until you erase or replace it. The third mistake ends the game. Restart the same puzzle or start a new one at any level.

NEVER LOSE PROGRESS
Every move is saved on the spot. Close the app, switch phones off, update it: your game is waiting on the Home screen with Resume.

MADE TO BE COMFORTABLE
• Light, dark or system theme
• Clear highlights for the selected row, column, box and matching digits
• Number pad shows how many of each digit are left
• Works in portrait and landscape
• Spoken labels for TalkBack, large text up to 200%, right-to-left layouts

PRIVATE BY DESIGN
The app collects nothing. No ads, no analytics, no sign-in, no internet permission. Your game stays on your device.
```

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
