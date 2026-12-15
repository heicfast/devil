# Optimization Session Report — 2026-12-15 (Session 10)

**Fork:** heicfast/devil · **Landed:** `64e11c9` (rebased on `127ada7`, pushed to main)
**Mandate:** optimization / memory / FPS only (PR/issue triage handled by parallel agents, sessions 6–9).

## Environment (sandbox was recycled — full rebuild)

- Rust 1.98.1 + `x86_64-pc-windows-msvc` + `x86_64-pc-windows-gnu` targets (project-local toolchain)
- Full mingw-w64 cross toolchain (gcc/g++ 14.2-posix, binutils, headers incl. d3d12.h) extracted from Debian debs — **real Windows-target `cargo check`/`clippy` now work in this sandbox again**
- llvm-19 ml64.exe/lib.exe shims (check-only, for blake3's MASM on the msvc target) + Linux winstub archive for running larp-shader tests
- Persisted under `/home/z/my-project/toolchain/` (env.sh, shims/, debs/extract/) — reusable next session

## Landed (commit 64e11c9, all provenance-headed)

| # | What | Source | Validation |
|---|---|---|---|
| 1 | **AVX2 streaming reads of write-combined upload memory** (`mips.rs::tight_upload`) — MOVNTDQA bypasses the cache for WC pages, several× faster CPU reads of unsent mip rows on Intel CPUs; MFENCE-ordered, 32B-aligned gate, scalar tail | larp `fad4e5d` (#6555) | 2 new tests (order/padding; streaming==scalar incl. tails); larp-gpu check+clippy clean on windows-gnu |
| 2 | **Overlay glyph strip-bounds** (`overlay.rs::raster`) — per-column source bounds computed once per 16-wide strip instead of per pixel; full-coverage pixels become plain copies | larp `89d6e58` (#6769) | New strip-boundary regression test (3× glyph reproduces 1× picture pixel-exactly); check+clippy clean |
| 3 | **Batched phi retries** (`larp-shader emit/lower.rs`) — `Stop::Retry` carries all failing phis per attempt; widening (`need()`) continues after an attempt is discarded; late-liveness retries deduped per phi. Kills quadratic re-lowering on shaders with many failing joins → faster shader translation (first-boot and cache-miss stutter) | larp `6133172` (#3426) | 3 new tests (incl. both lane/data orders); **larp-shader 266/266 on Linux**; check+clippy clean on windows-gnu |

Windows CI on `64e11c9` (real MSVC + Windows test run) is the final gate for the two larp-gpu test runs — it was still pending at session end (parallel-agent pushes were landing concurrently).

## Mined, mapped, designed — NOT landed (top of next session's queue)

From larpcity/larp mainline (385 commits since Dec 1 audited; 27 perf candidates, ~16 verified absent in our tree):

1. **`59e5224` + `790e494` — alias-pool share-by-need** (cardmem.rs/poolheap.rs): share pool members' host copies when they'd take >⅕ of budget on ≤16 GiB NVIDIA cards — measured 2.5 GB saved at native 4K on a 12 GB card. Our tree has the older budget-only `share_pool()` (10 GiB line); the graft needs `share_pool_why`/`may_share_by_need`/`share_pool_of` + poolheap `Why::Room` + the hardware scope test. **Fully read and mapped; biggest single VRAM win in the queue.**
2. **`d0457dd` — clearable alias-pool zero-fill skip**: give UAV-only pooled textures the RT flag where renderable, so their per-frame zeros come from `ClearRenderTargetView` instead of 167 MiB/frame of copy-buffer traffic (measured 3.6 ms/frame on a 3060). **Precondition check:** our barriers.rs lacks `Taken::Cleared`/`clear_range` (from larp #6271) — the taken/clear machinery must be ported with it, or the flag change alone is inert.
3. **`8b6daba` — preload workers on P-cores by L3** (affinity.rs + pipeline/make.rs): Intel-hybrid-aware worker placement using our existing `larp-core cpu.rs` topology. Maps directly; needs care with our `wait_for_commit` worker loop.
4. Also queued (verified absent, medium effort): `a6e488f` upload-arena recycling (pieces/texevents), `58f4edc` parallel detile/mip pre-creation pools, `4321006` indexed mip batches + grouped barriers, `245c7f9` RT update-index reuse, `04098d2` cached pipeline-key description subtrees, `8a16dd9` slab heaps outside the slab mutex, `41ad499` keep load pipelines by headroom, `940144f` budget-gated card-mapped staging arenas, `06d3fba` named buffer-view bytes off 16.

## Skipped with rationale

- `ed3d0ee` (menu choices read once): our fork never grew larp's `menu_choices`/settings-menu-file mechanism; our settings paths (SettingsManager, bindings.ini) are already rev-cached. Nothing to optimize.
- DirectXTex / common-shaders / Falcor etc. (Part B of previous session): verdicts unchanged, documented in HARVEST_REPORT §7.

## State for the next session

- Toolchain: `. /home/z/my-project/toolchain/env.sh` then work in `/home/z/my-project/devil`; shims make `--target x86_64-pc-windows-gnu` fully checkable incl. larp-gpu/larp-hle. larp-shader tests run on Linux with `RUSTFLAGS="-C link-arg=/tmp/libwinstub.a"` (rebuild stub from the recipe in this report if /tmp was wiped).
- Harvest clones at `/home/z/my-project/harvest/{larp,larp-amd,vodka-rdna}` (blobless, depth 200 — deepen with `git fetch --deepen`).
- Remote main moved twice during this session (parallel agents); always `git fetch origin` before pushing.
