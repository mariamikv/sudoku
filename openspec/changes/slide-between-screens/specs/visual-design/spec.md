## MODIFIED Requirements

### Requirement: Motion
Animations SHALL follow the design's motion list (screen slide, sheet slide, selection fade,
wrong-entry shake, solved ink wash, theme crossfade, splash exit), none longer than 600 ms and none
flashing. When the system asks for reduced motion (Android animator duration scale 0, iOS Reduce
Motion), each SHALL use its fallback: a fade, an instant change, or no animation.

#### Scenario: Reduce Motion on
- **WHEN** Reduce Motion is on and the player enters a wrong digit
- **THEN** the cell does not shake, and the wrong mark, haptic and announcement still happen
