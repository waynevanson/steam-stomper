# SpacetimeDB module

The module in `server/` stores each engineer's endless run and exposes it as
the public rail board. Clients simulate locally and push snapshots; the module
sanitises the values and keeps one row per identity.

## Tables

### `engineer` (public)

One row per SpacetimeDB identity.

| Column            | Type        | Meaning                                     |
| ----------------- | ----------- | ------------------------------------------- |
| `identity`        | `Identity`  | Primary key; the connected engineer         |
| `callsign`        | `String`    | Sanitised display name, up to 16 characters |
| `distance`        | `f64`       | Total metres travelled (never resets)       |
| `coal`            | `f64`       | Unburnt coal currently in the firebox       |
| `fare`            | `f64`       | Unspent fare                                |
| `shovels`         | `u64`       | Total shovels thrown into the firebox       |
| `shovel_level`    | `u32`       | Bigger Shovel level                         |
| `fire_level`      | `u32`       | Hotter Fire level                           |
| `wheel_level`     | `u32`       | Greased Wheels level                        |
| `stoker_level`    | `u32`       | Mechanical Stoker level                     |
| `conductor_level` | `u32`       | Fare Conductor level                        |
| `updated_at`      | `Timestamp` | Last accepted snapshot                      |

## Reducers

### `sync_engineer`

Creates or updates the caller's row. The client passes its full run:

```text
sync_engineer(
    callsign, distance, coal, fare, shovels,
    shovel_level, fire_level, wheel_level, stoker_level, conductor_level,
)
```

The reducer clamps amounts to finite, non-negative values, caps upgrade levels
at 100,000, and reduces callsigns to ASCII letters, digits, spaces, `_`, and `-`
(defaulting to `ENGINEER`). It is intentionally last-write-wins: the client owns
the single-player simulation and this module is the shared save and rail board.

## Client flow

1. Connect to `CLEVELAND_STEAMER_URI` (default `http://127.0.0.1:3000`) with
   database `CLEVELAND_STEAMER_DB` (default `cleveland-steamer`) and the token
   from the local save, if any.
2. Subscribe to `SELECT * FROM engineer` so all rows feed the Rail Board.
3. After the subscription applies, compare the caller's row with the local run.
   If the server row has travelled further, adopt it; otherwise keep the local
   run and mark it for sync.
4. Push `sync_engineer` at most once per second and immediately after buying an
   upgrade. `CLEVELAND_STEAMER_OFFLINE=1` skips all of the above.

## Local development

Run a node and publish the module:

```sh
spacetime start --data-dir .spacetime/data --listen-addr 127.0.0.1:3000 --non-interactive
spacetime publish --server http://127.0.0.1:3000 \
  --module-path server \
  --delete-data=on-conflict \
  --yes cleveland-steamer
```

Check the rows while the client is running:

```sh
spacetime sql --server http://127.0.0.1:3000 cleveland-steamer \
  "SELECT callsign, distance, fare, shovels FROM engineer"
```

Regenerate the Rust client bindings after changing the module:

```sh
spacetime generate --lang rust \
  --out-dir client/src/module_bindings \
  --module-path server \
  --yes
```

`devenv up` runs the node, a watched `server` process that publishes the module
and applies changed client bindings, and a watched `client` process running
`cargo run -p cleveland-steamer`. Saving server code republishes and updates
bindings (with schema-conflict replacement); saving client code rebuilds and
restarts the game.
