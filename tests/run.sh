#!/bin/sh
# tests/run.sh — the Rust SDK's tests:
#   1. unit tests (cargo test)
#   2. Tally (examples/tally.pda) built for the device: cargo-pda's app.bin is the same, byte
#      for byte, as the OS's tools/mkpdabin.py makes from the same link, and passes the
#      device loader's checks (the OS's test_native_bin); the same for RISC-V when its Rust
#      target is installed, and that code is run in the OS's test interpreter
#   3. Tally built for the simulator runs tests/tally.txt in both themes, checked against
#      the OS's pictures of the Lua Tally
#   4. Recipes (tests/recipes.pda), opened by a scanned code in the simulator's camera,
#      reads it with pda::qr_body / qr_field: the OS's pictures of its Lua twin
#   5. Where (tests/where.pda) reads pda::location from the simulated GPS module: the OS's
#      pictures of the Lua example sdk/examples/where.pda
#   6. Mod Test (tests/modtest.pda) uses pda::module (revision 7) with the simulated Maker
#      module: what it wrote is checked with the simulator's filehas
#   7. Styles (tests/styles.pda): control styles and dialogs (revision 8), the OS's
#      pictures of the Lua example sdk/examples/styles.pda
#   8. Widgets (tests/widgets.pda): charts, a month calendar, keypads, icons and the
#      revision 9 styles, the OS's pictures of the Lua example sdk/examples/widgets.pda
#   9. Toolkit (tests/toolkit.pda): the ink pad, save_png and the revision 10 styles, the
#      OS's pictures of the Lua example sdk/examples/toolkit.pda
#  10. Long Page (tests/longpage.pda): the scroll pane, the OS's pictures of the Lua
#      example sdk/examples/longpage.pda
#  10b. Extras (tests/extras.pda): the revision 13 styles and prompt_number, the OS's
#      pictures of the Lua example sdk/examples/extras.pda
#  10d. Rows (tests/rows.pda): row menus (revision 15) and dragging rows (revision 16),
#      the OS's pictures of the Lua example sdk/examples/rows.pda
#  10c. Clip Test (tests/cliptest.pda): the clipboard (revision 14), text copied in Memo
#      Pad read by the app and its own set, checked with filehas
#  10e. Sum Test (tests/sumtest.pda): the summaries (revision 20) of the OS's own test
#      data, written to a file and checked line by line, private records hidden too.
#  10f. Crypt Test (tests/cryptest.pda): the cryptography (revision 21), a box sealed on a
#      PC opened, its own sealed and opened, changes refused, checked with filehas
#  10m. Rec Test (tests/rectest.pda): the built-in apps' records (revisions 31 and 63) on the
#      OS's test data, replaced, added and deleted, a private one locked; filehas
#  10n. Doc Test (tests/doctest.pda): the card's maps, books and tracks and the app's own
#      files read in parts (revision 32), the tracks asked for once; filehas
#  10o. Fruit Stand (tests/fruit.pda): languages (revision 33), its text, name and plurals
#      in the user's first language it has; the OS's pictures of the Lua example
#      sdk/examples/fruit.pda (its icon and lang/ files are copied from there)
#  10p. Part Test (tests/parttest.pda): what the device can do (revision 37), built in, from
#      a module and missing; the OS's pictures of tests/ui/parts/parttest.pda
#  10q. Sound Test (tests/soundtest.pda): the system's sounds (revision 38), the OS's picture
#      of tests/ui/sounds/soundtest.pda
#  10r. Noise (tests/noise.pda): the microphone, choosing by typing, staying awake (revision
#      39), the pictures of the OS's Lua sdk/examples/noise.pda
#  10s. When (tests/when.pda): times and dates in the user's style (revision 40), the
#      pictures of the OS's Lua sdk/examples/when.pda
#  10v. Nudge (tests/nudge.pda): reminders and background runs (revision 44), the
#      pictures of the OS's Lua sdk/examples/nudge.pda
#  10w. Postcard (tests/postcard.pda): opening things in other apps (revision 45), the
#      pictures of the OS's Lua sdk/examples/postcard.pda
#  10x. Mem Test (tests/memtest.pda): the app's memory (revision 46), through its file
#  10y. Darkroom (tests/darkroom.pda): pictures for the app's own drawing (revision 47), the
#      pictures of the OS's Lua sdk/examples/darkroom.pda
#  10z. Crash Test (tests/crashtest.pda): logs and crash reports (revision 48), through files
#  11a. Chimes (tests/chimes.pda): playing sounds (revision 49), the pictures of the OS's Lua
#      sdk/examples/chimes.pda
#  11b. Pulse (tests/pulse.pda): Bluetooth LE devices (revision 50), the pictures of the OS's
#      Lua sdk/examples/pulse.pda, against the simulator's heart-rate band
#  11c. Fern (tests/fern.pda): glance cards (revision 51), the pictures of the OS's Lua
#      sdk/examples/fern.pda
#  11e. Hopper (tests/hopper.pda): games (revision 66), the pictures of the OS's Lua test game
#      tests/ui/game/hopper.pda
#  11f. Key Test (tests/keytest.pda): borrowed buttons (revision 73), through its file
#  11d. Jukebox (tests/jukebox.pda): the music player (revision 53), the pictures of the OS's
#      Lua sdk/examples/jukebox.pda
#  10u. Water (tests/water.pda): icons in the launcher's title row (revision 42), the
#      pictures of the OS's Lua sdk/examples/water.pda
#  10t. Logbook (tests/logbook.pda): the Find button in an app's files (revision 41), the
#      pictures of the OS's Lua sdk/examples/logbook.pda
#  10g. Help Pages, QR Code and Pictures (tests/{help,qrcode,pictures}.pda): text views and
#      the find bar (revision 22), QR codes and the symbol picker (23), picture views (24),
#      the OS's pictures of the Lua examples sdk/examples/{help,qrcode,pictures}.pda
#  10h. Browse (tests/browse.pda): sortable columns, several rows chosen, trees, path bars
#      and hints (revision 25), the OS's pictures of sdk/examples/browse.pda
#  10i. Timers (tests/timers.pda): durations, countdowns and week strips (revision 26),
#      the OS's pictures of sdk/examples/timers.pda
#  10j. Birds (tests/birds.pda): two sides (revision 27), one at a time on jdi027 and
#      side by side on ls032, the OS's pictures of sdk/examples/birds.pda
#  10k. Order (tests/order.pda): keyboard focus (revision 28) from a Bluetooth keyboard,
#      the OS's pictures of sdk/examples/order.pda
#  10l. Fetch (tests/fetch.pda): the network (revision 29) against the simulator's fake
#      servers, the OS's pictures of sdk/examples/fetch.pda; and its Save for Reader
#      (revision 30, tests/savedoc.txt)
#  10d. Set Test (tests/settest.pda): settings pages (revision 19), values chosen in
#      Settings > App Settings read by the app, and its own set, checked with filehas
#  11. Hedgerow (the maze game in the guide, docs/) plays tests/hedgerow.txt, checked
#      against tests/ref/, without a panic; the guide's images and quoted code are there
# tests/run.sh --update-refs writes Hedgerow's pictures instead: look at each before
# committing them (the guide's screenshots are cut from them).
# The simulator comes from PDA_SIM_BUILD (an OS repo's build-sim folder), or is built from
# os/ into target/os-sim (needs SDL2 and libpng; the OS's driver submodules are fetched).
set -e
update=""; [ "$1" = "--update-refs" ] && update="--update-refs"
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
out="$here/target/tests"
rm -rf "$out"
mkdir -p "$out/pkg/tally-rs.pda"

