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
# (`services.spacetime`); dev/watch mode runs `spacetime dev` against it.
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

  devOptions = {
    server = spacetimeUrl;
    module-path = "server";
    module-bindings-path = "client/src/module_bindings";
    client-lang = "rust";
    server-only = true;
    no-config = true;
    yes = true;
  };

  devCommand = lib.concatStringsSep " " [
    (lib.getExe config.services.spacetime.package)
    "dev"
    (lib.escapeShellArg publishDatabase)
    (lib.cli.toCommandLineShellGNU { } devOptions)
    "--delete-data=on-conflict"
  ];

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
    dataDir = ".spacetime/data";
  };

  env = {
    RUST_BACKTRACE = "1";
    RUST_LOG = "info";
    # Wrap rustc so Cargo reuses compiled artifacts across clean builds and
    # checkouts. The dev shell supplies sccache, so the name resolves on PATH.
    RUSTC_WRAPPER = "sccache";
    CLEVELAND_STEAMER_URI = spacetimeUrl;
    CLEVELAND_STEAMER_DB = publishDatabase;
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
    echo "  devenv up                          start SpacetimeDB + watch/publish server changes"
    echo "  publish                            watch the server module and refresh client bindings"
    echo "  spacetime-ping                     check the local node"
    echo "  cargo run -p cleveland-steamer     shovel coal, go forever"
    echo ""
  '';

  processes.publish = {
    exec = "exec ${devCommand}";
    after = lib.optional config.services.spacetime.enable "devenv:processes:spacetimedb@ready";
    start.enable = true;
    restart.on = "on_failure";
  };

  scripts.publish = {
    description = "Watch the SpacetimeDB module and regenerate client bindings";
    exec = ''
      set -euo pipefail
      cd ${lib.escapeShellArg (toString config.devenv.root)}
      exec ${devCommand}
    '';
  };

  scripts.train.exec = ''
    set -euo pipefail
    cargo run -p cleveland-steamer
  '';
}
