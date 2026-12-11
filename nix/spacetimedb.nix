{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  zlib,
}:

let
  version = "2.18.0";

  sources = {
    x86_64-linux = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-x86_64-unknown-linux-gnu.tar.gz";
      hash = "sha256-55PR4BASwW1EvHHwJFr8lbtqH3gSqJlChMvizRrIIeU=";
    };
    aarch64-linux = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-aarch64-unknown-linux-gnu.tar.gz";
      hash = "sha256-tEAgTpYtgm03ARt71pHAEC48yPaJndj1gBgE8lvkkdg=";
    };
    x86_64-darwin = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-x86_64-apple-darwin.tar.gz";
      hash = "sha256-Pcmhl1mTWmi2+eseTMAi0L6Atwn9KMpITjdXy6x3U98=";
    };
    aarch64-darwin = {
      url = "https://github.com/clockworklabs/SpacetimeDB/releases/download/v${version}/spacetime-aarch64-apple-darwin.tar.gz";
      hash = "sha256-FsESBQEpwtcdSFKdmidAOhRh9qeXcIAzk2pqzUtZZhA=";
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
