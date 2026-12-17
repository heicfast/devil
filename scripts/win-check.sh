#!/bin/bash
# Windows-target type-check for the whole workspace (GNU target via local mingw).
# Gives Linux full visibility of larp-gpu/larp-hle/apps/larp (compile-level),
# the exact blind spot that let the v0.7.3 merge's six Windows breaks through.
# Usage: scripts/win-check.sh [cargo-check-args...]
set -e
cd "$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:/home/z/my-project/mingw-root/usr/bin:$PATH"
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-posix
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++-posix
exec cargo check --target x86_64-pc-windows-gnu --workspace "$@"
