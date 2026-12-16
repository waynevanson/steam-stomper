# SpacetimeDB module

The module in `server/` implements server-authoritative co-op lobbies. A lobby
is one shared train; the module owns its simulation and clamps all values.
Lobbies are public or private: public lobbies are listed and joinable by any
user, while private lobbies stay unlisted and can only be joined with their
code. Clients subscribe to the caller-filtered `lobby_view` and `member_view`
views, send shovel, water, damper, kindling, and upgrade intents, and mirror
the resulting snapshots.

The pure simulation rules live in the `sim/` crate (`cleveland-steamer-sim`) so
the client and module run the same code.

## Tables

### `lobby` (private)

One row per shared train, keyed by its join code. The table itself is private;
clients read it through the `lobby_view` view.

| Column            | Type        | Meaning                                     |
| ----------------- | ----------- | ------------------------------------------- |
| `code`            | `String`    | Primary key; five-character join code       |
| `name`            | `String`    | Sanitised display name, up to 24 characters |
| `host`            | `Identity`  | Creator (informational; not enforced)       |
| `is_public`       | `bool`      | Listed in the depot and open to any user    |
| `created_at`      | `Timestamp` | Creation time                               |
| `updated_at`      | `Timestamp` | Last simulation advance                     |
| `distance`        | `f64`       | Total metres travelled (never resets)       |
| `coal`            | `f64`       | Unburnt coal currently in the firebox       |
| `boiler_water`    | `f64`       | Water in the boiler, ready to become steam  |
| `tender_water`    | `f64`       | Water remaining in the tender reservoir     |
| `fire_heat`       | `f64`       | Firebox heat in `0.0..=1.0`; zero is out    |
| `air`             | `f64`       | Firebox airflow in `0.0..=100.0`            |
| `fare`            | `f64`       | Unspent fare                                |
| `shovels`         | `u64`       | Total shovels thrown by all crew            |
| `shovel_level`    | `u32`       | Bigger Shovel level                         |
| `fire_level`      | `u32`       | Hotter Fire level                           |
| `wheel_level`     | `u32`       | Greased Wheels level                        |
| `stoker_level`    | `u32`       | Mechanical Stoker level                     |
| `conductor_level` | `u32`       | Fare Conductor level                        |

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
  Rejects a cold firebox that already holds its kindling limit and a lit
  firebox that is full.
- `add_water() -> Result<(), String>` — advances the lobby and moves
  `WATER_TRANSFER` water from the tender into the boiler. Errors when the
  boiler is full or the tender is empty.
- `add_air() -> Result<(), String>` — advances the lobby and opens the damper
  by `AIRFLOW_STEP` (25%). Errors when the damper is already wide open.
- `vent_air() -> Result<(), String>` — advances the lobby and closes the damper
  by `AIRFLOW_STEP`. Errors when it is already closed.
- `kindle() -> Result<(), String>` — advances the lobby and lights a cold
  firebox with wool and oily rags. Requires water in the boiler and a little
  coal (up to `KINDLE_COAL_MAX`); errors otherwise.
- `buy_upgrade(upgrade: u8) -> Result<(), String>` — buys upgrade index `0..=4`
  after advancing the lobby. Errors if the lobby cannot afford it.
- `tick_lobby() -> Result<(), String>` — advances the caller's lobby to the
  current timestamp and broadcasts the updated row.

Every reducer that touches a lobby first catches it up from `updated_at` in
fixed simulation substeps (capped at five minutes of absence per call), so the
fire and automatic stoker run without a dedicated scheduled reducer. The
client calls `tick_lobby` about once a second while playing so other members
see movement promptly.

A lit firebox burns coal at `effective_burn_rate * fire_heat` and turns boiler
water into steam at the same rate. Airflow scales the burn rate, and each coal
bed has a recommended airflow range: a gentle draft for kindling, a strong
draft for an even fire, and a full blast for a choked fire. Airflow outside the
recommended range reduces combustion efficiency; a fully closed damper
smothers the fire. Only steam moves the train, so a dry boiler wastes coal. A
kindling bed supports only a small fire; adding more coal raises it
toward an even, full-heat fire, while coal above `FIREBOX_OVERFEED` chokes the
fire, lowering both its heat and its steam efficiency. Passing a station
refills the tender to capacity.

The module clamps amounts to finite, non-negative values, caps upgrade levels
at 100,000, reduces callsigns and lobby names to ASCII letters, digits, spaces,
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
5. Shovel, water, damper, kindling, and upgrade actions apply locally for prediction
   and invoke the matching reducer; reducer errors are surfaced as a toast.
   Each authoritative `lobby` row update replaces the displayed `GameState`.
6. Call `tick_lobby` once a second while in a lobby.
   `CLEVELAND_STEAMER_OFFLINE=1` skips all of the above for local solo play.

## Local development

Run a node and publish the module:

```sh
spacetime start --in-memory --data-dir .spacetime/data --listen-addr 127.0.0.1:3000 --non-interactive
spacetime publish --server http://127.0.0.1:3000 \
  --module-path server \
  --delete-data=always \
  --yes cleveland-steamer
```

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
  --out-dir client/src/module_bindings \
  --module-path server \
  --yes
```

`devenv up` runs the ephemeral in-memory node, a watched `server` process that
publishes the module and applies changed client bindings, and a watched
`client` process running `cargo run -p cleveland-steamer`. Saving server or
`sim/` code republishes and updates bindings (replacing the in-memory
database); saving client or `sim/` code rebuilds and restarts the game.
Server-only edits do not restart the client unless they change the generated
bindings.
