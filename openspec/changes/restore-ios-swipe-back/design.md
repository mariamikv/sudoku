# Design: swipe back on iOS

## Context
`RootView` holds a `NavigationStack` over `path: [Route]`. `GameView` hides the back button and the
navigation bar. Underneath, SwiftUI uses a `UINavigationController`, which still owns the edge swipe
(`interactivePopGestureRecognizer`). The gesture is there, but its built-in delegate refuses to start
it while the bar or the back button is hidden.

## Approaches
1. **Let the system's own swipe start again (chosen by the owner, 2026-12-31).** While the game screen is showing, a small
   helper answers "may this swipe start?" in place of the built-in delegate. iOS does the rest: the
   screen follows the finger, letting go early cancels, right-to-left is mirrored, and SwiftUI updates
   `path`. Cost: about 40 lines of UIKit, and it relies on `NavigationStack` being built on
   `UINavigationController`. That is true from iOS 16 to 26 but Apple does not promise it. If it
   changes, the swipe stops working and the back button still does.
2. **The same, for the whole app.** An extension on `UINavigationController` that does this for every
   navigation stack. Shorter, and the most common answer online, but it overrides a UIKit method from
   an extension, which is not a supported thing to do, and it also affects screens that never asked.
3. **Our own drag gesture in SwiftUI.** No UIKit, but the screen would not follow the finger unless the
   system push were replaced too. It would also have to be kept from clashing with the scrolling and
   the board, and mirrored by hand.

Showing the system bar with a clear background would also bring the swipe back, but the bar is what
this change must not bring back.

## Decisions
- **Where it applies:** the helper takes over when the game screen has finished appearing and gives the
  original delegate back when the screen has gone. Home is never touched.
- **When a swipe may start:** only with a screen to go back to, and not while a push or pop is still
  running. Swiping on an empty stack is a known way to freeze a `UINavigationController`.
- **`path`:** SwiftUI empties it when the swipe finishes. The UI test proves it: Resume sets
  `path = [.game]`, which would do nothing if the old value were still there.
- **VoiceOver escape:** an explicit `.accessibilityAction(.escape)` that calls the same `onBack` as the
  back button, so it does not depend on what the hidden bar does.
- **While a new puzzle is being made:** the swipe works, as system Back does on Android. The puzzle
  still finishes and is saved.
- **Open sheets:** they cover the game screen and take the touches, so the swipe does not reach it.

## Testing
- Unit (`SwipeBackTests`): a swipe may not start with one screen on the stack, and may with two; the
  original delegate comes back.
- UI (`FlowTests`): swipe → Home → the same swipe on Home does nothing → Resume opens the same board;
  let go early → same board and selection, a drag in the middle of the board stays in the game, and a
  full swipe still works afterwards; from the right edge in right-to-left.
- CI runs iOS 26 only.

## Risks
- *iOS 16 to 18 are not tested.* CI has only iOS 26 simulators, and this computer cannot build iOS.
- *VoiceOver escape has no automatic test.* XCUITest cannot make the gesture, so it needs a check by
  hand on an iPhone (task 3.2).
- *No test covers* the screen following the finger (only that letting go early brings it back),
  landscape, an open sheet, or a swipe while a puzzle is being made.
- *CI time.* Runs take 28 to 42 minutes and stop at 45. The three UI tests add a few minutes, so the
  checks are grouped to keep the number of app launches low.
