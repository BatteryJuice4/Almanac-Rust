# Testing and the device

## A script that plays the game

The simulator can run without a window, following a script of taps, buttons and waits,
and compare the screen with saved pictures. Hedgerow's test,
`tests/hedgerow.txt`, plays a short game:

```text
{{#include ../../tests/hedgerow.txt:5:}}
```

`check NAME` compares the screen with `tests/ref/NAME.png`, pixel for pixel, and the test
fails on any difference. `wait` moves the simulator's clock on without really waiting, so
the minute of play at the end takes a moment.

That only works if the game does exactly the same thing on every run. Hedgerow makes sure
of that: everything happens on the 50 ms timer, the random numbers start from a fixed
seed, and the foxes break ties in a fixed order.

The SDK's `tests/run.sh` builds the game and runs the script. When you change how the game
looks, make new pictures with `tests/run.sh --update-refs`, **look at every one** before
you commit it, and say in the commit message which pictures changed. The screenshots in
this guide are cut from those pictures by `tools/docs.sh`, so they can never fall out of
date.

## Panics

In the simulator a panic shows an "App Error" alert and the message (with its file and
line) in the log, and the simulator keeps running. The test fails if the log has one. On
the device a panic shows the message and restarts the device, so test in the simulator
first.

`cargo pda` builds with Rust's release settings, where a number that runs past its
range wraps around silently instead of panicking. Where a number could run out of range,
the game says what it wants: `saturating_sub` stops at 0, `wrapping_add` wraps on
purpose.

## For the device

```sh
cargo pda build --device
```

makes `app.bin`: about 17 KB for Hedgerow. The device needs only `app.bin`,
`manifest.json` and `icon.pbm` in `PDA/apps/hedgerow.pda/` on the card. Studio's Install
to Card builds and copies exactly those. You can also copy them by hand while the device
is connected over USB as a drive.

What's different on the device:

- The app runs on a 150 MHz processor, not your PC. Hedgerow's tick takes a small part of
  its 50 ms, but a game doing much more work per tick should be timed on the device.
- Memory: the game's state is under 1 KB. Allocations (`String`, `Vec`, `format!`) come
  from the app's heap, which is generous, but games that allocate on every tick waste
  time. Hedgerow allocates only to format the score.
- The device is black and white. The simulator's default panel is the same.
