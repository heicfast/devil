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

Token handling per protocol: env-only, rotated by the operator after the
session.
