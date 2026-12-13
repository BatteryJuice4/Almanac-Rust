# CLAUDE.md — Almanac Rust SDK

Rust apps for the **Almanac** handheld (Phase 10 of the OS roadmap). Its own repository
(the OS's `docs/decisions.md`, 2026-11-24/26), like Almanac Desktop and Almanac Studio.
The OS repo is the submodule `os/`, pinned to a commit; its `os/CLAUDE.md` holds the
project-wide rules (licensing, trademarks, file formats, "ask before changing pda.h").

## Build and test

```sh
export PATH=$HOME/.cargo/bin:$PATH             # rustup lives in ~/.rustup, ~/.cargo
cargo build && cargo build -p pda --target thumbv8m.main-none-eabihf
PDA_SIM_BUILD=/path/to/Pico-PDA/build-sim tests/run.sh
```

## Rules

- **Never edit `os/` here.** Change the OS repo, commit, then move the submodule
  (`git -C os fetch && git -C os checkout <commit>`; local clones need
  `-c protocol.file.allow=always`).
- `pda-sys/src/bindings.rs` is generated: after pda.h changes, move `os/` and run
  `tools/bindgen.sh` (needs bindgen-cli and libclang). New pda.h functions also need a
  wrapper in the `pda` crate.
- `MACHINES` in `cargo-pda/src/main.rs` lists the processors (`--for`); the names, file names
  and header values are the OS's (`os/native_bin.c`, `sdk/include/pda_native.h`).
- `cargo-pda/src/pdabin.rs` mirrors the OS's `tools/mkpdabin.py` (app.bin format in
  `pda_native.h`): change both together; `tests/run.sh` compares their output.
- The `pda` crate is `#![no_std]` + `alloc`. On the device it provides the panic handler
  and the global allocator (pda_malloc); on the host (simulator) it links `std` for
  `catch_unwind` and the system allocator.
- What the system keeps pointers to (list items, field buffers, bitmaps, gadget/table
  closures) is owned by `ctl.rs`'s store until the control is removed, the form cleared
  or the app stopped. Keep that rule for new controls.
- Tally's screens must match the Lua Tally's pictures (`tests/tally.txt`, refs in
  `os/tests/ui/ref`); so must Recipes' (`tests/recipes.txt`, the OS's Lua
  `tests/ui/qrapp/recipes.pda`, scanned codes) and Where's (`tests/where.txt`, the OS's
  Lua `sdk/examples/where.pda`, the location, revision 6). `tests/modtest.txt` checks the
  module API (revision 7) through the files Mod Test writes (the simulator's `filehas`),
  and `tests/settest.txt` the settings pages (revision 19) through Set Test's, and
  `tests/sumtest.txt` the summaries (revision 20) through Sum Test's, and
  `tests/cryptest.txt` the cryptography (revision 21) through Crypt Test's.
  Styles (`tests/styles.txt`, revision 8: control styles and dialogs) must match the
  pictures of the OS's Lua `sdk/examples/styles.pda`, and Widgets (`tests/widgets.txt`,
  revision 9: charts, calendars, keypads, icons) those of `sdk/examples/widgets.pda`, and
  Toolkit (`tests/toolkit.txt`, revision 10) those of `sdk/examples/toolkit.pda`, and
  Long Page (`tests/longpage.txt`, revision 11) those of `sdk/examples/longpage.pda`.
  Help Pages, QR Code and Pictures (`tests/{help,qrcode,pictures}.txt`, revisions 22-24)
  must match the pictures of `sdk/examples/{help,qrcode,pictures}.pda` (Pictures' images
  are copied from `os/sdk/examples/pictures.pda/images` by `tests/run.sh`).
  Browse (`tests/browse.txt`, revision 25) must match those of `sdk/examples/browse.pda`.
  Timers (`tests/timers.txt`, revision 26) must match those of `sdk/examples/timers.pda`.
  Birds (`tests/{birds,birdswide}.txt`, revision 27; the wide one on ls032) must match
  those of `sdk/examples/birds.pda`. Order (`tests/order.txt`, revision 28, typed on the
  simulator's Bluetooth keyboard) must match those of `sdk/examples/order.pda`.
  Fetch (`tests/fetch.txt`, revision 29, the simulator's fake `.test` servers) must
  match those of `sdk/examples/fetch.pda` (its launcher Info is not compared), and its
  Save for Reader (`tests/savedoc.txt`, revision 30) the OS's `tests/ui/savedoc.txt`.
  Rec Test (`tests/rectest.txt`, revision 31) runs on the OS's `tests/ui/records/data`
  and is checked with `filehas` (no pictures); Doc Test (`tests/doctest.txt`, revision 32)
  likewise on `tests/ui/docread/data`.
  Fruit Stand (`tests/fruit.txt`, revision 33: languages) must match those of
  `sdk/examples/fruit.pda`, whose icon and `lang/` files `tests/run.sh` copies.
  Revision 34 (`ctl::set_words`, word suggestions off for a field) is used by Order's
  name field, as in the Lua example.
  Revision 35 is text-view markup only (nothing to wrap; `ctl::set_long_text` passes it
  on). Revision 36 (`fs::append`, `fs::write_at`, `fs::rename`) is checked by
  `tests/doctest.txt`. Revision 37 (`pda::feature`, `Event::Feature`): Part Test
  (`tests/parttest.txt`) must match the OS's pictures of `tests/ui/parts/parttest.pda`.
  Revision 38 (`pda::sound`, `Feature::Sound`, `Feature::Vibrate`): Sound Test
  (`tests/soundtest.txt`) must match the OS's `tests/ui/sounds/soundtest.pda`.
- The project drive is nearly full: build with `CARGO_INCREMENTAL=0`, and old builds
  under `target/debug/build/<app>/` (one folder per pda.h revision) may be deleted.
- The guide (`docs/`, mdBook) quotes `examples/hedgerow.pda/src/lib.rs` between its
  `ANCHOR` lines and cuts its screenshots from `tests/ref/` (`docs/images.txt`,
  `tools/docimages.py`): never draw them by hand. After changing the game, re-run
  `tests/run.sh` (and `--update-refs` if its look changed: look at every picture), then
  `tools/docs.sh`, and check the chapters still describe the code.
- Apps on the device are untested on hardware until a board arrives: say so.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
