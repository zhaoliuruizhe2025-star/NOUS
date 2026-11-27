#!/usr/bin/env bash
set -euo pipefail

if [[ ${1:-} == --help ]]; then
  printf '%s\n' 'Usage: NETWORK-FREE probe: bash release/check-metal.sh [GGUF RUNTIME_TAR_GZ]' 'Run in the synthetic Apple Silicon test session. Verifies host GPU and optionally both pinned files. Use installed NOUS for the Metal inference gate.'
  exit 0
fi
[[ $# -eq 0 || $# -eq 2 ]] || { echo 'Supply both asset paths or neither.' >&2; exit 1; }
[[ $(uname -s) == Darwin && $(uname -m) == arm64 ]] || { echo 'Native Apple Silicon is required.' >&2; exit 1; }
sw_vers
mem=$(sysctl -n hw.memsize)
printf 'Unified memory bytes %s\n' "$mem"
(( mem >= 24000000000 )) || { echo 'Below the NOUS setup floor.' >&2; exit 1; }
xcrun swift - <<'SWIFT'
import Metal
guard let gpu = MTLCreateSystemDefaultDevice(), gpu.hasUnifiedMemory else {
    fatalError("No unified-memory Metal device detected")
}
print("Metal device \(gpu.name)")
print("Recommended Metal working set bytes \(gpu.recommendedMaxWorkingSetSize)")
SWIFT
if [[ $# -eq 2 ]]; then
  check_asset() {
    local file=$1 size=$2 digest=$3 actual
    [[ -f $file && $(stat -f '%z' -- "$file") == "$size" ]] || { echo 'Asset size mismatch.' >&2; return 1; }
    actual=$(shasum -a 256 < "$file")
    [[ ${actual%% *} == "$digest" ]] || { echo 'Asset digest mismatch.' >&2; return 1; }
    printf 'Pinned asset verified %s bytes, %s\n' "$size" "$digest"
  }
  check_asset "$1" 6975879296 93567e57a8fe10b23569b9d9ec38cd005deedf71e29477c421a4b83f418a538b
  check_asset "$2" 11189714 1ad3f9eff80edb9dbef4259ad564d1720612ef7eea48fa4afed0e54f5f3d5711
fi
echo 'Host preflight complete. Installed Metal offload and synthetic queries require an interactive receipt.'