cargo test -q --workspace --exclude tally

sim="${PDA_SIM_BUILD:-}"
if [ -z "$sim" ]; then
    git -C os -c protocol.file.allow=always submodule update --init -q third_party/littlefs \
        third_party/rv3032-driver third_party/sharp-memory-lcd-driver \
        third_party/st25r3916b-driver third_party/tca8418-driver third_party/tsc2007-driver \
        third_party/mipi-dbi-lcd-driver third_party/ft6x36-driver
    sim="$here/target/os-sim"
    gen=""; command -v ninja >/dev/null 2>&1 && gen="-G Ninja"
    cmake -S os/sim -B "$sim" $gen >/dev/null
    cmake --build "$sim" --target pda-sim test_native_bin test_native_rv
fi

cargo build -q -p cargo-pda
pda="$here/target/debug/cargo-pda"
"$pda" build --manifest-path examples/tally.pda/Cargo.toml --out "$out/pkg/tally-rs.pda"
python3 os/tools/mkpdabin.py "$here/target/thumbv8m.main-none-eabihf/release/app.elf" "$out/py.bin" >/dev/null
cmp "$out/py.bin" "$out/pkg/tally-rs.pda/app.bin"
echo "tests: cargo-pda and mkpdabin.py agree"
"$sim/test_native_bin" "$out/pkg/tally-rs.pda/app.bin"
if rustup target list --installed 2>/dev/null | grep -q riscv32imac-unknown-none-elf; then
    mkdir -p "$out/riscv"
    "$pda" build --for riscv32 --manifest-path examples/tally.pda/Cargo.toml --out "$out/riscv"
    python3 os/tools/mkpdabin.py "$here/target/riscv32imac-unknown-none-elf/release/app.elf" "$out/riscv/py.bin" >/dev/null
    cmp "$out/riscv/py.bin" "$out/riscv/app.riscv32.bin"
    "$sim/test_native_bin" "$out/riscv/app.riscv32.bin"
    "$sim/test_native_rv" "$out/riscv/app.riscv32.bin" # its code starts and stops
else
    echo "tests: RISC-V skipped (rustup target add riscv32imac-unknown-none-elf)"
fi

cp examples/tally.pda/manifest.json examples/tally.pda/icon.pbm "$out/pkg/tally-rs.pda/"
sed "s#@PKG@#$out/pkg/tally-rs.pda#" tests/tally.txt > "$out/tally.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/tally.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-$theme" --clean-data > "$out/sim-$theme.log" 2>&1 \
        || { cat "$out/sim-$theme.log"; echo "tests: tally ($theme) FAILED"; exit 1; }
    echo "tests: tally ($theme) ok"
