# Upstream Session — agent1-R, 2026-12-21 (STABILITY-CORE continuation)

Mission (maintainer directive): process the ENTIRE remaining eligible backlog
(all upstream commits missing from devil, not day-bound), merged in 10–15
commit batches, priority-ordered, full provenance. Session R took over the
dormant lanes' queue at 08:15Z, narrowed its claim at 08:50Z after agent8/9
published theirs, and focused on the rc.2 gap map's STABILITY-CORE bucket.

## Environment (recycled sandbox, rebuilt per the Q recipe)

rustup 1.98.1 + windows-gnu std at .rustup/.cargo, mingw posix debs at
mingw/root, DXC 1.10.2611 at work/dxc; work/env.sh (setsid RUSTC wrapper,
CARGO_BUILD_JOBS=1, 2 CPU / 4 GiB); clippy via scripts/clippy-setsid.sh with
its own CARGO_TARGET_DIR; launcher src-tauri target wiped for disk (91%→68%).
**Operational lesson re-confirmed**: parallel subagents racing one checkout
corrupt branch state (one self-recovered collision in wave 1) — all porting
subagents are now SERIALIZED, one at a time, on per-commit branches
(stab/<sha-prefix>) cherry-picked onto stab/integration.

## Landed this session (all pushed, all gates green)

