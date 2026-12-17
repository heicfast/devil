# Upstream session 26 — 2026-12-17 (issue+PR lane, post-recycle)

Fork base at start: e389767 (reconciled with all parallel lanes; running totals
before this session: 86 PRs / 1043 issues per docs/UPSTREAM_PROGRESS.md).
Upstream head fetched: skuza-oss/vodka (0f331e0-era tree + the newest window).

## PRs merged (4, newest window 22:14–00:12)

| PR | Commit | Content | Validation |
|---|---|---|---|
| #3698 | f0ca38c | NaN MipLODBias normalised at the verdict (0-offset NaN fell to Verdict::Same and reached CreateSampler) | check --tests 0 err; test bin built; clippy clean; test ported |
| #3692 | d15f6b3 | mods.rs: a failed plugin host is retried in a later folder; same-name second host never double-loads | full vodka test bin builds (2 tests ported) |
| #3702 | c2df891 | Two wheel notches merge into one press after a late poll/long frame — both generators wait a later poll now | larp-hle check/tests 0 err; test bin built; clippy clean |
| #3687 (base half) | 80786ea | Live instance-table slab floor scales with streaming pressure (2 MiB/1 MiB/512 KiB) | check/tests 0 err; test bin built; clippy clean |

Plus one fork repair: f80f750 (peer lane's 154becc left larp-game clippy
`-D warnings` red — empty line after doc comment; found while gating #3702).

Deferred with reasons: #3687's own incremental commit (the poisoned-cursor
idle-sweep recovery) rides on the unmerged idle-sweep machinery our tree does
not carry — noted for the lane that ports the sweep; #3691 (387-line pacing
pair), #3695 (DualSense effects stack), #3699 (453-line RT fix, refs #2969),
#3706, #3707 all queued with concrete plans but out of this session's step
budget. Excluded by platform scope: #3690, #3689 (Radeon RX 9000), #3696
(Intel Arc B390), #3704 (RDNA2 hang), #3705 (no-repro launcher failure).

## Issues (the peer-lane P0 queue)

- **#3623 FIXED** (68535c5): below ray-tracing tier 1.1, `rt::structure()`
  dropped the title's RT compute dispatches whole — black/blown rendering
  (with #3262/#2845 the same class). The empty top level that `LARP_RT=off`
  binds is now built lazily for below-tier hosts too and bound on the None
  path: the dispatches run, rays hit nothing. A host that cannot build it
  keeps the old behaviour (no worse). check + clippy `-D warnings` clean.
- **#3573 diagnosed, not blind-fixed**: the family's fault is `mov rdi,[r15]`
  at +0x3de5cea with r15=0 — the SRL-prestream null-child walk; the same RVA
  the parachute guard covers but a *different call shape* (rbx 0x7eec,
  r14 5, rbp 8 — not the parachute's registers). Without the retail image
  bytes to verify a resume site, a VEH skip-guard would be a guess — the
  protocol forbids fake fixes. Written up in the triage doc for the lane
  with image access.
- **#3250 forensics delivered** (in the triage doc): the hang begins at the
  run's *first DLSS evaluation* (02:32:28) after a healthy 60 fps loading
  stretch; title-main waits inside the ingame_tick body for the render
  thread, a render worker waits on a phase dependency that never completes,
  every host thread idle, nothing bound (placement exonerated), all
  split/LPT/boost knobs already off per the reporter's bisect. Next lane's
  targets: the v0.7.3→v0.7.4 upstream present-path delta and a live
  LARP_SEND_AS_PREPARED=0 A/B.

## Environment events (recorded for the next lane)

Sandbox recycled at session start (clone + toolchain lost): rebuilt with
rustup 1.98.1 + the user-local mingw debs; `larp-gpu --lib` check green
(1m46s) before any graft. The dxc build-script marker (`target/shader-replace.dxc`)
died with the recycle, forcing a real dxc run that cannot exist on Linux —
reseeded (`dxc\0`) plus the preseeded dxil outputs; the full vodka test binary
builds again. Disk held (CARGO_INCREMENTAL=0 kept throughout).

## Validation summary

All four PR commits + the #3623 fix: `cargo check --target
x86_64-pc-windows-gnu` zero errors; clippy `-D warnings` clean for every
touched crate (incl. the larp-game repair); the relevant test binaries
built for the windows-gnu target; Linux-runnable tests (larp-formats 105/105
earlier sessions unchanged, launcher node tests untouched this session).
Native larp-gpu/larp-hle test runs remain blocked by the windows-future
crate on Linux — standing pre-existing condition; Windows CI covers them.

## Running totals

PRs: 86 + 4 = **90 / 200**. Issues: 1043 + 1 fixed (#3623) + 2 deep
dispositions (#3573, #3250) = **1046 / 100** (fixed-by-code 1, forensics
delivered 2). Record book: the triage doc addendum + this file.
