# Scores, menus and saving

## Catching and being caught

After everyone moves, the game checks whether the hedgehog and a fox are within 8 pixels
of each other:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:catch}}
```

A scared fox is caught: it's worth 200 points, then 400 and 800 for the next ones caught
on the same acorn, and it runs home as a pair of eyes. A fox that isn't scared costs a
life. `pda::beep(hz, ms)` plays a short sound on the device's buzzer for each.

Berries are worth 10 and acorns 50. Each level makes the foxes leave the den sooner and
run faster, until from level 8 they're as fast as the hedgehog.

## Menus

The menus are added once, in `start`:

```rust
let _ = pda::menu::add("Game", MENU_NEW, "New Game", Some('N'));
let _ = pda::menu::add("Game", MENU_PAUSE, "Pause", Some('P'));
let _ = pda::menu::add("Game", MENU_ABOUT, "About Hedgerow", None);
```

The first argument is the menu's name, then the item's id, its text, and an optional
shortcut letter (written with the command stroke). The user opens the menus by tapping
the title or the Menu button, and the choice arrives as `Event::Menu(id)`.

![The Game menu](img/menu.png)

"About Hedgerow" pauses a running game, then shows an alert with
`pda::alert(AlertKind::Info, title, message, button)`. The alert waits for the user, and
puts back what was under it when it closes.

## Saving the best score

Each app has its own private folder on the device. `pda::fs::write(name, data)` replaces
a file in it, and `pda::fs::read_to_string(name)` reads one. Hedgerow keeps its best score
as plain text in `best.txt`:

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:loadbest}}
```

```rust
{{#include ../../examples/hedgerow.pda/src/lib.rs:best}}
```

It's read when the game starts (a missing or unreadable file means 0) and written when a
game ends with a new best, and in `stop` in case the user leaves mid-game. A write never
leaves a half-written file, even if the power goes, and the folder is deleted with the
app.

![Game over](img/over.png) ![The best score, next time](img/best.png)
