# The app and its timer

## Three functions

An Almanac app is a type that implements `pda::App`. The device calls three of its
functions: `start` when the app opens, `event` for everything that happens while it's
open, and `stop` when the user leaves for another app. `pda::app!` registers the type:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:app}}
```

`start` sets the title, adds the menus and makes the game. `event` turns the device's
events into game actions:

- `Event::Redraw`: draw the whole screen. It comes after `start` and whenever the
  theme changes.
- `Event::Timer`: the next tick of the game.
- `Event::KeyDown(...)`: a button. Hedgerow uses the four directions.
- `Event::PenDown { x, y }`: the stylus touched the screen.
- `Event::Menu(id)`: the user chose a menu item.

`stop` saves the best score. The app can be stopped at any moment, mid-game included, so
anything worth keeping is saved there.

## The game's states

The game is always in one of a few states:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:state}}
```

`Starting`, `Dying` and `Cleared` count down a number of ticks: "Ready!" shows for 30
ticks, the hedgehog blinks for 24 when caught, and the cleared maze waits 40 before the
next level. `Title`, `Paused` and `Over` wait for a button.

![Ready](img/ready.png) ![Game over](img/over.png)

## The timer

A game needs to move things many times a second. On the Almanac the app asks for a
**timer**: `pda::set_timer(Some(ms))` sends one `Event::Timer` after `ms` milliseconds.
It fires once. To keep ticking, the game asks again on every tick:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:timer}}
```

Hedgerow ticks every 50 ms, 20 times a second. The interesting part is what happens in
`Title`, `Paused` and `Over`: the function returns **without** asking for another tick.
No timer is set, so no events come until the user presses something, and the device
goes to sleep.

That is the most important rule for Almanac games. The device is built to run for weeks
on a charge by sleeping between events. An app that keeps a timer running when nothing
moves keeps the device awake and drains the battery. Never tick on a screen that waits.

`start_ticking` keeps a flag so a second call doesn't set a second deadline (a new call
replaces the old one anyway, but the flag makes the intent clear).

## Never wait in a loop

There's no `sleep` in an Almanac app, and no loop that waits for a button. Every function
returns quickly and the next thing happens on the next event. A game written this way
works on the device, in the simulator and in Studio's debugger alike.
