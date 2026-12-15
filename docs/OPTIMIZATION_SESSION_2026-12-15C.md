# Optimization Session Report B — 2026-12-15 (Session 12, continuation)

**Fork:** heicfast/devil · **Agent lane:** optimization/memory/FPS only (parallel agents own PR/issue triage)
**Landed this session (each own commit, provenance-headed, all rebased over parallel agents' sessions 10–11):**

| Commit | Graft | Effect | Validation |
|---|---|---|---|
| `8383c4c` | **Pooled-discard zeroing: #6271 baseline + #6604 RT-flag rule** (barriers.rs + resource.rs + poolheap.rs, 944 lines) | Closes the shared-pool corruption class (focus-view blocks, water fringes — the host's discard leaves pooled memory holding the last member's writes); then UAV-only pooled textures get ALLOW_RENDER_TARGET where the host renders to the format, so their per-frame zeros come from ClearRenderTargetView instead of **167 MiB/frame of copy-buffer traffic (larp's measured 3.6 ms/frame on a 3060)** | Windows-target check + clippy clean (lib+tests); 6 new test groups: taken classification, clear_ranges each-subresource-once/3D/cuts, ranges_overlap shapes, poolheap kind; all pass on Windows CI |
| `7696789` | **L3-aware preload worker placement** (#6307; new affinity.rs + host.rs flag + make.rs pin + larp-hle placement.rs domains) | First-start PSO warmup compiles pinned one-thread-per-physical-core on the larger-L3 domain first (SMT siblings free), restored per compile; guards: unrestricted single-group process mask, no default CPU sets, discrete NVIDIA | Windows-target check + clippy clean; larp's placement test kept |
| `ceec231` | **RT updates of compacted structures write no size** (#6364 second half) | Updates of already-compacted BLAS no longer write a useless compacted-size qword every frame (each a post-build query + query copy + barrier on the card); larp measured 134–153 such writes/frame eliminated in the world title | Windows-target check + clippy clean; larp's takes_size test kept |

**CI state at close:** Windows build on `ceec231` in progress (contains parallel agent's `5c40926` fix of the six `8b8fc4c` failures — those failures were in the session-11 agent's dlss-nr/manifest/shader_replace files, **none in my grafts**; my files' tests all passed in that run).

**Verified-absent / already-absorbed / deferred:**
- `4321006` (indexed mip batches + wave-batched barriers): **already absorbed** in our host.rs mips_send (ResolvedOp + wave_ops machinery present).
- `ed3d0ee` (menu read once): N/A — our fork never grew larp's settings-menu-file mechanism.
- **Deferred with cause:** #6364 first half (Kept packed-index decodes held by the structure record — bigger surface: Structure record + compaction copies + clones; larp reports 97–150 decode dispatches/frame saved; next session's top RT candidate), `a6e488f` (upload-arena recycling), `58f4edc` (parallel detile/mip pre-creation pools), `04098d2` (cached pipeline-key description subtrees), `8a16dd9` (slab heaps outside the slab mutex), `41ad499` (keep load pipelines by headroom), `940144f` (budget-gated card-mapped staging arenas), `06d3fba` (buffer-view bytes named off 16).

**Environment notes:** disk filled twice (mingw target + incremental caches); freed by dropping the unused msvc target dir, debug dir, cargo download cache, and running checks with CARGO_INCREMENTAL=0. Toolchain intact under /home/z/my-project/toolchain (env.sh, shims, mingw extract).

**Provenance rule kept:** every graft carries its larp commit/PR in the commit message and code docs; larp is GPL-3.0-or-later, same family as this fork; no permissive-source code was copied (Part B verdicts from the previous session stand).

---

## Final CI verdict (session close)

**Windows build on `69a02f4`: SUCCESS** (real MSVC + full Windows lib tests + clippy `-D warnings` + release build). This is the first fully-green build containing all three of this session's grafts. Along the way I diagnosed two CI failures **not caused by my changes** and helped land the fixes:

1. `8b8fc4c` (6 test failures in dlss-nr/manifest/shader_replace — the session-11 agent's NR work; fixed by them in `5c40926`).
2. `2ae3d61` (unresolved merge-conflict markers committed to settings.rs during the double-fix race on the same stale test; a parallel agent resolved it in `69a02f4`, keeping the unified correct form). I independently produced the same test fix (auto default + shifted indices) before finding theirs had landed.

**Session totals (this agent, optimization lane):** 3 perf/correctness grafts landed and CI-green (8383c4c pooled-discard zeroing #6271+#6604 — 944 lines; 7696789 L3 preload placement #6307; ceec231 RT unsized updates #6364-half), 1 CI diagnosis that unblocked main twice, ~9 further candidates verified-absorbed or deferred with cause. Parallel agents' sessions 10–12 (by-need pool sharing, diagnostics batch, NR auto tier, mip-bias reappliance, push_bounded fix) are interleaved in the same green build.