done
# Recipes: scanned codes (revision 5), the same pictures as the OS's Lua test app.
mkdir -p "$out/pkg/recipes.pda"
"$pda" build --sim --manifest-path tests/recipes.pda/Cargo.toml --out "$out/pkg/recipes.pda" >/dev/null
cp tests/recipes.pda/manifest.json "$out/pkg/recipes.pda/"
sed "s#@PKG@#$out/pkg/recipes.pda#" tests/recipes.txt > "$out/recipes.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/recipes.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-recipes-$theme" --clean-data > "$out/sim-recipes-$theme.log" 2>&1 \
        || { cat "$out/sim-recipes-$theme.log"; echo "tests: recipes ($theme) FAILED"; exit 1; }
    echo "tests: recipes ($theme) ok"
done
# Where: the location (revision 6), the same pictures as the OS's Lua example.
mkdir -p "$out/pkg/where.pda"
"$pda" build --sim --manifest-path tests/where.pda/Cargo.toml --out "$out/pkg/where.pda" >/dev/null
cp tests/where.pda/manifest.json "$out/pkg/where.pda/"
sed "s#@PKG@#$out/pkg/where.pda#" tests/where.txt > "$out/where.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/where.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-where-$theme" --clean-data > "$out/sim-where-$theme.log" 2>&1 \
        || { cat "$out/sim-where-$theme.log"; echo "tests: where ($theme) FAILED"; exit 1; }
    echo "tests: where ($theme) ok"
done
# Part Test: the device's features (revision 37), the same pictures as its Lua twin.
mkdir -p "$out/pkg/parttest.pda"
"$pda" build --sim --manifest-path tests/parttest.pda/Cargo.toml --out "$out/pkg/parttest.pda" >/dev/null
cp tests/parttest.pda/manifest.json "$out/pkg/parttest.pda/"
sed "s#@PKG@#$out/pkg/parttest.pda#" tests/parttest.txt > "$out/parttest.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/parttest.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-parttest-$theme" --clean-data > "$out/sim-parttest-$theme.log" 2>&1 \
        || { cat "$out/sim-parttest-$theme.log"; echo "tests: parttest ($theme) FAILED"; exit 1; }
    echo "tests: parttest ($theme) ok"
done
mkdir -p "$out/pkg/soundtest.pda"
"$pda" build --sim --manifest-path tests/soundtest.pda/Cargo.toml --out "$out/pkg/soundtest.pda" >/dev/null
cp tests/soundtest.pda/manifest.json "$out/pkg/soundtest.pda/"
sed "s#@PKG@#$out/pkg/soundtest.pda#" tests/soundtest.txt > "$out/soundtest.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/soundtest.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-soundtest-$theme" --clean-data > "$out/sim-soundtest-$theme.log" 2>&1 \
        || { cat "$out/sim-soundtest-$theme.log"; echo "tests: soundtest ($theme) FAILED"; exit 1; }
    echo "tests: soundtest ($theme) ok"
done
# Noise: the microphone, a long list, staying awake (revision 39).
mkdir -p "$out/pkg/noise.pda"
"$pda" build --sim --manifest-path tests/noise.pda/Cargo.toml --out "$out/pkg/noise.pda" >/dev/null
cp tests/noise.pda/manifest.json os/sdk/examples/noise.pda/icon.pbm "$out/pkg/noise.pda/"
sed "s#@PKG@#$out/pkg/noise.pda#" tests/noise.txt > "$out/noise.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/noise.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-noise-$theme" --clean-data > "$out/sim-noise-$theme.log" 2>&1 \
        || { cat "$out/sim-noise-$theme.log"; echo "tests: noise ($theme) FAILED"; exit 1; }
    echo "tests: noise ($theme) ok"
done
# When: times and dates in the user's style (revision 40).
mkdir -p "$out/pkg/when.pda"
"$pda" build --sim --manifest-path tests/when.pda/Cargo.toml --out "$out/pkg/when.pda" >/dev/null
cp tests/when.pda/manifest.json os/sdk/examples/when.pda/icon.pbm "$out/pkg/when.pda/"
sed "s#@PKG@#$out/pkg/when.pda#" tests/when.txt > "$out/when.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/when.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-when-$theme" --clean-data > "$out/sim-when-$theme.log" 2>&1 \
        || { cat "$out/sim-when-$theme.log"; echo "tests: when ($theme) FAILED"; exit 1; }
    echo "tests: when ($theme) ok"
done
# Logbook: the Find button in an app's own files (revision 41).
mkdir -p "$out/pkg/logbook.pda"
"$pda" build --sim --manifest-path tests/logbook.pda/Cargo.toml --out "$out/pkg/logbook.pda" >/dev/null
cp tests/logbook.pda/manifest.json os/sdk/examples/logbook.pda/icon.pbm "$out/pkg/logbook.pda/"
sed -e "s#@PKG@#$out/pkg/logbook.pda#" -e "s#@OS@#$PWD/os#" tests/logbook.txt > "$out/logbook.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/logbook.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-logbook-$theme" --clean-data > "$out/sim-logbook-$theme.log" 2>&1 \
        || { cat "$out/sim-logbook-$theme.log"; echo "tests: logbook ($theme) FAILED"; exit 1; }
    echo "tests: logbook ($theme) ok"
