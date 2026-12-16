# Upstream Session — 2026-12-17 (Session 25, wave-2 absorption + fork-side root causes + the main-red chain)

Protocol: upstream PR & issue triage/fix/merge per the integration brief,
the lane after the DLSS-fidelity lane's session 24. Local gates: full-workspace
`scripts/win-check.sh` (zero errors, zero warnings), per-crate
`cargo check --target x86_64-pc-windows-gnu --tests` under both feature sets,
`node --test` 9/9. Windows CI (push on main) is the arbiter; landed as the
fast-forward `6f6c867..3e6fcf0` (PR #2 closed with it).

## Wave A — vodka absorption (the session-21 queued set)

| Source | Landed | Kept / dropped / adapted |
|---|---|---|
| vodka `0f331e0` (VRAM alert pressure gate + 180s cooldown) | `33066e6` | **unioned with the lane's RT-fit diagnosis** (77f5457): `VramFix` gains a `RayTracing` variant with the highest priority; the lane's "RT does not fit" strings kept verbatim for it; the lane's 912 test arithmetic (87.5% share fired no path under any threshold — red on their own tip, hidden by cancelled runs) repaired to the merged thresholds while preserving intent. `LARP_VIEW_STRIPES` joins RUNTIME_ONLY (the knob is real: renderopt.rs). Footer stays "F10 -> Perf Alerts" (this fork keeps that row on Picture). |
| vodka #3461 (8360875 + 498d54a) | `1add46c` + `24d07c4` | write-watch page intervals allocated only after physical views are filtered (deterministic query order, retries preserved); 498d54a is upstream's own mojibake repair, taken for byte-faithfulness. The #3307/#3314 CI prerequisite commits (linux launcher tests, tauri shortcut TEMP fixture) dropped with cause per the session-21 split verdict. |
| vodka #3445 (ed1bdbf, 9b5fd64, 098a767, 680dcdf, d6c8af9, cf152dc) | `c48f71a..6a6d258` | the DXC-switch DXIL rebuild stamp: compiler identity (`dxc --version`) pinned outside the shipped dir under the build lock; a switch invalidates every replacement output before any is replaced. Adapted onto the fork's richer view-heap dual-variant build machinery (1M/2M + nvidia-od -Od staging). **Both v072 pins recomputed for this fork's tree** with a standalone Rust harness (blake3 1.8.7) validated byte-exact against the fork's own pre-PR combined digest (`5fc67a35` @ 55dde58). That validation proved the pin had been **stale since 515942c** (the Legend d1b2ab5 adaptation changed sun_leaf_alpha.hlsli without updating it) — `replacement_inputs` now passes again. |
| vodka #3533 / #3569 / #3402 | (raced; the lane's b297818 / 6e6ae3f / e336afc stand) | my twins dropped at rebase with marker verification; kept only the fork-tail they did not carry: the nr status lines no longer promise FSR/XeSS upscaling this NVIDIA-only fork cannot offer (`d25b781`→`ef7...` line). |

## The main-red chain (all pre-existing, hidden by cancelled runs)

- `test_sampler_heap` orphaned since 5882a08 removed its last callers — dead in every `-D warnings` tests job.
- drs.rs `a_spiked_second` asserted a nonexistent `state()` (the lane's 5f507aa landed the same fix; theirs stands).
- barriers.rs card_copy test kept a computed `expected_writer_sync` its asserts never read — underscored as an intent variable (`5dc29b0`-series, rebased `7f...`).
- **`world_drawn_for` was never re-exported for its production caller** — main's larp-hle had not compiled since b4ea280 (the lane's c008131 landed theirs first; adopted).
- **rain.rs shipped `mod tests` without `#[cfg(test)]`** — WET/DRY/World compiled into the release binary as dead code; run 49902068784 failed "Cargo build (release, main binary)" on exactly this. The lane's 242ae4b allow-dead'ed the MappedCache scaffolding but left the tests module un-gated; `d2ab692` gates it and adopts their more precise `cfg_attr(not(test))` forms.
- texevents' diagnostics-only water test imported `water_shape` from `mips` (its super) where it lives in texevents — the diagnostics feature build was uncompilable; repaired.

## Wave C — larp-more-better (gtahub.st v0.6.2 snapshot)

- `f7d9da7`: **the 1 Hz kept-mip trim even without a release** (lmb `trim_if_needed`, adapted). The kept-mip store trims on every insertion against its ceiling, but nothing trimmed while the card sat over its budget target with no mip handle coming back — the #1445/#1687 VRAM-creep class. The host sweep now trims when `figures().used + reserve >= target`; `Store::trim` deduplicates by frame so the sweep costs one figures query at most. lmb's 30 s compaction log line rides this fork's drivercache path instead.
- **lmb's mip precreate ("priming") verified already-present**: both of lmb's sites (the detile worker's `Work::Change` and the loaded-texture path) are covered by this fork's richer `made_ahead`/`texture_maker` early-creation pool (with Full/Stopped accounting). Porting lmb's simpler direct `Maker::Thread` calls would be a regression. Disposition: not re-ported.

## Wave D — fork-side root causes (two reads each, evidence-cached)

- **#2878** (dstorage output-space assert): the reporter's anim.rpf at offset 2390646800 decodes to 334,052 bytes against a declared 327,680 — their archive differs from retail there (a clean copy decodes exactly, different digest). This fork already carries #2947's distinct `output exceeds destination` retry reason (dstorage.rs:1783, incl. the exact 327,680/334,052 test cases). Disposition: data-integrity class, not a layer defect; diagnostics carried; the title's own assert matches console expectations.
- **#2897** (relay CardWait permanent, 14 submissions unfinished, no TDR): `3e6fcf0` lands the discriminator the class never had — the relay's 5 s breadcrumb now runs in release builds (the call sites were the only diagnostics-gated part of that path), and at the bound each unfinished flight is logged with its queue fence's completed value against the value it awaits: already past it = a lost signal (the layer's to fix), short of it = a GPU that stopped mid-run (the driver's to answer for). Also repaired the diagnostics-feature build en passant.
- **#1515** (Built::reuse UAF, v0.7.0 family): audit of the current tree — `State` recycles through the single-owner `SPARE_STATES` pool behind a mutex, `State::clear` clears field-by-field in declaration order (the W1-W4-era discipline), each `SlotTable` owns its `Built` box inline. The v0.7.0 shared-mutation window the reporter's stacks imply is structurally gone; the remaining uncertainty (a detach/replay alias) needs a live repro on this tree to prove either way. In-diagnosis, surface reduced.
- **#3519** (VRAM creep, pressure 0): two reads + machinery audit. `Streamed` releases (2,029→1,553 MiB fresh-cache); the growth lives in `Copies` (+168 MiB/11 min, capped at 4/5 budget by `may_place`, grows as the world loads) and `Geometry` (+164 MiB/11 min: sparse chunks decommit on idle + whole-empty non-sparse buffers retire after EMPTY_US; freed slots reuse across buffers). The kept-mip 1 Hz trim + the 0f331e0 pressure-gated alerts land the actionable halves; the residual mid-range retention is under every existing watermark by design, so attribution on THIS fork needs a fork-side per-pool log over a session (named in-diagnosis). The stale-dstorage-cache amplification half was upstream-only (session 23's disposition stands).

## Queue forward (next lanes)

- The tracked list: #576 (runaway pipeline RAM), #539 (45 ms card waits) + #811 (deferred-list hitches), #488 (CPU-submission bound), #3541 (sleep-resume periodic stutter), #3320/#3236 (low-thread streaming), #1999 (27 ignored settings keys), #822, #832.
- The RTX 3070/3060 RT-ON anomaly: the advisor half landed (77f5457, unioned); the engine half — an adaptive per-card budget clamp for the RT path — is designed but gated on runtime A/B evidence this sandbox cannot produce.
- Crash families: 0x887A0005 (device-removed; #3530/#3509/#3489 DRED chains), 0xC0000374 (55-min heap corruption, #3554), #3256 (9 crashes at 9 sites), #3166 (13 title workers writing through a null host call during SRL prestream).
- The lane's own queue (session-J closeout) stands: Legend G07/G09/G10, #3641, #3639/#3623.

## Provenance rows this session

All vodka ports record `skuza-oss/vodka` (GPL-3.0-or-later, same lineage) in
PROVENANCE; lmb's `trim_if_needed` records git.gtahub.st's v0.6.2 snapshot
(GPL-3.0-or-later, same lineage). No new third-party files were introduced;
THIRD_PARTY_LICENSES is unchanged.
