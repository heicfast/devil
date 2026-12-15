# Optimization Session Report E — 2026-12-15 (grafts + absorption audit lane)

**Fork:** heicfast/devil · **Agent lane:** optimization/memory/FPS/NVIDIA support only
(parallel agents own PR/issue triage and their own memory fixes — `ce7a715`
working-set trim and the vodka-adapted perf batch landed alongside this one).

## A change in the source landscape, first

**`github.com/larpcity/larp` is gone** (404 even authenticated; deleted or
private to another account). The local clone under `sources/larp` is now a
frozen snapshot of its last 65 commits (through #6906, `411f3c9`); deepening
or SHA-fetching from that remote fails. Every graft below is from that
snapshot; the family's other repos (iceboerg00/larp-amd, VGLALALA/vodka-rdna)
remain publicly fetchable.

## Landed this session (each its own commit, provenance-headed)

| Commit | Graft | Effect | Validation |
|---|---|---|---|
| `323e1bb` (as `db2a6b3`) | **nvprofile refuses NVIDIA profiles of other programs** (larpcity/larp #6808, `9f27927`, GPL-3.0-or-later, adapted to this port's direct-NVAPI nvprofile) | The executable the driver has in *another program's* profile (hand-made profiles, renamed exes) no longer gets that profile's shader heap silently rewritten by `nv-profile --mb` **and by every start's `ensure()`** — the setting would change every program in that profile. `NvAPI_DRS_GetProfileInfo` (0x61CD6FD6) names the profile; only this layer's own `"larp"` profile is written without the new `--allow-existing-profile` flag (the start never opts in); the refusal names the profile and the way out; exit code 4 (distinct from 1/2/3) | Windows-target check (larp-gpu + larp app, tests) clean; CI clippy gate clean; ownership + clap tests (Windows CI); the source's ByPath lookup refinement and advisor/F10/recommend UX not ported — this fork has no such surfaces |
| `5227bbd` (as `2be3796`/`c7b26e3`) | **subrender partial hook installation failures stop startup** (larpcity/larp #6860, `20145f4`, GPL-3.0-or-later, adapted) | `recording_threads` returns `Result` and `run.rs` propagates: `MoveError::Protect` (image already partly patched) is fatal; the LIVE callback state is published only after every patch (before, callbacks ran over a half-installed image); `place_viewports` grows every allocation/sized free **before** any copy hook (the copies reach beyond the original objects — a hook placed before its object grew wrote past the old size). `place_viewports` + generic `install` live in larp-game (whose lib tests the CI gate actually runs; the app crate is bin-only) with both ported tests: the fail-injection prefix walk and the publish-only-after-placement walk. This port's LPT-scheduler path stays non-fatal as it was | larp-game host suite **73/73** (both new tests green); Windows-target check clean; CI clippy gate clean |
| `087a1a8` (as `2be3796`) | **XMA quant-step extension runs require their terminator** (larpcity/larp #6906, `d48a918`, GPL-3.0-or-later, adapted) | A subframe's saturated quantisation step whose 5-bit extension run the stream ends before a `< 31` terminator is now `Error("quant step")` instead of a silently made-up step (this port already read the final boundary chunk and accumulated each chunk once — `6c8f55f` — but accepted truncated runs). Checked/saturating arithmetic through the step, channel modifiers and scale-factor exponent (debug builds no longer panic on malformed streams). Table test upgraded to the error semantics with a 77-sentinel state check; boundary case exercised end to end through `packet()`/`read_frame()`/`decode()` (truncated packets with decoy 1-bits past the frame end) and on the direct 2-channel `subframe` call | larp-formats host suite **103/103** (101 pass + 2 device-ignored, both ported tests green); Windows-target check + clippy clean |

## The absorption audit (why the other candidates landed nothing)

Each of these was verified against this fork's tree before being skipped —
**already absorbed, under a different lineage or a stronger design**:

- `1867825` (staging-slot reclaim on thread exit): all three parts present
  — `impl Drop for Mine` returning unused slots, the weak `MINES` registry
  pruned by sweep, the registry-lock release before mine locks — plus an
  adapted hostless registry test (`the_registry_prunes_the_mines_of_threads_that_ended`).
- `ed28be4` (DLSS pre-exposure + render-size guards): `sanitize_pre_exposure`
  with test, and the `maximum[i].min(output[i]).max(render[i])` clamp in
  `feature_request` (asserted by `aligned_dlss_sizes_and_ngx_modes_do_not_depend_on_capacity`).
- `a447411` (XGameSave length-changing blobs): absorbed via the borxR
  lineage (`read_payload` with the +1 probe byte, `try_reserve_exact`, the
  length-mismatch refusal, `read_tests.rs` coverage).
- `82638cd` (copyback retention until submission): per-`Kept` `in_air` frame
  queues pushed at `sent` and popped at `ran` — the same lifetime rule by a
  different design.
- `06d3fba` (buffer-view bytes off 16): `heap_view`'s `(address - start) / 16`
  naming with the multiple-of-16 gate, plus `bytes_word`.
- `3bd1b4b` (8 GiB stream-pool headroom + thinning): the KEPT_DROPPED
  accounting family landed with Session 10's `fa438d1`.
- `58f4edc` (parallel detile/mip pools): this fork runs *sharded*
  texture-reader pools (`texture_shards`, `LARP_TEXEVENT_THREADS`, address
  sharding) and its own bounded mips `WorkQueue` with panic isolation —
  the same parallelization, arguably stronger.
- `4096bfc` (MVFG sizing/history pairs): **N/A** — this fork's FG layer has
  no MVFG generator (DLSS-only, per the platform scope), and its input-copy
  pool already validates by full resource-descriptor equality (stronger
  than the source's size-fit).

**Not applicable without a base feature**: `3297eaf` (hud_radar_group) refines
larp's `hud_layout` subsystem, which this fork never took; porting the whole
subsystem is its own decision, not this commit.

## Left for the next session, with the notes gathered

- **`411f3c9` (xmem late partial MEM_COMMIT on 64 KiB placeholders, ~1,500
  lines) — the top memory candidate.** This fork's own comment at
  `XMemVirtualAlloc` admits the gap: "committing part of such a reservation
  later would fail (the title's 23 calls never do)" — larp #6901 found
  titles that do. Late `MEM_COMMIT` on a placeholder range goes down the
  non-placeholder path and collides with the live placeholder. The fix
  (three parts: subrange commit with extent validation + write-watch
  before system-page recommit, implicit placeholder replacement restricted
  to commit-only requests, rollback machinery with the Win32 error carried)
  is a full-session graft against this 2,256-line divergence of larp's
  2,740-line pre-fix file. Diff saved in the lane's context; the frozen
  `sources/larp` clone carries it.
- **`e6a9561` (RT update-source revalidation, ~900 lines)**: this fork's
  rt.rs has its own evolved revalidate vocabulary; the source's
  `Kept<R>`/`BuildSource`/`BuildPlan` restructuring needs a real
  side-by-side before any hunk lands.
- **`940144f` (budget-gated 32 MiB card-mapped staging arenas, ~614 lines)**
  and **`a6e488f` (upload-arena recycling, ~2,128 lines)**: both sit on
  staging machinery this fork's 500-line staging.rs never grew; both need
  the base design ported first.

## Validation summary

- Windows-target `cargo check --tests`: larp-formats, larp-game, larp-gpu,
  larp app — clean (mingw, local dxc past the app build script).
- The CI clippy gate (`--workspace --lib -- -D warnings`): clean after each
  graft.
- Host tests: larp-formats **103/103**, larp-game **73/73**.
- Windows CI on the final push (`323e1bb`, atop the parallel lane's
  `0c690f4`) is the last gate — status recorded in the session summary.

**Token**: one-time authenticated use only (API checks + pushes), never
stored or committed — rotate as planned.
