# Upstream Session N — 2026-12-18 (graphics/stutter lane, session L continuation)

Directive: "Fix visual, graphics issues first, shutters, low fps, textures
related." Third hard sandbox reset today on entry (`.git`, cargo, mingw
headers, dxc env all lost; cred-store token rotated by the user) — everything
re-restored: rustup 1.98.1 + windows-gnu target + clippy component, mingw
debs re-extracted into `mingw/root` (wtypes.h trap from the record book),
`scripts/win-check.sh` path re-pinned to the surviving root.

## Landed

| Upstream | Fork | What | Gates |
|---|---|---|---|
| f95c0ab | 719b8cd | **SplitMix64 texture-reader sharding + lock-free paged RangeSet** (466+/68-, byte-equivalent to upstream's stat) | win-target check + `--tests` clean, clippy `--lib -D warnings` clean, exclusion grep 0 functional hits |

Why this one first: the texture readers' shard key was
`(page ^ page>>12) % count`, so a title's aligned 64 KiB texture strides all
route onto ONE reader while the others idle — that serialization is the
stutter family upstream shipped this commit for (their issue RDNA #99; the
mechanism is vendor-neutral, the RDNA gating was NOT taken). Second half:
the WC heap and coherent-heap reservation sets moved from `RwLock<Vec>` +
fast-path atomic bool to a lock-free paged `RangeSet` (HEAP_INLINE slots per
page, OnceLock links, published-prefix acquire/release) — `in_wc_heap`/
`meets`/`in_coherent` on the per-event read path no longer take a lock at
all (same shape as our own COMMITTED_FAST). Test set ported whole: shard
spread across readers, drain fallback for empty/partial pools, worker-panic
hand-back + cancelled-read discard; six RangeSet tests (labels, vector
oracle N=1/2/8, page boundaries, torn-slot readers, poison recovery,
concurrent prefixes).

## Issue dispositions (3, evidence-based comments)

- **#3763** "How did the author get 39fps on RTX 3070?" — answered with the
  actual provenance of the figure (v0.2.2→v0.3.0 same-path run: 39.67→47.14
  mean on RTX 3070 8 GB + Ryzen 5 7600, 1080p, DLSS Quality, HW RT, no FG;
  v0.7.7 verification runs on driver 621.47/6C/12T) and the reporter's own
  deltas (3060 class, driver 617, 720p CPU-bound, FG not working, FSR
  instead of DLSS) — not-a-code-bug.
- **#3752** CPU 99-100% since 0.7.x — primary thread: the v0.7.7 PGO/fat-LTO
  build is the fix family for exactly this CPU-bottleneck class; asked for a
  `larp.log` + worker counts (no blind fix without the log).
- **#3753** — duplicate of #3752 (identical text, same account); pointer
  comment only.

## Deferred with divergence maps (record book, section "DIVERGENCE MAPS")

Claims taken under the graphics-first directive, deep-diffed against our
tree, then released back to the queue rather than force-adapted:

1. **a88725f** RT BLAS compaction + RT ledger + 4 MiB RT slabs (899 lines):
   our `resolved_build_flags` is 4-arg vs upstream's 5-arg (+`keep_compaction`
   from an un-ported intermediate commit); `host::retire` lacks the
   `(resource, Option<CountedBytes>)` tuple form; `live()` needs the
   `live_with(cache, upload)` split; cpu_overhaul_tests helpers need
   `pub(super)` + `warp_buffer_of`. ~15 sites mapped. The vendor.rs half
   (compact_prebuilt_rt, default native-NVIDIA) was landed during the
   session and then **reverted** — the field without its rt.rs engine is a
   lying knob.
2. **0e53bc9** (split: DLSS-G fence safety #2918 + Reflex recovery + fenced
   Frame Warp IN; FSR hunks OUT; **xess.rs (152 lines) + XeSS/XeFG parts of
   xefg.rs are excluded XeSS-FG**). Our FG surface is Streamline-transport
   — trap 6 (`crate::xefg` doesn't exist here) applies.
3. **658fe2e** stale RT retirement + AliasPool retention — rt.rs on the same
   diverged base; land after a88725f.
4. **f87f5a6** NR session/VRAM/direct guardrails #3123 — our nr.rs carries
   its own VRAM-retry evolution (2-arg `fits_budget`); the genuinely-absent
   pieces are the Run/session marker, the **DIRECT pause (openNR + FG +
   MFG conflict — the #3756/#3766 fix family)**, the 300-frame Recovery
   window. `journal_startup_psos` (amd && wine) = EXCLUDED; `driver_labels()`
   is neutral and pairs with a635166.
5. **a635166** launcher driver versions — Session L's structural deferral
   confirmed: our Hardware struct diverged (cpu_brand/hybrid/avx2; no
   driver/driver_version/additional_adapters). The linux/hardware.rs hunks
   are test-literal completions, not excluded content.

Docs-wave rule recorded: f9fbdc7 + af43e43 land WITH the completed wave.

## Running totals

104 / 200 PRs · 1,345 / 100 issues (progress table). This session: 1
upstream commit, 3 dispositions.

## Validation record for 719b8cd

- `cargo check --target x86_64-pc-windows-gnu -p larp-gpu` — clean
- same with `--tests` — clean (host cannot run larp-gpu tests: pre-existing
  windows-future limitation; execution lands on Windows CI)
- `cargo clippy --target x86_64-pc-windows-gnu -p larp-gpu --lib -- -D
  warnings` — clean
- excluded-token grep on added lines — 0 functional hits
- manual diff review vs upstream f95c0ab — 466+/68- identical in aggregate;
  the RDNA-gated default dropped per split rules.
