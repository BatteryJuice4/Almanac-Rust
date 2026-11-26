#!/bin/sh
# Builds the guide "Making a Game in Rust for Almanac" (docs/, mdBook) into target/docs/.
# Needs mdBook (https://rust-lang.github.io/mdBook/) and Pillow. The screenshots come from
# tests/ref/: run tests/run.sh first if the game's pictures changed.
#   tools/docs.sh          build
#   tools/docs.sh serve    build, serve on http://localhost:3000 and rebuild on changes
set -e
cd "$(dirname "$0")/.."
python3 tools/docimages.py
mkdir -p docs/theme && cp os/sdk/docs/theme/almanac.css docs/theme/   # the OS guide's look
if [ "$1" = "serve" ]; then
    exec mdbook serve docs
fi
mdbook build docs
echo "docs: target/docs/index.html"