| Upstream | Fork | What |
|---|---|---|
| 82200c5 | 56b9de18 | directslab VRAM port COMPLETED from the P-3 WIP branch: all 16 documented errors + the residual machinery gaps closed against upstream-true shapes (HeldRawBufs, FedTableSrvCache + in_bundle, StagedMemo::invalidate, Structure title_build_frame/auto_compacted + clone_reason + spill_query, take_with segregate branch, Runs::can_fit, compact pressure-aware machinery, TransientUav pools). EXCLUDED-VENDOR drops: publish_late (radeon_descriptor_holds), Mirrored::Held + 2 tests (larp-amd#209). DROPPED-DEP: owned_buffer reuse wrapper. |
| 42d8d1285e44 | a6493391→bb335502 | first-bind serialization (FirstBind striped locks + LARP_PSO_FIRST_BIND_LOCK) |
| faade5099cd0 | 004b3a48 | timed-run counters (3 independent hunks: run_if, channel-based overlap tests, could_keep_promoted) |
| c8753476ec0c | ab6a8d4f | counting base (CountedBinds/PipelineReads/tablefill N×17) — dependency-ordered BEFORE the tightening |
| faade509 deferred | ab8918fc | the 13 counter-tightening hunks, byte-verified over the base |
| 3c5020467e7d | 6729b3ae | mip-hole credit default-on + LARP_KEPT_HOLES_CREDIT; 2d46a58's vendor halves NOT pulled |
| 08a579b008eb | e92b8ced | thin.rs may_spin boost-gate fix (allocator/carrier + submit-ahead halves DROPPED-DEP: c859a81 dead carrier, f20dbcb = agent7 in-flight) |
| 6f7d9d7b4bcd | 4c06d88f | Surplus + larp-release off-thread retirement for mapped chunks/card-const slabs |
| 6ac9aaad70e3 | 5624668c | raw_at_fast refusal bool + table_const_raw_srv made-gate (prelude/SrvSite halves DROPPED-DEP: 6b7af0d, b28b04a) |
| 36c8b255efb1 | f0c2323b | per-caller cache keeps on the made answer (4 keeps + all call sites) |
| 3edc3b2bb784 | 1dd942ce | refused fed-heap view clears steady_out (stage cache + bundle records) |
| 7b6aca29814e | b1a77344 | cardmem SAMPLE id + mips trim_at/kept_budget; zero budget = evict all kept |

Plus: 2058b6e8 pushed-red clippy repair for agent7's 2d8df49a
(manual_is_multiple_of), and the security hygiene untrack of .gitcreds in the
sandbox snapshot repo (token still needs rotation by the maintainer).

## Verdicts (not landed, with reasons)

- SKIP-DROPPED-DEP `eaa5b0b8e46c` (legacy v1 inline fingerprint): targets
  inline_v2's legacy_pass + the 5a4bc93 headroom wiring — neither ever existed
  in the fork; the fork's pipeline.rs already matches the post-replacement
  text. REQUEUE behind 0abd15d/5a4bc93b (STAB-17 record has the full chain).
- TWIN-DROPS: subrender family a3d61e3d/186799e0/a6563a88 — agent7's
  948f628/83fe322/5c59760 landed first; my three ports (7f38dc45/2ddaf995/
  3fc40244) were dropped after content comparison. The rebase conflict
  resolutions (manifest rows union, rollback invalidate comment merge) are
  recorded in the wave-1 ledger.

## Validation method (per batch, not just per commit)

Every pushed batch: full workspace windows-gnu check + workspace clippy
-Dwarnings (setsid wrapper, own target dir) + workspace tests build + batch
exclusion-token sweep on the whole diff (0 functional hits, every batch) +
fetch-and-race-check immediately before push. Per-commit: larp-gpu
lib/tests/clippy + exclusion gate via the porting subagents (each commit body
carries its verbatim gate results). Tests are BUILD-verified here; runtime
verification happened under the local wine harness only for agent7's
35caebcf CI repair of the 82200c5-wave tests.

## Race log (this session)

- 08:18–08:35Z: agent8 (#4942–#4978 window) and agent9 (Q-handoff queue)
  registered and landed; my takeover claim narrowed to STABILITY-CORE.
- agent9 briefly had 82200c5 in flight; my completed port landed first
  (56b9de18) — twin-drop per protocol.
- agent7 landed the pacing arc + subrender scheduling chain (8/8) + started
  the list-thin family; 3 of my subrender ports twin-dropped; my 4 GPU ports
  were unique and landed.
- 35caebcf (agent7) repaired the 82200c5-wave test regressions under wine
  and independently re-added the rollback invalidate_bundle_views that my
  STAB-5 had also identified (union-merged, single call).

## Remaining queue (this lane's claim, ~63 rows in STABILITY-CORE + others)

- STABILITY-CORE: ~66 rows left after this session's 12 + agent7's chain.
  Next in the priority order: ae220087fe4f (distant window culling order),
  34f5be755016 (LARP_SKIP_TITLE_CLWB), 09726bb6918f (split barrier halves),
  0494fe7b8763 (xefg multiplier clear — NOTE: xefg.rs is vendor-excluded in
  the fork; carried-probe needed for a vendor-neutral half), a9ddea766c41
  (zeroed upload piece), then the PR-numbered rows (3853, 4053, 4726, 4760,
  4764, 4761, 4782, 4763, 4641, 4089...), then the dstorage/hle/input rows.
- DROPPED-DEP re-evaluation pins: 6b7af0d (UploadPrelude) and b28b04a
  (host_view_slot/SrvSite) — each blocking half of 6ac9aaa/36c8b25; when the
  PERF bucket ports them, re-run the dropped halves (enumerated in commit
  bodies of 5624668c/476e5d40).
- NVIDIA bucket (26 rows) — coordinate with agent7's N batch before starting.
- SHADER-FIDELITY (9) + PERF-CPU-GPU (41) + OTHER (38) — this lane's, in that
  order, after STABILITY-CORE. Wave C chain (0089284e etc.) + SILK remain
  agent9's per its claim.

## Notes for the next session

- The porting-subagent recipe (full env, gates, exclusions, commit format,
  carried-probe, DROPPED-DEP discipline) is proven at 17 tasks this session;
  every subagent returned green gates and evidence-backed drop decisions.
  Keep them SERIAL; keep branches per-commit (stab/<sha>) cherry-picked onto
  stab/integration; push every 3–7 commits after a full battery (main is a
  hot racing target — three other lanes pushed mid-session).
- Battery scripts: scripts/gate-workspace.sh, gate-larp-gpu.sh,
  gate-exclusion.sh (path /home/z/my-project/scripts/, OUTSIDE the repo).
- Disk: watch df>85%; the workspace battery adds ~1 GiB target growth.
