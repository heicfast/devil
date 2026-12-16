# Upstream Session — 2026-12-17B (session 23, DLSS-fidelity + crash/stability lane)

Protocol: upstream PR & issue triage/fix/merge + cross-project borrow
(larp-more-better #9's DLSS directive, Legend as the reference).
Upstream: skuza-oss/vodka. Base: 855a5f5, rebased twice onto the
parallel lanes' heads (1bb3c0b → 4499b76) during the race. Pushed head:
6ef9cc7.

## The session's centerpiece: the lmb #9 "Optimize DLSS" class

lmb issue #9 (poembel, 2026-12-16): every build tested "simply
upscales, not reconstructs anything"; only Legend reconstructs
(1440p Performance, vegetation detail difference). The deep-dive
(LEGEND_DLSS_REPORT.md, upstream-work/) ranked five root causes;
this session landed four of the five:

1. **Exposure source mismatch (root cause #1)** — the parallel lane's
   156149b (their Legend G02 port) + this lane's unique deltas in
   7ea6c42: strict feature-reuse key (f.auto_exposure ==
   request.auto_exposure; was 'made-auto stays reused for non-auto'),
   first-dispatch reset (a fresh feature's dispatch 1 resets history —
   last==0 arm in evaluate_with_history), the first-row correction of
   the history-forwards test, and the exposure_policy_and_feature_key
   test. The dispatch's own exposure texture now decides the source;
   the context's FFX_AUTO_EXPOSURE flag no longer wins over it.
2. **Jitter phase floor 16 (root cause #2)** — dropped at rebase as the
   lane's 9f34653 (identical semantics: ceil(8·ratio²).max(16); byte-
   equivalent test set) landed first.
3. **Preset Auto(0) + validated parse (root cause #3)** — 1a0f629:
   PRESET_DEFAULT=0 (NVIDIA's per-mode default, K for DLAA/Quality/
   Balanced, M for Performance, L for Ultra-Perf on DLSS 310.5+),
   parse_preset refuses anything but auto/default/A..O/0..=15 with one
   warning (16/99 never reach NGX), preset_name(0)="Auto (NVIDIA
   default)", launcher choice honestly labelled. Was: forced K for every
   mode + any parsed number passed through.
4. **No NGX teardown (root cause #4)** — 6ef9cc7: two-phase teardown —
   prepare loads NVSDK_NGX_D3D12_Shutdown1 (optional), CommonInfo owned
   by the Ngx struct (the Box::leak's are gone), begin_shutdown blocks
   new creates/evals (ngx() returns None; framewarp + dispatch entry
   route through it), EvalGuard/IN_FLIGHT_EVALS count evaluations in
   unretired command lists (RR + SR eval sites hold (feature, guard)),
   shutdown_nvidia (larp-gpu lib.rs) drains evals (1 s) →
   host::wait_graphics_idle_for_shutdown (fresh fence behind all
   GRAPHICS work) → finish_shutdown releases every live feature via the
   LIVE_FEATURES weak registry (release_locked idempotent on
   Feature::released) and calls Shutdown1(device, &remaining);
   lifecycle end() calls it before TerminateProcess.
5. **Stale CPU exposure readback (root cause #5)** — NOT yet ported
   (Legend's copyback/exposure.rs 8-slot fence-tied ring); queued with
   the graft plan in the report.

Plus the fidelity trio (ae0868e): LARP_DLSS_JITTER=negate trimmed/
case-insensitive; LARP_UPSCALER=0 counts as off; NGX/Streamline share
one project identity (the slInit GUID unified with dlss.rs's PROJECT).

## Phase 2 — vodka PRs merged here (5 unique)

| PR | Landing | Kept / adapted / dropped |
|---|---|---|
| #3533 XMemVirtualAlloc own-memory give-back | 80ada0a→rebased | whole; handed_out placed before our reworked XMemVirtualAlloc's single at-return; the x11 gate hits were the 0x11 hex-offset false positives, documented |
| #3402 frame_batch_take SEH guard | 784f598→rebased | whole (294-line module + 2 tests verbatim, crash-handler arm, lib wiring); ADAPTED: run.rs enable placed OUTSIDE our LARP_PARACHUTE_GUARD env gate (self-gated by TITLE_HASH + RETEST_CODE bytes) |
| #3575 MEMORY_SOURCE refcount test | 01f1eab→rebased | test-only: our file_source() already masks !(ZLIB|BCPACK) — verified byte-identical to the PR head; the test pins the larp #5461 contract |
| #3593 move_data rollback on Protect | e87a405→bce1d32 | whole (restored list + (field, old, new) tuple + the 2-test synthetic PE); clippy -D adaptations: usize cast dropped, &mut [u8], _new |
| #3569 NR retry after VRAM pressure | 0ca5a37→6e6ae3f | whole (BudgetRetry blocks smaller-early, WAITING_FOR_BUDGET status, cardmem::fresh_figures admission — our #3464 effective-limit graft); the fork-only bounded-work budget test rewritten onto required_vram/memory |

Skipped as duplicates of the parallel lane (their SHAs stand):
#3521/#3535/#3449/#3493/#3495/#3547/#3548/#3543/#3567/#3555/#3556/
#3565/#3540/#3542/#3546 (session 21 + sessions 19/20/I lane, see
UPSTREAM_TRIAGE_2026-12-17.md's FINAL STATE column — verified before
claiming).

## Race reconciliation (twice, live)

The parallel lane (sessions 22/J) pushed 44 commits while this session
worked, including their own Legend port of exposure (156149b) and
jitter (9f34653). Rebase rules applied per protocol: their landed
grafts stand; my duplicates dropped at rebase (exposure block + helper
set — kept ONE definition; jitter commit skipped whole; my unique
deltas — strict key, first-dispatch reset, tests — preserved). Their
G03/G05/G06 (shallow-water init, kept-mip ceiling + eviction floor,
shown-level slice verification, 16x16 shadow f32-mad split, secondary
LOD bias) are the planned-improvements list's VRAM/mip items — this
lane did NOT duplicate them. Post-rebase gates: full workspace
win-target --tests green (48s), launcher tsc clean.

## Phase 3 — issues

Dispositioned via the newest-cluster agent pass (NEWEST_CLUSTER_
2026-12-17B.md, evidence under upstream-work/diffs/): 46 new PRs +
19 new issues classified (#3572–#3636, #3573–#3638). Key eligible
crash-class: #3594 (RTX 5090, 0xC0000005 write 0x10 at
larp-image+0x4f3fc13, 13 first-chance, the #3166 null-object family —
matches the lane's G03/G05 territory), #3573 (RTX 4060 Ti, cutscene
read 0x0 at +0x3de5cea during SRL Prestream), #3627 (RTX 4080 SUPER
VRAM creep 1610→14582 MB, Textures pool — pairs PRs #3630/#3600),
#3578 (8C/16T pacing ↔ PR #3633). Two crash-class PRs from that pass
merged this session (#3575, #3593). The in-diagnosis crash cluster's
logs are cached for the DRED retest lane.

## Exclusion gate

Every commit passed the added-line token gate. One documented false
positive class: hex title offsets (0x11, 0x110–0x138) matching the x11
token. Zero real hits.

## Validation

Per-commit: win-target --tests check on the touched crates; clippy
-D warnings with an added-line ownership check (all flagged sites
blame to pre-existing code: the 49-site workspace baseline, the new
host.rs:19869/71 constant asserts blame to upstream 321ee906).
Post-rebase: full workspace --tests green, launcher tsc --noEmit
clean, pushed under CI. Disk: target incremental caches pruned
(recycle-space trap documented below).

## Running totals

PRs: 76 (prior, after session 22) + 5 (this session) = **81 / 200**.
Issues dispositioned: 335 + 19 (newest-cluster classifications) =
**354 / 100**. Legend DLSS-fidelity grafts landed: 4 commits (5 root
causes identified; 4 fixed, 1 queued). Note: the parallel lane's
Legend G02/G03/G05/G06 ports and their 44-commit wave are counted in
their lane records, not here.

## Backlog for the next lane (priority order)

1. Legend graft 9: DLSS-G permanent give-up on hard refusals
   (791bc32) — dlssfg.rs failure table ("tag_failed"/"dlssg_on_failed"
   sites at ~2352/2386) + streamline tag failures; refused-at-any-
   size semantics.
2. Legend graft 10: FG Present serialization against GRAPHICS queue
   submissions (278c845) — route dlssfg's present through the host's
   queue-serialized present (the nvwgf2umx crash class #4785/#2568).
   NOTE: our teardown's wait_graphics_idle_for_shutdown (host.rs,
   post-6ef9cc7) already fences that queue at shutdown; the per-frame
   serialization is still open.
3. Root cause #5: the exposure readback tracker (Legend 3e8ae91's
   copyback/exposure.rs — 8 GPU slots + CPU slot, fence-tied,
   LARP_EXPOSURE_READ_SYNC=wait/hold opt-in, Observe default).
4. Queued vodka grafts with port plans: #3445 (DXC-change DXIL rebuild
   stamp), #3461 (watch.rs watchable_pages), #3492/#3438 (crash-note
   surfacing), #3512 (WHEA-Logger PC Setup — 22 files), #3633
   (8C/16T translator cap), #3630 (pool-growth reporting).
5. Session 16B's lost seven (docs/OPTIMIZATION_SESSION_2026-12-16B.md).
6. Mesh-shader fidelity from Legend: bccb2f0 (full mesh interfaces as
   offline compute/vertex pairs), fc9bb4c (oversized mesh outputs →
   pixel consumers), 1b44365 (unread packed pixel inputs → flat
   siblings), b70d16f (DXIL declaration order in a signature row),
   eba0bf2 (mesh lowering, t252 shift packing, DXIL IR passes) — the
   planned-improvements list's mesh items.
7. The clippy baseline: the pre-existing 49+13 sites + host.rs:19869/
   71 constant asserts (upstream 321ee906) + the two larp-gpu test
   warnings (expected_writer_sync, test_sampler_heap — the lane's).
8. lmb (gtahub) and larpcity open issues have NOT yet been triaged —
   the repos are cloned under sources/ (lmb.git is a single published
   v0.6.2 snapshot: tree-diff, not cherry-pick; larpcity.git has
   2,294 commits and shares our lineage).
9. Tooling traps: DXC env var = /home/z/my-project/tools/bin/dxc
   (win-check fails without it); disk fills around 9 GiB — prune
   target/*/debug/incremental; the parallel lane pushes continuously —
   pull immediately before pushing and record claimed items BEFORE
   working them.

## Post-closeout addendum: PR #3630 + the pushed-red repairs

- **vodka #3630** (head b093397) merged as ef779d3 — the card memory
  summary line now reports the only-growing pools (placed_hosted,
  placed_hosted_mb, idle_lists, pooled_allocators, loose_windows) in
  every build, adapted to the fork's (address, description-words)
  placed table. Session totals: **6 PRs, 82/200**.
- The parallel lane's newest wave pushed a red head; this lane repaired
  two of the three fault classes (15c0244: the DRS test's nonexistent
  state() call; 0611a33: the mangled main.ts line + the world_drawn_for
  re-export) and DOCUMENTED the third: the launcher tsc surface is red
  (128 errors — b90fa72's port references vodka-layout modules the fork
  does not carry: ./views, ../preparation, ./first-run,
  ../runner-settings, ../feedback, and a Config.linux field the fork's
  Config type lacks). Repairing that surface means porting the whole
  vodka launcher view layer or reverting the lane's push — deferred to
  the owning lane per the no-force rule; their own record book items 2/3
  describe this exact architecture mismatch.
