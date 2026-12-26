# Rust style guide

Only the practices the codebase does not follow yet. Everything else already
matches the house style: follow the surrounding code and keep `rustfmt` and
Clippy clean.

## Documentation

- Document exported items and public fields with `///`. Many are still bare:
  `clicker-core`'s builders and struct fields, the `CoalStage` accessors and
  `TickOutcome` fields in `cleveland-steamer-sim`, the server reducers, and many
  `capture`, `net`, and `save` items in the client.
- Add runnable doc examples for public APIs; the workspace has no doctests.
  Once coverage is in place, enable `#![warn(missing_docs)]` in `clicker-core`
  and `cleveland-steamer-sim`.
- Name or document the remaining numeric knobs: fire tuning constants at the top
  of `fire.rs` (`LIFT`, `SWIRL_*`, `*_COOLING_RATE`, `SIM_HEIGHT`, and others),
  the PRNG constants in the server's `generate_code`, and tolerance literals
  such as `1e-6` and `1e-9`.

## Visibility and structure

- In the client binary, items in private modules (`capture.rs`, `fire.rs`,
  `game.rs`, `net/`, `save/`, `ui/mod.rs`) use bare `pub`. Use `pub(crate)` or
  `pub(super)` so visibility matches the item's actual reach.
- Split oversized UI code: `update_hud`, `spawn_options_overlay`,
  `spawn_lobby_page`, `spawn_furnace`, and `update_lobby_ui` run 170–230 lines
  each. Extract focused helpers for repeated node, text, and gauge
  construction.
- Bundle parameters (with `#[derive(SystemParam)]` for systems, or a small
  context struct elsewhere) instead of using
  `#[allow(clippy::too_many_arguments)]`; there are six such allows in
  `ui/systems.rs` and `capture.rs`.
- Prefer `#[derive(Default)]` over a manual impl that only repeats zeros.
  `GameState` writes out an all-zero `Default` implementation by hand.

## Tests

- `crates/cleveland-steamer-server/` has no tests. Add unit tests for its pure
  helpers (`normalize_code`, `clean_callsign`, `clean_lobby_name`) and for any
  validation logic extracted from the reducers.
- Cover untested pure client helpers: `gauge_info` and `in_recommended` in
  `ui/systems.rs`, plus scenario parsing/state and `sample_indices` in
  `capture.rs`.

## Dependencies and automation

- `serde_json` is declared separately in `clicker-core` and `cleveland-steamer`
  with the same version. Declare it once in `[workspace.dependencies]` and use
  `serde_json.workspace = true`.
- CI runs no style or test checks: `.github/workflows/build.yml` only builds
  release binaries, checks the wasm module, and builds the Nix package. Add a
  job that runs `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, the
  `clicker-core`/`cleveland-steamer`/`cleveland-steamer-sim` tests, and
  `cargo check --workspace`.
