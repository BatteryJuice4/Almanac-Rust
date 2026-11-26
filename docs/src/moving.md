# Moving with the buttons

## Creatures on a grid

The hedgehog and the foxes are all `Actor`s: a position in pixels and a direction.

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:actor}}
```

The position is the creature's **centre**. A creature is exactly on a tile when its
centre is the tile's centre (`centred`), and that's the only place it may turn. This one
rule keeps everyone lined up with the corridors. `step` moves one pixel and handles the
tunnel.

`Dir::ALL` lists the directions in a fixed order. The foxes use it to break ties, so the
game always makes the same choice in the same situation. That makes it predictable to
test.

## Reading the buttons

The device's buttons arrive as `Event::KeyDown(Key::...)`:

```rust
Event::KeyDown(Key::Up) => self.steer(Dir::Up),
Event::KeyDown(Key::Down) => self.steer(Dir::Down),
Event::KeyDown(Key::Left) => self.steer(Dir::Left),
Event::KeyDown(Key::Right) => self.steer(Dir::Right),
```

`steer` does what a button means at the moment: start a game on the title or game-over
screen, carry on after a pause, or, during play, remember the direction:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:steer}}
```

## Remembering the turn

A press rarely comes at the exact pixel where a corridor opens. If the game only turned
when the button was pressed at that pixel, it would feel broken. So the game **remembers**
the wanted direction (`want`) and takes the turn as soon as it can. That happens in the
hedgehog's half of each tick:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:play}}
```

The hedgehog moves 2 pixels a tick, one at a time, so it can't skip past a tile's
centre. On a centre it eats what's there, takes the wanted turn if the way is open, and
stops if it would walk into a hedge. Between centres it can only reverse, which it does
at once: turning back should never wait.

Then the foxes move, the screen is updated, and the game checks whether anyone met.

## Tapping to steer

Not every user wants buttons, so a tap steers too. The game compares the tap with the
hedgehog's position and takes whichever direction is further:

```rust
Event::PenDown { x, y } if y >= OY - 2 => {
    // Tap towards where to go.
    let (dx, dy) = (x - (OX + self.hog.x), y - (OY + self.hog.y));
    ...
```

The `if` leaves taps on the title bar alone, so the menu still opens there.
