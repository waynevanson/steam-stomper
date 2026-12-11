# TRAIN RANCH

A comic-strip game about a steam train, six ranches, and a boiler that will not
stoke itself.

You are the engineer. Haul coal, hold pressure, and keep the old engine rolling
between ranches. At each stop you talk your way into the ranch owner's parlour,
make a little small talk, and — if the invitation is genuinely there — stay a
while. Every ranch pays better, asks sharper questions, and comes with more
company than the last.

The engine improves as you earn: a bigger tender, a wider firebox, better
bearings, and eventually catenary wire, electric motors, and a white-and-red
bullet train. The last stop is Neon Junction. The future has a cab and a love
seat.

> **Adults only.** Train Ranch is a flirty, suggestive comedy for players aged
> 18 and over. It contains innuendo and sexual themes, but it is not explicit:
> the camera stays on the curtains, the sparks, and the morning after. Every
> character is an adult. Every encounter is consensual, can be declined, and can
> be stopped at any time.

The style is deliberately simple: flat ink-outlined shapes, speech bubbles, and
one screen per comic panel. There are no cross-panel animations.

The repository is a Cargo workspace: `client/` is the Bevy game and `server/` is
the optional SpacetimeDB module.

## The six stops

| Stop | Ranch         | Owner                      | Engine         |
| ---- | ------------- | -------------------------- | -------------- |
| 1    | Dusty Gulch   | Mabel Dust                 | Old Bess       |
| 2    | Cactus Bluff  | Rosalind Cactus + Hank     | Twin Stack     |
| 3    | Iron Mesa     | Juno Iron + Tex + August   | Compound Queen |
| 4    | Silver Creek  | Vivien Silver + Cole       | Diesel Dame    |
| 5    | Aspen Heights | Sierra Aspen + Beau + Rafa | Current King   |
| 6    | Neon Junction | Nova Volt + Dash + Kit     | Bullet Express |

Ranch owners and their cowboys become more capable as the line goes on. Their
style, buff, wit, and heart are shown on the consent panel, and the later
parlours ask for more trust before they reward you with sparks.

## Controls

| Key                      | Action                                                            |
| ------------------------ | ----------------------------------------------------------------- |
| `Enter` / `Numpad Enter` | advance the panel, answer, confirm                                |
| `Space`                  | hold to shovel coal on the journey; ask a question in the parlour |
| `Up` / `Down`            | choose a small-talk answer; raise/lower the throttle              |
| `1` / `2` / `3`          | choose an answer or buy an upgrade                                |
| `Backspace`              | decline an invitation, or leave a cold shoulder                   |
| `R`                      | start a new run from the title / ending                           |
| `Esc`                    | quit                                                              |

Each panel opens with a 0.22 second input lock so the key that advanced the last
panel cannot accidentally answer the next one.

## Play

### From a release binary

Download the artifact for your platform from the repository's GitHub Actions
**build** workflow (or a tagged release, if one is published):

- Linux x86_64
- macOS x86_64 and Apple silicon
- Windows x86_64

### With Nix (Linux and macOS)

The flake exposes Linux packages for x86_64 and aarch64, and an Apple-silicon
macOS package. It uses [fenix](https://github.com/nix-community/fenix) for the
Rust toolchain, not rust-overlay. Intel Macs can use the `macos-15-intel` CI
binary, or build from source with Cargo.

```sh
nix run .#              # build and play
nix build .#            # result/bin/train-ranch
nix develop             # dev shell with Rust, SpacetimeDB, pkg-config and libs
```

With direnv, `.envrc` is already set to `use flake`:

```sh
direnv allow
```

### From source

Requires Rust 1.97.1 or newer and the usual native Bevy dependencies for your
platform. Linux also needs ALSA, udev, OpenSSL, X11/Wayland and their pkg-config
files.

```sh
cargo run --release -p train-ranch
```

Build a redistributable binary with:

```sh
cargo build --release -p train-ranch
# target/release/train-ranch(.exe)
```

## The Rail Board (optional)

The game is fully playable offline. When a SpacetimeDB server is reachable, the
client also mirrors public run summaries — callsign, highest ranch, best sparks,
bankroll, train stage, and a small journey log — to the **Rail Board** shown on
the title and payout panels.

Only progress numbers and callsigns are sent. Dialogue, choices, consent, and
anything from the parlour stay local. The server module source is in `server/`.

Environment variables:

| Variable              | Default                 | Meaning                                 |
| --------------------- | ----------------------- | --------------------------------------- |
| `TRAIN_RANCH_OFFLINE` | unset                   | set to `1` to skip SpacetimeDB entirely |
| `TRAIN_RANCH_URI`     | `http://127.0.0.1:3000` | SpacetimeDB server URI                  |
| `TRAIN_RANCH_DB`      | `train-ranch`           | database name                           |
| `TRAIN_RANCH_SAVE`    | platform save path      | override the save file location         |

See [`docs/server.md`](docs/server.md) for publishing the module and verifying
the board locally.

## Saves

Progress saves automatically when a journey starts, at payout, after upgrades,
and on departure.

- Windows: `%APPDATA%\TrainRanch\save.json`
- macOS: `~/Library/Application Support/TrainRanch/save.json`
- Linux: `$XDG_DATA_HOME/train-ranch/save.json`, or
  `~/.local/share/train-ranch/save.json`

Set `TRAIN_RANCH_SAVE` to choose a different file. Delete the file to reset.
Callsign and the age acknowledgement are kept when starting a new run with `R`;
the journey, cash, upgrades, and engine stage reset.

## Development

```sh
cargo fmt --all --check
cargo test -p train-ranch
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace
```

```sh
cargo check -p train-ranch-server --target wasm32-unknown-unknown
```

The client's `src/module_bindings/` is generated SpacetimeDB output and is
committed so the game builds without the CLI present. To regenerate it:

```sh
spacetime generate --lang rust \
  --out-dir client/src/module_bindings \
  --module-path server \
  --yes
```

The CI workflow builds Windows, macOS (x86_64 and arm64), and Linux binaries,
checks the wasm server module, and builds the flake package on Linux.

## License

Train Ranch is dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Comic Neue is bundled under the SIL Open Font License; see
`client/assets/fonts/OFL.txt`.
