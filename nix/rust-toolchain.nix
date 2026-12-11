{ pkgs }:

# Pin the package and devenv shell to rust-toolchain.toml. In pure evaluation
# fenix needs the hash of the Rust release manifest rather than the hash of the
# toolchain file. This is the SHA-256 of
# https://static.rust-lang.org/dist/channel-rust-<channel>.toml.
pkgs.fenix.fromToolchainFile {
  file = ../rust-toolchain.toml;
  sha256 = "sha256-A1abGIbOtcBSdrUMhDGrER3pRM1hQP4fp9gh3Y4PKc8=";
}
