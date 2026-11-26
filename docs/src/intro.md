# Making a Game in Rust for Almanac

This guide builds **Hedgerow**, a maze game for the Almanac handheld, from an empty
project to a game you can install on the device. A hedgehog eats the berries in a garden
maze while three foxes hunt it. An acorn scares the foxes for a while, and a scared fox
can be caught. The device's four direction buttons steer.

![Hedgerow's title screen](img/title.png) ![Playing](img/playing.png)

On the way it covers what most Almanac games need:

- a game loop driven by a **timer**, which runs only while the game is being played so
  the device can sleep the rest of the time
- reading the **buttons** and the stylus
- **1-bit pictures** written right in the source
- drawing **only what changed**, which keeps the game fast and the battery full
- **menus**, alerts, and a **saved best score**
- **tests**: a script plays the game in the simulator and checks every picture

The whole game is one file, about 900 lines:
`examples/hedgerow.pda/src/lib.rs` in this repository. Every code
listing in this guide is quoted from it, and every screenshot comes from its test, so
what you read is what the game does.

## What you need

- The Almanac Rust SDK (this repository) and its `cargo pda` tool. Its README says how
  to install them.
- The simulator, from the Almanac OS repository, or Almanac Studio, which has it built
  in.
- Some Rust. You don't need to know the Almanac API: this guide introduces each part as
  it comes up. The OS's guide, *Making Apps for Almanac*, has the full story of events,
  controls and files, and the `pda` crate's documentation (`cargo doc -p pda --open`)
  lists every function.

> Native apps run in the simulator and in Almanac Studio today. On the device they are
> untested until the hardware arrives.

## An original game

Hedgerow plays like the maze-chase games of the arcades, but its name, maze, characters
and pictures are its own. Do the same with your games: borrowing a *kind* of game is
fine, copying a particular game's name, art, levels or sounds is not.
