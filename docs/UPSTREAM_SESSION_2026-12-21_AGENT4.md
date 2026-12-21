# Upstream session — agent4 (2026-12-21): gap map + v0.7.7 perf wave 8/16

Scope: all-days continuation. Deliverables this session: the refreshed
whole-window gap map (`docs/UPSTREAM_GAP_2026-12-21.md` — 321 post-cut
commits each with a verdict; deep ancestry check: upstream's full history
is 515 commits, pre-cut 100% shared, 0 missing) and the first half of the
Dec-16 v0.7.7 perf wave (7 ports landed + 1 verified already-carried).

Merged (see PROVENANCE rows for per-commit kept/dropped): a88725f8,
658fe2e9, d9ea23e9, 24754871, b96831ad, 907360fa, 7b818221; 8a34cee8
verified ALREADY-CARRIED (read_records_batch / raw_at_fast / vzeroupper
safecopy in tree; hashed-stripes half via the 7ce22e1b twin).

Races reconciled: single_card_list CI-red fix (lane's 2656ea96 kept);
two push races rebased clean; agent1-Q's batch B/C/D + 82200c5 claims
honored, zero overlap.

Remaining (exact continuation in todo/agent/assigned-4/progress.md):
c4a948a8, 75441f26, fcffdc13, ae5890b5, 2b493766, 2898e858, 6cf4b1bf,
1e913fe4 — then the docs-wave changelog rows, then gap-map §B mixed
bundles and §D bundle verification.

Risks: B3's published() port (from 3f1f5ef0) is the only machinery this
wave introduced that upstream built on the unported W1-W4 overhaul — if
a later port needs more of that commit, trace it there first. The
pre-existing duplicated hitch::note line in host.rs remains unfixed.
