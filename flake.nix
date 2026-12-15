{
  description = "Cleveland Steamer — a comic-strip steam train romance game";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    devenv = {
      url = "github:cachix/devenv/v2.4.0";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    nix-config = {
      url = "github:waynevanson/nix-config";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{
      self,
      nixpkgs,
      flake-utils,
      fenix,
      devenv,
      nix-config,
    }:
    flake-utils.lib.eachSystem
      # nixpkgs 26.11 dropped x86_64-darwin. Intel macOS binaries are still
      # built by the GitHub Actions matrix; the flake covers Linux and
      # Apple-silicon macOS.
      [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ]
      (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ fenix.overlays.default ];
            # SpacetimeDB is BSL-licensed. It is used for local development and
            # publishing, never redistributed with the game.
            config.allowUnfreePredicate = pkg: builtins.elem (lib.getName pkg) [ "spacetimedb" ];
          };

          inherit (pkgs) lib;

          rust = import ./nix/rust-toolchain.nix { inherit pkgs; };
          rustPlatform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };

          spacetimedb = pkgs.callPackage ./nix/spacetimedb.nix { };
          cleveland-steamer = pkgs.callPackage ./nix/client.nix { inherit rustPlatform; };
        in
        {
          packages.client = cleveland-steamer;
          packages.server = spacetimedb;

          apps.client = {
            type = "app";
            program = "${cleveland-steamer}/bin/cleveland-steamer";
            meta.description = "Play Cleveland Steamer";
          };

          apps.server = {
            type = "app";
            program = "${spacetimedb}/bin/spacetime";
            meta.description = "SpacetimeDB 2.18.0 CLI from the upstream release";
          };

          # devenv supplies the interactive shell, including the SpacetimeDB
          # node/publish services defined in devenv.nix.
          devShells.default = devenv.lib.mkShell {
            inherit inputs pkgs;
            modules = [ ./devenv.nix ];
          };

          formatter = pkgs.nixfmt;
        }
      );
}
