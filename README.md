# CLEVELAND STEAMER

An endless steam-train clicker built with Bevy 0.20 and SpacetimeDB 2.18.

You are the engineer of an old steam engine with a firebox that will not stoke
itself. Fill the boiler with water, lay a little coal, light the wool and oily
rags, then build an even fire and keep the water and coal balanced so the train
rolls further down an endless line. Every metre travelled earns fare; fare buys
bigger shovels, hotter fires, better wheels, and a mechanical stoker that keeps
working while you rest. There is no last stop and no ending: every upgrade
repeats forever and the distance counter only goes up.

## How it plays

- **Start the fire.** Add water from the tender to the boiler (`W` or the
  `ADD WATER` button), shovel a little coal into the firebox (`Space` or click
  the furnace), then add wool and oily rags (`K` or the `WOOL & OILY RAGS`
  button) to light it. The boiler needs water before it will light, and too much
  coal smothers the kindling.
- **Build an even fire.** Once lit, add more coal so the firebox grows from a
  kindling flame to a full, even fire. A bed of about five coal holds an even
  fire; above six coal chokes and wastes fuel, while an empty firebox lets the
  fire die out.
- **Work the damper.** `ADD AIR` (`A`) opens the firebox damper and `VENT AIR`
  (`S`) closes it, in 25% steps. More air burns coal faster, but each coal bed
  has a recommended airflow: a gentle draft for kindling, a strong draft for an
  even fire, and the full blast to clear a choked firebox. Starved fires lose
  heat and can smother; too much draft wastes heat up the stack.
- **Read the gauges.** The engine gauges show coal, airflow, firebox heat,
  boiler water and tender water against their minimums and maximums. The green
  band on each gauge marks the recommended range for the current firebox state.
- **Boil water into steam.** Heat from the firebox turns boiler water into
  steam, and steam drives the train 10 metres per unit of water. A dry boiler
  burns coal without moving the train, so keep topping the boiler up from the
  tender.
- **Keep the balance.** Coal burns at 1 per second at an even fire. The tender
  refills whenever the train passes a station (every 1,000 metres), so keep
  transferring water into the boiler and shovelling coal as the fire burns.
- **Earn fare.** Every metre travelled earns fare (0.25 per metre to begin
  with). Fare is spent on upgrades; it is never a score that ends the run.
- **Buy upgrades forever.** Costs rise each level, effects compound, and the
  list never runs out. Upgrades can be clicked or bought with `1`–`5`.
- **Build an engine that runs itself.** The Mechanical Stoker shovels coal
  automatically into a lit fire and never overfeeds it, so an upgraded engine
  keeps travelling even while you watch.
- **Share a train.** Online, the depot lobby browser lets you create a public
  or private game. Public games are listed in the depot and can be joined by
  any user; private games stay unlisted and are joined by their code. Everyone
  in a lobby shares one boiler, tender, firebox, fare and upgrades; the crew
  board ranks each engineer's shovels. With `CLEVELAND_STEAMER_OFFLINE=1` the
  game plays as a local solo run.

| #   | Upgrade           | Effect                               | Base cost |
| --- | ----------------- | ------------------------------------ | --------- |
| 1   | Bigger Shovel     | +25% coal per shovel                 | 25 fare   |
| 2   | Hotter Fire       | +20% coal burnt per second (faster)  | 40 fare   |
| 3   | Greased Wheels    | +30% distance per steam              | 60 fare   |
| 4   | Mechanical Stoker | +25% automatic shovelling per second | 100 fare  |
| 5   | Fare Conductor    | +30% fare per metre travelled        | 140 fare  |

All five upgrades repeat without limit. Costs grow geometrically while the line
goes on forever; large values are shown with `K`, `M`, `B`, `T`, and so on.

## Controls

