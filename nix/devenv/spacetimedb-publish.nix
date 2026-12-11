{
  config,
  lib,
  pkgs,
  ...
}:

# Publishing is deliberately separate from the node service: the node keeps
# running while the module is rebuilt, published, and its bindings regenerated.
let
  cfg = config.services.spacetimedb.publish;
  node = config.services.spacetimedb;
  url = "http://${node.host}:${toString node.port}";

  # `spacetime dev` wants a bindings directory even when generation is skipped.
  bindingsDir = if cfg.bindingsDir == null then ".spacetime/module_bindings" else cfg.bindingsDir;

  # wasm-opt 133 enables the compact-imports proposal when passed `-all`, but
  # SpacetimeDB 2.17's module inspector does not enable that proposal. Append
  # the opt-out after the caller's arguments so the module remains publishable.
  wasmOpt = pkgs.writeShellScriptBin "wasm-opt" ''
    exec ${lib.getExe' pkgs.binaryen "wasm-opt"} "$@" --disable-compact-imports
  '';

  # Watch only the server module. `--no-config` avoids writing spacetime.json,
  # `--server-only` skips the client watch process, and `--module-path` scopes
  # the watcher to the module crate.
  devCommand = lib.concatStringsSep " " (
    [
      (lib.getExe node.package)
      "dev"
      (lib.escapeShellArg cfg.database)
      "--server"
      (lib.escapeShellArg url)
      "--module-path"
      (lib.escapeShellArg cfg.modulePath)
      "--module-bindings-path"
      (lib.escapeShellArg bindingsDir)
    ]
    ++ lib.optionals (cfg.bindingsDir != null) [
      "--client-lang"
      "rust"
    ]
    ++ lib.optional (cfg.bindingsDir == null) "--skip-generate"
    ++ [
      "--server-only"
      "--no-config"
      "--yes"
    ]
  );
in
{
  options.services.spacetimedb.publish = {
    enable = lib.mkEnableOption "the module watch/publish process and devenv script";

    database = lib.mkOption {
      type = lib.types.strMatching "[a-z0-9]+(-[a-z0-9]+)*";
      default = "train-ranch";
      description = "SpacetimeDB database to create or update.";
    };

    modulePath = lib.mkOption {
      type = lib.types.str;
      default = "server";
      description = "Path to the SpacetimeDB module crate, relative to the project root.";
    };

    bindingsDir = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = "client/src/module_bindings";
      description = ''
        Directory where Rust client bindings are regenerated, relative to the
        project root. Set to null to watch and publish without generating
        bindings.
      '';
    };

    autoStart = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Start the watch/publish process from `devenv up` once the node passes
        its readiness probe. When false, the process stays available to start
        manually from the `devenv up` TUI.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    packages = [ wasmOpt ];

    env = {
      SPACETIMEDB_DB_NAME = cfg.database;
      SPACETIMEDB_MODULE_PATH = cfg.modulePath;
      SPACETIMEDB_BINDINGS_DIR = if cfg.bindingsDir == null then "" else cfg.bindingsDir;
    };

    processes.publish = {
      exec = "exec ${devCommand}";
      after = lib.optional node.enable "devenv:processes:spacetimedb@ready";
      start.enable = cfg.autoStart;
      restart.on = "on_failure";
    };

    scripts.publish.exec = ''
      set -euo pipefail
      exec ./scripts/publish.sh
    '';
  };
}
