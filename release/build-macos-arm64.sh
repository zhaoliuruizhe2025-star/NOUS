#!/usr/bin/env bash
set -euo pipefail

if [[ ${1:-} == --help ]]; then
  printf '%s\n' 'Run from the reviewed NOUS source root on Apple Silicon with Xcode, Node and Rust ARM64. Builds a local review DMG. No signing credentials are used.'
  exit 0
fi
[[ $# -eq 0 && $(uname -s) == Darwin && $(uname -m) == arm64 ]] || { echo 'Native Apple Silicon is required.' >&2; exit 1; }
[[ -f src-tauri/tauri.v1-release.conf.json && -f package-lock.json ]] || { echo 'Run from the reviewed NOUS source root.' >&2; exit 1; }
xcodebuild -version
node --version
rustc --version
rustup target list --installed | grep -Fx aarch64-apple-darwin
export APPLE_SIGNING_IDENTITY=-
unset APPLE_CERTIFICATE APPLE_CERTIFICATE_PASSWORD APPLE_ID APPLE_PASSWORD APPLE_TEAM_ID APPLE_API_ISSUER APPLE_API_KEY APPLE_API_KEY_PATH
project_dir=$(pwd -P)
cargo_cache_dir=${CARGO_HOME:-$HOME/.cargo}
export CARGO_ENCODED_RUSTFLAGS
CARGO_ENCODED_RUSTFLAGS=$(printf '%s\037%s' "--remap-path-prefix=$project_dir=." "--remap-path-prefix=$cargo_cache_dir=./registry")
export CFLAGS="-ffile-prefix-map=$cargo_cache_dir=./registry"
npm ci --no-audit --no-fund
npm test
npm run tauri -- build --target aarch64-apple-darwin --bundles dmg --config src-tauri/tauri.v1-release.conf.json -- --locked
output=${CARGO_TARGET_DIR:-src-tauri/target}/aarch64-apple-darwin/release/bundle/dmg
shopt -s nullglob
images=("$output"/*.dmg)
[[ ${#images[@]} == 1 ]] || { echo 'Expected exactly one DMG in the clean build output.' >&2; exit 1; }
shasum -a 256 "${images[0]}"
