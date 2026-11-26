# Setting up

## A new project

In **Almanac Studio**: File ▸ New Project, choose **Rust**, and give it a name. Studio
makes the project and opens `src/lib.rs`. Run (F5) builds it and starts it on the
built-in device.

From a terminal:

```sh
cargo pda new "Hedgerow"
cd hedgerow.pda
cargo pda build --sim      # app.so, for the simulator and Studio
cargo pda build --device   # app.bin, for the device
```

> If `cargo pda build --device` says it can't find the device target, a Rust from your
> Linux distribution came first on your `PATH`. Use rustup's:
> `PATH=$HOME/.cargo/bin:$PATH`.

## What's in it

```text
hedgerow.pda/
  Cargo.toml        the Rust package: a library that depends on the pda crate
  manifest.json     the app's name, version and category
  icon.pbm          the launcher's 24 x 24 icon (1-bit)
  src/lib.rs        the game
```

The folder name, without `.pda`, is the app's id. The **manifest** tells the device
about the app. `"native": "app.bin"` says it is compiled code rather than Lua, and
`"categories"` files it under Games in the launcher:

```json
{{#include ../../examples/hedgerow.pda/manifest.json}}
```

The **icon** is a plain PBM: a header, then one row of `0`s and `1`s per line. Hedgerow
uses its hedgehog picture at double size. Any editor that saves PBM works, and so does
Studio's icon editor.

`Cargo.toml` asks for a library (`lib`), because the device loads the app as code
rather than running it as a program. The template sets this up. The only dependency is
the `pda` crate.

## Running it

Install it in the simulator by copying the package into the simulated card's
`PDA/apps/` folder (`sim-data/sd/PDA/apps/hedgerow.pda`, with `app.so`, the manifest
and the icon), then tap it in the launcher. Studio does all of that on Run.

In the simulator the arrow keys are the device's direction buttons.
