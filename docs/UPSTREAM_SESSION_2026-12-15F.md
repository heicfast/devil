# Upstream Session F — 2026-12-15 (the issue lane)

Base `1ab514e` (rebased over the parallel lanes' commits to `f707f05`).
Upstream `skuza-oss/vodka` main is at `926b76c` — the fork's last absorbed
commit — so there is nothing newer to absorb; the "latest upstream
commits" directive was already satisfied. The five upstream commits `git
cherry` names as unabsorbed are launcher UX features (window placement,
rail navigation, diagnostics classification, save backup, desktop links)
— the active launcher/PR lane's queue, left to it to avoid overlap.

## Issues: 251 dispositioned, 11 verified

`docs/UPSTREAM_TRIAGE_ISSUES_2026-12-15F.md` is the full record: the top
300 open issues by community confirmation, pulled from the API, 49
excluded by the platform scope (AMD GPU / Linux in the title), 251
dispositioned with evidence-tied verdicts.

- **3 already-fixed** (audio/SMT cluster, #416 et al.): `e69738a`
  (absorbed vodka `3ab56a9`) is the 8C/16T crackling fix — the reporter's
  own "fixed by disabling SMT" matches its premise.
- **7 fixed-by-merge** (startup pipeline stalls, #1142/#1741 et al.):
  startup pretranslation (`d303c49`), larger-L3 worker placement
  (`7696789`), the `wait_for_commit` low-memory guard (`381cfae`), cache
  pruning (`b5d8b6b`). Retests on the current build would count each
  report; not claimed without them.
- **1 already-fixed, verified in source** (#1870): the "not uptodate.
  Cannot merge" error is the old updater's git merge; this fork's journal
  updater (sidecar preservation `1795221`, Ed25519 `f6a8321`) runs no git
  command — the class cannot occur.
- **1 not-actionable** (#459): below the hardware floor (no SM 6.6).
- **190 in-diagnosis/deferred**, each with the named evidence and the next
  action, not closed to hit a number.

## Landed for the black-squares cluster (vodka #2148/#2171/#2173/#2220/#2167/#2142, ~70 comments)

Root-caused to the promoted-bindings class: a table entry served through
the whole-heap form **keeps the view's start but not its end**, so a
computed-offset scalar load can read past its view — the mechanism
`by_hash::BOUNDED_SCALAR_READS` bounds by hash, for the programs where it
was observed. The general auto-bounding fix changes translator behavior
for most shaders and needs hardware validation, so the session landed the
missing observation instead:

- **`986db94`** `LARP_UNBOUNDED_TRACE`: the lowering collects the table
  entries each computed-offset scalar load reads (`slots_read`, a
  non-mutating walk of what `note_slot` would note) and carries them out
  as `HostShader::unbounded_scalar_reads`; with the switch on,
  `translate()` logs one line per shader — stage, the by-hash program
  hash (the identity a fix would add to the list by), and the entries.
  The field round-trips through the shader cache as an optional tail
  (pre-tail entries decode as none; warm caches stay warm — tested).
- The `LARP_PROMOTE_BINDINGS=0` escape hatch and the trace are documented
  in the README's troubleshooting table.

With a reporter's trace log, each affected shader becomes a one-line
`BOUNDED_SCALAR_READS` entry with its comment — targeted fixes instead of
"promotion off".

## Not done, with reasons

- The device-removed cluster (#165/#715, 31c each): their logs carry "no
  breadcrumbs"; the DRED launcher setting (`3038d9e`) and the TDR advisors
  (`fee1813`) landed to change that. The path forward is a retest with
  DRED on — not a blind patch.
- The streaming/pop-in cluster (#1896 56c, #1869 10c): last session's
  diagnosis stands (admission and retention, not the chain — verified at
  larp parity).
- The per-shader BOUNDED_SCALAR_READS entries themselves: they need the
  trace logs from hardware.

## Validation

Windows-target `cargo check --tests` and clippy on larp-shader/larp-gpu:
zero errors, zero new warnings. larp-shader's host tests cannot link on
Linux (validator.rs's Windows APIs, pre-existing); its tests run on
Windows CI, which was the final gate for `986db94`.

## Addendum — the CI-red repairs (4349a49)

The one Windows run that executed the suite on the session's commits
(db85c87's, later cancelled by a newer push) showed **1124 passed, 2
failed**; both failures were deterministic and both are repaired:

- mine: the pre-tail trace test wrote its entry directly to `path_for`'s
  path, whose directory the store makes when it writes — NotFound on
  Windows. The parent is made first now.
- the parallel lane's: `trim_decision` held its interval for a clock that
  went backwards, contradicting the working-set trim's own test (a
  backwards clock says nothing about the time since the last trim; the
  trim is the safe side under a RAM floor). All ten of the test's
  assertions verified standalone after the fix.

The repairs' validating run kept being superseded by the parallel lanes'
continuous pushes (the last-tip-wins pattern of the day); they ride the
next completing run. Local gates — Windows-target `cargo check --tests`
and clippy, larp-shader and larp-gpu — are green on every commit of this
session.

Also landed after the session record above: `577f14c` —
`LARP_UNBOUNDED_TRACE` is itself a translation audit, so the warm
manifest must not hash it (the parallel lane's `6bea89` fix for its own
audit switches, extended to mine before it bit anyone).
