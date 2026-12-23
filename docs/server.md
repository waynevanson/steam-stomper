# SpacetimeDB module

The module in `games/cleveland-steamer/server/` implements server-authoritative
co-op lobbies. A lobby
is one shared train; the module owns its simulation and clamps all values.
Lobbies are public or private: public lobbies are listed and joinable by any
user, while private lobbies stay unlisted and can only be joined with their
code. Clients subscribe to the caller-filtered `lobby_view` and `member_view`
views, send shovel intents, and mirror the resulting snapshots.

The pure simulation rules live in the `games/cleveland-steamer/sim/` crate
(`cleveland-steamer-sim`) so the client and module run the same code.

## Tables

### `lobby` (private)

One row per shared train, keyed by its join code. The table itself is private;
clients read it through the `lobby_view` view.

| Column           | Type        | Meaning                                     |
| ---------------- | ----------- | ------------------------------------------- |
| `code`           | `String`    | Primary key; five-character join code       |
| `name`           | `String`    | Sanitised display name, up to 24 characters |
| `host`           | `Identity`  | Creator (informational; not enforced)       |
| `is_public`      | `bool`      | Listed in the depot and open to any user    |
| `created_at`     | `Timestamp` | Creation time                               |
| `updated_at`     | `Timestamp` | Last simulation advance                     |
| `distance`       | `f64`       | Total metres travelled (never resets)       |
| `coal`           | `f64`       | Unburnt coal currently in the firebox       |
| `fire_heat`      | `f64`       | Firebox heat in `0.0..=1.0`; zero is out    |
| `steam_pressure` | `f64`       | Boiler steam pressure in psi                |
| `fare`           | `f64`       | Fare collected                              |
| `shovels`        | `u64`       | Total shovels thrown by all crew            |

### `member` (private)

One row per SpacetimeDB identity currently in a lobby. Clients read it through
the `member_view` view.

| Column       | Type        | Meaning                                     |
| ------------ | ----------- | ------------------------------------------- |
| `identity`   | `Identity`  | Primary key; the connected engineer         |
| `callsign`   | `String`    | Sanitised display name, up to 16 characters |
| `lobby_code` | `String`    | Lobby the player belongs to                 |
| `shovels`    | `u64`       | Personal shovels thrown in this lobby       |
| `joined_at`  | `Timestamp` | When the player joined the current lobby    |

### `lobby_view` (public view)

Returns every public lobby to every client, plus the caller's own current lobby
when it is private. Private lobbies are never visible to non-members.

### `member_view` (public view)

Returns the members of every public lobby to every client, plus the full crew of
the caller's own lobby so a private crew can see its own board.

## Reducers

- `create_lobby(name, callsign, is_public) -> Result<(), String>` — creates a
  public or private lobby with a unique generated code, inserts the caller's
  member row, and returns. Public lobbies are listed for everyone; private
  lobbies are unlisted.
- `join_lobby(code, callsign) -> Result<(), String>` — joins an existing public
  or private lobby by code (case-insensitive). Errors if the code is unknown.
  Switching lobbies resets personal shovels; rejoining the same lobby keeps
  them.
- `leave_lobby() -> Result<(), String>` — removes the caller's member row and
  deletes the lobby when the last member leaves.
- `shovel() -> Result<(), String>` — advances the caller's lobby to the current
  timestamp, shovels once, updates the lobby and the member's shovel count.
  Adding coal to a cold firebox lights it, and each shovelled unit stokes a
  lit fire hotter; a full firebox is rejected.
- `tick_lobby() -> Result<(), String>` — advances the caller's lobby to the
  current timestamp and broadcasts the updated row.

Every reducer that touches a lobby first catches it up from `updated_at` in
fixed simulation substeps (capped at five minutes of absence per call), so the
fire keeps burning without a dedicated scheduled reducer. The client calls
`tick_lobby` about once a second while playing so other members see movement
promptly.

