# Where next

Some ideas to try, roughly from easy to harder:

- **Sounds**: a short `pda::beep` on each acorn, a tune on a new level.
- **A fruit bonus**: something worth extra points appears near the den for a few seconds
  once half the berries are gone.
- **More mazes**: put several mazes in the source and pick one per level. The maze is
  just text, so drawing new ones is quick.
- **Mazes on the card**: load mazes from text files in the app's folder
  (`pda::fs::read_to_string`), so players can make their own.
- **High-score table**: keep the top five with initials entered on the on-screen
  keyboard.
- **A bigger screen**: add `"screen": "any"` to the manifest and lay the maze out from
  `pda::screen()`, centred, with bigger tiles where they fit. Without that key the app
  always gets exactly 240 × 240.

Beyond this game:

- *Making Apps for Almanac*, the OS's guide (in the OS repository under `sdk/docs`, and in
  Studio's Guide tab), covers the controls (buttons, lists, fields), forms and the rest
  of the API.
- `examples/tally.pda` in this repository is a small app made from controls rather than
  drawing.
- The `pda` crate's documentation, `cargo doc -p pda --open`, lists everything.