| Input                           | Action                                                                                |
| ------------------------------- | ------------------------------------------------------------------------------------- |
| Click the furnace               | Shovel a little coal into the firebox, or feed a lit fire                             |
| `Space` (tap or hold)           | Shovel coal; holding repeats automatically                                            |
| Click `ADD WATER` or `W`        | Move water from the tender reservoir into the boiler                                  |
| Click `ADD AIR` or `A`          | Open the damper by 25% to increase airflow to the firebox                             |
| Click `VENT AIR` or `S`         | Close the damper by 25% to reduce airflow                                             |
| Click `WOOL & OILY RAGS` or `K` | Add kindling to a cold firebox and light it                                           |
| Click an upgrade                | Buy one level if you have enough fare                                                 |
| `1` / `2` / `3` / `4` / `5`     | Buy Bigger Shovel / Hotter Fire / Greased Wheels / Mechanical Stoker / Fare Conductor |
| Click a field and type          | Enter a lobby name or join code in the depot browser                                  |
| Click `PUBLIC` / `PRIVATE`      | List a new game in the depot or keep it unlisted                                      |
| `Enter`                         | Create or join from the focused lobby field                                           |
| Click `LEAVE LOBBY`             | Return to the lobby browser                                                           |
| `Esc`                           | Quit (local progress is saved)                                                        |

## Play

The repository is a Cargo workspace: `client/` is the Bevy game, `server/` is
the SpacetimeDB module, and `sim/` holds the pure simulation rules shared by
both. The client runs on Linux, macOS, and Windows; the dev shell and Nix
packages cover Linux and macOS.

### With Nix and devenv

```sh
nix run .#client        # build and play
nix build .#client      # result/bin/cleveland-steamer
nix develop             # devenv shell: Rust, Bevy libs, SpacetimeDB services
```

With direnv, `.envrc` is already set to `use flake`:

```sh
direnv allow
```