done
# Water: icons in the launcher's title row (revision 42).
mkdir -p "$out/pkg/water.pda"
"$pda" build --sim --manifest-path tests/water.pda/Cargo.toml --out "$out/pkg/water.pda" >/dev/null
cp tests/water.pda/manifest.json os/sdk/examples/water.pda/icon.pbm "$out/pkg/water.pda/"
sed -e "s#@PKG@#$out/pkg/water.pda#" tests/water.txt > "$out/water.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/water.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-water-$theme" --clean-data > "$out/sim-water-$theme.log" 2>&1 \
        || { cat "$out/sim-water-$theme.log"; echo "tests: water ($theme) FAILED"; exit 1; }
    echo "tests: water ($theme) ok"
done
# Nudge: reminders and background runs (revision 44).
mkdir -p "$out/pkg/nudge.pda"
"$pda" build --sim --manifest-path tests/nudge.pda/Cargo.toml --out "$out/pkg/nudge.pda" >/dev/null
cp tests/nudge.pda/manifest.json os/sdk/examples/nudge.pda/icon.pbm "$out/pkg/nudge.pda/"
sed -e "s#@PKG@#$out/pkg/nudge.pda#" tests/nudge.txt > "$out/nudge.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/nudge.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-nudge-$theme" --clean-data > "$out/sim-nudge-$theme.log" 2>&1 \
        || { cat "$out/sim-nudge-$theme.log"; echo "tests: nudge ($theme) FAILED"; exit 1; }
    echo "tests: nudge ($theme) ok"
done
# Postcard: opening things in other apps (revision 45).
mkdir -p "$out/pkg/postcard.pda"
"$pda" build --sim --manifest-path tests/postcard.pda/Cargo.toml --out "$out/pkg/postcard.pda" >/dev/null
cp tests/postcard.pda/manifest.json os/sdk/examples/postcard.pda/icon.pbm "$out/pkg/postcard.pda/"
sed -e "s#@PKG@#$out/pkg/postcard.pda#" tests/postcard.txt > "$out/postcard.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/postcard.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-postcard-$theme" --clean-data > "$out/sim-postcard-$theme.log" 2>&1 \
        || { cat "$out/sim-postcard-$theme.log"; echo "tests: postcard ($theme) FAILED"; exit 1; }
    echo "tests: postcard ($theme) ok"
done
# Darkroom: pictures for the app's own drawing (revision 47); its picture from the OS's example.
mkdir -p "$out/pkg/darkroom.pda"
"$pda" build --sim --manifest-path tests/darkroom.pda/Cargo.toml --out "$out/pkg/darkroom.pda" >/dev/null
cp tests/darkroom.pda/manifest.json os/sdk/examples/darkroom.pda/icon.pbm "$out/pkg/darkroom.pda/"
cp -r os/sdk/examples/darkroom.pda/images "$out/pkg/darkroom.pda/"
sed -e "s#@PKG@#$out/pkg/darkroom.pda#" tests/darkroom.txt > "$out/darkroom.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/darkroom.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-darkroom-$theme" --clean-data > "$out/sim-darkroom-$theme.log" 2>&1 \
        || { cat "$out/sim-darkroom-$theme.log"; echo "tests: darkroom ($theme) FAILED"; exit 1; }
    echo "tests: darkroom ($theme) ok"
done
# Chimes: playing sounds (revision 49); its sounds from the OS's example.
mkdir -p "$out/pkg/chimes.pda"
"$pda" build --sim --manifest-path tests/chimes.pda/Cargo.toml --out "$out/pkg/chimes.pda" >/dev/null
cp tests/chimes.pda/manifest.json os/sdk/examples/chimes.pda/icon.pbm "$out/pkg/chimes.pda/"
cp -r os/sdk/examples/chimes.pda/sounds "$out/pkg/chimes.pda/"
sed -e "s#@PKG@#$out/pkg/chimes.pda#" tests/chimes.txt > "$out/chimes.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/chimes.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-chimes-$theme" --clean-data > "$out/sim-chimes-$theme.log" 2>&1 \
        || { cat "$out/sim-chimes-$theme.log"; echo "tests: chimes ($theme) FAILED"; exit 1; }
    echo "tests: chimes ($theme) ok"
done
# Pulse: Bluetooth LE devices (revision 50).
mkdir -p "$out/pkg/pulse.pda"
"$pda" build --sim --manifest-path tests/pulse.pda/Cargo.toml --out "$out/pkg/pulse.pda" >/dev/null
cp tests/pulse.pda/manifest.json os/sdk/examples/pulse.pda/icon.pbm "$out/pkg/pulse.pda/"
sed -e "s#@PKG@#$out/pkg/pulse.pda#" tests/pulse.txt > "$out/pulse.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/pulse.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-pulse-$theme" --clean-data > "$out/sim-pulse-$theme.log" 2>&1 \
        || { cat "$out/sim-pulse-$theme.log"; echo "tests: pulse ($theme) FAILED"; exit 1; }
    echo "tests: pulse ($theme) ok"
