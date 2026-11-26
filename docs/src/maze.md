# The maze and its pictures

## A maze you can read

The easiest way to design a level is to draw it. Hedgerow's maze is a list of strings, one
per row of tiles, so the source looks like the game:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:maze}}
```

Each tile is 12 × 12 pixels, so the 19 × 17 maze takes 228 × 204 pixels. An app's area is
240 × 240, which leaves room for the score above the maze and the lives below. Row 8 has
no hedge at its ends: that's a tunnel, and a creature leaving one side comes back on the
other.

When a game starts, the strings become an array of `Tile`s the game can change (an eaten
berry becomes open ground), and it counts the berries, so it knows when the maze is
cleared:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:load}}
```

## Pictures in the source

The Almanac's screen is black and white, and a 1-bit picture is just bits: 12 × 12 pixels
fit in 24 bytes, two bytes per row. Writing those bytes by hand is no fun, so Hedgerow
draws each picture as text and lets a `const fn` turn it into bytes **when the game is
compiled**:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:sprite}}
```

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:hog}}
```

`#` is a black pixel and `.` a clear one. Because `sprite` runs at compile time, the
game holds only the 24 bytes, not the text, and drawing a picture costs nothing extra.
`mirror` makes the left-facing hedgehog from the right-facing one the same way.

`pda::bitmap(x, y, w, h, &bits, color)` draws one. Set bits are drawn in the color, clear
ones are left alone, so a picture can sit on top of anything.

## Hedges that read well

The first version filled hedges with a dense leafy pattern. On the device's screen it was
too busy: the hedgehog got lost against it. The hedges now have a light pattern of leaves
and a solid edge wherever they meet a path:

![The hedges up close](img/hedges.png)

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:tile}}
```

Each hedge tile looks at its four neighbours and draws a 2-pixel line on every side that
faces open ground. The lines join up into clean outlines without a separate picture for
every corner.

## Colors are roles

The drawing code never says "black" or "white". It uses **theme roles**:
`Color::BG` for the background, `Color::TEXT` for things drawn on it, `Color::FRAME` for
lines. The device maps each role to the right color for its theme, so the game looks
right in the mono theme, in a color theme and on a color panel, with no extra work.
