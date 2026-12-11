# Rail Board server

Train Ranch is offline-first. SpacetimeDB is an optional, asynchronous mirror
for a public "Rail Board" of run summaries. If the server is missing, slow, or
unhappy, the game keeps running and the public board reads `OFFLINE`.

## What is stored

The module in `server/src/lib.rs` defines two public tables:

`player_profile` — one row per SpacetimeDB identity:

| Column          | Type        | Notes                                |
| --------------- | ----------- | ------------------------------------ |
| `identity`      | `Identity`  | primary key, supplied by SpacetimeDB |
| `callsign`      | `String`    | cleaned to 16 safe characters        |
| `highest_ranch` | `u8`        | clamped to `0..=5`                   |
| `best_sparks`   | `u16`       | clamped to `0..=99`                  |
| `total_cash`    | `u32`       | current bankroll                     |
| `train_stage`   | `u8`        | clamped to `0..=5`                   |
| `completed`     | `bool`      | finished the six-stop run            |
| `updated_at`    | `Timestamp` | server time                          |

`journey_log` — one append-only row per successful stop:

| Column        | Type                    |
| ------------- | ----------------------- |
| `id`          | auto-incrementing `u64` |
| `identity`    | `Identity`              |
| `callsign`    | `String`                |
| `ranch_index` | `u8`                    |
| `sparks`      | `u16`                   |
| `payout`      | `u32`                   |

No dialogue, small-talk choices, consent state, save file, or intimate material
is sent to the server.

The reducers are intentionally simple last-write-wins operations:

- `sync_profile(callsign, highest_ranch, best_sparks, total_cash, train_stage, completed)`
- `record_journey(callsign, ranch_index, sparks, payout)`

## Local server

Install SpacetimeDB 2.17 (the Nix dev shell includes the CLI), then:

```sh
# Terminal 1: start the local node
spacetime start

# Terminal 2: publish the module
spacetime publish train-ranch \
  --module-path server \
  --server http://127.0.0.1:3000 \
  -y
```

The first publish creates the `train-ranch` database. The client's defaults
already point at that URI and database name:

```sh
cargo run --release -p train-ranch
```

You should see `RAIL BOARD // ONLINE` after the subscription applies. The board
shows the top public profiles and recent journeys.

To force offline mode:

```sh
TRAIN_RANCH_OFFLINE=1 cargo run --release -p train-ranch
```

## Using another server

```sh
TRAIN_RANCH_URI=https://maincloud.spacetimedb.com \
TRAIN_RANCH_DB=your-database-name \
cargo run --release -p train-ranch
```

For a remote publish, authenticate first with `spacetime login`, then publish to
the chosen server:

```sh
spacetime login
spacetime publish your-database-name \
  --module-path server \
  --server https://maincloud.spacetimedb.com \
  -y
```

Do not commit tokens or credentials to the repository.

## Inspecting the board

```sh
spacetime sql train-ranch "SELECT callsign, highest_ranch, best_sparks, train_stage, completed FROM player_profile"
spacetime sql train-ranch "SELECT callsign, ranch_index, sparks, payout FROM journey_log ORDER BY id DESC LIMIT 10"
```

Add `--server http://127.0.0.1:3000` if you are working against a non-default
server.

## Reset and migration

This is a toy public leaderboard, so the simplest reset is destructive:

```sh
spacetime publish train-ranch \
  --module-path server \
  --server http://127.0.0.1:3000 \
  --delete-data=always \
  -y
```

A normal republish with compatible schema changes preserves rows:

```sh
spacetime publish train-ranch \
  --module-path server \
  --server http://127.0.0.1:3000 \
  -y
```

The module is pinned to `spacetimedb = "=2.17.0"` and the generated client
bindings are committed. If you upgrade the server version, regenerate both:

```sh
cargo update -p spacetimedb
spacetime generate --lang rust \
  --out-dir client/src/module_bindings \
  --module-path server \
  --yes
```

Then run `cargo check -p train-ranch` to catch any API changes.

## Trust model

- The client is the source of truth for a single-player run. The server is a
  mirror, not a referee.
- Rows are public. Treat callsigns as public names; do not use real names.
- `sync_profile` and `record_journey` clamp values and sanitise callsigns, but
  they do not try to prevent a modified client from posting inflated numbers.
  This is a community scoreboard, not an anti-cheat service.
- The client never sends the save file or any parlour content.
