# Session ledger — borrow lanes (2026-12-16→17, sessions J–K continuation)

## This lane, session K (post-recycle; toolchain rebuilt from scratch — recipe in d097bfa's session-K record)
| Commit | Source | What |
|---|---|---|
| 3b4d2b1 | Legend a3be0e2 | register-waterfall headers seeded wide — Wave64 indexed retries group-uniform on Wave32 (0x0b68/0x2510); regression test ported |
| 1f7b9c5 | Legend 35699f9 | scalar-load skips (terrain family default on wave32 hosts, LARP_EXEC_LOAD_SKIPS) + CS_ResolveVolumetrics WaveWide opt-in; names_program; left() EXEC-restore guard; 2 tests |
| 5794723 | lmb v0.6.2 | full early-texture queue → the detiling worker makes it (Maker::Thread) instead of Host::submit's synchronous creation — the 28–31 ms burst path |

## CI-red repairs this session (mine diagnosed, parallel lane's commits adopted; my duplicates dropped at rebase)
- 1e7b731's NaN-bias port had two hunks spliced wrong (mip_bias.rs unparseable) + a98379c left an unused `api` in reflex.rs: the lane's 39f75ad repaired both; 412bccb deduped the NaN test.

## Verified ALREADY-PRESENT (do NOT re-port)
- Legend fc9bb4c mesh linker (base tree carries it). lmb LARP_MIPS_PRECREATE as such (we queue early; the *full-queue* half was the gap — now closed by 5794723). vodka #3633/#3635/#3640(0f11026 last session)/#3698(1e7b731).

## Next session queue
1. Legend d382253 — shader-replace pack (2615-line HLSL for 2620618869072a85 + LARP_SHADOW_CLASSIFIER_EXT switch in shader_replace.rs): check our shaders/replace/ dir for the same program hash; port the pack if absent.
2. keptagain `trim_if_needed()` periodic sweep (1 Hz over-budget trim with no handle release) — the Guard is in (8a45035), the periodic hook is not.
3. Legend 2188da1 (sun-shadow foliage alpha), 1d9684a (GI-Ultra reflections + NaN guard), 8562474 (GI restart-on-change) — RT/visual fidelity series.
4. Newest vodka PRs/issues: #3636 present-queue (verify the hunk is present infra, not FSR — FSR is excluded), #3628 script hooks, #3630 growing-pools report.
5. larpcity head: fe2c716af give-kept-mip-back-under-commit-pressure — likely overlap with our keptagain floor; check before porting.
