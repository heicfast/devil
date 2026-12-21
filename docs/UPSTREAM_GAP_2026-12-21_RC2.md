# Upstream Gap Map RC2 — v0.8.1 → v0.9.0-rc.2 (agent7, 2026-12-21)

Scope: every vodka commit in `da4549a7..1066fa2` (v0.8.1 release → the
v0.9.0-rc.2 tag; 274 non-merge commits). The rc.2 source exists only as
the upstream release archive — upstream `main` does not contain it — so a
verbatim mirror was pushed as `heicfast/vodka` (tag `v0.9.0-rc.2`, zip
SHA-256 in the mirror's initial commit; zip == tag tree verified by
`diff -qr`, one line: the worktree's own `.git`). Merge base for this
window is therefore the mirror, exactly as directed by the maintainer.

Method: `scripts/portmap_rc2.py` (upstream-side): SHA-prefix
cross-reference (7..40 chars) against every fork commit message,
CHANGELOG.md and every `docs/*.md`, plus PR-number matching and the
agent5/6 claim windows from `AGENT_RECORD_BOOK.md`.

**CAUTION — LANDED under-detection**: the other lanes ported v0.8.1-side
PR heads whose hashes differ from the rc.2-line merges, so hash
cross-reference finds only 1 LANDED. Every item below still gets a
tree-level carried-probe before porting (the established method);
already-carried rows are recorded as such, twins dropped per the race
protocol.

## Session progress (agent7, updated live)

| Upstream | Verdict | Fork commit |
|---|---|---|
| `96ea7423` wrap inspector reset labels | SKIP-NO-SURFACE (fork rows use icon-only reset buttons) | - |
| `a1ef48fa6700` explicit sizes over Ultrawide | LANDED | `db2dfcd` |
| `3592afcf3692` 24 aspect-grouped sizes | LANDED (hardware.rs Auto mapping + budget display rows SKIP-NO-SURFACE) | `24f252d` |
| `6662e03b3e5d` aspect derivation + grouping | LANDED (display-first ordering + display hints SKIP-NO-SURFACE) | `56106c8` |
| `8b2ad439938c` themed keyboard dropdowns | SKIP-ALREADY-CARRIED (fork's native `<select>`: keyboard + theming inherent; machinery is redesign-internal) | - |
| `c4f91bb0c365` polish grouped dropdowns | LANDED in part: the ultrawide doc hunk (this wave's behavior) rides the docs-wave commit; redesign-internal files SKIP-NO-SURFACE | docs-wave |
| `9594fd7eadf8` stepper ring + × sign | SKIP-ALREADY-CARRIED (`formatChoiceLabel` already renders ×; no stepper surface) | - |
| `27b05e6ff68f` Reflex 2 FW download gating (#4839) | pending | - |
| VIrage rows (`55c440af`, `0552f6e`, `a35bc15`, `2a3e80e`) | DEFERRED-VIRAGE (launcher benchmark surface depends on upstream's VIrage runtime contract) | - |

Pacing-arc status (agent7, session 2): six of the eight arc commits are
LANDED — `c06350c` (218c354 structural half), `2688659` (47c8e38),
`355410e` (8923bad3), `0b9db0f` (e0e64442 adapted), `cf8c6a6` (57cb75d),
`f731b65` (a5b88ddb), `f9a4e78` (58237be, the launcher wave). The
remaining pair — `06fb0aed9a6b` (S4 defaults) + `ac4a427d2ae2` (test
alignment) — is queued behind its real prerequisites (the subrender /
list-thin rows that define early-large and defer-wake), which this lane
ports next in upstream order. Next after that: the NVIDIA batch (DLSS 5
NR controls #2531, RR set, Reflex set, DLSS-G release #4814 — carried-
probe first against e618fe5, RTSS #4897, jitter 8c0a147, Blackwell RT
compaction a38d381, NGX/FG VRAM headroom 2d9c4a55 with xefg hunks
stripped).

## Totals

| Verdict | Count |
|---|---|
| CLAIMED-agent5 | 1 |
| EXCLUDED-AMD/XESS | 3 |
| EXCLUDED-CHORE | 21 |
| EXCLUDED-CHORE+UPSTREAM-INFRA | 1 |
| EXCLUDED-LINUX | 13 |
| EXCLUDED-UPSTREAM-INFRA | 5 |
| LANDED | 1 |
| TODO-PORT | 229 |

Exclusions: Linux/Wine/Proton 13, AMD/XeSS 3 (xefg.rs, fsrfg.rs,
amd digests — fork-stripped files, hunks dropped wherever they appear
inside mixed commits), release chores 22, upstream evidence/VIrage/agent
infra 5.

## TODO-PORT queue (229 rows, bucketed; buckets are priority classes,
not strict order — per-item carried-probes decide)

### LAUNCHER-UI-WAVE (21)

| Upstream | PR | Subject |
|---|---|---|
| `cc6777b97b3b` |  | fix(launcher): ask the game to close on Stop before ending it |
| `c157c75606dc` |  | fix(launcher): show 16 GB as the automatic DirectStorage cache size |
| `d7a943403050` |  | fix(launcher): add missing DLSS 5 descriptions to locale catalogs |
| `4ce3f10971b9` |  | fix(launcher): give back pre-Pro values when the console row leaves Pro |
| `9f600237fde7` |  | fix(ultrawide): cfg-gate Win32 screen_size so tests link on Linux |
| `7492a4ca3d18` | 4746 | Preserve in-game Default settings across profile switches and exports (#4746) |
| `88734b8cf7cb` | 4748 | Track the console used for Balanced and Full shader preparation (#4748) |
| `692e19f26974` | 4729 | Show failed game file checks and link to System Health (#4729) |
| `96ea7423d7fa` |  | fix(launcher): wrap long localized inspector reset button labels inside panel |
| `a1ef48fa6700` |  | Give explicit output sizes precedence over Ultrawide options |
| `3592afcf3692` |  | Offer 24 aspect-grouped output sizes while preserving Auto budgets |
| `6662e03b3e5d` |  | Derive aspect ratio from resolution and group launcher and benchmark choices |
| `8b2ad439938c` |  | Use themed keyboard-accessible dropdowns across the launcher |
| `c4f91bb0c365` |  | Polish grouped launcher dropdowns, Settings shortcuts and Auto resolution handling |
| `9594fd7eadf8` |  | launcher: keep stepper accent ring unbroken when dropdown opens and use multiplication sign in Auto resolution |
| `14ba97136a7a` |  | Resolve package manifests consistently and preserve legacy zero-ID saves |
| `76573e18ae21` |  | run,launcher: remap zero-ID save SCIDs on recovery and align oversized Auto ultrawide display |
| `cbe31edae881` | 4862 | fix(launcher): suppress duplicate Windows caption controls and request rounded corners (#4862) |
| `10461bbb522c` | 4825 | launcher: retain failure history across cancellation and worker panics (#4825) |
| `a820e09714f9` | 4584 | launcher: reconcile dropped shader preparation warnings with the log (#4584) |
| `d2acfab6177f` | 3784 | launcher: clarify current HAGS status in Simplified Chinese (#3784) |

### FRAME-PACING (8)

| Upstream | PR | Subject |
|---|---|---|
| `47c8e3850427` |  | feat(gpu): opt in to adaptive blocking-flip pacing | LANDED `2688659` (on the `218c354` structural half `c06350c`; controller suite host-executed 14/14; INTERVAL_US store restored — reflex sl_limit_us had read an always-zero cap) |
| `8923bad32d09` |  | fix(gpu): isolate adaptive flip holds from native cap timing | LANDED `355410e` (EVENT_KINDS, Timer.generation, FrameClock.last under CLOCK, Plan.extra/cap_wait_us) |
| `06fb0aed9a6b` |  | feat(pacing): enable S4-combo-all defaults (adaptive flip pacing, early-large, defer-wake) for playtest | QUEUED behind its true prerequisites: the S4 early-large/defer-wake switches are the subrender/list-thin rows (55f4323/0f7180a) — this lane ports them in order, then flips the pacing default with the LARP_FRAME_PACING=0 kill switch |
| `ac4a427d2ae2` |  | test(frame): align disabled-clock coverage with the S4 pacing default | QUEUED with `06fb0aed9a6b` (its parent; test-only alignment) |
| `e0e64442c20a` |  | frame: add an opt-in reusable Windows deadline timer | LANDED-ADAPTED `0b9db0f` (finite bounded waits + timer_request conversion + 600 us tail + coarse fallback; the fork's sleep.rs already carried the TLS timer always-on, so no opt-in knob; **polarity fix**: WAIT_OBJECT_0 success had been read as failure) |
| `57cb75d7ca4c` |  | frame: separate cap attribution from the waitable timer experiment | LANDED `cf8c6a6` (CapEvents/`LARP_FRAME_FLIP_CAP_ONLY`, runtime-only + pinned; opt_in helper) |
| `58237bee6d9d` |  | feat(ui): wire Smooth frame pacing toggle into F10 menu and launcher | LANDED `f9a4e78` (semantic onto v5: catalog entry auto-renders on F10's Picture page and the launcher graphics tab; 13 locales; menu/catalog.rs hunk SKIP-AUTOMATIC) |
| `a5b88ddb211f` |  | Reset adaptive flip pacing after loading gaps and during live frame generation | LANDED `f731b65` (controller resets on loading gaps, host-executed 16/16; flip gate reads `dlssfg::generated_each()` — upstream's Observed cache is a commit this fork never took; HITCH_ADAPTIVE_WAIT) |

### NVIDIA-DLSS-RR-REFLEX (26)

| Upstream | PR | Subject |
|---|---|---|
| `ec055d6b34f1` |  | fix(reflex): judge the CPU limit by a sustained GPU share |
| `10616aaf8c50` | 2531 | Port live DLSS 5 Neural Rendering controls from @amazedturnip (#2531) |
| `e061d58fc39e` |  | Keep DLSS 5 running at the highest affordable pass count |
| `a38d381d32d7` |  | Disable automatic prebuilt RT compaction on Blackwell and protect pinned readers |
| `2d46a581d055` |  | Combine RR transparency guides, correct specular decode and adjust mip credit |
| `72a165b4cb42` |  | Preserve RR title masks, limit SR churn and expose the TLAS override |
| `e0a958d27074` |  | docs: update SR hold backoff note and 8 GB DLSS 5 pass cap hint |
| `a78ed7035d05` |  | fix(gpu): route inline_v2 dynamic graphics user-row check through vendor policy |
| `265de6ef8e99` |  | Keep Reflex auto sleep usable with overlay latency markers |
| `198f78972d27` |  | Count GPU work attributed to overlay markers in Reflex readings |
| `02b49c4c1189` |  | fix(shader): match material mask and RR specular decoding to the title |
| `92f2070edbfa` |  | fix(dlss): allow atomic settings saves while NR holds model directories open |
| `9bb13502b019` |  | dlss: recognize RTX PRO 5000 72GB Blackwell for Neural Rendering |
| `8ba2f2cb5a57` |  | fix(dlss): hold the last picture for a short Ray Reconstruction miss |
| `ac7cda8f9ee8` |  | dlss-nr: run NVIDIA's signed model directly on RTX 50 when NGX does not offer feature 18 |
| `2d9c4a55c33e` |  | fix(gpu): reserve VRAM headroom for stacked NGX/FG features and tag Frame Warp allocations |
| `e55a8b2717ca` |  | Keep world entry behind the NVIDIA cache probe and skip it under RAM pressure |
| `e3beab5e815b` |  | Check NVIDIA cache mappings before gating the startup probe on RAM |
| `167cc7d8667a` |  | Use a bilinear menu pass for brief gaps in Ray Reconstruction guides |
| `3004150f05c9` | 4471 | gpu: Prepare the Ray Reconstruction conversion pass in the background (#4471) |
| `081d84da33c3` | 4642 | hle: Accept saved upscaler mode names in the environment (#4642) |
| `5347af8b0af7` |  | Keep frame generation headroom through pauses and hold emergency memory pressure |
| `d2663455558b` |  | fix(framewarp): skip direct and DLSS-G warps without a UI plane |
| `07b05e6ff68f` | 4839 | Launcher: skip the Reflex 2 Frame Warp download when settings block it (#4839) |
| `b2fa71b2901b` |  | Warn about the RTSS overlay only when RTSS is running |
| `8c0a147c9558` |  | fix(settings): preserve jitter across external upscaler switches |

### SHADER-FIDELITY (9)

| Upstream | PR | Subject |
|---|---|---|
| `c8a724fbad20` |  | Refresh inline compute views and guard shader specialization on retries |
| `643a8c3c9f32` |  | fix(shader): give the road material's normals gradients from where their coordinates join |
| `8b30b1410a8b` |  | Revalidate staged slots after streaming and retain shader-readable resting textures |
| `b66448fd90f0` | 3894 | fix(shader): keep promoted graphics CBV rows dynamic on NVIDIA (#3894) |
| `951bb6655fee` |  | fix(shader): normalize the nine local shadow samples before packing |
| `1b022a53aeb8` |  | fix(shader): keep DXIL derivatives lane-dependent and quad mask rows dynamic |
| `095136c60e2e` |  | chore(shader): pin three rebuilt replacements and verify all five translation profiles |
| `6a35f102bb22` |  | Guard against mismatched lighting-tile shaders and runtime builds |
| `458e31b6489f` |  | fix(gpu): update STRUCTURED_SHADOW digest for v0.9.0 wide-tile 191ecaed66eea3b1 |

### STABILITY-CORE (86)

| Upstream | PR | Subject |
|---|---|---|
| `bb71ae2ffc7e` |  | fix(gpu): never leave older bytes in the fed heap |
| `560f2bdf67d4` |  | fix(gpu): keep one descriptor slot per fed table range and list |
| `42d8d1285e44` |  | fix(gpu): serialize the first bind of each pipeline |
| `da0e088c63e6` |  | fix(gpu): hide faint fades while their mask variant is being made |
| `faade5099cd0` |  | fix(gpu): tighten the timed-run counters and the first bind test |
| `a3d61e3d8a5c` |  | fix(subrender): hold lighting Part C until Part A1 has left the title |
| `186799e0669d` |  | fix(subrender): keep Part A1's promotion in the hoist budget and wait out a running A1 |
| `a6563a881e60` |  | fix(subrender): keep the tasks behind a wave's hoists in FIFO order |
| `3c5020467e7d` |  | fix(gpu): keep mip-hole credit enabled by default after 8 GB regression |
| `e3f5a2c36c69` |  | perf(gpu): resolve-once unified descriptor table & promoted prep (LARP_BIND_UNIFIED) |
| `5da65a1ce06a` |  | perf(gpu): gate clamp hoisting on telemetry and refine descriptor reuse |
| `a597aecec15c` |  | Offer one-pass striped descriptor snapshots without batch scratch |
| `08a579b008eb` |  | fix(gpu): keep sent allocators until the fence, and close the submit-ahead review gaps |
| `0fb344544f0c` |  | fix(gpu): make opening a carrier unsafe and bound the submit-ahead test waits |
| `6f7d9d7b4bcd` |  | fix(gpu): drop retired mapped buffer chunks off the landing thread and outside locks |
| `eeed3cddbb5b` |  | perf(gpu): support sharded announcements in LARP_HEAP_DIRECT |
| `640814a3c2aa` |  | perf(gpu): take the CPU-mapped fed heap's copies in the upload prelude |
| `d1f9ef41775a` |  | fix(gpu): decide a fed-heap announcement once, whole, on the card's ranges of now |
| `259f05cf9cff` |  | fix(gpu): send the fed heap's small writes again that had no upload memory |
| `7e212c8062f1` |  | perf(gpu): let the title recordings of a submission share host lists (LARP_CARRIERS) |
| `7ab20256c835` |  | fix(gpu): one placer per recording, and nothing stale across a carrier's segments |
| `7ffd323deb89` |  | fix(gpu): place submissions in the order they are finished, and hold recordings until taken |
| `c52887f8100b` |  | fix(gpu): hold back the part before a wait while another submission is waited for |
| `7ade7da3e767` |  | Select validated late heap carriers for mixed compute and native graphics pairs |
| `6210c3dd0a42` |  | Exercise wave profiles, signature stability and cache isolation in the CPU census |
| `5a4bc93b000c` |  | fix(gpu): admit startup pipeline workers again once the driver cache is trimmed |
| `3b8f25bed455` |  | fix(gpu): fit each bulk phase and its warm workers to the memory free then |
| `373a9e2d2473` |  | Exercise graphics variant ownership and failed selection with fixed native profiles |
| `d4bbdecb1264` |  | fix(gpu): hold the pressure trial's second trim to the shared cooldown |
| `6ac9aaad70e3` |  | fix(gpu): keep refused views out of the host-keyed cache, and copy states apart across the whole call |
| `36c8b255efb1` |  | fix(gpu): keep a refused view out of its callers' caches, and promote only sources that were copied |
| `3edc3b2bb784` |  | fix(gpu): a refused fed-heap view is no steady binding |
| `7b6aca29814e` |  | fix(gpu): follow the card's budget within a long frame, and treat zero as none |
| `eaa5b0b8e46c` |  | fix(gpu): keep legacy v1 inline fingerprint stable across headroom module wiring |
| `ae220087fe4f` |  | fix(gpu): order the distant window culling before its indirect draws |
| `34f5be755016` |  | perf(hooks): leave the title's clwb write-back loop out while the heap is fed (LARP_SKIP_TITLE_CLWB) |
| `a9ddea766c41` |  | fix(gpu): zero a piece's upload that could not be read, and close a copy's uploads one after the other |
| `446fc384855f` |  | GPU: respect SR headroom under pool pressure and reject refused heap views |
| `a08bdd9a2761` | 3853 | fix(gpu): make secondary sampler mip bias opt-in to prevent fabric/surface moire (#3853) |
| `8c9925930e74` |  | dstorage: protect polled realtime tails and aged mip landings on request |
| `9dfe76a05194` |  | gpu: opt into a single timed-out submission owner priority boost |
| `e0a93bd4368d` |  | Group descriptor sequence counters and copy writes on request |
| `c694c8a433ce` |  | Defer empty D3D12 heaps, upload arenas and ray tracing buffers |
| `9e4d382b6e89` |  | Stream disjoint heap snapshots directly into upload staging |
| `28f8fffc8ed3` |  | Fix promoted content replay scopes and batch coarse sampler copies |
| `09726bb6918f` |  | fix(gpu): keep split barrier halves when merge is off |
| `0494fe7b8763` |  | fix(xefg): clear the reported multiplier on plain or failed presents |
| `4a770ce3b7db` |  | fix(pipeline): retain the first history key in UTF-8 BOM files |
| `de806819e074` |  | fix(mips): reject overflowing MiB overrides for the kept limit |
| `2e2d12bfab5d` |  | fix(input): preserve the on-foot layout when rebinding a key in F10 |
| `8b7934a41918` |  | fix(prompts): keep the pad icon when a remapped key sprite is missing |
| `c9d12afbabc2` |  | fix(input): drop queued wheel presses when the scroll direction reverses |
| `377ad2fe29a5` |  | fix(core): keep draining a batch after an urgent error so flush acks land |
| `4bda76b98013` |  | fix(gpu): fix VirtualAlloc commit failure accounting in wcdemand LIVE map |
| `3f8b7d78527d` |  | fix(weather): sync rainy atmosphere and precipitation intensity in Rain Fix |
| `a5c12d3ab287` |  | feat(hooks): opt-in remove cinematic letterboxing (LARP_NO_LETTERBOX) |
| `6319af14ef03` |  | perf(gpu): opt-in coalesce adjacent ready Held::Run submissions in queue drain |
| `3bfdc0f480e9` |  | fix(weather): keep rainy skies when the title restores only the preset |
| `220fbdcea183` |  | fix(audio): warn with a repair hint when MMCSS registration fails |
| `3245c5dcde68` |  | fix(texevents): saturate upload refunds and check publication epochs |
| `130089cc309b` |  | hle: reject malformed DualSense lightbar hex before slicing |
| `b3f0dd079abb` |  | gpu: preserve linear samplers beyond the title heap |
| `7fa4e93bb37a` | 4053 | Retire placed views with their last texture owner and reap fence pins each frame (#4053) |
| `3661ad38c8a8` | 4726 | Honor Native input when SDL lists a PlayStation controller (#4726) |
| `de38e0d845df` | 4760 | gpu: Sum rectangle vertex ranges in u64 before bounds checks (#4760) |
| `7c5a5b35e188` | 4762 | gpu: Saturate sparse buffer range arithmetic (#4762) |
| `0d3b11607175` | 4764 | gpu: Sign-extend truncated 48-bit DRED fault addresses (#4764) |
| `098ee80c279d` | 4641 | loader: Append concurrent crash records with intact launcher headers (#4641) |
| `ee6a282201c0` | 4766 | Capture stalled title probes and optionally bound lookups to one pass (#4766) |
| `339b1886b1ec` |  | fix(gpu/primitive): convert CPU corners to f16 with ties-to-even, keep NaN |
| `2757e8ca0f29` |  | Keep mip readback resources alive until the copy fence completes |
| `6eaef939fe46` | 4850 | fix(launcher): leave no second copy of Default changes a profile already holds (#4850) |
| `da97fb11f99f` |  | Use the submission queue type for standalone card comparisons |
| `3bf6b12583cf` |  | Retry failed descriptor heap creation and skip incomplete binds |
| `773405cb3412` | 4089 | gpu: keep overlapping GPU writes and CPU reads in separate submissions (#4089) |
| `be53e4548afc` | 4782 | loader: limit repeated first-chance access violation reports (#4782) |
| `dae4ed9c50b8` | 4763 | gpu: account for reused allocations before realloc returns (#4763) |
| `6cbc42c899fa` |  | Enable free-roam Rain Fix by default and preserve launcher and F10 overrides |
| `6a6695161993` | 4761 | gpu: verify descriptor carry storage before reusing a table (#4761) |
| `43a627422c6f` | 2078 | input: require unsigned hexadecimal digits in bindings and runtime parsing (#2078) |
| `a01f43625be6` | 2074 | test(input): recover a live lightbar setting after malformed text (#2074) |
| `091655566001` | 3883 | test(launcher): preserve explicit cache paths across Linux profile reloads (#3883) |
| `cd4a8c7054ad` |  | fix(launcher): stop stack capture on non-frame lines and detect #4904 zlib RPF assert |
| `e5f57700bec8` | 3862 | feat(input): add an optional Walk key for slow keyboard walking (#3862) |
| `d5800d0536d0` |  | fix(gpu): roll back refused heap ownership before falling back |
| `272d26f9f265` |  | fix(files): normalize virtual tails consistently across Windows path forms |

### PERF-CPU-GPU (41)

| Upstream | PR | Subject |
|---|---|---|
| `53c629f81526` |  | perf(dstorage): rotate the decoded zlib cache by least recently used segment |
| `d16acabf8f0f` |  | perf(subrender): add a switch to skip the title's Sleep(0) inside a recording task |
| `0f7180ac804a` |  | perf(subrender): add a switch to wake a wave's workers after its sentinels |
| `1ef442f57451` |  | perf(gpu): add LARP_CARD_TIMES counters for clamp resets, forced root re-emits & CreateSRV |
| `8ad959176541` |  | perf(gpu): eliminate indirect-clamp compute PSO thrashing (LARP_CLAMP_HOIST) |
| `304bc04d9da0` |  | Add a compact opt-in AVX2 loop for long guarded upload snapshots |
| `f7f5f0004b4e` |  | perf(gpu): eliminate redundant translator priority drops in list/thin.rs |
| `f20dbcb70251` |  | perf(gpu): decouple Submit thin-wait / LARP_SUBMIT_AHEAD pipeline overlap |
| `c859a8161c16` |  | refactor(gpu): carrier-owned cross-thread allocator leases in allocators.rs |
| `8dfa9ed24b48` |  | perf(gpu): fold per-frame uploads into graphics-queue prelude (LARP_PRELUDE_UPLOADS) |
| `3b45a2f2677d` |  | Specialize uniform native compute table views into b0 behind an opt-in |
| `73c7d8b6bd7c` |  | perf(gpu): ask which slots a wait named only where recordings are placed |
| `6b7af0d6b80c` |  | perf(gpu): leave the copy queue idle in a frame of play on one hardware queue (LARP_PRELUDE_UPLOADS=all) |
| `b28b04aaeb54` |  | perf(gpu): find a host list's own view slots by what they show (LARP_VIEW_CACHE_HOST_KEY) |
| `6ab517fb659b` |  | Bound DirectStorage retention and collect stale GPU cache entries after warmup |
| `8c3a92e9d4ee` |  | Isolate staged memo and transient carry from unrelated streaming |
| `a288e6c98c97` |  | perf(gpu): keep streamed memory committed across reuse |
| `eaee8e6661ac` |  | perf(hle): reuse evicted inflate cache buffers for new outputs |
| `c54de2c3b8dd` |  | perf(gpu): copy a close's bytes outside the uploads' lock, and let unchanged objects stay (LARP_UNLOCK_COPY_OFFLOCK) |
| `72b292148b48` |  | perf(gpu): read a piece's system copy where it is, the kernel as fallback (LARP_PIECES_READ_IN_PLACE) |
| `3dc44011482b` |  | perf(gpu): opt-in cap on speculative list translation (LARP_THIN_BACKGROUND_MAX) |
| `55f4323daa6c` |  | Opt into bounded early translation of large speculative lists |
| `f2b22c4868f5` |  | gpu: opt into six translators on 14–16 thread frame pools |
| `949b7592b597` |  | gpu: opt in to per-address texture read deferral |
| `6d7f053773e3` |  | dstorage: opt in to RAM-bounded worker sizing through 16 threads |
| `4cfa97bbaf11` |  | gpu: shed speculative translators in two steps during sustained streaming |
| `ab92a484e90e` |  | Preserve realtime read fairness and guard streaming workers |
| `3ae468826ed9` |  | Add opt-in title-only Windows wake boost control |
| `5d661a04a246` |  | Revalidate transient tables across streaming changes on request |
| `243ce9b51623` |  | Preserve wake boosts for off and report tracked title threads outside the lock |
| `d1bcdd2e4d8e` |  | Prefetch staged entries and memo sets on opt-in table builds |
| `c4a876352cb8` |  | feat(v0.9.0): enable benchmark-verified draw, scheduling & streaming defaults |
| `01a41319bb7e` |  | perf(gpu): reduce shadow-memory scan work with AVX2 |
| `7d3ebbb61036` |  | perf(dstorage): opt-in reclaim decoded zlib cache under host RAM pressure |
| `8d4da75a20f7` |  | chore(benchmark): reset stopping flag on start, document LARP_MODS_DIR_ONLY, credit #4733 |
| `43ba8a2f0976` | 4657 | hle: Bound DirectStorage retries under transient memory pressure (#4657) |
| `ccc1da2a7131` | 3040 | gpu: Let streaming pressure backoff decay at any level (#3040) |
| `04ae51ced028` |  | Opt in to lower WDDM priority for idle committed read-only textures |
| `b114e8616c4c` | 3431 | gpu: Begin in-place title reads in per-thread watch slots (#3431) |
| `b7408a0c712b` | 4781 | gpu: Add opt-in RT build logging and serialization for #1568 (#4781) |
| `ac19e716ea90` |  | Damp sustained returns to emergency streaming pressure |

### OTHER (38)

| Upstream | PR | Subject |
|---|---|---|
| `c8753476ec0c` |  | feat(gpu): count who reads transient table entries in timed runs |
| `5f2120ca0e2e` |  | Keep fresh RR bindings on cuts and bound SR retention |
| `e9077e160098` |  | Trace steady pipeline activity separately from driver background work |
| `2a8ce1a63e34` |  | Route split wakes only to recorders whose dependency can advance |
| `ae805e0e906a` |  | Favor ready split producers after consecutive observed consumer delays |
| `60eb7f5c48ae` |  | Track late producer streaks by render invocation and report applied biases |
| `4772f5f73d03` |  | Isolate enabled inline carrier modes in warm manifest identity |
| `d43fc84156dc` |  | Widen lighting tile columns for native 5120x2160 rendering |
| `6f36a0031dc8` |  | Preserve shared view-ID arrays when extending the user cbuffer |
| `1cf1023070e7` |  | Require graphics history for blob eviction and reopen full stores with headroom |
| `23b7599bfe1c` |  | Share native inline variants by stage and harden runtime selection and fallback |
| `4a50ea759fa2` |  | Keep ordinary depth SRV reads ready until writes and exclude resting textures |
| `8385a72d01d1` |  | Trim sparse list resets and reuse table offsets, fed ranges and staged shifts |
| `529f8084fd0c` |  | GPU: bind null buffer SRVs when byte-offset view creation fails |
| `5f33dae007a9` |  | Gate the speculative thin worker cap on active recording waves |
| `3db395910268` |  | Require the recording hook for phase-aware background translation |
| `0c08d945887c` |  | gpu: optionally report a stalled texture drain without releasing its read |
| `5f461e675941` |  | Guard inline compiles and preserve native frame wait accounting |
| `59c056f58994` |  | Precompute indirect execution decisions on finished pipelines |
| `7948ffeb1433` |  | Reuse warm manifests when toggling compiler throttling |
| `3d1091f41038` |  | Replay steady promoted arguments by transient content on request |
| `db5ab17aeb30` |  | Allow skipping redundant uploads of retired transient pages |
| `144e3aa239c5` |  | Filter known views before allocating write-watch intervals |
| `55c0bf0de7fc` |  | docs(readme): add official-downloads security warning banner |
| `9606f0725623` |  | Refund cancelled and panicked texture worker upload reservations |
| `a43e795c292c` |  | Honor no in the default-on thin early-large flag |
| `f12599c5a67b` |  | launcher: enforce 512 MB floor on card/stream budgets to prevent GB typos |
| `ce38f2db8483` |  | feat(gpu/ui): live yellow-cast reduction setting (default 0%) |
| `eebb4ccabd7b` |  | hle: avoid doubled separators on drive-root mounts |
| `55c440af7f08` |  | Add VIrage benchmarks to System on Windows |
| `0552f6e99944` |  | Isolate benchmark mods and make benchmark startup, cancellation and errors reliable |
| `fbe4d3660a71` | 4816 | Check DXR with the runner's Agility SDK on Windows 10 (#4816) |
| `16437d3237d0` | 4803 | gpu: Avoid cascading tiled HDR alias detachments (#4803) |
| `9aee88379492` |  | Add configurable aircraft roll and fire and separate yaw from phone actions |
| `05152310fc14` | 4759 | gpu: Preserve the warm manifest across four runtime switches (#4759) |
| `ec6b44f7db85` |  | Preserve existing flight bindings and verify live yaw routes |
| `a35bc15a27d5` |  | launcher: pin VIrage v0.7.3 for built-in benchmark |
| `a74f7ffd63af` |  | Identify vodka.build as the official site in the README, launcher and installer |

### DEFERRED-VIRAGE (recorded, not ported without maintainer sign-off)

VIrage benchmark rows (`55c440af`, `0552f6e`, `a35bc15`, `2a3e80e`):
the launcher-side benchmark panel depends on upstream's VIrage runtime
download contract, which this fork does not carry; fork runs its own
release gates per AGENT_RECORD_BOOK exclusions.
