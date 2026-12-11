{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  zlib,
}:

let
  version = "2.17.0";

  sources = {
    x86_64-linux = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-x86_64-unknown-linux-gnu.tar.gz";
      hash = "sha256-vWSAj69IeqDe63pmeuFUro83DwlzmuyMki9A+vT/TMI=";
    };
    aarch64-linux = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-aarch64-unknown-linux-gnu.tar.gz";
      hash = "sha256-R30/KYVfxNjH8qngH+9eSPfuK6GgOxlBE8EZJ2fTNzU=";
    };
    x86_64-darwin = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-x86_64-apple-darwin.tar.gz";
      hash = "sha256-7Y4IFzBWe4jxpIyexs4mb5bdJQDhegtog+mEiZA4Nic=";
    };
    aarch64-darwin = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-aarch64-apple-darwin.tar.gz";
      hash = "sha256-FDFEHMapyzSrUozLy4iSYKC6sAdZ5X5ZJ6MjUwPszQA=";
    };
  };

  source =
    sources.${stdenv.hostPlatform.system}
      or (throw "SpacetimeDB ${version} is not packaged for ${stdenv.hostPlatform.system}");
in
stdenv.mkDerivation {
  pname = "spacetimedb";
  inherit version;

  src = fetchurl source;
  sourceRoot = ".";

  nativeBuildInputs = lib.optionals stdenv.hostPlatform.isLinux [ autoPatchelfHook ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    zlib
    stdenv.cc.cc.lib
  ];

  # Keep the upstream macOS signatures intact.
  dontStrip = stdenv.hostPlatform.isDarwin;
  dontConfigure = true;
  dontBuild = true;

  installPhase = ''
    runHook preInstall
    install -Dm755 spacetimedb-cli "$out/bin/spacetime"
    install -Dm755 spacetimedb-standalone "$out/bin/spacetimedb-standalone"
    runHook postInstall
  '';

  meta = {
    description = "SpacetimeDB CLI and standalone server, installed from the upstream release";
    homepage = "https://spacetimedb.com";
    license = lib.licenses.bsl11;
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
    platforms = builtins.attrNames sources;
    mainProgram = "spacetime";
  };
}