The interactive shell is generated by [devenv](https://devenv.sh). Its
processes run under devenv with file watching:

```sh
devenv up       # start SpacetimeDB, sync/publish the server, and run the game
publish         # publish the server module once and regenerate client bindings
spacetime-ping  # check the local node
cargo run -p cleveland-steamer  # run the client by itself
```

`devenv up` keeps the full stack running:

- The **SpacetimeDB** process starts an ephemeral in-memory node at
  `http://127.0.0.1:3000`. Lobbies and members are lost whenever the node
  stops; `services.spacetime.inMemory` is enabled in `devenv.nix`.
- The watched **server** process publishes `server/` and regenerates
  `client/src/module_bindings/` whenever server sources or workspace manifests
  change. Bindings are only written when their contents actually changed.
  Publishing uses `--delete-data=always`, so schema changes replace the
  in-memory database automatically.
- The watched **client** process runs `cargo run -p cleveland-steamer`. Saving
  files under `client/src`, `client/assets`, or the Cargo manifests rebuilds and
  restarts the game; regenerated bindings also restart it when they change.
  Server-only edits do not restart the game unless they change the bindings.

Run `cargo run -p cleveland-steamer` directly to run the client by itself. For
workspace checks, use Cargo directly:

- `cargo check --workspace --all-targets`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test -p cleveland-steamer -p cleveland-steamer-sim`
- `cargo check -p cleveland-steamer-server --target wasm32-unknown-unknown`

Failed builds leave the watcher running, so fixing the error and saving is
enough to re-sync. Press `Ctrl-C` in `devenv up` to stop the client, server
sync, and SpacetimeDB together. The shell exports `CLEVELAND_STEAMER_URI` and
`CLEVELAND_STEAMER_DB` to match the local node.

### From source

Requires Rust 1.97.1 or newer and the usual native Bevy dependencies for your
platform. Linux also needs ALSA, udev, OpenSSL, X11/Wayland and their pkg-config
files.

```sh
cargo run --release -p cleveland-steamer
```

Build a redistributable binary with:

```sh
cargo build --release -p cleveland-steamer
# target/release/cleveland-steamer(.exe)
```

## Lobbies and SpacetimeDB

Online play is server-authoritative and organised into lobbies. Each lobby is
one shared train: the SpacetimeDB module owns the coal, fare, distance and
upgrade levels, while each member row records a player's lobby and personal
shovel count. When creating a game in the **depot** browser you choose whether
it is **public** or **private**. Public games are listed for every user to
browse and click to join; private games are unlisted and only accessible by
typing their five-character code.

The server keeps the raw `lobby` and `member` tables private and exposes
caller-filtered `lobby_view` and `member_view` views. Public lobbies and their
crews are visible to everyone; a private lobby and its crew are visible only
to its members. Clicking the furnace or buying an upgrade applies immediately
locally for responsiveness and sends the intent to the server with the `shovel`
or `buy_upgrade` reducer. The server validates the action, advances the lobby
by the wall-clock time since its last update, and broadcasts the new snapshot;
the client replaces its local run with that snapshot. While in a lobby the
client also calls `tick_lobby` once a second so the fire keeps burning and the
automatic stoker keeps working. Leaving a lobby deletes the membership (and the
lobby itself if nobody else is aboard).

The SpacetimeDB access token is saved in the local save file, so the next launch
reconnects as the same engineer and re-enters their lobby if it still exists.
If a client starts without a saved callsign, it defaults to `ENG-` plus four hex
characters derived from its identity. Set `CLEVELAND_STEAMER_CALLSIGN` to choose
a callsign at launch.

When the local node is unreachable, the client keeps retrying in the background
and shows `SERVER OFFLINE - RETRYING` in the lobby browser. Set
`CLEVELAND_STEAMER_OFFLINE=1` to skip SpacetimeDB entirely and play a local solo
run instead.

| Variable                     | Default                 | Meaning                                 |
| ---------------------------- | ----------------------- | --------------------------------------- |
| `CLEVELAND_STEAMER_OFFLINE`  | unset                   | set to `1` to skip SpacetimeDB entirely |
| `CLEVELAND_STEAMER_URI`      | `http://127.0.0.1:3000` | SpacetimeDB server URI                  |
| `CLEVELAND_STEAMER_DB`       | `cleveland-steamer`     | database name                           |
| `CLEVELAND_STEAMER_CALLSIGN` | unset                   | callsign for this launch                |
| `CLEVELAND_STEAMER_SAVE`     | platform save path      | override the save file location         |

Server module source lives in `server/`; the generated client bindings live in
`client/src/module_bindings/`. See [`docs/server.md`](docs/server.md) for the
module API and local verification commands.

### Vendored `bevy_stdb`

The client uses the Bevy-native SpacetimeDB integration
[`bevy_stdb`](https://github.com/onx2/bevy_stdb) 0.14.0. Upstream `main` (and
the crates.io release) still targets an older SpacetimeDB SDK callback shape
and does not compile against `spacetimedb-sdk` 2.18. A patched copy is kept in
`vendor/bevy_stdb` (see `vendor/bevy_stdb/PATCHES.md`); it applies three small
API-compatibility fixes and keeps the upstream MIT/Apache-2.0 license.

## Saves

The client writes its run to disk automatically at most once per second while
active and again on exit. The save contains the callsign, SpacetimeDB token, and
the latest run (`coal`, `boiler_water`, `tender_water`, `fire_heat`, `air`,
`distance`, `fare`, `shovels`, and upgrade levels). In a lobby the server is the source of
truth; the saved run keeps offline solo play working and caches the last
snapshot seen.

- Windows: `%APPDATA%\ClevelandSteamer\save.json`
- macOS: `~/Library/Application Support/ClevelandSteamer/save.json`
- Linux: `$XDG_DATA_HOME/cleveland-steamer/save.json`, or
  `~/.local/share/cleveland-steamer/save.json`

Set `CLEVELAND_STEAMER_SAVE` to choose a different file. Delete the file to
start a new run with a new SpacetimeDB identity.

## Development

To inspect the game's visuals without playing, render a scripted scene to
PNGs, GIFs, and contact sheets:

```sh
./scripts/capture.sh even   # or: cold, kindling, building, choked
```

Outputs land in `captures/<scenario>/` (for example
`firebox-contact-sheet.png` and `textures/flame-contact-sheet.png`). Capture
mode runs offline and never touches the player's save. See [`AGENTS.md`](AGENTS.md)
for the full feedback-loop guide.

```sh
cargo fmt --all --check
cargo test -p cleveland-steamer -p cleveland-steamer-sim
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace
cargo check -p cleveland-steamer-server --target wasm32-unknown-unknown
```

The client's `src/module_bindings/` is generated SpacetimeDB output and is
committed so the game builds without the CLI present. To regenerate it after
changing the server module:

```sh
spacetime generate --lang rust \
  --out-dir client/src/module_bindings \
  --module-path server \
  --yes
```

If your local SpacetimeDB already has an older `cleveland-steamer` schema,
publish the new module over it with `--delete-data=always`:

```sh
spacetime publish --server http://127.0.0.1:3000 \
  --module-path server \
  --delete-data=always \
  --yes cleveland-steamer
```

## License

Cleveland Steamer is dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Rye, Cinzel, and Spectral are bundled under the SIL Open Font License;
see `client/assets/fonts/licenses/`. `vendor/bevy_stdb` retains its upstream
MIT/Apache-2.0 licenses.
