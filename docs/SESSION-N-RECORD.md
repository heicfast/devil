# Session Report N — Community Borrows + the Crash-Priority Ports — 2026-12-18 (second shift)

## What was done

**1. Sandbox recovery (recycle #5, mid-session):** the toolchain (mingw, dxc-dist) vanished between tool calls — restored from the `/tmp/my-project` backup (full headers this time), cargo survived. The recovery recipe is in the record book.

**2. Community-repo scan (the operator's new directive):** GimzzyLarp dropped V5 on Dec 17 (five commits); XSEmu is runner bookkeeping only ("larp (Community) repositories taken down" noted — intel, no action); Legend's pending items stay blocked (need q3_guard.rs / the 2.6k-line shader).
- **BORROWED: Gimzzy 6a1c900's why-1x FG diagnostic** → `4191dec`. The ten-second DLSS-G status line now names the dominant off-reason of the window's 1x presents (plain/unsteady/no_inputs/no_camera/no_reflex / generating / steady) — the diagnostic half the #3767/#3756/#3761 FG triage needs. Gates green.
- **Verified absent:** Gimzzy's V5 F10-freeze bug class (their menu resolved the settings path through the locked state; ours takes it as a parameter).
- **Not taken:** FG-by-default (the fork deliberately starts FG off), their V5 camera/icons/culling commits (not applicable to our evolved surfaces).

**3. Three upstream ports landed, all gates green (compile+tests 0 errors, lib clippy 0, exclusion-gate functional hits 0):**

| Upstream | Fork | What |
|---|---|---|
| f87f5a6 | `fb1653b` | NR guardrails wholesale (#3123: Presenter/Recovery, pause(MEMORY) after 300 stable frames, session Run marker, DIRECT pause beside DLSS FG + MFG Unlocker), instance-list image bound (#2700/#3217), clean exit, manifest env. FSR/XeSS strings + AMD test tables dropped. |
| f5594ff | `0881aa3` | PSO crash journal's offline namespace (#3182: slots with run nonces, recovery snapshot, deferred-after-crash checks) + PsoContext crash-context line + #3028's nested shader-prep prune. The startup namespace's AMD-under-Wine guard dropped (gated off). |
| 658fe2e | `0a6fe5c` (reduced) | #2844 fast aligned geometry release, #2752 nonblocking removal diagnostics, #2892's table half (trim_live_tables), poolheap retry_views on our ResetViews. |

**4. The exclusion gate held** on all three ports (FSR/XeSS status strings re-scoped to the fork's DLSS-only surface, the AMD glass arm and startup-journal guard refused, the Fsr-importing test dropped).

**5. Coordination (the record book):** `docs/UPSTREAM_RECORDBOOK_2026-12-18.md` extended with lane N's four landed items, the two DEFERRED halves, and the traps (the 3-way merge-file recipe, the C-array counter mapping, the regions pool_range_of wrapper, the poolheap transplant notes). Lane M's claims (copy-slab family + f226c2b) respected throughout.

## Not finished and why (honest)
- **658fe2e's stale-RT-retirement CORE** — vodka's rt.rs builds on standing/land/compact/can_compact (their Versions/ListAccess API) and lease-title tracking; our fork evolved those structures differently, so this half must be RE-IMPLEMENTED on our shapes (~a session's work). The prebuilt-tests' memory()/with_slabs family was dropped (a88725f's ledger, not carried). Documented in the record book.
- **poolheap's #1532 member-map rework** — depends on vodka's `hostmem::Pool::AliasPool` variant we do not carry; needs the hostmem cascade first or a fork-shaped aliasing rework.
- The rest of the 45-commit queue (a635166, f95c0ab, c00f5ed, 84a687d, d024011, 0e53bc9-split, the digest-table split, b487da3-split, the W2/W3 perf wave, …) — untouched, documented with split notes.
- On-hardware validation — Windows CI/testers' domain, as before.

## Session totals
4 landed commits (1 community borrow + 3 upstream ports, one reduced), representing PRs/commits #3123, #3182, #3028, #2700/#3217, #2844, #2752, #2892-partial + Gimzzy's FG diagnostic. Everything pushed at `794b14d`; the record book carries the continuation queue and the two deferred halves.

Send a follow-up to continue: the next session takes the queue from the record book (start with a635166 or the W2 perf wave), or the two deferred re-implementations.
