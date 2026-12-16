# Upstream Session — 2026-12-17 (Session 23, issue-driven v0.7.6 absorption + race reconciliation + CI-red repair)

Protocol: upstream PR & issue triage/fix/merge per the integration brief,
driven by the fresh upstream issue harvest. Upstream: skuza-oss/vodka at
0f331e0 (v0.7.6, released 2026-12-16T01:11Z — this fork sat one release
behind at the v0.7.5 core). Environment rebuilt from a fresh sandbox:
rustup 1.98.1 + x86_64-pc-windows-gnu target, mingw (gcc/g++-posix) and
mingw-w64-x86-64-dev CRT headers extracted from the debs into
`mingw/root`, Microsoft's official Linux dxc 1.10.2611 via `DXC` for
`apps/larp`'s shader build script, win-check + targeted `cargo check
--target x86_64-pc-windows-gnu --tests` as the local gate.

## Phase 1 — the fresh harvest and its clusters (the "100s of reports" pass)

All 1677 open issues + 944 open PRs of skuza-oss/vodka harvested with
bodies and form-parsed specs (`launcher.log`/`crashes.log` attachments
marked); comments pulled for the deep-dive set (anchor issues + the top
of each cluster by community confirmation). Strict platform classifier
per session 13's rule (reporter's own hardware in title/spec lines only):

| Cluster | Eligible | Fresh (>= 2026-12-15) | Anchor evidence |
|---|---|---|---|
| crash | 444 | 60 | #1739/#715/#165 device-removed family, #931/#2824 0x80000003 asserts |
| memory | 148 | 31 | #3519 VRAM creep (13.5/14.3 GB, pressure 0), #3416 VRAM out of control, #1445 creep |
| graphics | 95 | 8 | #2148/#2220 black squares, #3270/#3417 RT reflections (0.7.5-0.7.6) |
| low-fps | 82 | 11 | #488 CPU-submission bound, #2380/#2406 version regressions |
| stutter | 68 | 11 | #3541 periodic 1-2 s drops after sleep, #2832 highway stretch |
| freeze | 63 | 4 | #1896 driving stalls (88c — the tracker's top report) |
| high-usage | 14 | 4 | #3464 FG 95-100% CPU (D3D12 Background Threads), #3038 |
| launch-error | 24 | 3 | #1741 pipeline compile crawl, #676 prewarm hang |
| excluded (AMD/Arc/Platform) | 317 | — | per the strict title/spec-line rule |

All 18 tracked HIGH-VALUE items from UPSTREAM_PROGRESS.md re-verified
still open. Deep-read findings that seeded the waves: #1896's
`launcher.log` pins CPU oversubscription (`dstorage workers=2`,
translators `above_normal`, priority caps) — not VRAM; #3464's reporter
built and measured the fix (`SetBackgroundProcessingMode(DISABLE_BACKGROUND_WORK)`:
process CPU 91.6→68.7%, hitches 4.1-5.6/min→1.0/min, worst frame 860→154 ms,
needs Windows Developer Mode or it fails — must be logged, not fatal);
#3519's analysis shows `Streamed` ~1.9 GB while the card sits at 13.5 GB —
the creep lives in the other pools, and a stale v0.6.x dstorage cache
survives into v0.7.6 (cache delete: −1.6 GB), which is this fork's own
`FORMAT`-raise rule to audit next.

## Phase 2 — the v0.7.6 absorption wave (8 commits, landed on main 0a7f913)

| Upstream | Landing | Content | Kept / dropped / adapted |
|---|---|---|---|
| 19c68e6 #1896 | (the lane's f2294c2 after the race) | driving-stalls core, Dekker priority inheritance, decoded-cache reclaim | raced: my 8f87c34 and the lane's port both existed; the lane's tip kept, my cardmem contributions reconciled (usable_figures merged with the lane's #3546 adaptation; upstream v0.7.5's pool_milli dropped with the lane's refused_level model) |
| b3fd722 | 993cf35 | promoted-stage placeholder cache poisoning + descriptor slot hardening (black-squares family) | kept whole: the fork's weather-count machinery and taken-SRV wrapper beside upstream's bind_promoted_held/finish; the lane's 64-MRU set sizing kept (one PROMOTED_STAGE_SETS), b3fd722's 32 dropped; duplicate return_single deduplicated |
| 90aeb8f | (the lane's ecc6435 after the race) | DLSS SR released under steady RR on <=10 GiB | raced: duplicate dropped; the advisor-only API the upstream commit carried (advisor.rs, active_preset/output_size) is not carried — the fork never took the advisor overlay |
| a40d8cf | 56db39c | NVIDIA DXCache warm-map + bounded in-world non-cull PSO waits (multi-second freeze class) | kept; the fork's watchdog same-frames stall counter AND upstream's HERE_STARTS long-compile notification both feed; wait_until_ready absorbs the fork's skips_new lazy path |
| 8080459 | 5a46c64 | ultrawide alloc_near below the image (ASLR-high loads, vodka #2830) | clean port |
| db5079b #416 | e9e9e1a | SMT/hybrid CPU audio placement hardening, EcoQoS opt-out, opt-in MMCSS | kept; the fork's preload-worker placement block stays ahead of upstream's select_cores() |
| bf7b00e | 07e281e | LARP_THIN_STREAM_YIELD made opt-in after VIrage A/B | clean port (the shedding kept the fork's stronger 16T thread table earlier in the file) |
| 1280548 | c449d9a | sun-tile guard across vendors (byte-identical on this NVIDIA-only fork), build-id log, prerelease release-gate | clean port |

Every port: hand-resolved conflicts against the fork's lineage state, the
excluded-token gate clean (grep of added lines for radeon/rdna/amdgpu/
fsr/xess/arc_/wayland/x11/drm_/mesa_/macos/bsd: zero functional hits), and
`cargo check --target x86_64-pc-windows-gnu --tests` green on the touched
crates (larp-gpu, larp-hle, larp-ultrawide, larp). The Wine/vkd3d
allocator-retirement default is stripped with the platform;
`LARP_ALLOCATOR_RESETS` stays explicit-only.

## Phase 3 — the parallel-lane race, reconciled three times

The lane shared this repository live during the session and pushed ~60
commits (sessions 18–22): their own 19c68e6/90aeb8f/6fe66ca ports, the
scan-call-site repair, the #3464 SetBackgroundProcessingMode fix,
3f1f5ef's W1-W4 pieces, #3521/#2669/#2817, and the lmb #9/Legend grafts.
This lane rebased onto 855a5f5, then 156149b, then 9663e87, dropping its
own duplicates at each step (the house precedent: "duplicated with
session 8 and dropped at rebase"). Final overlap check before landing:
sun-tile/b3fd722/a40d8cf/8080459/db5079b/bf7b00e still absent upstream of
this fork — all six landed.

## Phase 4 — CI-red repairs

Main's last two Windows-build runs before the merge (#176/#177) failed
the tests job with five failures. Root-caused by reading plus a
standalone Linux harness that runs the exact Pressure logic:

- cardmem (3): the lane's own 53e1e57 landed the margin-only fix while
  this session had independently verified the same outcome in the harness
  (the plain floor hold); their fix is honored — the card-only gate is
  now unreachable in their form (`level == floor && level > 2 && floor
  <= 2`), a dead-code cleanup candidate recorded in the queue.
- dlss (1) + query (1): landed as 0a7f913's "repair the dlss and query
  tests" — the Disabled-backoff phase now sets Disabled before asserting
  it never asks the room, and the query warmup test is restored to
  upstream 3f1f5ef's own contract (the lane's "warm pool never allocates"
  rewrite breaks by design: prewarm fills to the target; their prewarm(4)
  no-op variant passes but covers nothing).
- The five stale `scan` test call sites (E0061/E0593 cascade) were
  repaired by the lane's ae23e8d in the race; this lane's twin was
  dropped at rebase. The `scripts/tests` node suite passes 9/9 on the
  merged tip (the #1 dispatch-run failure at 9663e87 does not reproduce
  on the merge).

## Verification

- Local: `cargo check --target x86_64-pc-windows-gnu --locked --tests`
  green on larp-gpu, larp-hle, larp-ultrawide, larp (dxc 1.10.2611);
  the three cardmem pressure traces pass in the standalone harness
  (including brief_budget_crossings' bounce timing); node 9/9 on
  `scripts/tests`.
- Windows CI is the arbiter: run #185 (Windows build + the tests job) on
  the merged tip 0a7f913 — verdict recorded in UPSTREAM_PROGRESS.md when
  it lands.

## Queue forward (next lanes)

- The launcher-facing v0.7.6 tail (HDR picture settings 1c0235c, the F10
  Picture/HDR&FX split bfc640e, Series S Quality default 8792e78, Perf
  Alerts f71bf6b + VRAM fit bar 164d9fa) needs the fork's launcher
  re-implementation lane, per the fork's own "different implementation"
  rule.
- Fork-side root causes with the evidence already in hand: #3519/#3416
  stale v0.6.x dstorage cache surviving into v0.7.6 (audit the `FORMAT`
  raise rule against every pre-decoder change since v0.6.x), #3464's
  Developer-Mode caveat needs launcher/PC-Setup guidance, and the tracked
  list: #2878 (dstorage output-space assert), #2897 (relay CardWait
  stuck), #1515 (Built::reuse), #576 (runaway pipeline RAM), #1999 (27
  ignored settings keys), #815 (0xC000001D graceful gate), #822 (21:9
  cursor), #832 (subrenderWorkers UI).
- Hygiene: the 28 pre-existing test-code clippy lints that only a full
  `--tests` sweep on the windows-gnu target surfaces, and the lane's
  dead card_only gate + write-only refused_level.

## Addendum — the #3519/#3416 stale-cache disposition (audited, not a fork defect)

The dstorage store's identity is BLAKE3(`FORMAT` + `bcpack::IDENTITY` +
the BC7 reading mode), and `bcpack::IDENTITY` embeds the decoder's
**source bytes** (`include_bytes!("bcpack/bcpack.rs")`) — so the
v0.7.3 fast-bcpack switch (8ae22b0) moved the identity and emptied
every pre-v0.7.3 store, as designed. `unpacked_source` changed only
before the store's introduction on this lineage (88d765f), and the
fork absorbed v0.7.3+ in one hop — the v0.6.x-cache-survives-v0.7.6
defect the upstream reporters hit is an upstream migration-window bug
this fork never inherited. Disposition: upstream-only, verified by
history; no fork code change. The VRAM-creep half of #3519 (the other
pools growing while `Streamed` stays flat and pressure reads 0) remains
in the queue with its log evidence.