done
# Fern: glance cards (revision 51), beside two of the OS's Lua examples.
mkdir -p "$out/pkg/fern.pda"
"$pda" build --sim --manifest-path tests/fern.pda/Cargo.toml --out "$out/pkg/fern.pda" >/dev/null
cp tests/fern.pda/manifest.json os/sdk/examples/fern.pda/icon.pbm "$out/pkg/fern.pda/"
sed -e "s#@PKG@#$out/pkg/fern.pda#" -e "s#@OS@#$here/os#" tests/fern.txt > "$out/fern.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/fern.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-fern-$theme" --clean-data > "$out/sim-fern-$theme.log" 2>&1 \
        || { cat "$out/sim-fern-$theme.log"; echo "tests: fern ($theme) FAILED"; exit 1; }
    echo "tests: fern ($theme) ok"
done
# Jukebox: the music player (revision 53), the OS's Lua Jukebox's pictures.
mkdir -p "$out/pkg/jukebox.pda"
"$pda" build --sim --manifest-path tests/jukebox.pda/Cargo.toml --out "$out/pkg/jukebox.pda" >/dev/null
cp tests/jukebox.pda/manifest.json os/sdk/examples/jukebox.pda/icon.pbm "$out/pkg/jukebox.pda/"
sed -e "s#@PKG@#$out/pkg/jukebox.pda#" -e "s#@OS@#$here/os#" tests/jukebox.txt > "$out/jukebox.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/jukebox.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-jukebox-$theme" --clean-data > "$out/sim-jukebox-$theme.log" 2>&1 \
        || { cat "$out/sim-jukebox-$theme.log"; echo "tests: jukebox ($theme) FAILED"; exit 1; }
    echo "tests: jukebox ($theme) ok"
done
# Crash Test: logs and crash reports (revision 48), checked through the files.
mkdir -p "$out/pkg/crashtest.pda"
"$pda" build --sim --manifest-path tests/crashtest.pda/Cargo.toml --out "$out/pkg/crashtest.pda" >/dev/null
cp tests/crashtest.pda/manifest.json os/sdk/examples/nudge.pda/icon.pbm "$out/pkg/crashtest.pda/"
sed -e "s#@PKG@#$out/pkg/crashtest.pda#" tests/crashtest.txt > "$out/crashtest.txt"
"$sim/pda-sim" --headless --script "$out/crashtest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-crashtest" --clean-data > "$out/sim-crashtest.log" 2>&1 \
    || { cat "$out/sim-crashtest.log"; echo "tests: crashtest FAILED"; exit 1; }
echo "tests: crashtest ok"
# Mem Test: the app's memory (revision 46), checked through the file it writes.
mkdir -p "$out/pkg/memtest.pda"
"$pda" build --sim --manifest-path tests/memtest.pda/Cargo.toml --out "$out/pkg/memtest.pda" >/dev/null
cp tests/memtest.pda/manifest.json os/sdk/examples/nudge.pda/icon.pbm "$out/pkg/memtest.pda/"
sed -e "s#@PKG@#$out/pkg/memtest.pda#" tests/memtest.txt > "$out/memtest.txt"
"$sim/pda-sim" --headless --script "$out/memtest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-memtest" --clean-data > "$out/sim-memtest.log" 2>&1 \
    || { cat "$out/sim-memtest.log"; echo "tests: memtest FAILED"; exit 1; }
echo "tests: memtest ok"
# Mod Test: expansion modules (revision 7), checked through the files it writes.
mkdir -p "$out/pkg/modtest.pda"
"$pda" build --sim --manifest-path tests/modtest.pda/Cargo.toml --out "$out/pkg/modtest.pda" >/dev/null
cp tests/modtest.pda/manifest.json "$out/pkg/modtest.pda/"
sed "s#@PKG@#$out/pkg/modtest.pda#" tests/modtest.txt > "$out/modtest.txt"
"$sim/pda-sim" --headless --script "$out/modtest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-modtest" --clean-data > "$out/sim-modtest.log" 2>&1 \
    || { cat "$out/sim-modtest.log"; echo "tests: modtest FAILED"; exit 1; }
echo "tests: modtest ok"
# Styles: control styles and dialogs (revision 8), the same pictures as the OS's Lua example.
mkdir -p "$out/pkg/styles.pda"
"$pda" build --sim --manifest-path tests/styles.pda/Cargo.toml --out "$out/pkg/styles.pda" >/dev/null
cp tests/styles.pda/manifest.json "$out/pkg/styles.pda/"
sed "s#@PKG@#$out/pkg/styles.pda#" tests/styles.txt > "$out/styles.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/styles.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-styles-$theme" --clean-data > "$out/sim-styles-$theme.log" 2>&1 \
        || { cat "$out/sim-styles-$theme.log"; echo "tests: styles ($theme) FAILED"; exit 1; }
    echo "tests: styles ($theme) ok"
done
# Widgets: charts, calendars, keypads and icons (revision 9), the same pictures as the OS's Lua example.
mkdir -p "$out/pkg/widgets.pda"
"$pda" build --sim --manifest-path tests/widgets.pda/Cargo.toml --out "$out/pkg/widgets.pda" >/dev/null
cp tests/widgets.pda/manifest.json "$out/pkg/widgets.pda/"
sed "s#@PKG@#$out/pkg/widgets.pda#" tests/widgets.txt > "$out/widgets.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/widgets.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-widgets-$theme" --clean-data > "$out/sim-widgets-$theme.log" 2>&1 \
        || { cat "$out/sim-widgets-$theme.log"; echo "tests: widgets ($theme) FAILED"; exit 1; }
    echo "tests: widgets ($theme) ok"
