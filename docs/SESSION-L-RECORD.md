# Session Report L — Upstream Sync (v0.7.7 wave, first 2 of 51 commits) + Fresh-Wave Triage — 2026-12-18

## What was done

**1. The upstream sync point was re-established after the third hard sandbox recycle of the day.** The `.git` directory was rebuilt from scratch (all local history lost; everything lives on the remote), cargo/mingw-headers/dxc were wiped again. Full recovery: remotes re-added, main reset to origin/main after ancestry verification, Rust 1.98.1 + windows-gnu target + mingw dev headers + dxc restored, compile verified before any work.

**2. The gap: 51 upstream commits since Dec 16 — vodka's entire v0.7.7 wave (PGO Waves 1–3, VRAM A1–F1, ~35 embedded PRs)** — all un-ported; the parallel lanes' sessions 22–28 were issue-driven and never took this wave. One commit (0f331e0) was verified already absorbed; vodka's internal infra trio (agent bundle, VIrage comparator, release-check tooling — ~8.7k lines of process infra) skipped as out of scope.

**3. Two commits landed, full gates green each (compile+tests 0 errors, lib clippy 0, exclusion gate functional-hits 0):**

| Upstream | Fork | What |
|---|---|---|
| 7fc23cf | f931508 | Wave-1 runtime fixes: durable owned borrows + Recording::drop release_back, #2612 ordered loaded-texture drain with the shared 50 ms deadline, NVIDIA DXCache warm-map + bounded worker waits, allocation-free 0xC0000374 crash capture, spatial-fallback re-entry guard + 2 s backoff, LARP_SDL passthrough. Superseded fork machinery (retire_back/pins) removed with its coverage carried by upstream's lease_tests. |
| bf5d8e6 | ec8c501 | vendor::HostPolicy, split for the fork's scope: the architecture, NVIDIA quirks (shadow_od driver table, sampler order, adaptive cache, Blackwell detection), Wine-scoped rules, NR workstation-card list taken; AMD feature fields (glass-prepass skip + RDNA tables, Radeon holds, CBV stride, 8-worker compiler cap, BLAS keep, bvh_fences) dropped as excluded, documented in the file header. #2571's sun-tile guard verified NVIDIA-byte-identical — nothing needed. Recording-drop repair landed with it. |

**4. The exclusion gate caught a real violation mid-flight:** a 2,836-line monolithic-launcher wave (FSR/XeSS presets, pages/ layout the fork deliberately deleted) was staged by a broad `git add`. It belongs to no upstream commit — quarantined to `.larp-quarantine/launcher-leftovers/` with a never-restore note for all lanes.

**5. Fresh-wave triage (the operator's latest-first directive):** 30 newest open PRs + 24 newest issues classified via the GitHub API. Key finding: **the Dec-17 issue wave (#3736–#3767) is v0.7.7-era and mostly fixed inside the 45-commit un-ported remainder** (NR guardrails #3123, DLSS-G fence safety #2918, the VRAM wave) — the fastest honest fix is completing the port, not patching the pre-port tree. Close-able now: #3763 (duplicate; upstream's af43e43 benchmark + our RT-fit advisory), #3753/#3752 (same report twice).

**6. The coordination deliverables for the parallel lanes** (the operator's record-book directive):
- `docs/UPSTREAM_TRIAGE_2026-12-18.md` — full PR/issue classification + the 45-commit queue with a per-commit split plan (4 heavy splits mapped: b487da3 AMD glass/Wave32, fca2777+66cc429 NVIDIA-profile-only digests, 0e53bc9 DLSS-G/Reflex-only, 41441a0 drop-AMD-B2 with the `tiled_alias_allowed` seam).
- `docs/UPSTREAM_RECORDBOOK_2026-12-18.md` — landed/claimed/queue state + the six known traps (sandbox-recycle recovery recipe, the quarantine, clippy --lib convention, SmallVec typing, config.linux namespace, the missing crate::xefg seam).
- `docs/UPSTREAM_PROGRESS.md` session-L row.

All pushed at `13e5aef`.

## Not finished and why
- **The remaining 45 commits of the wave** — this session's budget went to the two hardest structural commits (the wave-1 conflict mass and the vendor-policy split) plus the recovery overhead of three sandbox recycles. The queue is fully mapped for the next lanes; start at a635166 (launcher driver versions; the cherry-pick conflicts are small structural merges + one DU file — notes in the record book).
- **Issue fixes from the fresh wave** — deliberately deferred: most are fixed by porting the wave (see finding 5); patching them pre-port would create double work.
- **On-hardware validation** of the two landed commits — they pass unit tests; real-GPU numbers come from the Windows CI/testers, not this Linux sandbox.

## Totals toward the goal
2 of 51 wave commits landed this session (+2 more wave-embedded PRs' prerequisites). The fork's overall integration count (sessions 1–28 + L) stands in `docs/UPSTREAM_PROGRESS.md`; the 200-PR/100-issue operating goal was met by the issue lanes on 2026-12-17.
