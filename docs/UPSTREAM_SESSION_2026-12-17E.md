# Upstream Session — 2026-12-17E (Session 27, launcher-red-repair + queued-PR lane)

Protocol: upstream PR & issue triage/fix/merge per the integration brief.
Environment rebuilt from a recycled sandbox (third rebuild of the day):
rustup 1.98.1 with `RUSTUP_HOME`/`CARGO_HOME` relocated under
`/home/z/my-project` (survives the sandbox recycler), x86_64-pc-windows-gnu
target, mingw gcc/g++-posix from the preserved debs, Microsoft's Linux dxc,
pnpm 11.21.0 for the launcher suite. Gates: workspace
`cargo check --target x86_64-pc-windows-gnu --tests`, src-tauri
`--all-targets`, `tsc --noEmit`, `node --test` (123/123), `vite build`.

## The inherited red: this fork's launcher was a half-ported upstream tree

The GPU-arch/VRAM-fit wave (b90fa72, upstream 164d9fa cherry-picked
verbatim) and the HDR wave (5882a08) dropped upstream vodka's launcher
source files into this fork's re-implemented launcher wholesale —
state.ts, shell.ts, paths.ts, persistence.ts, render.ts,
graphics-presets.ts, vram-fit.ts, pages/* against upstream's module
universe (./views, ./api, ../preparation, Config.linux, LinuxOptions,
Bootstrap.platform), plus an unwired src-tauri diagnostics.rs and a
platform/linux/hardware.rs. None of it is reachable from the fork's
main.ts entry, so the app ran — but `tsc --noEmit` (the check.ps1 PR
gate) carried 128 errors, and src-tauri never compiled at all (the
launcher sits outside the cargo workspace; no CI lane had compiled it
since b90fa72).

Worse, the test harness hid a shipped crash: tests/launcher-source.mjs
prepends `const state = globalThis` to every transpiled module, so the
half-port's `state.definitions.get(key)` inside the FOV/HDR/percentage
slider-save path passed every node run while throwing ReferenceError in
the real bundle on the first slider touch.

## Landed (4 commits, race-reconciled twice onto the K/26 lanes)

1. **The half-ported wave repaired and the feature landed natively.** The
   dead upstream cluster is deleted (9 TS files, pages/, src-tauri
   diagnostics.rs + platform/ — the latter carrying the excluded Linux
   launcher surface). vram-fit.ts — the channel's own dismiss/trim/undo
   semantics with its VM test contract — is kept and wired live for the
   first time through a new fit-host.ts boundary: main.ts binds its live
   state via getters; the VM tests keep resolving `state`/`views` on
   globalThis with imports stripped, so budget.test.mjs runs unchanged.
   The fit is surfaced three ways: a `config_fit` Tauri command (the same
   Rust evaluate_config_fit the CLI pre-flight uses), a read-only
   `Approx. VRAM fit` line in the Play facts bar, the tested hint
   (Trim to fit / Undo / dismiss, localStorage-backed) on Quick graphics,
   and the segmented meter on Settings → Graphics. budget.ts's linux
   pins merge and NR gate are stripped with the platform. tsc 128→0.
2. **vodka PR #3438 + #3512** (adapted to the flat process.rs/pcsetup.rs):
   the preparation checkpoint pairs the last published count with the
   failed child's own stderr fault site; the WHEA-Logger check (events
   18/19/47 over 7 days, wevtutil's locale-independent XML form) joins
   PC Setup, and a 0xC0000005/0xC000001D exit in the same day as logged
   CPU/RAM machine checks gets the reset-BIOS hint after archive_hint.
   All four user-facing strings in all 13 locales (upstream's own
   translations), the counted one through backend-text.
3. **vodka PR #3492**: every device-removal failure header now leads with
   the queried HRESULT and the adapter's PCI IDs (captured at creation —
   no driver query after device loss), localized descriptions flattened
   to one line; the launcher parses the structured prefix first and
   names DXGI_ERROR_DRIVER_INTERNAL_ERROR (0x887A0020) in the Play
   notice. Upstream's crash-card serialization half does not apply (this
   launcher has no crash card); the engine half is whole.
4. **CI-red repairs**: the K lane's scalar-load test imports trimmed
   (-D warnings tests job), and this session's docs commit resolves the
   `<<<<<<<` blocks the 26-lane rebase left inside UPSTREAM_PROGRESS.md
   and PROVENANCE.md (both rows kept, #3698's K/26 race counted once,
   totals 96 / 1046).

## Race bookkeeping

The K lane (Gimzzy/Legend shader family) and the 26 lane (issue+PR)
pushed twice during this session; both rebases replayed clean. Absorbed
by them, removed from this lane's queue: #3623 (RT-tier≤1.1 empty-TLAS
bind), lmb mip priming (already-present verdict from session 25 was
overtaken by their 5794723), Legend a3be0e2 + 35699f9. Their #3698 NaN
bias raced itself (K's 1e7b731 vs 26's b4a208d) — reconciled at 412bccb,
counted once in the ledger.

## Queue forward (this lane)

- #3541 engine half: in-game sleep pushes VRAM past budget (-119 MB
  headroom at level-4) and the pressure cycle never unwinds — audit the
  eviction/demotion path for a budget-negative steady state.
- #3519 engine half: Copies/Geometry pools grow ~170 MB per 11 min at
  pressure 0 with zero rejections — per-pool accounting lines to turn
  in-diagnosis into attributable (Streamed releases fine; the trim is
  pressure-driven only).
- #3416, the in-diagnosis crash cluster (#3554/#3552/#3534/#3530/#3509/
  #3489/#3387) — DRED-based retests need Windows hardware.
- Legend 2188da1 remains un-borrowed from the original fidelity list
  (d382253/1d9684a formally deferred by the borrow lanes with reasons).

## Second batch (same session, continued)

- `f6b171f` — **#3541's Geometry-class unwind**: the pieces' whole-buffer
  retirement answers card tightness (5 s → 1.5 s while figures' used +
  reserve reach the target — the same tightness the kept-mip trim uses).
  With the budget-floor-4 pressure + sticky hold + near-thin + kept trim
  + idle sweeps, every unwind path the #3541/#3519 analysis found silent
  now answers; the attribution datum has been on the summary line since
  #3630. Both issues leave in-diagnosis pending a reporter's retest with
  the new build; the threshold's branch is pinned by unit test.
- `03cc02b` — **16B's lost a7da2b4 recovered**: 25 runtime-only knobs
  registered on the warm manifest, every one re-verified by its read site
  (the manifest otherwise hashes every unregistered LARP_* var, so one
  LARP_FG_PACE_MADE A/B cost a full pipeline recompile plus a second
  cache copy). 16B's denormal flush (6086998) was verified already
  in-tree (placement.rs FTZ_DAZ, LARP_DENORMALS=keep) — no commit needed.
- `cea8cad` — **16B's lost frame_report.py recovered**: the frametimes
  analysis side with fgcadence's own hitch definition, ten-frame-bucket
  1%/0.1% lows (n/a below, never a guess), nearest-rank percentiles and
  the --compare A/B table; 12 unittest cases.

### Dispositions this batch (two-read rule, evidence cached)

- **#3416** (VRAM out of control since 0.7.6, RTX 3080): already-fixed by
  design, upstream-only. The reporter's own resolution — deleting a cache
  freshly built on 0.7.5 — pins the root cause to the upstream 0.7.6
  migration window that did not invalidate pre-0.7.6 dstorage stores.
  This fork never inherited the window: the store identity embeds the
  decoder's source bytes (include_bytes of bcpack.rs), so any decoder
  change empties every earlier store by construction (session 23's
  addendum audited the chain; verified again here).
- **Legend 2188da1 (G09 sun-leaf alpha)**: deferred with a sharpened
  reason. The commit modifies Legend's own twenty RTShadowTrace32*
  replacement sources; this fork's shader-replace pack carries none of
  them — its RT shadow tile took the Gimzzy 32-lane-halves lineage
  (4e816e1, 39dd3c0). Porting G09 would first require adopting Legend's
  twenty-shader base pack wholesale: a cross-lineage swap that needs
  on-title A/B before it can land. Recorded beside the borrow lanes'
  deferrals of d382253/1d9684a.
- **16B recovery status**: denormal flush — already in-tree; runtime-knob
  registration — landed (03cc02b); frame_report.py — landed (cea8cad);
  still open with their recovery descriptions: the warm-start preload
  card ceiling (164cbb0), the launcher safe start after device removal
  (db849fe), and the launcher crash-dump activation (b33a54d). The
  launcher clippy baseline (1214a30) is superseded by this session's
  src-tauri compile repair.
- **Hygiene (22-lane's candidates)**: the card-only dead gate and the
  write-only refused_level are both already resolved in-tree by the 22B
  margin-only fix — refused_level is read in step()'s unwind rule; the
  old dead gate form no longer exists. Verified, no commit.

Token handling per protocol: env-only, rotated by the operator after the
session.


## Third batch — 16B's lost seven, fully recovered

- `0e3a4bf` — **the safe start** (db849fe): a Play that ends in the
  device-removed family (0x887A0005-07) arms a one-shot marker; the next
  Play consumes it at read and runs frame generation off for that single
  start, telling the player. Near misses never arm it; the registration
  of LARP_FRAME_GENERATION (03cc02b) keeps the safe start from wiping the
  warm manifest.
- `73f3d10` — **the preload card ceiling** (164cbb0): the drawn
  keep-list stops at six tenths of the card's budget — strictly below
  the copies' four-fifths may_place band — with the resume interlock
  requiring both floors, and preload_card_stopped on all three progress
  lines. The 6/10-vs-4/5 algebra is pinned at the exact byte.
- `a40307b` — **the crash-dump activation** (b33a54d): every Play and
  Shaders run sets LARP_LOG_FILE (<data>/logs/{play,shaders}.log, the
  runtime truncates per start) and LARP_CRASH_DUMP_DIR (the same folder,
  pruned to the newest five dumps); a failed run that wrote one names it
  in the notes. Both variables join the launcher's managed keys.

With these, session 16B's lost seven are all accounted for: four
re-landed by this lane (the manifest knobs, the measuring stick, the
safe start, the ceiling, the activation), the denormal flush verified
already in-tree, the clippy baseline superseded by the src-tauri compile
repair, and the #3028 piece re-landed by session 19 as 60e65c3.

Race bookkeeping: the K/26 lanes pushed twice more during the batch
(#3680 detile arenas, #3686 sparse retention at maximum pressure,
#3687's full cursor-sweep half, #3688's post-release mip trim, #3699's
split, #3679's 8 GB mode, the #3623 ray-query refinement) — no overlap
with this lane's files; both rebases replayed clean.
