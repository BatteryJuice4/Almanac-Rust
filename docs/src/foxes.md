# The foxes

Three foxes that all ran straight at the hedgehog would bunch up and be easy to escape.
Hedgerow gives each fox its own idea of where to go, and lets them all follow the same
simple rule to get there.

## Choosing a way

A fox decides only at tile centres. It looks at the ways it could go, never straight back
unless it's stuck, and takes the one that gets it closest to its **target**:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:chase}}
```

"Closest" is measured in a straight line, ignoring hedges. That's not the shortest path
through the maze, and that's the point: the foxes are clever enough to be dangerous and
dumb enough to be outwitted. (A real path search would make them much harder, and on a
small device it would cost time on every tick.)

The targets:

- The first fox goes **straight for the hedgehog**.
- The second goes for a spot **four tiles ahead** of it, to cut it off.
- The third closes in, then **loses interest** within six tiles and heads for its corner.
  It hangs around nearby and is hard to predict.
- Every 27 seconds, all three spend 6 seconds **wandering** to their corners, which gives
  the player a breather.

A fox leaving the den heads for the tile outside the gate, and a caught fox ("eyes")
heads home. Only they may pass the gate (`fox_can`).

## Scared foxes

When the hedgehog eats an acorn, every roaming fox turns around (an instant clue that
something changed) and becomes scared. A scared fox picks its way at random and moves at
half speed:

![A scared fox](img/scared.png)

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:eat}}
```

The scared time gets shorter level by level, from 6.5 seconds down to 2.5. Near the end
the foxes flash (`draw_fox` swaps pictures every few ticks) to warn the player.

## Random numbers

`no_std` Rust has no random number generator, and the game doesn't need a good one. A
three-line xorshift does:

```rust
fn random(&mut self) -> u32 {
    self.rng ^= self.rng << 13;
    self.rng ^= self.rng >> 17;
    self.rng ^= self.rng << 5;
    self.rng
}
```

It starts from the same number every time, so the foxes make the same moves when the
player makes the same moves. That's what lets the test script replay a game and get the
same pictures every time.