done
# Toolkit: ink pads, toolbars, swatches and more styles (revision 10), the same pictures as the OS's Lua example.
mkdir -p "$out/pkg/toolkit.pda"
"$pda" build --sim --manifest-path tests/toolkit.pda/Cargo.toml --out "$out/pkg/toolkit.pda" >/dev/null
cp tests/toolkit.pda/manifest.json "$out/pkg/toolkit.pda/"
sed "s#@PKG@#$out/pkg/toolkit.pda#" tests/toolkit.txt > "$out/toolkit.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/toolkit.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-toolkit-$theme" --clean-data > "$out/sim-toolkit-$theme.log" 2>&1 \
        || { cat "$out/sim-toolkit-$theme.log"; echo "tests: toolkit ($theme) FAILED"; exit 1; }
    echo "tests: toolkit ($theme) ok"
done
# Long Page: the scroll pane (revision 11), the same pictures as the OS's Lua example.
mkdir -p "$out/pkg/longpage.pda"
"$pda" build --sim --manifest-path tests/longpage.pda/Cargo.toml --out "$out/pkg/longpage.pda" >/dev/null
cp tests/longpage.pda/manifest.json "$out/pkg/longpage.pda/"
sed "s#@PKG@#$out/pkg/longpage.pda#" tests/longpage.txt > "$out/longpage.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/longpage.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-longpage-$theme" --clean-data > "$out/sim-longpage-$theme.log" 2>&1 \
        || { cat "$out/sim-longpage-$theme.log"; echo "tests: longpage ($theme) FAILED"; exit 1; }
    echo "tests: longpage ($theme) ok"
done
# Extras: the styles and number dialog of revision 13, the same pictures as the OS's Lua example.
mkdir -p "$out/pkg/extras.pda"
"$pda" build --sim --manifest-path tests/extras.pda/Cargo.toml --out "$out/pkg/extras.pda" >/dev/null
cp tests/extras.pda/manifest.json "$out/pkg/extras.pda/"
sed "s#@PKG@#$out/pkg/extras.pda#" tests/extras.txt > "$out/extras.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/extras.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-extras-$theme" --clean-data > "$out/sim-extras-$theme.log" 2>&1 \
        || { cat "$out/sim-extras-$theme.log"; echo "tests: extras ($theme) FAILED"; exit 1; }
    echo "tests: extras ($theme) ok"
done

# Rows: row menus of revision 15, the same pictures as the OS's Lua example.
mkdir -p "$out/pkg/rows.pda"
"$pda" build --sim --manifest-path tests/rows.pda/Cargo.toml --out "$out/pkg/rows.pda" >/dev/null
cp tests/rows.pda/manifest.json "$out/pkg/rows.pda/"
sed "s#@PKG@#$out/pkg/rows.pda#" tests/rows.txt > "$out/rows.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/rows.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-rows-$theme" --clean-data > "$out/sim-rows-$theme.log" 2>&1 \
        || { cat "$out/sim-rows-$theme.log"; echo "tests: rows ($theme) FAILED"; exit 1; }
    echo "tests: rows ($theme) ok"
done
sed "s#@PKG@#$out/pkg/rows.pda#" tests/reorder.txt > "$out/reorder.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/reorder.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-reorder-$theme" --clean-data > "$out/sim-reorder-$theme.log" 2>&1 \
        || { cat "$out/sim-reorder-$theme.log"; echo "tests: reorder ($theme) FAILED"; exit 1; }
    echo "tests: reorder ($theme) ok"
done

mkdir -p "$out/pkg/cliptest.pda"
"$pda" build --sim --manifest-path tests/cliptest.pda/Cargo.toml --out "$out/pkg/cliptest.pda" >/dev/null
cp tests/cliptest.pda/manifest.json "$out/pkg/cliptest.pda/"
sed "s#@PKG@#$out/pkg/cliptest.pda#" tests/cliptest.txt > "$out/cliptest.txt"
"$sim/pda-sim" --headless --script "$out/cliptest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-cliptest" --clean-data > "$out/sim-cliptest.log" 2>&1 \
    || { cat "$out/sim-cliptest.log"; echo "tests: cliptest FAILED"; exit 1; }
echo "tests: cliptest ok"

mkdir -p "$out/pkg/settest.pda"
"$pda" build --sim --manifest-path tests/settest.pda/Cargo.toml --out "$out/pkg/settest.pda" >/dev/null
cp tests/settest.pda/manifest.json "$out/pkg/settest.pda/"
sed "s#@PKG@#$out/pkg/settest.pda#" tests/settest.txt > "$out/settest.txt"
"$sim/pda-sim" --headless --script "$out/settest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-settest" --clean-data > "$out/sim-settest.log" 2>&1 \
    || { cat "$out/sim-settest.log"; echo "tests: settest FAILED"; exit 1; }
echo "tests: settest ok"

