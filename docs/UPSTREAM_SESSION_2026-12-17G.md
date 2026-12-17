<<<<<<< HEAD
# Session G (issue lane continuation, post-recycle #2) — 2026-12-17

Environment rebuilt from scratch after a second full recycle (libs+dxc from the /tmp mirror, 4 clones, rust 1.98.1; recipe in the session-K record). Toolchain smoke check green before any graft.

## Landed this session

1. **cf111e7 — #3544 fixed** (ryaav's own patch from the upstream thread, ported whole): 0.7.6 released the idle DLSS SR fallback whenever headroom dipped below 1 GiB; on 16 GiB cards that cycled release/recreate, each recreation a measured 235–475 ms hitch (Agellar's forensics: six SR recreations per run, each followed by a hitch warning within 12.9 ms). On a local DXGI budget ≥ 12 GiB, automatic mode now keeps the already-loaded SR until usage reaches the budget; smaller-budget rule, explicit override and prewarming unchanged. Regression test ported. Gates: Windows-target check + tests compile + lib clippy -D warnings clean.
2. **21c79ae — #2652 sub-family b fixed** (the plain-Dispatch DRED family, P0): the unconditional whole-buffer card fetch dispatched one group per 64 KiB piece with no bound — a fresh shadow copy over ~4 GiB held more pieces than one Dispatch's group limit (the compare's `add()` refuses twin spans past 65,535; the whole-buffer path bypassed it). Now split in PART groups, each chunk's constants naming its own first piece (the fetch shader's stride loop makes chunked dispatch exactly the one-run semantics). Test: chunks cover the pieces exactly.

## #3250 deep audit (diagnosis delivered, no blind fix)

Audited the entire wait/notify graph the timeline implicates: LINE_LANDED/RELAY_MOVED/LINE_MOVED pairing and the `settling` window; `relay_wait`'s done-check; `needs_wake`/`progress_waiters` accounting; `boost_owner`'s epoch Dekker ordering; `SUBMITTING` guard; fence `changed.notify_all` strictly after lock release; submitahead's RAN/GIVEN pairing; NGX::prepare timing (startup — the first-eval FFX_ERROR hypothesis is dead); Recording::wait's 2 ms timeout (every lost wake self-heals). **No missed-wake window exists in our tree.** The surviving hypothesis matches the log shape: priority inversion — the DLSS eval's `for_external → wait → claim → run_guarded` inline path runs the title render worker at NORMAL priority with no boost while all six translator workers are busy elsewhere (first-eval follows 101,541 pipeline builds + audio at priority 2). The forensics' own named next step (upstream v0.7.3→v0.7.4 present-path delta + a live LARP_SEND_AS_PREPARED=0 A/B) needs a Windows host. Handed to the owning lane with this audit; no fake fix.

## Not done this session (with reasons)

- **#3573** (P0): needs the title image's bytes to byte-verify a VEH resume site — protocol forbids a guessed guard. The symbolication assets (v0.7.6 binary in upstream-work/bin/, scripts/symbolicate_23b.py) are cached for the lane with image access.
- Remaining P1s with sketches (from the F-session doc): #3255 placement_cap (cardmem.rs:986), #3111/#3666 lighting-split, #794 entry gate, #2782 PR #2365, #2711 PR #2808, #764 PR #1123, #1339, #2068/#2580/#2762 late-streaming trio, #2185 (needs visual retest), #2254, #2445.
- Deferred borrow-queue: Legend d382253 pack, RT series (2188da1/1d9684a/8562474), larpcity fe2c716af audit. keptagain periodic trim: verified already landed by a lane (mips::trim_if_needed in sweep()).
=======
# Upstream session 29 — 2026-12-17G (post-recycle, PR + 0.7.7-issue window)

Fork base at start: 21c79ae (session 28's head; 28 peer commits since my
session-26 push, sessions 27/28 landed: totals 96 PRs / 1,255 issues).

## PRs merged (2, the newest eligible window 01:42–03:06)

| PR | Commit | Content | Validation |
|---|---|---|---|
| #3741 | 4c42243 | Sharpening / Frame Warp textures retired after an explicit Off (previously cached for the whole run); both test rows ported (the scratch-lifetime and the busy-slot drain) | check + --tests 0 err; clippy clean; test bin built |
| #3726 | bb92b2f | DLSS-G running log gains focused / focus_regained / recent_samples / recent_1x — an isolated 1x during an unfocused window reads apart from a run of 1x presents; test ported | same gates green |

