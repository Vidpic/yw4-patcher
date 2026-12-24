#!/usr/bin/env bash
# Cross-compiles the Windows program (MSVC) on Linux with cargo-xwin.
# Needs clang-cl, lld-link, llvm-lib and llvm-rc in PATH, or LLVM=<folder with usr/lib/llvm-*>.
set -euo pipefail
cd "$(dirname "$0")/.."
LLVM=${LLVM:-$HOME/.local/share/llvm-xwin}
if ! command -v clang-cl >/dev/null && [ -d "$LLVM" ]; then
  bin=$(ls -d "$LLVM"/usr/lib/llvm-*/bin | tail -1)
  export PATH="$bin:$PATH" LD_LIBRARY_PATH="${bin%/bin}/lib:$LLVM/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
export CARGO_TARGET_DIR="$PWD/target/win"
[ -d node_modules ] || npm ci
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --no-bundle "$@"
