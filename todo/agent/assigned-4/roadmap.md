# AGENT-4 ROADMAP — v0.7.7 perf wave lane (2026-12-21)

Owner: agent4 (all-days continuation, fresh session). Claims the Dec-16
v0.7.7 perf wave from `docs/UPSTREAM_GAP_2026-12-21.md` §A — 16 upstream
commits, upstream chronological order. Serializes on main against the
agent1-P2 lane (whose queue is the Dec-18/19 window); no overlap with its
declared queue (DRED ✓ landed, b79e623f ✓, d3491718 ✓, launcher pair ✓).

Priority order: crash/stability → NVIDIA/Intel features → VRAM/RAM →
perf → launcher/UX. Intel-relevant first inside the wave where order
allows (the wave is internally ordered by upstream chronology — required,
it builds on itself).

## Wave (16 commits, upstream order)

| # | Upstream | Subject (short) | Status |
|---|---|---|---|
| 1 | a88725f8 | RT BLAS compaction + ledger + 4 MiB RT slabs | pending |
| 2 | 658fe2e9 | stale RT retirement #2892 + AliasPool #1532 | pending (after 1) |
| 3 | d9ea23e9 | B2 HeapScatter prelude + zero-gap heapfeed | pending |
| 4 | 24754871 | B1 ZLIB dstorage store 8 GiB cap | pending |
| 5 | b96831ad | B5 empty thin-list short-circuit | pending |
| 6 | 907360fa | B3 8 KiB L1 StagedMemo + table_const_raw_srv | pending |
| 7 | 7b818221 | B4 remake batch (Hold::Unchanged, SRV dedup) | VERIFY-CARRIED |
| 8 | 8a34cee8 | B7 safecopy + batched descriptor reads | VERIFY-CARRIED |
| 9 | c4a948a8 | G3 mips::sent defer | pending |
| 10 | 75441f26 | adaptive sendprep + regions::taken_epoch + masks | pending |
| 11 | fcffdc13 | XMA 64-bit reservoir + SIMD to_i16 | pending |
| 12 | ae5890b5 | #3350 Sent bitmask + W2-1 + TransientTableCache | pending |
| 13 | 2b493766 | AVX2+FMA DSP convolver/FFT + opus RTCD | pending (Intel) |
| 14 | 2898e858 | W3-1 spare_list + W3-5 COM retain + G4 barriers | pending |
| 15 | 6cf4b1bf | two-window cold Bind trim | pending |
| 16 | 1e913fe4 | pgo-flush opt-in | pending |

After the wave: fork-adapted changelog rows (docs-wave rule), then gap
map §B mixed bundles (0baee1c6/75aada96/8792e784/e3882f86/cac12de8/
e3f08bd3/b487da39 split/fca2777+66cc429/f87f5a6 halves), then §D bundle
verification. Gates per port: affected-crate win-gnu check + clippy --lib
-D warnings + tests build + exclusion grep on added lines; full workspace
check once per batch. Windows execution stays CI's (check.ps1).

Race protocol: fetch origin before every port; the landed commit wins;
twin-drops recorded in progress.md with evidence.