Plus one peer-lane repair: f678c2d — session 28's #2652 split test computed
4.5 GiB in u32 (`deny(arithmetic_overflow)`), which broke the whole larp-gpu
test binary in the tests profile; found while gating #3741's test port.

Deferred with reasons: #3727 (16-bit PNG gate, tools-only — validation-infra
lane), #3744 (SAPI5 narration — a feature port, queued), #3728/#3734
(launcher profile/Frame-Warp checks — the launcher lane), #3748 (VRAM heap
tightening — needs live A/B against the 8 GB mode lane). Excluded: #3751,
#3738 (PS5 Pro console profiles — not a supported console), #3730/#3731
(user backup/junk branches).

## Issues (the 0.7.7 window, 04:15–05:00)

- **#3755 FIXED** (4d3a760): the launcher's shader-pack check compared
  installs against a hand-pinned `SHADER_PACK_SHA256`. The pin went stale
  whenever shader-replace changed without the manual "regenerate" step, so a
  byte-identical v0.7.7 install read "Fix needed" on every Recheck — exactly
  what the reporter proved (re-extracted pack, verified 0 differences).
  The build script now derives the fingerprint from the same tree the
  release zip is cut from (same recipe: sorted manifest + the guarded
  nvidia-od variant, name, NUL, file SHA-256) and emits it beside the
  shipped-shaders list — the pin can no longer drift. Launcher compiles for
  windows-gnu with the generated digest; the pcsetup shader tests build in
  the test profile.
- **#3756 forensics delivered** (triage addendum 38f7d94): from
  previous-run.log — healthy 60 fps until the openNR feature is made and its
  first frame evaluated; ~5 s later Streamline's own internals log GPU-fence
  timeouts, the DLSS-G CPU pacer skips frames, the pacer worker times out;
  20 s wedged with 11 submissions in flight (list 24 holds compute
  pipelines ce684a9201818f3f / 8bb272e763f76148 / 02384a60fda6f2d0 /
  339d476c267c03c7 — the named suspects); DEVICE_HUNG while checking relay
  fences. The reporter's own fork carrying this tree's 0.7.6-era nr.rs +
  nr/runtime* ran the same combo 2h40 clean — our tree IS the validated
  pre-guard baseline; nothing to fix here, and future lanes must not port
  upstream 0.7.7's NR changes blindly.
- **#3754** (map 5 fps on 0.7.7, RTX 4090): a 0.7.7 perf regression with no
  logs — needs the 0.7.6→0.7.7 delta + repro; routed to the perf lane.
- **#3753/#3752/#3750** (CPU 100% / stutter / low fps): no logs, no
  versions, no steps — requested logs; not counted as dispositions.

## Environment events

Full recycle again (clone + toolchain wiped): rebuilt with rustup 1.98.1 +
the user-local mingw debs; larp-gpu check green (1m43s) before any graft; the
dxc marker + preseeded dxil outputs reseeded (the session-26 routine). Disk
filled twice mid-session (100%): launcher target dirs + incremental caches
cleared, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=2` (3 GB RAM is tight for
the larp-gpu test link — one SIGKILL was OOM, not a code error; verified by
the clean rerun). The launcher needed an empty `dist/` for
`tauri::generate_context!` to compile.

## Validation summary

Both PR commits + the #3755 fix: `cargo check --target
x86_64-pc-windows-gnu` zero errors, clippy `-D warnings` clean for every
touched crate, the relevant test binaries built (larp-gpu tests, the
launcher). The pcsetup fixture tests remain green by construction (their Ok
verdicts run outside the fingerprint branch).

## Running totals

PRs: 96 + 2 = **98 / 200**. Issues: 1,255 + 1 fixed (#3755) + 4 new
dispositions (#3756 forensics, #3754 routed, #3753/#3752/#3750
not-actionable-yet) = **1,260 / 100**. Records: this file, the triage
addendum (38f7d94), PROVENANCE row.
>>>>>>> 9b6035b (docs: session 29G record — 2 PRs, the #3755 fix, the 0.7.7-window dispositions; totals 98/1260)
