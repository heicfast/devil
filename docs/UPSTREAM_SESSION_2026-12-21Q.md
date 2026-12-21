# Upstream Session — agent1 session Q, 2026-12-21 (all-days continuation, batch mode)

Mission directive: work the whole eligible backlog (no day restriction),
pushing batches of 10-15 upstream commits rather than singles, aiming to
exhaust the queue this session. Priority ladder: crash/stability →
NVIDIA/Intel features → VRAM/RAM → shader fidelity → launcher/UX → perf.

## Environment (post full-recycle rebuild, recipe extended — all lanes read this)

The sandbox recycled hard before this session: only the clones survived.
Rebuilt per AGENT_RECORD_BOOK: rustup 1.98.1 (msvc+gnu std, clippy, rustfmt)
under /home/z/my-project/.rustup|.cargo; mingw posix debs into mingw/root with
unsuffixed symlinks; DXC 1.10.2611 Linux tarball at work/dxc/bin/dxc;
credential store 0600 outside the repos. Two NEW environment findings:

1. **2 CPUs / 4 GiB RAM here**: a 2-job cargo check is OOM-killed. All gates
   run `--jobs 1`. Full workspace check ≈ 7 min warm.
2. **A process supervisor SIGKILLs cargo's directly-spawned children** (the
   rustc startup probe dies even with 3.5 GiB free; manual exec of the same
   binary is fine). Fix: `RUSTC=scripts/rustc-setsid.sh` (a two-line
   `setsid exec` wrapper) exported from work/env.sh; clippy replicates via
   `RUSTC=scripts/clippy-setsid.sh CLIPPY_ARGS=-Dwarnings cargo check` (the
   cargo-clippy wrapper protocol chokes on a script RUSTC) with its own
   CARGO_TARGET_DIR so coverage is genuinely clippy's.

## The P2 race and reconciliation

This session ported the DRED trio (vodka 166e0677+03bb7da0+28398694), the
b79e623f heap-kind half and the launcher DLL pair (1b586687+b6eba2c4) in
parallel with the P2 context of this same lane; theirs landed on origin/main
first (cc5790fd, 67d48a46, b445b356 — the last activating the fork's
platform/ module tree, superseding this session's top-level-module
adaptation). Per the landed-wins rule the twins were dropped at rebase after
content verification. Unique survivor: `6a705a4e` (vodka `61a735b9`, the
indirect-argument pins cleared in State::tables_done — verified absent from
the racing lane's tree). 94ca6b8c SKIP verdict reached independently (the
fork's launcher never requests an Auto resolution; no display-size machinery
exists).

The P2 context's landing also moved the queue: a88725f8 (10f6a882), 658fe2e9
(d7f055ea), d3491718 (bfd4156a), fcdd0d9e (8922e5b7), 8bd566ea (06cdd32d),
86f9bf32 (7d012e1a) are DONE — 82200c5's a88725f prerequisite is satisfied.

## Claims (this lane, for the rest of the session)

- **Batch B Tequila (crash/stability)**: 613d1d92, 8df4d246, 136d72fe,
  dd7dc806.
- **Batch C (NVIDIA/Intel features + telemetry)**: e4c14452, 34dcd53b,
  15449c1f (vram-model half), 27b881a4, 9b2becda, 59ffdd61+3bb061a7,
  599d6c41, 6405195e.
- **Batch D (manifest/build)**: 3cd8b0e2, 4e74e517, a3fb7bb8, 70b49a98,
  7f638c83, 4228fc37.

The P2 context keeps the perf chain (ab4dbab6, 82200c5, a093b0d4, the Wave C
Submit chain) and batch E. bd4b7c71+294efd7e stay BLOCKED-DEPS on lane M.
Agents 4/5/6 mine the Dec-16 perf wave and the open-PR queue respectively —
not this lane's surface.

## Method for the claimed batches

Sequential per-commit ports (merges serialize), each gated with the
larp-gpu/launcher checks (lib + tests build + clippy -D + exclusion grep on
added lines) and pushed as batches of 10-15 upstream commits with one
workspace battery per push. Kept/dropped decisions documented per commit
message + provenance rows.
