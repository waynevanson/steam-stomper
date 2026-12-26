{
  inputs,
  config,
  lib,
  pkgs,
  ...
}:

# devenv evaluates the flake in the pure Nix store, so automatic PWD detection
# is empty. These low-priority defaults keep the working root relative to the
# shell's cwd and put mutable state under /tmp. A real devenv CLI injects
# normal-priority values for the same options and takes precedence.
#
# SpacetimeDB node comes from waynevanson/nix-config's devenv module
# (`services.spacetime`). The `server` and `client` processes are watched by
# devenv so `devenv up` keeps the module, bindings, and game in sync.
let
  rust = import ./nix/rust-toolchain.nix { inherit pkgs; };
  spacetimedb = pkgs.callPackage ./nix/spacetimedb.nix { };

  publishDatabase = "cleveland-steamer";

  clientHost =
    if config.services.spacetime.listenAddress == "0.0.0.0" then
      "127.0.0.1"
    else if config.services.spacetime.listenAddress == "::" then
      "::1"
    else
      config.services.spacetime.listenAddress;

  spacetimeUrl = "http://${
    if lib.hasInfix ":" clientHost then "[${clientHost}]" else clientHost
  }:${toString config.services.spacetime.port}";

  # wasm-opt 133 enables the compact-imports proposal when passed `-all`, but
  # SpacetimeDB's module inspector does not enable that proposal. Append the
  # opt-out after the caller's arguments so the module remains publishable.
  wasmOpt = pkgs.writeShellScriptBin "wasm-opt" ''
    exec ${lib.getExe' pkgs.binaryen "wasm-opt"} "$@" --disable-compact-imports
  '';

  # Watch paths are evaluated inside the Nix store when the flake is pure,
  # which would leave devenv watching read-only copies of the source. Use the
  # live working directory when Nix is evaluated impurely (nix develop/devenv).
  # In a pure-eval shell such as direnv, resolve /proc/self/cwd at watch time
  # (the process manager runs from the project root), and fall back to the
  # store copy on other platforms so pure devShell evaluation still succeeds.
  pwd = builtins.getEnv "PWD";
  liveRoot =
    if pwd != "" then
      pwd
    else if pkgs.stdenv.hostPlatform.isLinux then
      "/proc/self/cwd"
    else
      null;
  watchPath = rel: if liveRoot != null then "${liveRoot}/${rel}" else "${toString (./. + "/${rel}")}";

  spacetimeCli = lib.getExe config.services.spacetime.package;

  # SpacetimeDB issues access tokens per node, signed by that node's key, so a
  # token saved by the user's global CLI login (for example a maincloud token)
  # is rejected by the local node. Keep the sync script's CLI config beside the
  # node's own state so the two share a lifetime: when the node's keys and
  # control database are cleared, the stale local token is cleared with them.
  localCliConfigDir = "${toString config.devenv.dotfile}/state/spacetime-cli";
  localCliConfig = "${localCliConfigDir}/cli.toml";

  # One-shot server sync: wait for the node, publish the module, then
  # regenerate the Rust client bindings. devenv re-runs this whenever watched
  # server sources change. Startup waiting lives here rather than in an
  # `after` edge so the watched process has no cross-process task dependency.
  syncServer = pkgs.writeShellScriptBin "cleveland-steamer-sync-server" ''
    set -euo pipefail
    cd ${lib.escapeShellArg (toString config.devenv.root)}

    echo "==> Waiting for SpacetimeDB at ${spacetimeUrl}"
    attempt=0
    until ${spacetimeCli} server ping ${lib.escapeShellArg spacetimeUrl} >/dev/null 2>&1; do
      attempt=$((attempt + 1))
      if [ "$attempt" -ge 60 ]; then
        echo "SpacetimeDB did not become ready at ${spacetimeUrl}" >&2
        exit 1
      fi
      sleep 0.5
    done

    cli_config=${lib.escapeShellArg localCliConfig}
    publish_log=${lib.escapeShellArg "${localCliConfigDir}/publish.log"}
    mkdir -p ${lib.escapeShellArg localCliConfigDir}

    publish_module() {
      ${spacetimeCli} --config-path "$cli_config" publish \
        --server ${lib.escapeShellArg spacetimeUrl} \
        --module-path crates/cleveland-steamer-server \
        --delete-data=always \
        --yes ${lib.escapeShellArg publishDatabase}
    }

    echo "==> Publishing SpacetimeDB module to ${spacetimeUrl}"
    for attempt in 1 2; do
      if publish_module 2>&1 | tee "$publish_log"; then
        break
      fi
      if [ "$attempt" -eq 1 ] && grep -q -E "Invalid token|401 Unauthorized" "$publish_log"; then
        # The node's keys changed (or the config came from another node). Drop
        # the rejected local token so the CLI logs in to this node again.
        echo "==> Local SpacetimeDB rejected the saved token; requesting a fresh local identity"
        rm -f "$cli_config"
        continue
      fi
      if grep -q -E "403 Forbidden|is not authorized" "$publish_log"; then
        echo "SpacetimeDB database ${publishDatabase} belongs to a different local identity." >&2
        echo "Clear the local node state and run again: rm -rf ${toString config.devenv.dotfile}/state/spacetimedb" >&2
      fi
      exit 1
    done

    echo "==> Regenerating Rust client bindings"
    bindings_dir=$(mktemp -d)
    trap 'rm -rf "$bindings_dir"' EXIT
    ${spacetimeCli} --config-path "$cli_config" generate \
      --lang rust \
      --module-path crates/cleveland-steamer-server \
      --out-dir "$bindings_dir" \
      --yes

    # Only touch bindings that actually changed, so server-only edits do not
    # trigger a client rebuild and restart.
    bindings_target=crates/cleveland-steamer/src/module_bindings
    mkdir -p "$bindings_target"
    for generated in "$bindings_dir"/*.rs; do
      name=$(basename "$generated")
      target="$bindings_target/$name"
      if ! cmp -s "$generated" "$target" 2>/dev/null; then
        cp "$generated" "$target"
        echo "    updated $target"
      fi
    done
    for existing in "$bindings_target"/*.rs; do
      name=$(basename "$existing")
      if [ ! -f "$bindings_dir/$name" ]; then
        rm -f "$existing"
        echo "    removed $existing"
      fi
    done

    echo "==> Server module and client bindings are up to date"
  '';

  desktopLibs = lib.optionals pkgs.stdenv.hostPlatform.isLinux (
    with pkgs;
    [
      alsa-lib
      libGL
      vulkan-loader
      wayland
      libxkbcommon
      libX11
      libXcursor
      libXi
      libXrandr
      libXrender
      libxcb
      libgbm
      libdrm
      fontconfig
      freetype
      udev
    ]
  );
in
{
  imports = [ inputs.nix-config.devenvModules.spacetime ];

  # Use the devenv flake's prebuilt task runner instead of the tasks module's
  # fetch-from-GitHub bootstrap, which can yield an invalid source path during
  # pure flake evaluation.
  task.package = lib.mkIf (inputs ? devenv) (
    lib.mkForce inputs.devenv.packages.${pkgs.stdenv.hostPlatform.system}.devenv-tasks
  );

  # The flake integration has no devenv CLI version to infer this from, so the
  # default would fall back to process-compose. Use the built-in process manager.
  process.manager.implementation = "native";

  devenv.root = lib.mkOverride 500 ".";
  devenv.dotfile = lib.mkOverride 500 "/tmp/cleveland-steamer-devenv";
  devenv.runtime = lib.mkOverride 500 "/tmp/cleveland-steamer-devenv-runtime";
  devenv.tmpdir = lib.mkOverride 500 "/tmp";

  packages = [
    rust
    wasmOpt
    pkgs.sccache
    pkgs.pkg-config
    pkgs.openssl
    pkgs.git
    pkgs.curl
    pkgs.jq
  ]
  ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.gcc ]
  ++ desktopLibs;

  services.spacetime = {
    enable = true;
    package = spacetimedb;
    # The database lives entirely in memory and starts empty with every node.
    inMemory = true;
  };

  env = {
    RUST_BACKTRACE = "1";
    RUST_LOG = "info";
    # Wrap rustc so Cargo reuses compiled artifacts across clean builds and
    # checkouts. The dev shell supplies sccache, so the name resolves on PATH.
    RUSTC_WRAPPER = "sccache";
    CLEVELAND_STEAMER_URI = spacetimeUrl;
    CLEVELAND_STEAMER_DB = publishDatabase;
    # The debug fire tuning panel starts hidden. Set CLEVELAND_STEAMER_DEV_UI=1
    # to open it on startup, or press F1 during a debug run to toggle it.
  }
  // lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
    # Bevy's windowing and graphics libraries are dlopen'd at runtime rather
    # than linked into the Cargo binary.
    LD_LIBRARY_PATH = lib.makeLibraryPath desktopLibs;
  };

  enterShell = ''
    echo ""
    echo "  CLEVELAND STEAMER // ENDLESS LINE"
    echo "  Rust $(rustc --version | cut -d' ' -f2)  |  Bevy 0.20  |  SpacetimeDB 2.18.0"
    echo ""
    echo "  devenv up                          start SpacetimeDB + server + game, restart on changes"
    echo "  publish                            publish the server module and regenerate client bindings"
    echo "  spacetime-ping                     check the local node"
    echo "  cargo run -p cleveland-steamer     run the client by itself"
    echo "  cargo run -p cookie-clicker        run the Cookie Clicker reference demo"
    echo ""
  '';

  processes.server = {
    exec = lib.getExe syncServer;
    start.enable = true;
    # The file watcher owns re-runs for watched processes. Disabling crash-loop
    # restarts keeps a failed build from killing the watcher before the next fix.
    restart.on = "never";
    watch = {
      paths = map watchPath [
        "crates/cleveland-steamer-server"
        "crates/cleveland-steamer-sim"
        "crates/clicker-core/src"
        "crates/clicker-core/Cargo.toml"
        "Cargo.toml"
        "Cargo.lock"
      ];
      extensions = [
        "rs"
        "toml"
        "lock"
      ];
      ignore = [ "target" ];
    };
  };

  processes.client = {
    # Cargo's default dev profile compiles the opt-in debug fire tuning panel;
    # set CLEVELAND_STEAMER_DEV_UI=1 to open it on startup.
    exec = "cargo run -p cleveland-steamer";
    cwd = toString config.devenv.root;
    start.enable = true;
    # The file watcher owns re-runs for watched processes. Disabling crash-loop
    # restarts keeps a failed build from killing the watcher before the next fix.
    restart.on = "never";
    watch = {
      paths = map watchPath [
        "crates/cleveland-steamer/src"
        "crates/cleveland-steamer/assets"
        "crates/cleveland-steamer/Cargo.toml"
        "crates/cleveland-steamer-sim/src"
        "crates/cleveland-steamer-sim/Cargo.toml"
        "crates/clicker-core/src"
        "crates/clicker-core/Cargo.toml"
        "Cargo.toml"
        "Cargo.lock"
      ];
      extensions = [
        "rs"
        "toml"
        "lock"
        "ttf"
        "png"
      ];
      ignore = [
        "target"
        "*.log"
      ];
    };
  };

  scripts.publish = {
    description = "Publish the SpacetimeDB module and regenerate client bindings";
    exec = ''
      set -euo pipefail
      cd ${lib.escapeShellArg (toString config.devenv.root)}
      exec ${lib.getExe syncServer}
    '';
  };
}
