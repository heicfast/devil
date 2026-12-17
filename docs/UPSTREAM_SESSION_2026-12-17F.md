# Upstream Session — 2026-12-17F (Session 28, issue lane continuation — the 200+ directive, post-recycle rebuild)

Protocol: the operator's standing directive — logs first for validation and
verification, fix 200+ issues this session, pick important ones first.
Environment rebuilt from a hard recycle that wiped the clone, the rustup
toolchain, the mingw CRT headers and dxc (the 731M upstream-work issue cache,
the record books in download/ and the git credential survived): rustup 1.98.1
(x86_64-pc-windows-gnu target pinned by the repo's rust-toolchain.toml),
Debian trixie mingw-w64 14.2.0-19+27 (posix gcc/g++ + runtime + dev headers,
d3d12.h/dxgi.h included), Microsoft's official Linux dxc 1.10.2611, cargo
fetch pre-warmed. Gates re-proven on the rebuilt toolchain: workspace
`cargo check --target x86_64-pc-windows-gnu --locked --tests` green.

## The harvest (incremental, deduped against the 2217 pool)

All 1,725 open upstream issues pulled (newest first): **38 brand-new** (the
~3 h window) and **59 refreshed** comment threads re-fetched with their new
attachments (80 comment sets, 60 text logs, images skipped). Signatures and
the mini-ledger for all 97 in `upstream-work/ledger23_new.json` +
`sigs23_new.json`. Eight parallel review agents (briefing
`upstream-work/REVIEW23_BRIEFING.md`, verdicts `upstream-work/review23/`
W23A-D + W23E1-E4) worked three sets: the new 38, the refreshed 59 (prior
verdicts upgraded only with a quoted new datum), and 112 never-verdicted
backlog issues (crash > memory > visual > perf priority, comments-first).

## Issues dispositioned this session: 209 (directive met)

Verdict histogram (reconciliation `scripts/reconcile23b.py` ->
`upstream-work/master_ledger23.json`, copied to download/):

| Verdict | Count |
|---|---|
| in-diagnosis (missing datum named) | 71 |
| excluded-amd (reporter's own hardware quoted) | 23 |
| not-a-code-bug | 23 |
| needs-new-fix (root-caused; the queue below) | 21 |
| duplicate (of a named tracked issue) | 19 |
| already-fixed (verified in-tree with file:line) | 19 |
| excluded-linux (incl. NVIDIA-on-Linux: the OS is the scope) | 15 |
| fixed-by-merge (absorbed commit verified per issue) | 11 |
| excluded-arc | 5 |
| fixed-here (this session's commits) | 2 (+4 covered by commits counted under other verdicts) |

Notable upgrades from the refreshed threads: #2652 in-diagnosis →
needs-new-fix (mirjomi's measurement: 0f303afc7d91c03a "exactly 65,536 x 1 x 1
nine times within about a minute — one group over the limit"; CoverRat's
resolution math puts 1a90e86251be0059 at ~76,800 at 5120x2160), #1739 →
not-a-code-bug (reporter's own 2h23m clean run after BIOS 5044 + clean
install; all dumps dxgmms2!CVirtualAddressAllocator INVALID_BALANCED_TREE),
#346 → not-a-code-bug (the "10 GB" is the launcher's 88% usable estimate),
#1478 → excluded-linux (CachyOS host, reporter's own comment), #3627 →
fixed-by-merge (#3569 NR VRAM retry + the creep-wave commits), #3611-class
platform-exclusion noise corrected in three waves (Ryzen CPU lines and the
canned needs-logs bot template had tagged Windows/NVIDIA reporters).

## Fixes landed (3 commits, one provenance-headed each)

| Commit | What | Upstream anchor |
|---|---|---|
| a12774a | the title-made RT structure blocks answer the empty structure, not garbage: below tier 1.1 the walkers of never-built console-structure memory read the allocator's fresh pages; zeroed blocks walk as zero entries and the composite keeps its non-RT lighting. LARP_RT_ZERO_UNBUILT=0 opts out | vodka #3262/#2845 (+ the brand-new #3669, same hashes); the complementary half of session 27's 0875eca (their .rtq sidecar covers the 59 RayQuery replacement shaders; this covers the title's own walkers) |
| 279d01b | the D3D12 background re-optimization pool stands down automatically the first time a frame generator turns on (both DLSS-G and MVFG transitions); LARP_D3D12_BACKGROUND=on opts out, =off as before at creation | vodka #3641 (FG present-chain cold-boot crash, nvwgf2umx+0xb1722c read 0x1a9, second launch always fine) + #3464's measured A/B |
| 116e15b | the DiffusionInScattering pair and TrailMapBlitBlitBlurCombineFade_indirect join the OVER split list — over-limit indirect dispatches run in parts, never clamped ("Splitting is right" per CoverRat; safe by construction: bound_split only runs when the pipeline declares USER_GROUP_BASE) | vodka #2652 (+ the #1867 send-ahead hang family's over-limit sub-family) |

Dropped at rebase as verified duplicates of session 27/K's wave: my launcher
pushed-red repair (their 9b1a3a6/362d2fc cut the same orphans, stripped
budget's linux reads, fixed Hardware's arch field — and mounted the VRAM-fit
bar natively via fit-host.ts, the more complete repair; substance verified
line-by-line before dropping).

## The needs-new-fix queue for the next lanes (21 root-caused)

P0 crash families still open: **#3573 SRL-prestream null-child walk** (now
two reporters' evidence; the cutscene call shape is rbx 0x7eec / rbp 0x8 /
r14 0x5 / script program 0x0 vs the parachute guard's 0x82a6/40/3 — a
widened parachute-shaped recovery needs the title image's disassembly to
byte-verify; session 26's RVA forensics + session 22's W3 sketch stand),
**#3250 Reflex/PCL loading deadlock** (session 26's first-DLSS-frame
timeline + the +0x8102d stall; vodka.exe+0x23cf683 is a .data static, not
code — symbolicated against the downloaded v0.7.6 release binary in
upstream-work/bin/), **the plain-Dispatch DRED stops** (BatchCullInitArgs
9146291b/e30970f — upstream PR #3683's mesh-drain barrier is the candidate).

P1s with concrete sketches: #3544 keep_sr_room (ryaav's complete patch;
fork dlss.rs:1732 still has the 0.7.6 rule), #3255 budget placement_cap
(cardmem.rs:986), #3111 lighting-split A2-before-A1 (+ the #3666 fix),
#794 diagnostics entry gate (draw.rs:9409's !check_constants), #2782
firstperson selecting() deadlock (upstream PR #2365 port),
#2711 4K HUD plane + warp guard (upstream PR #2808 port), #764 GI grid
rows (upstream PR #1123 port), #1339 packed-meshlet foliage, #3662,
#2068/#2580/#2762 late-streaming trio, #2185 pingpong-exchange default
(three reporter A/Bs; visual retest needed before a flip), #2254 WASAPI
non-spatial fallback, #2445 promoted-bindings vs RenoDX.

## Symbolication assets for the next lanes

Upstream's v0.7.6 `vodka-win64.zip` (the exact binary reporters crash on)
downloaded and stripped-symbol tooling written: `scripts/symbolicate_23b.py`
parses PE .pdata function bounds and extracts the Rust &str (ptr,len)
constants each function references — #506's fork-side site b2db65 names
larp-shader emit/lower.rs; #1292's 88db6f sits beside alloc/string.rs. The
write-0x10 thunk at 5c405 (#3166 class) needs one more hop (its callees
carry no strings); the crash RVAs are in the script's TARGETS list.

## Validation (every commit, on the combined tree after the race rebase)

workspace `cargo check --target x86_64-pc-windows-gnu --locked --tests`
green; clippy `-p larp-gpu --lib -D warnings` green; launcher tsc --noEmit
green (the 126-error surface I also repaired was carried by session 27's
identical repair at rebase), node --test **123/123**, vite dist build green;
excluded-token gate over all added lines: zero hits (the removed lines were
the only "linux" carriers). Reporter A/B on tier-0/1.0 GPUs (#3262 class),
RTX 50-series cold boots (#3641) and >=4K DLSS-Q sessions (#2652) remain the
on-hardware residuals CI cannot give.

## Race log

Session 27/K's 48-commit wave landed mid-session (their closeout fb82aba
says it, not the docs diff, was the race marker). The rebase onto fb82aba
replayed all three unique commits clean; the launcher commit's conflicts
resolved to their side per the duplicate-dropping precedent, and every
overlap was substance-verified before the drop: their OVER list lacked my
three hashes, their tree had no background auto stand-down and no
zero_unbuilt — all three kept; their launcher/src has no shell/state/render/
pages/paths/persistence orphans (same cut, plus the fit-host.ts mount mine
had queued).

## Running totals

PRs 96/200 (no new ports this session — all three commits are fork-authored
issue fixes). Issues 1,255/100 cumulative dispositions (1,046 + this
session's 209). Master ledger: 1,155 issues verdicted with quoted evidence
(upstream-work/master_ledger23.json; download/ISSUE_LEDGER_SESSION_28.json).
