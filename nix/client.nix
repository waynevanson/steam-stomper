{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  autoPatchelfHook,
  makeWrapper,
  alsa-lib,
  libGL,
  libxkbcommon,
  libX11,
  libXcursor,
  libXi,
  libXrandr,
  openssl,
  udev,
  vulkan-loader,
  wayland,
}:

let
  linuxRuntimeLibs = [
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
in
rustPlatform.buildRustPackage {
  pname = "cleveland-steamer";
  version = "0.1.0";
  src = lib.cleanSourceWith {
    src = ../.;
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

  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [
    pkg-config
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [
    autoPatchelfHook
    makeWrapper
  ];

  buildInputs = runtimeLibs;
  env = darwinEnv;

  # Bevy resolves many libraries at runtime. On NixOS the wrapped
  # binary needs an explicit library path; Darwin binaries link
  # against the system frameworks directly.
  postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
    wrapProgram $out/bin/cleveland-steamer \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath linuxRuntimeLibs}
  '';

  meta = {
    description = "An endless steam train clicker built with Bevy and SpacetimeDB";
    homepage = "https://github.com/waynevanson/train-ramch";
    license = with lib.licenses; [
      mit
      asl20
    ];
    mainProgram = "cleveland-steamer";
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
      "aarch64-darwin"
    ];
  };
}
