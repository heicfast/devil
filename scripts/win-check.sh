#!/bin/bash
# Windows-target type-check for the whole workspace (GNU target via local mingw).
# Gives Linux full visibility of larp-gpu/larp-hle/apps/larp (compile-level),
# the exact blind spot that let the v0.7.3 merge's six Windows breaks through.
# Usage: scripts/win-check.sh [cargo-check-args...]
#
# Path-independent: derives the workspace from this script's location, and
# finds the local mingw prefix either next to the workspace (mingw/root/usr/bin)
# or at $LARP_MINGW_BIN when set.
set -e
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"
MINGW_BIN="${LARP_MINGW_BIN:-$REPO_ROOT/mingw/root/usr/bin}"
export PATH="$HOME/.cargo/bin:$MINGW_BIN:$PATH"
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-posix
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++-posix
exec cargo check --target x86_64-pc-windows-gnu --workspace "$@"
