# Design: slide between screens

## Context
`NavHost` in `SudokuApp` has two destinations and no transitions of its own. The defaults in
navigation-compose 2.10.2 are `fadeIn/fadeOut(tween(700))`, and for the back swipe
`scaleOut(0.7)` with a fade.

## Approaches
1. **Slide (chosen by the owner, 2026-12-31).** The game screen moves in over Home, and out again.
   Both screens are opaque, so nothing shows through, and moving a layer is cheaper to draw than
   blending two full screens. It matches the iOS app and says where Home is.
2. **Quick fade.** The old screen goes, then the new one fades in. Calm, but with a short empty moment.
3. **No animation.** The fastest, but abrupt.

## Decisions
- **Timing:** 300 ms, `FastOutSlowInEasing`, the same length as the sheet slide.
- **Movement:** the game screen travels the full width. Home shifts by a quarter of the width in the
  same direction, underneath. Going back plays the same in reverse.
- **Direction:** start / end, so it mirrors in right-to-left layouts.
- **Back swipe:** the same slide, driven by the gesture with linear easing so it tracks the finger.
  It goes the way the finger moves: to the right from the left edge, to the left from the right
  edge. Letting go before the threshold puts the game screen back. The manifest sets
  `enableOnBackInvokedCallback`: Android 16 has it on by default for this target SDK, Android 14 and
  15 need it. Android 13 and older report no swipe progress.
- **Reduced motion:** no transition at all, also during the back swipe. A fade would bring the
  overlap back.

## Risks
- *The back swipe is not seen on Android 14 and 15.* Only an Android 17 emulator image is installed.
  The opt-in also turns on the system's back animations there for the sheets and for leaving Home.
- *Smoothness on a real phone is not measured.* The emulator is too slow to judge by. The owner
  checks it on a phone (task 3.2).
