{
  description = "Train Ranch — a comic-strip steam train romance game";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      fenix,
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
            # The SpacetimeDB CLI is BSL-licensed. It is only used as a local
            # development/publishing tool, never redistributed with the game.
            config.allowUnfreePredicate = pkg: builtins.elem (lib.getName pkg) [ "spacetimedb" ];
          };

          inherit (pkgs) lib stdenv;

          fenixPkgs = fenix.packages.${system};
          rust = fenixPkgs.combine [
            fenixPkgs.stable.rustc
            fenixPkgs.stable.cargo
            fenixPkgs.stable.rustfmt
            fenixPkgs.stable.clippy
            fenixPkgs.stable.rust-src
            fenixPkgs.targets.wasm32-unknown-unknown.stable.rust-std
          ];
          rustPlatform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };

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

          apps.default = {
            type = "app";
            program = "${train-ranch}/bin/train-ranch";
            meta.description = "Play Train Ranch";
          };

          devShells.default = pkgs.mkShell {
            packages = [
              rust
              pkgs.spacetimedb
              pkgs.git
              pkgs.curl
              pkgs.jq
            ];

            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = runtimeLibs;
            env = darwinEnv;

            LD_LIBRARY_PATH = lib.optionalString stdenv.hostPlatform.isLinux (
              lib.makeLibraryPath linuxRuntimeLibs
            );

            shellHook = ''
              echo "Train Ranch dev shell"
              echo "  cargo check    — type-check the game"
              echo "  cargo run      — play from source"
              echo "  spacetime      — local SpacetimeDB server / module tooling"
            '';
          };

          formatter = pkgs.nixfmt;
        }
      );
}
