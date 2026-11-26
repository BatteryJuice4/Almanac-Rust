# Drawing only what changes

The Almanac's screen keeps its picture by itself: nothing needs redrawing until something
changes, and sending fewer lines to the panel is faster and uses less power. The system
works out which lines the app touched and sends only those.

So a game should touch as little as it can. Redrawing the whole maze 20 times a second
would work, but every tick would cost as much as a full screen. Hedgerow draws the whole
screen only when it must (`draw_all`: on `Event::Redraw`, at the start of a round, on a
new level), and on each tick redraws just the creatures:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:redraw}}
```

`play` remembers where everyone was before moving (`before`). Afterwards `redraw_moved`:

1. **erases** each old position by redrawing the maze tiles under it (a 12 × 12 creature
   between tiles overlaps up to four),
2. draws the foxes, then the hedgehog on top.

Erasing with the tiles, rather than a blank square, puts the berries and hedge edges
back exactly. A tick touches only the rows the creatures are on.

Eating a berry redraws just that tile, and the score is redrawn only when it changes
(`draw_hud`).

## Messages

"Ready!", "Paused" and "Game over" are drawn in a box over the maze (`message2`): a
filled rectangle, a double frame and centred text, using `pda::text_width` to centre it.
There's no need to save what was underneath: when the message goes, `draw_all` draws the
maze again.

## Fonts

`pda::text(Font::Bold, x, y, "text", Color::TEXT)` draws text. The system's fonts are
`Font::Std`, `Font::Bold`, `Font::Large` and `Font::Small`. Hedgerow uses Bold for the
score and messages and Small for the level.
