#!/usr/bin/env bash
set -euo pipefail

# Publish the SpacetimeDB module, then regenerate the checked-in Rust bindings
# from the exact module source that the database accepted.
#
# The node must already be running. `devenv up` starts both the node and the
# live `spacetime dev` watcher; this script is the one-shot alternative.

cd "$(dirname "$0")/.."

DB_NAME="${SPACETIMEDB_DB_NAME:-train-ranch}"
SERVER="${SPACETIMEDB_HOST:-http://127.0.0.1:3000}"
MODULE_PATH="${SPACETIMEDB_MODULE_PATH:-server}"

if [ -n "${SPACETIMEDB_BINDINGS_DIR+x}" ]; then
  BINDINGS_DIR="$SPACETIMEDB_BINDINGS_DIR"
else
  BINDINGS_DIR="client/src/module_bindings"
fi

spacetime publish "$DB_NAME" \
  --module-path "$MODULE_PATH" \
  --server "$SERVER" \
  --yes=all \
  --no-config

if [ -n "$BINDINGS_DIR" ]; then
  spacetime generate \
    --lang rust \
    --module-path "$MODULE_PATH" \
    --out-dir "$BINDINGS_DIR" \
    --yes

  # The generator's raw output is not guaranteed to be rustfmt-stable.
  cargo fmt --all
  echo "Published $DB_NAME and regenerated $BINDINGS_DIR."
else
  echo "Published $DB_NAME."
fi
