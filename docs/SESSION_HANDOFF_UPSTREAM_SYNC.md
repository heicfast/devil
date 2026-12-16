# Session Handoff — Upstream Sync (vodka → devil), 2026-12-16

## State at close
- `origin/main` = the parallel lanes' 30 commits (session 18-19 era, latest: 932f72b). This fork's main was **reset to origin/main** — nothing unvalidated was pushed from this session.
- Local branch **`upstream-sync-3f1f5ef`** holds the most valuable artifact: a fully-resolved, **compiling** stack of vodka 19c68e6 (#1896) + b3fd722 (descriptor poisoning) + 3f1f5ef (W1-W4 PIX overhaul) — resolved against the PRE-lane-push tree, with seam fixes (`wip:` + fix commits on top). Rebase it onto current main, resolving W2/W3/W4 regions to the lanes' versions (see below).

## The key finding: the lanes overlapped my work
The parallel lanes' 30 commits already landed W2/W3/W4 of 3f1f5ef as **adapted grafts**: 74ae029 (batched detile/pooled query/scratch prewarm = W2), 6747a7d + 5f50a75 (copy coalescing + held/used caches = W3), 932f72b (promoted-stage 64-MRU = W4), plus **90aeb8f** (DLSS SR release under RR — my todo item #8 is DONE by them, commit ecc6435). They also fixed the prepare.rs scan test debt (ae23e8d).

## What remains to port (from the 18-commit gap since 926b76c) — none pushed yet
1. **19c68e6** (#1896 driving streaming): my redo commit fc3686a did NOT compile (12 errors at close — the quick conflict resolutions in cardmem/thin/make/inflate_cache were incomplete). The FULLY-VALIDATED version exists inside branch `upstream-sync-3f1f5ef` (its 3 commits compiled clean pre-rebase). Re-derive from there.
2. **b3fd722** (placeholder-poisoning guards): the lanes DO NOT have it (verified: no placeholder handling in their draw.rs). The lane's cardmem decision: hold-by-refused_level, **no pool_milli** — respect it.
3. **3f1f5ef**: port ONLY its **W1** (async logger: logging.rs/crash.rs Text<N>/threads.rs flush hooks + heapfeed/query/detile/sendprep/main/texevents/manifest) — NOT draw.rs/host.rs W2-W4 (the lanes have those). Draw.rs should stay the lanes' version + b3fd722's poisoning hunks transplanted (make_held tuple + finish_held_view + bind_promoted_held + PromotedNull + placeholder_slots).
4. **db5079b** (#416 SMT/hybrid audio EcoQoS/MMCSS), **f71bf6b** (Perf Alerts F11 + Limiter advisor), **0f3cfc6** (lazy NGX #2629/#2633), **164d9fa** (launcher VRAM fit), **bfc640e** (F10 split), **1c0235c** (HDR settings), **bc03b22** (release gate), **bf7b00e** (THIN_STREAM_YIELD opt-in).
5. SKIP (already adapted by lanes): a40d8cf, 8080459, 1280548, 8792e78, 6fe66ca, 0f331e0, 90aeb8f.

## Exclusion gate verdicts recorded this session
Wine/RADV allocator retirement (allocators.rs — keep ours), LARP_AMD_FAST_FP / LARP_AMD_GLASS_PREPASS / VKD3D_CONFIG / LARP_ALLOCATOR_RESETS manifest keys — all dropped. THIN_STREAM_YIELD lands only with bf7b00e (opt-in, after 19c68e6).

## Toolchain notes (recycled sandbox)
Repo = /home/z/my-project (root). mingw posix debs re-extracted + unsuffixed gcc/g++ symlinks; dxc restored from /tmp/my-project/dxc-dist; win-check needs DXC env var; the `git add -A` trap hit TWICE (sandbox root = repo root — stage explicit paths only!). A mid-session sandbox hiccup wiped dxc-dist + /home/z/research once.