A lit firebox burns coal at `burn_rate * fire_heat` and heats the boiler's
water into steam. Each unit of coal burnt cleanly raises boiler pressure by
45 psi; the engine spends pressure as it rolls, and boiler pressure sets the
train's speed. Above 175 psi the safety valve lifts and vents 30 psi. Firebox
heat is the only thermal state: it depletes proportionally to its current
value, so a hotter firebox loses heat faster, and every shovelled unit of
coal stokes it with logarithmic diminishing returns. The compressed
burn-cycle position and its combustion stage (heating and drying, volatiles,
char burning, burning down, cooling down) are derived from `fire_heat`
through the stage temperature table. Coal above `FIREBOX_OVERFEED` chokes the
fire, lowering its steam efficiency.

The module clamps amounts to finite, non-negative values, reduces callsigns and
lobby names to ASCII letters, digits, spaces,
`_`, and `-` (defaulting to `ENGINEER` and `ENDLESS LINE`), and normalises join
codes to uppercase ASCII alphanumerics.

## Client flow

1. Connect to `CLEVELAND_STEAMER_URI` (default `http://127.0.0.1:3000`) with
   database `CLEVELAND_STEAMER_DB` (default `cleveland-steamer`) and the token
   from the local save, if any.
2. Subscribe to `SELECT * FROM lobby_view` and `SELECT * FROM member_view`.
3. Seed the local lobby board from the subscribed views. If the caller's
   member row exists, enter that lobby and load its snapshot.
4. In the depot browser: create a public or private lobby, enter a join code,
   or click a listed public lobby row. While in a lobby, the crew board lists
   members ranked by personal shovels and a `LEAVE LOBBY` button returns to the
   browser.
5. Shovel actions apply locally for prediction and invoke the reducer;
   reducer errors are surfaced as a toast.
   Each authoritative `lobby` row update replaces the displayed `GameState`.
6. Call `tick_lobby` once a second while in a lobby.
   `CLEVELAND_STEAMER_OFFLINE=1` skips all of the above for local solo play.

## Local development

Run a node and publish the module:

```sh
spacetime start --in-memory --data-dir .spacetime/data --listen-addr 127.0.0.1:3000 --non-interactive
spacetime publish --server http://127.0.0.1:3000 \
  --module-path games/cleveland-steamer/server \
  --delete-data=always \
  --yes cleveland-steamer
```

Local nodes issue their own access tokens, signed by that node's key. A token
saved by the global CLI login (for example a maincloud token, or one issued by
a previous local node) is rejected with `401 Invalid token`. The old module
stays published, and the client is left decoding its stale `lobby_view` rows.
`devenv up` keeps the sync script's CLI config under
`/tmp/cleveland-steamer-devenv/state/spacetime-cli/cli.toml` and recreates it
when the node rejects the token. For a manual publish, pass `--config-path`
pointing at a local config. If the node reports that the database belongs to
another identity (403), stop the node, remove
`/tmp/cleveland-steamer-devenv/state/spacetimedb`, and start it again.

Inspect lobbies and members while the client is running. The raw tables are
private, so query the views; the rows shown depend on the caller's identity:

```sh
spacetime sql --server http://127.0.0.1:3000 cleveland-steamer \
  "SELECT code, name, is_public, distance, fare, shovels FROM lobby_view"
spacetime sql --server http://127.0.0.1:3000 cleveland-steamer \
  "SELECT callsign, lobby_code, shovels FROM member_view"
```

Regenerate the Rust client bindings after changing the module:

```sh
spacetime generate --lang rust \
  --out-dir games/cleveland-steamer/client/src/module_bindings \
  --module-path games/cleveland-steamer/server \
  --yes
```

`devenv up` runs the ephemeral in-memory node, a watched `server` process that
publishes the module and applies changed client bindings, and a watched
`client` process running `cargo run -p cleveland-steamer`. Saving files under
`games/cleveland-steamer/server/` or `games/cleveland-steamer/sim/` republishes
and updates bindings (replacing the in-memory database); saving files under
`games/cleveland-steamer/client/`, `games/cleveland-steamer/sim/`, or
`crates/clicker-core/` rebuilds and restarts the game. Server-only edits do not
restart the client unless they change the generated bindings.
