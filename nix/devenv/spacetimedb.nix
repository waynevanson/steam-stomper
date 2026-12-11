{
  config,
  lib,
  pkgs,
  ...
}:

# A devenv service for the local SpacetimeDB node.
#
# The node is long-lived: one node can host any number of databases and
# modules. Publishing is a separate process (see ./spacetimedb-publish.nix),
# so a module can be redeployed without restarting the node.
let
  cfg = config.services.spacetimedb;
  listenAddr = "${cfg.host}:${toString cfg.port}";
  url = "http://${listenAddr}";
in
{
  options.services.spacetimedb = {
    enable = lib.mkEnableOption "the local SpacetimeDB node";

    package = lib.mkOption {
      type = lib.types.package;
      default = pkgs.callPackage ../spacetimedb.nix { };
      defaultText = lib.literalExpression "pkgs.callPackage ../spacetimedb.nix { }";
      description = "SpacetimeDB package providing the spacetime CLI and standalone server.";
    };

    host = lib.mkOption {
      type = lib.types.str;
      default = "127.0.0.1";
      description = "Host the node listens on, and the host clients connect to.";
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 3000;
      description = "Port the node listens on.";
    };

    dataDir = lib.mkOption {
      type = lib.types.str;
      default = ".spacetime/data";
      description = ''
        Persistent data directory for the node. Relative paths are resolved
        from the directory `devenv up` is started in.
      '';
    };
  };

  config = lib.mkMerge [
    {
      env = {
        SPACETIMEDB_HOST = url;
        SPACETIMEDB_LISTEN_ADDR = listenAddr;
      };

      scripts.spacetime-ping.exec = ''
        set -euo pipefail
        exec ${lib.getExe cfg.package} server ping ${lib.escapeShellArg url}
      '';
    }

    (lib.mkIf cfg.enable {
      packages = [ cfg.package ];

      processes.spacetimedb = {
        exec = ''
          set -euo pipefail
          mkdir -p ${lib.escapeShellArg cfg.dataDir}
          exec ${lib.getExe cfg.package} start \
            --listen-addr ${lib.escapeShellArg listenAddr} \
            --data-dir ${lib.escapeShellArg cfg.dataDir} \
            --non-interactive
        '';

        ready = {
          exec = "${lib.getExe cfg.package} server ping ${lib.escapeShellArg url} >/dev/null 2>&1";
          initial_delay = 1;
          period = 1;
          probe_timeout = 2;
          failure_threshold = 60;
          timeout = 120;
        };
      };
    })
  ];
}
