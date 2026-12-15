{
  description = "Train Ranch — a comic-strip steam train romance game";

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

          inherit (pkgs) lib stdenv;

          rust = import ./nix/rust-toolchain.nix { inherit pkgs; };
          rustPlatform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };

          spacetimedb = pkgs.callPackage ./nix/spacetimedb.nix { };

          linuxRuntimeLibs = with pkgs; [
            alsa-lib
            stdenv.cc.cc.lib
            libGL
            libxkbcommon
            libX11
            libXcursor
            libXi
            libXrandr
            openssl
            udev
            vulkan-loader
            wayland
          ];

          # Modern nixpkgs packages the SDK as a single `apple-sdk` dependency
          # propagated by stdenv. The framework names are still passed to the
          # linker explicitly so the Rust crates that use them resolve cleanly
          # inside the Darwin build sandbox.
          darwinFrameworks = [
            "AppKit"
            "CoreFoundation"
            "CoreGraphics"
            "CoreServices"
            "CoreVideo"
            "IOKit"
            "Metal"
            "QuartzCore"
            "Security"
            "SystemConfiguration"
          ];

          darwinLdFlags = toString (
            lib.concatMap (framework: [
              "-framework"
              framework
            ]) darwinFrameworks
          );

          runtimeLibs = lib.optionals stdenv.hostPlatform.isLinux linuxRuntimeLibs;
          darwinEnv = lib.optionalAttrs stdenv.hostPlatform.isDarwin {
            NIX_LDFLAGS = darwinLdFlags;
          };

          train-ranch = rustPlatform.buildRustPackage {
            pname = "train-ranch";
            version = "0.1.0";
            src = lib.cleanSourceWith {
              src = ./.;
              filter =
                path: _type:
                let
                  name = baseNameOf (toString path);
                in
                !(builtins.elem name [
                  "target"
                  ".git"
                  ".tools"
                  ".direnv"
                  ".devenv"
                  ".spacetime"
                  "devenv.lock"
                  "result"
                ])
                && !(lib.hasPrefix "result-" name);
            };

            cargoLock.lockFile = ./Cargo.lock;

            nativeBuildInputs = [
              pkgs.pkg-config
            ]
            ++ lib.optionals stdenv.hostPlatform.isLinux [
              pkgs.autoPatchelfHook
              pkgs.makeWrapper
            ];

            buildInputs = runtimeLibs;
            env = darwinEnv;

            # Bevy resolves many libraries at runtime. On NixOS the wrapped
            # binary needs an explicit library path; Darwin binaries link
            # against the system frameworks directly.
            postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
              wrapProgram $out/bin/train-ranch \
                --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath linuxRuntimeLibs}
            '';

            meta = {
              description = "Train Ranch — a comic-strip steam train romance game";
              homepage = "https://github.com/waynevanson/train-ramch";
              license = with lib.licenses; [
                mit
                asl20
              ];
              mainProgram = "train-ranch";
              platforms = [
                "x86_64-linux"
                "aarch64-linux"
                "aarch64-darwin"
              ];
            };
          };
        in
        {
          packages.default = train-ranch;
          packages.train-ranch = train-ranch;
          packages.spacetimedb = spacetimedb;
          packages.spacetime = spacetimedb;

          apps.default = {
            type = "app";
            program = "${train-ranch}/bin/train-ranch";
            meta.description = "Play Train Ranch";
          };

          apps.spacetimedb = {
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