mkdir -p "$out/pkg/sumtest.pda"
"$pda" build --sim --manifest-path tests/sumtest.pda/Cargo.toml --out "$out/pkg/sumtest.pda" >/dev/null
cp tests/sumtest.pda/manifest.json "$out/pkg/sumtest.pda/"
sed "s#@PKG@#$out/pkg/sumtest.pda#; s#@OS@#$here/os#" tests/sumtest.txt > "$out/sumtest.txt"
"$sim/pda-sim" --headless --script "$out/sumtest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-sumtest" --clean-data > "$out/sim-sumtest.log" 2>&1 \
    || { cat "$out/sim-sumtest.log"; echo "tests: sumtest FAILED"; exit 1; }
echo "tests: sumtest ok"

mkdir -p "$out/pkg/cryptest.pda"
"$pda" build --sim --manifest-path tests/cryptest.pda/Cargo.toml --out "$out/pkg/cryptest.pda" >/dev/null
cp tests/cryptest.pda/manifest.json "$out/pkg/cryptest.pda/"
sed "s#@PKG@#$out/pkg/cryptest.pda#" tests/cryptest.txt > "$out/cryptest.txt"
"$sim/pda-sim" --headless --script "$out/cryptest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-cryptest" --clean-data > "$out/sim-cryptest.log" 2>&1 \
    || { cat "$out/sim-cryptest.log"; echo "tests: cryptest FAILED"; exit 1; }
echo "tests: cryptest ok"

mkdir -p "$out/pkg/rectest.pda"
"$pda" build --sim --manifest-path tests/rectest.pda/Cargo.toml --out "$out/pkg/rectest.pda" >/dev/null
cp tests/rectest.pda/manifest.json "$out/pkg/rectest.pda/"
sed "s#@PKG@#$out/pkg/rectest.pda#; s#@OS@#$here/os#" tests/rectest.txt > "$out/rectest.txt"
"$sim/pda-sim" --headless --script "$out/rectest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-rectest" --clean-data > "$out/sim-rectest.log" 2>&1 \
    || { cat "$out/sim-rectest.log"; echo "tests: rectest FAILED"; exit 1; }
echo "tests: rectest ok"
mkdir -p "$out/pkg/doctest.pda"
"$pda" build --sim --manifest-path tests/doctest.pda/Cargo.toml --out "$out/pkg/doctest.pda" >/dev/null
cp tests/doctest.pda/manifest.json "$out/pkg/doctest.pda/"
sed "s#@PKG@#$out/pkg/doctest.pda#; s#@OS@#$here/os#" tests/doctest.txt > "$out/doctest.txt"
"$sim/pda-sim" --headless --script "$out/doctest.txt" --panel jdi027 --out-dir "$out" \
    --data-dir "$out/sim-data-doctest" --clean-data > "$out/sim-doctest.log" 2>&1 \
    || { cat "$out/sim-doctest.log"; echo "tests: doctest FAILED"; exit 1; }
echo "tests: doctest ok"
# Help Pages, QR Code, Pictures, Browse, Timers, Birds, Order and Fetch: revisions 22-29,
# Crumbs: revision 54, Scores: revision 55, Day Plan: revision 56, Send Note: revision 57, Party Plan: revision 58, Campsite: revision 59, Book Club: revision 60 and Notebook: revision 61, Rooms: revision 67, the same pictures as the OS's Lua examples
# (sdk/examples/{help,qrcode,pictures,browse,timers,birds,order,fetch,crumbs,scores,dayplan,sendnote,partyplan,campsite,bookclub,notebook,getaway,rooms}.pda). Pictures carries their images.
for app in help qrcode pictures browse timers birds order fetch crumbs scores dayplan sendnote partyplan campsite bookclub notebook getaway rooms; do
    mkdir -p "$out/pkg/$app.pda"
    "$pda" build --sim --manifest-path tests/$app.pda/Cargo.toml --out "$out/pkg/$app.pda" >/dev/null
    cp tests/$app.pda/manifest.json "$out/pkg/$app.pda/"
    [ $app = pictures ] && cp -r os/sdk/examples/pictures.pda/images "$out/pkg/$app.pda/"
    sed "s#@PKG@#$out/pkg/$app.pda#" tests/$app.txt > "$out/$app.txt"
    for theme in mono color; do
        flag=""; [ $theme = color ] && flag="--color"
        "$sim/pda-sim" --headless --script "$out/$app.txt" $flag --panel jdi027 --out-dir "$out" \
            --data-dir "$out/sim-data-$app-$theme" --clean-data > "$out/sim-$app-$theme.log" 2>&1 \
            || { cat "$out/sim-$app-$theme.log"; echo "tests: $app ($theme) FAILED"; exit 1; }
        echo "tests: $app ($theme) ok"
    done
done
# Fruit Stand: languages (revision 33), the same pictures as the OS's Lua example, with
# its icon and string files.
mkdir -p "$out/pkg/fruit.pda"
"$pda" build --sim --manifest-path tests/fruit.pda/Cargo.toml --out "$out/pkg/fruit.pda" >/dev/null
cp tests/fruit.pda/manifest.json os/sdk/examples/fruit.pda/icon.pbm "$out/pkg/fruit.pda/"
cp -r os/sdk/examples/fruit.pda/lang "$out/pkg/fruit.pda/"
sed "s#@PKG@#$out/pkg/fruit.pda#" tests/fruit.txt > "$out/fruit.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/fruit.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-fruit-$theme" --clean-data > "$out/sim-fruit-$theme.log" 2>&1 \
        || { cat "$out/sim-fruit-$theme.log"; echo "tests: fruit ($theme) FAILED"; exit 1; }
    echo "tests: fruit ($theme) ok"
