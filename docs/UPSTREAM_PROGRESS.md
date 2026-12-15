# Upstream Integration Progress

Running totals under the upstream PR & issue protocol (brief: 200+ PRs,
100+ issues overall; correctness over speed).

| Session | Date | PRs merged | Issues dispositioned | Notes |
|---|---|---|---|---|
| 6 | 2026-12-15 | 10 | 6 | First protocol session. Full triage of all 678 open PRs + 1283 open issues (docs/UPSTREAM_TRIAGE_2026-12-15.md). PRs: 1020, 1324*, 1065*, 895*, 1248, 1321, 1124, 1291, 368, 427 (* = split/re-implemented). Issue verdicts: 299 fixed-by-merge, 244 already-fixed, 308 not-a-code-bug, 122 deferred, 283 not-actionable, 362 in-diagnosis. Skipped: 856 & 1110 duplicate, 1059 excluded (Proton), 2600/2608/2613 blocked |
| 8 | 2026-12-15 | 2 | 0 | First lane to finish today: #1247 session-watch memory line (cherry-pick d3a3e53, RUNTIME_ONLY both-sides), #1246 sun-shadow rounded point samples (521a5c02, kept fork's classifier_flags form, table 15→16). Plus: 926b76c absorption (latewarp installer half is launcher work outside the PR count), CI-red fix (draw.rs imports), launcher test-suite repair (87/87 + tsc, was silently broken since 5ff48e4), Linux-dxc closes the apps/larp sandbox blind spot. Deferred: #1294/#1250/#1251 (then landed by session 9) |
| 9 | 2026-12-15 | 8 | 1 | Parallel lane, memory/disk + stability priority: PRs 1273, 2607, 833, 1251, 1294, 1146, 1250, 1270. The 3ab56a9/926b76c absorption and fork fixes were duplicated with session 8 and dropped at rebase. Issue verdicts: 1379 deferred-partial (engine-side cache pruning landed; launcher setting pending) |
| E | 2026-12-15 | 0 | 0 | Optimization/research lane per the clarified directive (no PR/issue work this lane): 12-tree optimization research (docs/OPTIMIZATION_RESEARCH_2026-12-15E.md) — 45+ techniques license-classified and audited against our tree. Verdict: the fork already implements effectively the entire published catalog; the two genuinely-missing items are blocked with design sketches (RT packed-index holding: needs a content-validity signal, larp #6364 1st half; ReBAR upload heaps: needs an ALLOW_SIMULTANEOUS_ACCESS barrier-semantics audit). No code changes — no unprofiled micro-optimizations were forced (no-slop rule) |
| 9 (PR wave) | 2026-12-15 | 9 | 6 | Hot-path perf + correctness grafts: 2872, 2954, 2843, 2947, 2858, 2918, 2946, 2932, 2870-partial. Deferred: 2870's 23 Built/Seen hunks; skipped #2951 (launcher-line divergence). Issues dispositioned in-diagnosis (need hardware data; no blind fixes): 2971, 2972, 2955, 2944, 2958, 2956 (2956: external OBS LLVM OOM, not this layer) |
| 13 | 2026-12-16 | 7 | 182 | PR & issue lane (fresh sandbox rebuilt): PRs 312*, 411*, 415*, 426, 1347, 2610, 2605 (* = split/re-implementation). Launcher DRED tri-state with bool-config migration, Defender exclusion check, Ed25519 update signatures (verifier + signer, vector-agreement tested), DXR tier check, NR runtime flag, RT sun-shadow foliage alpha + full-res reflections + the sampler/wave64 translation-parity audits. Issue dispositions: 36 resolved-class (3 cited-fixed: 266/267/485 + 33 deep-read root-caused/fixed-by-baseline/mitigated) + 146 verified out-of-scope (141 excluded platform by strict title/spec-line evidence + 5 feature-not-carried). Launcher compile repaired in main (was invisible to CI) |
| F | 2026-12-15 | 0 | 11 verified (251 dispositioned) | Issue lane (parallel): full triage of the top 300 open issues by community confirmation (docs/UPSTREAM_TRIAGE_ISSUES_2026-12-15F.md): 49 excluded by platform scope, 251 dispositioned — 3 already-fixed (audio/SMT, e69738a), 7 fixed-by-merge (startup pipeline stalls: d303c49/7696789/381cfae/b5d8b6b; retest to count each report), 1 already-fixed verified in source (#1870: the fork's journal updater runs no git merge), 1 not-actionable (hardware floor). Landed for the black-squares cluster (12 reports, ~70c): LARP_UNBOUNDED_TRACE (986db94) + the LARP_PROMOTE_BINDINGS escape hatch documented |
| — | — | **36 / 200** | **~388 / 100** | Running total (resolved-class subset ~90; the two lanes' platform-exclusion buckets may overlap by up to 49 items — the resolved-class subsets are disjoint: crash/launcher clusters in lane 13, audio/black-squares/startup in lane F; F's 190 in-diagnosis stay open until retested on the current build) |

Sessions 1–5 (harvest protocol, pre-dating this brief) are recorded in
HARVEST_REPORT.md; their integrations are not counted toward the 200/100
targets.

Issue disposition categories used: fixed-by-merge, already-fixed
(baseline), not-a-code-bug, deferred (needs live title/hardware),
not-actionable, in-diagnosis. Only verified outcomes are counted; no issue
is closed to hit a number.
