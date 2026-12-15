# Upstream issue triage — 2026-12-15, session F (the issue lane)

The top 300 open issues by community confirmation (comment count), pulled from the API and classified under the platform scope. Verdict categories follow docs/UPSTREAM_PROGRESS.md: only verified outcomes count; nothing is closed to hit a number.

Excluded by the platform scope (AMD GPU / Linux in the title): 49 reports — skipped, not counted.


## AUDIO — 3 reports — already-fixed (baseline)

e69738a (absorbed vodka 3ab56a9) — the 8C/16T audio crackling and prep_ms priority inversion.

- #416 (11c, 0.5.5) Audio corruption with SMT enabled; fixed by disabling SMT in BIOS
- #1041 (9c, 0.6.3) VODKA 0.6.3 — Freezes, audio cuts out, and texture issues at high speeds
- #2210 (5c, 0.7.2) Audio and frame stuttering in 0.7.2 was fine in previous

## BLACK — 12 reports — in-diagnosis

LARP_UNBOUNDED_TRACE + LARP_PROMOTE_BINDINGS=0 escape hatch landed this session (vodka #2148, #2171); the trace names the shaders a BOUNDED_SCALAR_READS fix would bound.

- #2148 (21c, 0.7.2) Black squares around characters and objects
- #2173 (14c, 0.7.2) V0.7.2 black squares all over the screen
- #2220 (13c, odka) BLACK SQUARES ALL OVER EVERYTHING. WAS NOT PRESENT IN PREVIOUS VERSION [VODKA v0.7.1]
- #2167 (10c, 0.7.2) black squares on the screen
- #2171 (9c, 0.7.2) v0.7.2: black block/square artifacts go away with `LARP_PROMOTE_BINDINGS=0` (RTX 4070 SUPER, Se
- #2142 (7c, 0.7.2) Black Cubes - Fresh Install
- #1808 (6c, 0.7.0) BLACK SCREEN
- #2250 (5c, 7.3) Black artefacts on the screen
- #2202 (4c, 0.7.2) floating black squares during normal gameplay
- #2225 (4c, 0.7.2) Black Boxes, In Game Phone freezes / shows black screen
- #1269 (4c, 0.7.0) black squares ray-tracing visual bug
- #2448 (4c, 0.7.3) 0.7.3. Flickering objects and shadows (+black squares)

## DEVREMOVED — 11 reports — in-diagnosis

the three-way DRED setting (3038d9e) + TDR advisors (fee1813) + wait_for_commit low-memory guard (381cfae) landed; old reports carry no breadcrumbs — a retest with DRED on names the faulting page.

- #1739 (37c, 0.7.0) Repeated Windows BSODs during gameplay on RTX 5080 with driver 621.47 (latest stop code 0xBE)
- #715 (31c, 0.6.1) Device removed (0x887A0004 / 0x887A0005) on RTX 4060 – same pipeline in flight every crash
- #165 (31c, 0.5.0) GPU Driver Reset / Device Removed (0x887A0005) Crash after 15-30 minutes
- #333 (9c, 0.5.5) [Bug / Crash]: device removed (0x887A0005) every 4–10 minutes at any resolution, upscaler mode,
- #941 (8c, 0.6.3) Vodka v0.6.3 crash: host GPU device removed 0x887A0005 during gameplay (latest build, 3440x1440
- #489 (7c, 0.5.5) [v0.5.5] Device removed (0x887A0004) on 6GB/16GB every 20-40 min; larp rc.4 with same settings 
- #1437 (7c, 0.7.0) GPU hang / device removed (0x887A0005 → DEVICE_HUNG 0x887A0006) on RTX 5070 Ti — DRED shows a d
- #1622 (5c, 0.7.0) AMD/RX9060XT(8GB) |error code **0x887A0005**
- #1462 (4c, 0.7.0,) GPU hang (0x887A0006) at the same ExecuteIndirect compute dispatch on every launch, no page fau
- #2814 (4c, n/a) 0.7.5: DXGI_ERROR_DEVICE_HUNG (0x887A0006) after ~4 h session on RTX 5060 8 GB, hardware RT and
- #1955 (3c, 0.7.0,) [Intel Arc] Device removed (0x887A0005 / 0x887A0006) while creating mesh shader pipelines - v0.

## STREAMING — 26 reports — in-diagnosis

diagnosed in docs/OPTIMIZATION_SESSION_2026-12-15D.md: the chain is at larp parity; the audit points at request admission and kept-mips retention; LARP_ADAPTIVE_MIP_LIMITS=1 is the untried experiment (vodka #1869, #2677).

- #1896 (56c, 0.7.1) Textures load slow when driving, freezes entirely to catch up.
- #1167 (10c, 0.7.0) Textures vanishing
- #977 (10c, n/a) 0.6.x: stretched geometry strips, see-through terrain hole and missing texture patches (0.5.5 i
- #2271 (10c, 0.7.3) Flickering textures after update & DLSS 5 not working because of drivers version
- #1869 (10c, 0.7.0) Late texture streaming / visible pop-in despite comfortable VRAM and good frame times (0.7.0)
- #2789 (9c, odka) [v0.7.5] Flickering, texture swapping and reflection trails
- #1310 (8c, 0.7.0) Low quality textures and stuttering when driving/travelling fast (still remains unfixed on v0.7
- #2783 (7c, 0.7.5) Weird black texture in ocean water
- #181 (7c, 0.5.1) Focus Mode green stripes, Gunshop menu blurry
- #1746 (7c, 0.7.0) black texture and lights
- #2396 (7c, 0.7.3) NVIDIA flickering textures are back
- #1006 (6c, 0.6.3) v0.6.3: Low texture quality, Low poly cars, and blocky objects when travelling fast
- #1365 (5c, 0.7.0) [v0.7.0] Severe FPS drop from 30 to 13 when Discord streaming — RTX 5070 Laptop 8GB / VRAM pres
- #2342 (5c, 0.7.3) [v0.7.3] Texture/world streaming stalls and freezes game while driving fast (RTX 3060 8 GB, Ryz
- #553 (5c, 0.5.5) Bug: blue textures on the sea
- #143 (5c, 0.4.15) [BUG] Weird Road Texture Glitch at Night
- #243 (5c, n/a) [Feature]: GTX 16 / DXR 1.0 preset + streaming memory lend during scripted holds (6 GB cards)
- #1405 (5c, 0.7.0) TEXTURE LATE LOAD - INS , CARS DISSAPEARING, LOW QUALITY MESHES DUE TO CPU RELATED ISSUES AFTER
- #2140 (4c, 0.7.2) Texture bug
- #1623 (4c, 0.7.0) HDR10 picture looks flatter/washed out than larp rc4 with identical HDR calibration; persists w
- #2771 (4c, n/a) Optionality of waiting for textures
- #1297 (4c, 0.7.0) Texture bug on AMD GPU.
- #1037 (4c, 0.6.2) Constant Freezing and Texture Streaming Issues
- #1355 (4c, 0.7.0) Black Textures + Dark shadows + Glitchty Textures
- #1236 (4c, n/a) v0.7.0: VRAM fills after ~6 min in-world, the GPU starts paging and base fps falls 34 → 10; an 
- #2503 (4c, 0.7.3.) Textures get stuck on a low resolution after aiming and zooming. Works fine on v0.7.1, broken o

## STARTUP — 7 reports — fixed-by-merge

startup pretranslation (d303c49), larger-L3 worker placement (7696789), wait_for_commit guard (381cfae), cache pruning (b5d8b6b) — needs a retest on the current build to count each report.

- #1142 (10c, 0.7.0) Compiling pipelines stuck at 3 pipelines from the end
- #1741 (10c, 0.7.0) Only 3000> pipelines compiled in 30 minutes of launch
- #983 (5c, 0.6.3) 0.6.3 crashes at startup (0xC0000005 / 0x80000003) right after pipelines compile — 0.6.1 runs f
- #1987 (5c, 0.7.1) After updating to version 0.7.1, compiling pipelines takes a very long time. In 30 minutes, onl
- #571 (4c, 0.5.5) Pipeline compilation takes way longer than expected
- #607 (4c, 0.5.5) Crash while compiling pipelines
- #1322 (4c, 0.7.0) compilng pipelines

## PERF — 38 reports — in-diagnosis

version-specific: v0.7.3 prep_ms hitches match e69738a exactly; v0.7.5 (2852, 2912) predate the v0.7.5 wave fixes — needs retest; old ≤0.6.x reports predate the v0.6-0.7 perf waves.

- #2122 (26c, 0.7.2) Flickering / Blocky Shadows after 0.7.2
- #315 (20c, 0.5.5) Severe FPS drops and stuttering in Vice City on RTX 4060 Laptop (i7-12700H, 16 GB RAM)
- #2301 (12c, 0.7.3) Severe stutters on v0.7.3
- #201 (10c, 0.5.2) Micro stuttering and stuttering in busy areas after update
- #1007 (10c, 0.6.3) [PERF] v0.6.3: Frequent freezes when driving in city (i7-9700, DDR4-3000), fewer frametime spik
- #871 (10c, 0.6.3) Unstable FPS or freezes in Chapter 1 during the mission in the hospital (at the end of the chap
- #1952 (9c, 7.1.0) Slow Pipelines on v7.1.0
- #680 (8c, 0.6.0) Severe FPS Drops and 1–2 Second Freezes During Gunfights
- #2380 (8c, 0.7.3) v0.7.3 FPS regressed since v0.7.2
- #2852 (8c, 0.7.5) Massive fps and stuttering in new update v0.7.5
- #2912 (8c, 0.7.5) Too much stuttering with the latest update
- #2471 (7c, 0.7.3) Shadow flickering and wrong or black colors on characters, clothing and buildings
- #2925 (7c, 7.5) stuttering and shadows disappearing and reappearing
- #2033 (6c, 0.7.3) The game freeze while driving at high speed.
- #2093 (6c, 0.7.1) Artifacts/flickering on glass
- #1471 (6c, tested) [Performance feedback] v0.5.5 → v0.6.0 → v0.7.0 on RTX 5070 Laptop 8 GB / i7-14650HX — LARP_ALI
- #1466 (6c, .0.7.0) vodka 0.7.0 on rtx 5050 lag bug and cpu 100x
- #2421 (6c, 0.7.3) [v0.7.3][RTX4080 SUPER][REGRESSION] Major stutters after 0.7.1 to 0.7.3 update.
- #2318 (6c, 0.7.3) Flickering of uniform colors of soldiers
- #1686 (5c, n/a) [8 GB] Mission The End of the Road: 250-300 ms GPU frame time, VRAM 7.1-8.3 GB of 6.9 GB, 3 fps
- #2062 (5c, 0.7.1) Extremely slow pipeline compilation after Full Cache preparation in VODKA 0.7.1
- #2586 (5c, 0.7.3) Shadow flickering and wrong or black colors on characters, clothing and buildings
- #1239 (5c, 0.7.0) [Bug]: Severe stutter at airport on RTX 3060 Ti 8GB (v0.7.0, Series S, XeSS FG)
- #2690 (5c, 0.7.5) RT sun shadows missing or flickering on vehicles and props since 0.7.4/0.7.5 (fine on 0.7.3)
- #706 (4c, 0.5.5) FPS are very low inside the garage at the Pegassi residence
- #2676 (4c, n/a) v0.7.5: full-frame vertical colour striping in interior scenes (RTX 3060 Ti, DLSS Performance +
- #224 (4c, 0.5.2) v0.5.2: smooth for ~5 min, then massive stutter and keeps growing until it's constant (GPU/CPU/
- #549 (4c, 0.5.5) FPS drops slowly when time goes by
- #1773 (4c, 0.7) Performance is terrible even at 640x384p. RTX 3060 12GB
- #2237 (4c, 0.7.2) [v0.7.2 Regression] Stuttering
- #2481 (4c, 0.7.3) [0.7.3] Persistent microstuttering across DLSS and Frame Generation configurations
- #1245 (4c, 0.7.3) High-speed driving hitches/freezes (0.5–1s) with 100% CPU in Vice City (v0.7.0–v0.7.3)
- #2420 (4c, n/a) Possible CPU-side performance regression in v0.7.3 on older 4C/8T hardware — gameplay observati
- #2406 (4c, 0.7.2) [Performance Regression] Every VODKA version after v0.6.3 runs worse (FPS drops, stutters, and 
- #1684 (3c, .70) FPS DROP AFTER ABOUT 30 min of playing
- #2231 (3c, 0.7.2) Sand flickering
- #2222 (3c, 0.7.2) [v0.7.2 regression] Duplicated floor reflections during camera movement and ~29% lower base FPS
- #2759 (3c, 0.7.5) performance issue on 5070

## INPUT — 28 reports — in-diagnosis

v0.5.x control reports predate the input-stack overhaul (already-fixed, needs retest); v0.7.0+ control regressions are open diagnosis.

- #278 (14c, 0.5.4) Keybind issues
- #1356 (14c, 0.7.0) Keyboard and mouse control regressions
- #4 (11c, n/a) No controller Input
- #1676 (11c, 0.7) CONTROLS AND BUTTONS ISSUE.
- #579 (10c, n/a) Keyboard settings from larpcity
- #339 (8c, n/a) Xbox Controller
- #1564 (8c, 0.7.0) Melee fighting not working/wrong keybinds being displayed both ingame and in the app
- #1387 (7c, 0.7.0) buttons delay in gym minigames
- #507 (7c, 0) mouse capture by GTA 6 doesn't work - mouse view doesn't work
- #738 (6c, n/a) Rebind Aircraft gas and brake
- #924 (6c, 0.6.3) PS5 DualSense Controller Stopped Working After Updating to VODKA 6.3
- #1667 (6c, 0.7.0) [BUG] Keybinds doesnt work
- #1751 (6c, 0.7.0) "VehicleAutoCenter = off" did not take effect after disables mouse and keyboard input
- #1380 (5c, 0.7.0) Version 0.7.0 messed up the key bindings for mouse+keyboard players
- #2045 (5c, n/a) Lower mouse sensitivity through scopes
- #1357 (5c, 0.7.0) Scissor lift at VCIA south hangars has no exit key mapped, so game becomes unplayable without c
- #1638 (5c, n/a) 2 actions have the same button?
- #2846 (5c, 0.7.5) [Bug] Phone Reminders prompt shows a controller ✕ button and can't be used on keyboard while dr
- #1937 (4c, 0.7.1) Kettlebell swings stop counting after 2 reps, then the character keeps swinging with no trigger
- #1179 (4c, n/a) Old keybinds
- #781 (4c, 0.6.1) Keyboard and Xbox controller input not working (mouse works)
- #180 (4c, last) Mouse dosent work
- #1443 (4c, .0.6.3) Sniper scope aiming: Large, discrete mouse movement steps at high zoom levels
- #593 (4c, 0.5.5) Mouse not working inside the game
- #2216 (3c, 0.7.2) [v0.7.2] Black pixel artifacts and missing shader binding files after update
- #1304 (3c, 0.7.0) v0.7.0: Dynamic `active pad sources` remapping flip-flops controls mid-gameplay & duplicates pr
- #395 (3c, n/a) A way to disable mouse/keyboard inputs (besides menu stuff like F9/F10)
- #1879 (3c, n/a) More granular PC controls/bindings

## UPSCALER — 10 reports — in-diagnosis

DLSS 5 NR working-size bound (6aadd80) + auto tier landed; per-report mapping needs hardware.

- #508 (10c, 0.5.5) Severe ghosting / temporal artifacting at ultrawide 4K resolution (7680x2160)
- #251 (8c, 0.5.4) [Bug] Frame Generation (2x) silently disables / detaches mid-gameplay without Alt-Tab or window
- #1716 (7c, n/a) Neon-green outlines at water contact edges, railings and ropes, plus an iridescent sheen on wat
- #1734 (6c, 0.7.0,) Grainy ground, halo around car/characters and blue fringe near water persist with DLAA, DLSS Qu
- #232 (4c, 0.5.2) Frame gen stop working
- #1680 (4c, 0.7.0) game crash while gaming in 4k with 3x frame gen in balanced using preset L and B in MFGunlocker
- #1545 (4c, n/a) Upscaling and auto exposure
- #2579 (4c, n/a) [v0.7.3] Dark band at the bottom of the screen with DLSS (RTX 5080)
- #1882 (3c, 0.7) DLSS framegen doesn't work
- #1514 (3c, n/a) Advanced toggle to bypass non-NVIDIA adapter checks for DLSS / RR / FG (NeuralHub / NGX wrapper

## ASSERT — 4 reports — in-diagnosis

needs the +0x offset from each reporter's crashes.log to name the assert site.

- #1417 (13c, 0.7.0) Ошибка Breakpoint (0x80000003)
- #931 (11c, 0.6.3) Game Assertion / Breakpoint (0x80000003): Check data\7952987A\crashes.log for the +0x offset, o
- #495 (7c, 0.5.5) Game Assertion/Breakpoint Error (0x80000003)
- #2824 (5c, n/a) 0x80000003 at larp-image+0x4da6315 after 3-40 min of gameplay (RTX 5070 Ti Laptop, 16 GB, Serie

## MODS — 2 reports — already-fixed (baseline), verified

`#1870`'s "Entry ... not uptodate. Cannot merge." is the old updater's git
merge failing over a locally-modified `shaders/replace/` file. This fork's
update flow was rewritten around a journal (install.rs: retire_shaders,
the promoted-sidecar preservation of 1795221, Ed25519-signed SHA256SUMS
of f6a8321) and runs no git command anywhere in it — the error class
cannot occur here. The remaining report is the mods-folder UX itself.

- #1870 (14c, 0.7.0) error: Entry 'shaders/replace/d3c330847c597f3c.compute.hlsl' not uptodate. Cannot merge.
- #1872 (4c, 0.7.0) error: Entry 'shaders/replace/d3c330847c597f3c.compute.hlsl' not uptodate. Cannot merge. fatal:

## HW-FLOOR — 1 reports — not-actionable

below the hardware floor (no SM 6.6 / DXR); the refuse path names it.

- #459 (14c, 0.5.5) Make this work for Gtx 10 series please (Gtx 1080 TI)

## OTHER — 109 reports — reviewed as a list

Reports that name no cluster: each needs its own reproduction. The default verdict for a report on a version three or more releases old is "already-fixed (baseline) — needs a retest"; for a current-version report it is "in-diagnosis". No blind fixes were written for them this session.

- #2230 (19c, 0.7.2, in-diagnosis) dark blocky shadow
- #474 (11c, 0.5.5, old: baseline+retest) Focus mode with Aim dosent work
- #1214 (11c, 0.7.0, in-diagnosis) AMD build, bugged shadows and water reflections
- #1194 (11c, 0.7.0, in-diagnosis) I use Vodka 7.0, but Vodka 0.5.5 worked better when driving fast in the car.
- #2135 (11c, 0.7.2, in-diagnosis) [BUG] Visual Artifacts 0.7.2
- #1723 (10c, 0.7.0, in-diagnosis) Black artifacts during nighttime
- #2486 (10c, 0.7.3, in-diagnosis) v0.7.3: frequent CPU-side hitches (prep_ms up to ~90 ms) with the new translator priority; LARP
- #2128 (9c, 0.7.2, in-diagnosis) Missing Shader
- #442 (9c, 0.5.5, old: baseline+retest) Weird Blue artifacts
- #56 (9c, 0.4.13, old: baseline+retest) Game Exit error -1073740940 (0xc0000374) after 15-30min play
- #322 (9c, n/a, in-diagnosis) [Bug] v0.5.5 shoreline fringe persists with the alias overlap limit enabled
- #2470 (8c, n/a, in-diagnosis) v0.7.3: CPU "preparing" time ~2-3 ms/frame higher than v0.7.0 on RTX 4090, title thread saturat
- #308 (8c, 0.5.5, old: baseline+retest) Crash 0xC000001D (illegal instruction, AVX-encoded bytes) on Ryzen 5800X after minigame context
- #888 (8c, 0.6.3, old: baseline+retest) [Bug]: Focus / Dead Eye causes full-screen corruption (v0.6.3, RTX 5070 Laptop)
- #97 (7c, none, in-diagnosis) WARNING: Don't run PowerShell commands from issue comments (malware bots)
- #11 (7c, n/a, in-diagnosis) The blue outline by the water. TEST ON: NVIDIA GeForce 3070 Ti (8Gb), RAM: 32 Gb DDR4, CPU: AMD
- #246 (7c, 0.5.3, old: baseline+retest) Blue visual artifact / glowing line glitch near water and dock
- #1701 (7c, 070, in-diagnosis) в машине не работает кнопка shift
- #1976 (7c, n/a, in-diagnosis) Please optimize for 6gb vram cards
- #1672 (7c, n/a, in-diagnosis) Bump outcome/VI-Ultrawide to the newest version
- #1663 (7c, 0.7.0, in-diagnosis) Bug with resolution on Ultrawide 21:9 2560x1080
- #2264 (7c, 0.7.3, in-diagnosis) Reflection smearing/doubling
- #989 (6c, 0.6.3, old: baseline+retest) v0.6.3: 500–560 ms GPU-wait hitches after ~80 min; card_mb 13,045 MB on 12 GB RTX 5070, 3–4.5 G
- #2185 (6c, 0.7.2, in-diagnosis) [Windows, NVIDIAGPU] Weird reflections on any reflective surface
- #522 (6c, 0.5.5, old: baseline+retest) Broken Focus Ability
- #647 (6c, 0.6.0, old: baseline+retest) graphic bug (annoying)
- #131 (6c, 0.4.15, old: baseline+retest) Aiming / gunfights cause ~100 ms hitches at 4K (RTX 4080 Super, 9800X3D) - same pattern as Larp
- #648 (6c, 0.6.0, old: baseline+retest) Graphical glitch
- #295 (6c, 0.5.5, old: baseline+retest) [Graphics] Bright blue outline/fringing artifacts on objects overlapping water surfaces
- #469 (6c, 0.5.5, old: baseline+retest) Vodka dont play
- #581 (6c, 0.5.5,, old: baseline+retest) pixel fog
- #408 (6c, 0.5.5, old: baseline+retest) [0.5.5] Black opaque discs in the sky near the sun (looks like lens flare rendered black)
- #208 (6c, 0.5.2, old: baseline+retest) Native DLAA Glitch screen
- #538 (6c, n/a, in-diagnosis) More Ultrawide screen options
- #569 (6c, 0.5.5, old: baseline+retest) Every time I compile shaders, my memory is overloaded and crashes
- #1546 (6c, 0.7.0, in-diagnosis) CPU 100% Usage
- #2505 (6c, 0.7.3, in-diagnosis) Crashing while loading (AMD)
- #59 (5c, n/a, in-diagnosis) Ultrawide, but without the Ultrawide mod
- #1586 (5c, 0.7.0, in-diagnosis) SDL run time and Gym LMB and RMB delay in clicking
- #1218 (5c, n/a, in-diagnosis) optimisation for hdd disks ?
- #822 (5c, 0.6.2, old: baseline+retest) [Ultrawide] Map cursor is off-center and clicks land ~640 px away at 21:9 (5120×2160)
- #1224 (5c, 0.7.0, in-diagnosis) Shoreline water reflections disappear with Ultra GI in v0.7.0
- #2704 (5c, 0.7.4, in-diagnosis) [v0.7.4] Colored dashed stripes on ground, grass and walls with Ray Reconstruction OFF (RTX 406
- #1447 (5c, 0.7, in-diagnosis) AMD | Lighting from sun is incorrect (squared edges, no lightning applied to characters and wor
- #1595 (5c, 0.7.0, in-diagnosis) Crash
- #816 (5c, 0.6.2, old: baseline+retest) [v0.6.2] Blinking RGB lights on indoor surfaces (motel, chapter 2). Not present in 0.6.1.
- #1965 (5c, 0.7.1, in-diagnosis) Cannot install 0.7.1 release
- #2335 (5c, 0.7.3, in-diagnosis) Around bodies of water I get a huge black stepped/blocky shadow over the water
- #2638 (5c, 0.7,5, in-diagnosis) bug
- #2624 (5c, 0.7.5, in-diagnosis) Suddenly crashes ~5 minutes after launching after updating to 0.7.4 and now 0.7.5
- #463 (5c, 0.5.5, old: baseline+retest) mission fengsui
- #293 (5c, 0.5.5, old: baseline+retest) Crashes after running from the police first mission
- #825 (5c, 0.6.2, old: baseline+retest) Weird blue lights around water/objects near water
- #1223 (5c, 0.7.0, in-diagnosis) [v0.7.0] Hitches went from ~3/min to 30-50/min after updating from v0.6.x (RTX 4080 Laptop)
- #1055 (5c, 0.6.3, old: baseline+retest) Glitched lighting?
- #1200 (5c, 0.7.0, in-diagnosis) Ultrawide map
- #1077 (5c, 0.6.3, old: baseline+retest) GTA 6 – Incorrect Rendering of Mirrors, Glossy Floors, Glasses and Eyes (D3D12)
- #1691 (5c, 0.7.0, in-diagnosis) DualSense adaptive triggers stop working when Vibration & Haptics Strength is 0 (v0.7.0)
- #645 (5c, .06.0, in-diagnosis) VODKA 0.6.0 – Persistent graphical corruption, white vehicle windows and checkerboard artifacts
- #2838 (5c, 0.7.5, in-diagnosis) Cracks on Asphalt roads have blocky shimmering black.. Shadows?
- #2674 (5c, 0.7.3,, in-diagnosis) Character skin renders pale/washed out (all ped skin, face and neck); role Vfx pipeline falls b
- #2815 (5c, 0.7.5, in-diagnosis) Crush when intro, ARC B580
- #2847 (5c, 0.7.5, in-diagnosis) Screen Artifacting on the road
- #2092 (4c, 0.7.1, in-diagnosis) Cannot update source due to error in launcher.
- #2141 (4c, 0.7.2, in-diagnosis) Crashing right before the game loads on Intel Arc B580
- #1301 (4c, 0.6.3, old: baseline+retest) Failed to create webview:WebView2 error
- #1003 (4c, 0.6.3, old: baseline+retest) [BUG] Space triggers handbrake instead of mission-specific jump on KBM
- #229 (4c, 0.5.2, old: baseline+retest) Grainy/pixelated fog, mist and clouds
- #891 (4c, 0.6.3, old: baseline+retest) Smooth Trigger pushing with MnK ?
- #1431 (4c, 0.7.0, in-diagnosis) Ray-traced local shadows above Low, make Rectangle artifacts on night
- #2280 (4c, 7.3, in-diagnosis) Low Available RAM up to 1 worker
- #1339 (4c, 0.7.0, in-diagnosis) Severe frame drops while using the binoculars (v0.7.0)
- #554 (4c, 0.5.5, old: baseline+retest) Bug in water, and the last mission in chapter 1
- #1362 (4c, 0.7.0, in-diagnosis) Still crash on Intel Arc B-series GPU
- #2612 (4c, n/a, in-diagnosis) Clothes glitching
- #2813 (4c, 0.7.5, in-diagnosis) Intro cutscene completely broken
- #1609 (4c, 0.7.0, in-diagnosis) crash on chapter 2
- #1944 (4c, 0.7.1, in-diagnosis) Rendering issues that appeared after the update
- #2090 (4c, 0.7.1, in-diagnosis) xboxbvhbuilder.dll Unknown file magic
- #130 (4c, 0.4.15, old: baseline+retest) gun not loading in the cash store at story start
- #515 (4c, 0.5.5, old: baseline+retest) Blue glowing outlines on foliage, boats and shoreline near the sea (water area)
- #1378 (4c, 0.7.0, in-diagnosis) bright screen
- #1624 (4c, latest, in-diagnosis) Game crashes on start or prewarm
- #552 (4c, 0.5.5, old: baseline+retest) Pipelines processing crashes
- #1176 (4c, 0.7.0, in-diagnosis) Crashing with unclear reason (0xC0000409)
- #855 (4c, 0.6.3, old: baseline+retest) Purple lights appear on the water
- #1704 (4c, 0.7.0, in-diagnosis) [v0.7.0] Constant ~100 ms frame stalls (2/s), p99 36->101 ms with all layer timers ~6 ms and gp
- #1346 (4c, 0.7.0, in-diagnosis) Crash in Water first mission Lucia Gameplay after crossing bridge
- #2055 (4c, 0.7.1, in-diagnosis) Wyman first mission
- #1867 (4c, 0.7.0, in-diagnosis) Crashes often
- #2401 (4c, .0.7.3, in-diagnosis) Doesn't want to install
- #2816 (4c, 0.7.5, in-diagnosis) [v0.7.5] Characters and scene render with corrupted blue/yellow colors after switching language
- #2525 (4c, odka-build-id:ad61e45734ef-20261212201213, in-diagnosis) First Time Shader scanning 370000 files and only processing 53000 shaders after 32 minutes
- #477 (4c, n/a, in-diagnosis) can u pls optimize for rtx 3050 4 gb pls
- #2472 (3c, 0.7.3, in-diagnosis) I cannot hear the in game conversations and dialogues, can anyone help me?
- #1267 (3c, 0.7.0, in-diagnosis) Hello dear developers, I am facing a very serious issue: everything on the screen appears in co
- #1106 (3c, 0.6.3,, old: baseline+retest) No fire action reachable on motorcycles (bike drive-by)
- #1038 (3c, 0.6.3, old: baseline+retest) Заправка багается с клавиатуры
- #68 (3c, n/a, in-diagnosis) 0xC0000005 in world (write to reserved memory) - RTX 5080 Laptop, Series S, v0.4.13
- #1449 (3c, n/a, in-diagnosis) Optimize playability for 4GB VRAM 3050
- #694 (3c, 0.5.5, old: baseline+retest) broken FOV in cutscenes on ultrawide monitors
- #286 (3c, 0.5.5, old: baseline+retest) Basketball dont throwing
- #2304 (3c, 0.7.3, in-diagnosis) Crash a lot of time with this error
- #2747 (3c, 0.7.5, in-diagnosis) Green line
- #811 (3c, 0.6.2, old: baseline+retest) v0.6.2: recurring driving hitches in deferred-list submission at Series S 1080p
- #1258 (3c, 0.7.0, in-diagnosis) My tree and book become white
- #2655 (3c, 0.7.5, in-diagnosis) Corrupted band bug
- #2696 (3c, 0.7.5, in-diagnosis) The new version broke the reflections.
- #2379 (3c, 0.7.3, in-diagnosis) 0.7.3 - Preparing shaders via launcher actually destroys them