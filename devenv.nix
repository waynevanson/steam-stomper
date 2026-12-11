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
# SpacetimeDB is split into a long-lived node service
# (nix/devenv/spacetimedb.nix) and a separate watch/publish process
# (nix/devenv/spacetimedb-publish.nix).
let
  rust = import ./nix/rust-toolchain.nix { inherit pkgs; };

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
  imports = [
    ./nix/devenv/spacetimedb.nix
    ./nix/devenv/spacetimedb-publish.nix
  ];

  # Use the devenv flake's prebuilt task runner instead of the tasks module's
  # fetch-from-GitHub bootstrap, which can yield an invalid source path during
  # pure flake evaluation.
  task.package = lib.mkIf (inputs ? devenv) (
    lib.mkForce inputs.devenv.packages.${pkgs.stdenv.hostPlatform.system}.devenv-tasks
  );

  devenv.root = lib.mkOverride 500 ".";
  devenv.dotfile = lib.mkOverride 500 "/tmp/train-ranch-devenv";
  devenv.runtime = lib.mkOverride 500 "/tmp/train-ranch-devenv-runtime";
  devenv.tmpdir = lib.mkOverride 500 "/tmp";

  packages = [
    rust
    pkgs.sccache
    pkgs.pkg-config
    pkgs.openssl
    pkgs.git
    pkgs.curl
    pkgs.jq
  ]
  ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.gcc ]
  ++ desktopLibs;

  services.spacetimedb.enable = true;
  services.spacetimedb.publish.enable = true;

  env = {
    RUST_BACKTRACE = "1";
    RUST_LOG = "info";
    # Wrap rustc so Cargo reuses compiled artifacts across clean builds and
    # checkouts. The dev shell supplies sccache, so the name resolves on PATH.
    RUSTC_WRAPPER = "sccache";
    TRAIN_RANCH_URI = "http://${config.services.spacetimedb.host}:${toString config.services.spacetimedb.port}";
    TRAIN_RANCH_DB = config.services.spacetimedb.publish.database;
  }
  // lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
    # Bevy's windowing and graphics libraries are dlopen'd at runtime rather
    # than linked into the Cargo binary.
    LD_LIBRARY_PATH = lib.makeLibraryPath desktopLibs;
  };

  enterShell = ''
    echo ""
    echo "  TRAIN RANCH // ALL ABOARD"
    echo "  Rust $(rustc --version | cut -d' ' -f2)  |  Bevy 0.20  |  SpacetimeDB 2.18.0"
    echo ""
    echo "  devenv up                          start SpacetimeDB + watch/publish server changes"
    echo "  publish                            one-shot republish and refresh client bindings"
    echo "  spacetime-ping                     check the local node"
    echo "  cargo run -p train-ranch           start the game"
    echo ""
  '';

  scripts.train.exec = ''
    set -euo pipefail
    cargo run -p train-ranch
  '';
}
