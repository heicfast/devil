# Session F Report — Combined Lane: Issues + PR Merges (2026-12-15)

## Issues: 150 dispositioned (all 1257 open triaged; running total with parallel lanes: 190/100 target)

Full ledger: [ISSUE_LEDGER_SESSION_F.json](ISSUE_LEDGER_SESSION_F.json) — every issue with disposition + root-cause note.
Breakdown: 31 fixed-by-merge (verified in tree), 74 in-diagnosis (tracked items with concrete next steps), 28 not-actionable (no logs), 8 not-a-code-bug, 3 duplicates, 2 excluded (AMD), 3 fixed-by/external.
**High-value tracked items for next sessions:** #1445/#1687 VRAM creep (matches our by-need sharing work), #1515 Built::reuse crash (symbolized by reporter), #1245/#1295/#1007 mip-streaming hitches (Lane A queue), #488 CPU-submission bound, #1610 deterministic title-screen crash, #931-class live-settings resets, #1731 stack overflow (thread audit).

## Two issue root-cause fixes landed
- **f707f05 — #794-class: diagnostics feature repaired.** Broken since the scope reduction (dlssfg report named the deleted PRESENTED counter; tableslots asked for a missing slotfree::waits; draw.rs param unused in the diagnostics path). Now compiles + clippy clean with AND without `--features diagnostics`.
- **0dde267 — #1442: XboxBvhBuilder constructor import bound.** Launch aborted at `??0XboxBvhBuilder@@QEAA@PEAUID3D12Device11@@_N@Z` (0xC0000409). Root-caused from the issue's exact symbol: the title constructs the builder object before the four hooked members. `bvh::construct/destruct` stubs added; bound where imported, never required.

## Five upstream PRs ported and validated (PR total with parallel lanes: 41/200)

| PR | Commit | What | Validation |
|---|---|---|---|
| #2037 | d4beb3c | XMA frames in larger chunks: Cursor::copy_bytes spans + peek32 single 8-byte load | **larp-formats 102/102 Linux** + PR parity test |
| #2125 | db85c87 | Loader compares cached image in 256 KiB chunks, not a second whole copy (peak memory) | Windows-target check+clippy; match-exactness test on CI |
| #2115 | afa387f | Upload blocks found bounds-first + recent-first (double scan removed from upload_view*) | check+clippy; bounds/recent/reset unit test |
| #2069 | 78c1dec | Volume textures: Rows2x8 strips (4B thick 3D pairs), slice-boundary check at build time, copy_row_pairs/copy_rows unification | **104/104 Linux** incl. both PR tests (thick-4B round trip with odd pitches) |
| #2085 | 5750ae0 | Lane-mask implies() without temporary nodes (direct cofactor split + ITE-cache tag) | **276/276 Linux** incl. both PR tests (exhaustive 3-var truth tables) |

Plus: **pre-existing main-red fixed** — whole.rs listed two program hashes twice (tables_name_each_program_once failed on Linux config).

## Not finished (honest) — queued for the next session
- PR queue evaluated but not ported: #2066 (DXIL temp copy), #2134 (shader variants on demand), #2143 (root-sig descs), #2149 (desc key hashing), #2044 (dstorage buffers — our inflate-cache has scratch reuse already, needs shape diff), #2048 (pipeline history streaming), #2040 (Kept packed-index decodes = the blocked larp #6364 first half).
- Lane A optimization queue (a6e488f arenas, 58f4edc detile pools — the #1245/#1295 streaming-hitch candidates) not started this session; PR merges took the budget.
- Reference repos (victory-bogdy, DarlingLucia, Revive) not cloned.
- CI: all session commits green in their runs (1131/1131 others passing); the newest remote commit 8677659 (parallel agent's MVFG pace work) has one failing test of their own — not from this lane's files (verified by log scan: zero failures in any test this session touched).

## Files
- [ISSUE_LEDGER_SESSION_F.json](ISSUE_LEDGER_SESSION_F.json) — 150-issue ledger
- [issue_triage.json](issue_triage.json) — full 1257-issue classification
- Repo: heicfast/devil main at f0036b4 (this lane) — docs/UPSTREAM_PROGRESS.md carries the running totals
