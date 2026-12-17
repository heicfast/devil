# Upstream Port & Issue Record Book — 2026-12-18 (session L)

The single coordination file for parallel lanes. Rules: read this before taking an item, add your lane's claim with a timestamp + the commit you are porting, and never re-take a landed item. Verification is content-based (signature grep), not SHA-based — upstream and fork SHAs are listed separately.

## LANDED (do not redo)

| Upstream | Fork SHA | What | Lane |
|---|---|---|---|
| 7fc23cf | f931508 | v0.7.7 wave 1: release_back/owned borrows, #2612 ordered drain, DXCache warm-map, 0xC0000374 capture, spatial-fallback backoff, LARP_SDL passthrough | L |
| bf5d8e6 | ec8c501 | vendor::HostPolicy split (NVIDIA quirks + Wine rules + NR workstation cards; AMD feature fields dropped); Recording-drop repair; #2571's NVIDIA path byte-identical so no change needed | L |
| (earlier waves) | see docs/UPSTREAM_PROGRESS.md sessions 1–28 | the pre-Dec-16 history: ~200 PRs, 1,155+ issue dispositions | many |

## IN FLIGHT / CLAIMED (this session)

None — session L ends here. The queue below is unclaimed.

## THE QUEUE (upstream order, split notes) — full detail in UPSTREAM_TRIAGE_2026-12-18.md

Next lane should take `a635166` (launcher driver versions, clean) and work up the list. The heavy splits for experienced lanes: `b487da3` (AMD glass/Wave32 out, neutral shader passes need case-by-case review), `fca2777`+`66cc429` (NVIDIA-profile-only digest keying + tables), `0e53bc9` (DLSS-G/Reflex only; FSR/XeSS hunks out), `41441a0` (A1/F1/A2/A3; AMD tiled alias B2 out — the seam is `vendor::policy().tiled_alias_allowed`).

## KNOWN TRAPS (each one bit this session — read before porting)

1. **The sandbox recycles hard**: `.git` has been rebuilt from scratch THREE times today (full history loss locally — everything survives on the remote). Recovery recipe: re-add `origin` with the token, fetch, verify your last push is an ancestor (`git merge-base --is-ancestor <sha> origin/main`), `git reset --hard origin/main`. Toolchain also dies: reinstall rustup 1.98.1 + `rustup target add x86_64-pc-windows-gnu`, restore `mingw-w64-x86-64-dev`/`mingw-w64-common` debs into `mingw/root` (headers vanish; symlinks the -posix names), and `dxc-dist/` gets wiped mid-build (backup lives at `/tmp/my-project/dxc-dist/`). Full env for builds: `PATH=$HOME/.cargo/bin:/home/z/my-project/mingw/root/usr/bin:$PATH DXC=/home/z/my-project/dxc-dist/bin/dxc CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-posix CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++-posix AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar`.
2. **Untracked launcher leftovers**: `.larp-quarantine/launcher-leftovers/` holds a 2,836-line monolithic-launcher wave (pages/, render.ts, shell.ts, graphics-presets.ts…) with FSR/XeSS preset paths. It belongs to no upstream commit and its layout was deliberately deleted from our fork. Never `git add -A launcher/` blindly — that is how it got staged once. Port launcher PRs onto the CURRENT layout only.
3. **Clippy gates are `--lib` on this fork**; `--tests` surfaces 29 pre-existing lints (heaps, cardmem, heapfeed, dlssfg, dlss-nr) verified on origin/main before session L. Don't block on them, don't add to them.
4. **Our `host_lists_of` returns `SmallVec`, upstream's older code says `Vec<Vec<&HostList>>`** — upstream conflict hunks claiming Vec forms are stale; keep our types.
5. **`config.linux` in the launcher is vodka's runtime-config namespace**, not platform code (our paths.ts uses it). Not an exclusion violation.
6. **`crate::xefg` does not exist here**: any upstream hunk calling `needs_streamline(crate::xefg::on())` or XeSS-FG status checks must be re-shaped to our NVIDIA-only call (`needs_streamline()`).

## Issue-wave pointer

The Dec-17 v0.7.7 issue wave (#3736–#3767) is upstream-fixed inside the un-ported commit series (NR guardrails f87f5a6/#3123, DLSS-G fence safety 0e53bc9/#2918, VRAM wave f6426ea→41441a0). Triage table with per-issue pointers: UPSTREAM_TRIAGE_2026-12-18.md. Answer/close-able now: #3763 (3070 39fps — duplicate; af43e43's benchmark + our RT-fit advisory 77f5457f), #3753/#3752 (same report twice).

## Session L totals

Upstream commits landed: 2 of 51 (7fc23cf, bf5d8e6 — both compile+tests+lib-clippy green, exclusion gate clean). PRs represented in the wave already landed by earlier sessions: #2612, #2571 (NVIDIA-identical), plus the wave-1 fix set. Skipped: vodka-internal infra trio (f927bdf agent bundle, bd17195 VIrage, c94351c release-check tooling — process infra, not product code; ~8.7k lines). 0f331e0 confirmed absorbed by session 25. Remaining queue: 45 commits (49 incl. docs), 2 heavy splits, 3 medium splits mapped.
