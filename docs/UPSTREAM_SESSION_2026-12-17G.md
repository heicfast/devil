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
