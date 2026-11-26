#!/bin/sh
# tests/run.sh — the Rust SDK's tests:
#   1. unit tests (cargo test)
#   2. Tally (examples/tally.pda) built for the device: cargo-pda's app.bin is the same, byte
#      for byte, as the OS's tools/mkpdabin.py makes from the same link, and passes the
#      device loader's checks (the OS's test_native_bin)
#   3. Tally built for the simulator runs tests/tally.txt in both themes, checked against
#      the OS's pictures of the Lua Tally
#   4. Hedgerow (the maze game) plays a scripted game without a panic
# The simulator comes from PDA_SIM_BUILD (an OS repo's build-sim folder), or is built from
# os/ into target/os-sim (needs SDL2 and libpng; the OS's driver submodules are fetched).
set -e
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
        third_party/st25r3916b-driver third_party/tca8418-driver third_party/tsc2007-driver
    sim="$here/target/os-sim"
    gen=""; command -v ninja >/dev/null 2>&1 && gen="-G Ninja"
    cmake -S os/sim -B "$sim" $gen >/dev/null
    cmake --build "$sim" --target pda-sim test_native_bin
fi

cargo build -q -p cargo-pda
pda="$here/target/debug/cargo-pda"
"$pda" build --manifest-path examples/tally.pda/Cargo.toml --out "$out/pkg/tally-rs.pda"
python3 os/tools/mkpdabin.py "$here/target/thumbv8m.main-none-eabihf/release/app.elf" "$out/py.bin" >/dev/null
cmp "$out/py.bin" "$out/pkg/tally-rs.pda/app.bin"
echo "tests: cargo-pda and mkpdabin.py agree"
"$sim/test_native_bin" "$out/pkg/tally-rs.pda/app.bin"

cp examples/tally.pda/manifest.json examples/tally.pda/icon.pbm "$out/pkg/tally-rs.pda/"
sed "s#@PKG@#$out/pkg/tally-rs.pda#" tests/tally.txt > "$out/tally.txt"
for theme in mono color; do
    flag=""; [ $theme = color ] && flag="--color"
    "$sim/pda-sim" --headless --script "$out/tally.txt" $flag --panel jdi027 --out-dir "$out" \
        --data-dir "$out/sim-data-$theme" --clean-data > "$out/sim-$theme.log" 2>&1 \
        || { cat "$out/sim-$theme.log"; echo "tests: tally ($theme) FAILED"; exit 1; }
    echo "tests: tally ($theme) ok"
done
# Hedgerow, the maze game: a scripted game must run without a panic.
mkdir -p "$out/pkg/hedgerow.pda"
"$pda" build --sim --manifest-path examples/hedgerow.pda/Cargo.toml --out "$out/pkg/hedgerow.pda" >/dev/null
cp examples/hedgerow.pda/manifest.json examples/hedgerow.pda/icon.pbm "$out/pkg/hedgerow.pda/"
sed -e "s#@PKG@#$out/pkg/hedgerow.pda#" -e "s#@OUT@#$out#" tests/hedgerow.txt > "$out/hedgerow.txt"
"$sim/pda-sim" --headless --script "$out/hedgerow.txt" --data-dir "$out/sim-data-hedgerow" \
    --clean-data > "$out/sim-hedgerow.log" 2>&1 || { cat "$out/sim-hedgerow.log"; echo "tests: hedgerow FAILED"; exit 1; }
if grep -q "panic\|App Error\|native:.*\(error\|fail\)" "$out/sim-hedgerow.log"; then
    cat "$out/sim-hedgerow.log"; echo "tests: hedgerow FAILED"; exit 1
fi
echo "tests: hedgerow ok"
echo "tests: all passed"