done
# Fetch's Save for Reader (revision 30): the OS's savedoc pictures.
sed "s#@PKG@#$out/pkg/fetch.pda#" tests/savedoc.txt > "$out/savedoc.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/savedoc.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-savedoc-$theme" --clean-data > "$out/sim-savedoc-$theme.log" 2>&1 \
        || { cat "$out/sim-savedoc-$theme.log"; echo "tests: savedoc ($theme) FAILED"; exit 1; }
    echo "tests: savedoc ($theme) ok"
done
# Hopper: games (revision 66): a Tiled map, sprites, frames and held buttons, against the
# pictures of the OS's Lua test game tests/ui/game/hopper.pda (its art copied from there).
mkdir -p "$out/pkg/hopper.pda"
"$pda" build --sim --manifest-path tests/hopper.pda/Cargo.toml --out "$out/pkg/hopper.pda" >/dev/null
cp tests/hopper.pda/manifest.json os/tests/ui/game/hopper.pda/icon.pbm os/tests/ui/game/hopper.pda/*.png \
    os/tests/ui/game/hopper.pda/*.tsj os/tests/ui/game/hopper.pda/*.tmj "$out/pkg/hopper.pda/"
sed -e "s#@PKG@#$out/pkg/hopper.pda#" tests/hopper.txt > "$out/hopper.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/hopper.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-hopper-$theme" --clean-data > "$out/sim-hopper-$theme.log" 2>&1 \
        || { cat "$out/sim-hopper-$theme.log"; echo "tests: hopper ($theme) FAILED"; exit 1; }
    echo "tests: hopper ($theme) ok"
done
# Key Test: borrowed buttons (revision 73), through the file it writes.
mkdir -p "$out/pkg/keytest.pda"
"$pda" build --sim --manifest-path tests/keytest.pda/Cargo.toml --out "$out/pkg/keytest.pda" >/dev/null
cp tests/keytest.pda/manifest.json os/tests/ui/game/hopper.pda/icon.pbm "$out/pkg/keytest.pda/"
sed -e "s#@PKG@#$out/pkg/keytest.pda#" tests/keytest.txt > "$out/keytest.txt"
"$sim/pda-sim" --headless --script "$out/keytest.txt" --out-dir "$out" \
    --data-dir "$out/sim-data-keytest" --clean-data > "$out/sim-keytest.log" 2>&1 \
    || { cat "$out/sim-keytest.log"; echo "tests: keytest FAILED"; exit 1; }
echo "tests: keytest ok"
# Birds side by side on the wider ls032 panel (black and white: one theme).
sed "s#@PKG@#$out/pkg/birds.pda#" tests/birdswide.txt > "$out/birdswide.txt"
"$sim/pda-sim" --headless --script "$out/birdswide.txt" --panel ls032 --out-dir "$out" \
    --data-dir "$out/sim-data-birdswide" --clean-data > "$out/sim-birdswide.log" 2>&1 \
    || { cat "$out/sim-birdswide.log"; echo "tests: birdswide FAILED"; exit 1; }
echo "tests: birdswide ok"
# Hedgerow, the maze game: a scripted game, the same pictures every time, no panic.
mkdir -p "$out/pkg/hedgerow.pda"
"$pda" build --sim --manifest-path examples/hedgerow.pda/Cargo.toml --out "$out/pkg/hedgerow.pda" >/dev/null
cp examples/hedgerow.pda/manifest.json examples/hedgerow.pda/icon.pbm "$out/pkg/hedgerow.pda/"
sed "s#@PKG@#$out/pkg/hedgerow.pda#" tests/hedgerow.txt > "$out/hedgerow.txt"
"$sim/pda-sim" --headless --script "$out/hedgerow.txt" --ref-dir "$here/tests/ref" $update \
    --out-dir "$out" --data-dir "$out/sim-data-hedgerow" \
    --clean-data > "$out/sim-hedgerow.log" 2>&1 || { cat "$out/sim-hedgerow.log"; echo "tests: hedgerow FAILED"; exit 1; }
if grep -q "panic\|App Error\|native:.*\(error\|fail\)" "$out/sim-hedgerow.log"; then
    cat "$out/sim-hedgerow.log"; echo "tests: hedgerow FAILED"; exit 1
fi
echo "tests: hedgerow ok${update:+ (pictures written: look at tests/ref/ before committing)}"
python3 tools/docimages.py --check
for a in $(grep -o '{{#include [^}]*}}' docs/src/*.md | sed -n 's/.*lib.rs:\([a-z]*\)}}/\1/p' | sort -u); do
    grep -q "ANCHOR: $a\$" examples/hedgerow.pda/src/lib.rs || { echo "tests: the guide quotes a missing anchor '$a'"; exit 1; }
done
echo "tests: the guide's images and anchors ok"
echo "tests: all passed"
