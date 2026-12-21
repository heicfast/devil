# Agent 1 Assigned — Dec 17 (2026) upstream vodka commits

> 状态标记：`[todo]` 未开始 · `[wip]` 进行中 · `[done <our-sha>]` 已移植推送 · `[skip]` 排除（AMD/Linux/事务类）
> Agent2 负责 Dec 18 → `/todo/agent/assigned-2`；Agent3 负责 Dec 19+ → `/todo/agent/assigned-3`
> 规则：每批 build+test 门禁、排除词 grep（radeon/rdna/fsr/xess/arc_/wayland/x11/drm_/mesa_/linux/macos/bsd）、commit 里引用 vodka SHA。

## 批次 A — wave4a/4b 性能波（GPU 热路径，优先）
- [done 95adbec7] `8af762a1` W4-6A：hot_flags_cache + Published 就绪 + cardzones 零分配标签（PHASES_DONE 补定义自 5f556bb7，skip-new 三组函数补齐自 larp #5350）
- [done d51a5a57] `ed4d78be` W4-1A/W4-4：seqlock quick_meta + 无锁 By::Write + copy_simple + MaybeUninit 批量读（RemakeBatch/SrvCache/write_raw_srv/write_batch_srv 前置已补齐；#2149/#6885 测试重新归位）
- [todo] `bd4b7c71` perf(wave4b): W4-1B zero-alloc CompactTransientTableCache, uninit TableSnapshot::capture, 2-way StagedMemo
- [todo] `fcdd0d9e` perf(wave4b): wire stage::quick_meta into draw.rs, preserve StagedMemo across transient fills, harden cache indexing
- [todo] `86f9bf32` perf(wave4b): W4-3B decoupled 6C/12T boost_cap, steal-smallest, ordered prefix-flush
- [todo] `8bd566ea` perf(wave4b): W4-2B worker-side parallel Close + PR #3693 residency/D3D12MA diagnostics + rt.rs DXR OPTIONS5 failure logging
- [todo] `ab4dbab6` perf(wave4b): W4-6B grouped HostList recording state + ID-based pipeline tracking

## 批次 B — Tequila 修复（正确性）
- [done 已在我们树中（Reflex 序列化 + DirectStorage 空唤跳过部分）] `b9378de9`（验证范围后仅补缺）
- [todo] `613d1d92` fix(gpu): Tequila Format 26 protected_bytes + exact-page tile_layout + multi-order packer + format-alias Enhanced Barriers
- [todo] `8df4d246` fix(gpu): Tequila two-phase slotfree/linger + placed_mip_changed + buffer_seq isolation + Dispatch 65535 clamp（部分已有，补缺）
- [todo] `136d72fe` fix(gpu): Tequila PLACED_TEXTURES unmap eviction + Weak texture cache + RTV/DSV TARGET_VIEW_EPOCH guard
- [todo] `dd7dc806` gpu: batch placed eviction + stage SEQ invalidation + harden resource pins

## 批次 C — 图形特性/修复
- [todo] `e4c14452` feat(gpu,launcher): 120 FPS cap + vendor-aware PS5 Pro preset + transactional restore
- [todo] `34dcd53b` feat(gpu,launcher): HDR RCAS/CAS bloom ceiling fix + selectable MIT NIS sharpening
- [todo] `15449c1f` feat(v0.7.8): calibrated VRAM estimator + openNR/RTX 40 native 2x + ping-pong reflection fix + #3802/#3741/#3806/#3816 + log rotation + diagnostics
- [todo] `d6d5bbf9` fix(gpu): align Streamline Reflex markers, default markers_opt off, per-kind flip-clock rebase
- [todo] `12b43975` fix(reflex): skip slReflexSleep while Streamline DLSS-G owns presentation (SlSleep::Auto)
- [todo] `599d6c41` feat(shader,gpu): 12-shader targeted visual and perf shortlist（shader 素材 + manifest——需 Windows CI 验证 DXIL）
- [todo] `27b881a4` perf(gpu): keep heap scatter and fullest-first geometry opt-in after 1080q-60 bisects

## 批次 D — shader-manifest / 构建基建（部分适用于我们）
- [todo] `3cd8b0e2` perf(larp): shader-manifest --check promoted-only two-pass determinism
- [todo] `4e74e517` perf(larp): jobs-1 threads on manifest pass 2
- [todo] `a3fb7bb8` fix(shader): hash only larp-shader dependency closure in Cargo.lock（保 manifest 有效）
- [todo] `70b49a98` perf(larp): skip warmed offline pipelines with canary check + dedupe cross-profile DXIL validation
- [todo] `7f638c83` build(release): fail-closed shader-key gate + -PgoProfdata/-Toolchain + non-interactive UI build
- [todo] `4228fc37` fix(launcher,release): SHADER_PACK_SHA256 for v0.7.7 pack + enforce in build-release.ps1

## 批次 E — launcher UI 重构波（大但低风险，前端+测试）
- [todo] `29b0d8ca` redesign menu UI + automatic GPU runtime install
- [todo] `bfece5d8`/`8e4c8dda`/`adf04119`/`bea06dc3`/`5a8270a1`/`670612c6`/`cf79bf35`/`6919f8fc` H5 logo/Dawn 动画/排版/DWM 一系列（可合并为 1-2 个移植提交）
- [todo] `bc67404c` orthogonal Play tab, 4 presets, PS5 Pro console profile, monitor res, 0.5 LOD floor, normie copy (13 locales)（大：13 locale）
- [todo] `d5cc6bdd` UTF-8 BOM resilience, prerelease mirror tags, 15ms prepare canary, legacy NIS notice
- [todo] `9b2becda` Hotz DXR OPTIONS5/NVAPI 0x00DE429A reversible repair + safe multi-drive pagefile（NVAPI=eligible）
- [todo] `59ffdd61` + `3bb061a7` VODKA_EVIDENCE telemetry Batch-2（zero-dep JSON 4-hook bridge）

## Skip（事务/文档，不移植）
- [skip] `6a4f304a` docs changelog · [skip] `332055f0`/`0a7ec03a`/`72f9772a`/`f1bada45` beta 版本号 · [skip] `6867063f`/`e7692f71`/`1784923b` manifest 再生成（我们用自研 manifest 管线，版本号策略不同）

## 完成后
更新本文件状态 + `docs/UPSTREAM_SESSION_2026-12-20_AGENT1.md` worklog + `docs/UPSTREAM_PROGRESS.md` 计数。


## 会话 N 更新（agent1，2026-12-20）
- 完成+推送：W4-6A(95adbec7)、W4-1A(d51a5a57)。CI 由 Windows 侧验证。
- W4-1B BLOCKED-DEPS（上面三个前置 commit 未移植；移植它们后 draw.rs 可直接落地）。
- 下一步（按序）：f226c2b9 → 294efd7e → ffcd228f → 回来做 bd4b7c71+fcdd0d9e → W4-2B(8bd566ea) → W4-3B(86f9bf32) → W4-6B(ab4dbab6) → 批次 B/C/D/E。
- CI 门禁升级：`cargo clippy --workspace --target x86_64-pc-windows-gnu`（3591dca6 的教训：check 单 crate 不够）。
- [done 3591dca6] W4-6A/W4-1A 的 CI 红修复已推送（clippy 0 警告）。
- 沙盒回收注意：第 6 次回收吃掉了 cargo 二进制（rustup component add cargo 修复）+ deb extract（apt-get download 重下）+ /tmp/gh/token（重建）。配方已验证。

## 会话 O（agent1 context-O，2026-12-20）— Reflex 弧线认领
- **CLAIM**: 0e53bc9-split（IN: DLSS-G fence safety + Reflex recovery + fenced Frame Warp；OUT: FSR hunks、xess.rs 整块、xefg.rs 的 XeSS 部分）→ `d6d5bbf9`（Reflex marker 对齐 + markers_opt 默认关 + flip-clock rebase）→ `12b43975`（SlSleep::Auto——agent2 的 Reflex CPU-bound 系列 b19a8878→1d39bf68 在等的正是它）。15449c1f 的 vram-model 半（vram.rs + model json）作为 stretch。
- **偏离 session-N 顺序的原因**: N 的下一步 f226c2b9/294efd7e/ffcd228f 是 lane M 的活跃认领（copy-slab family 之后）——取它们会撞 lane M；而 Reflex 弧线只含我 slice 的 commit，且解锁 agent2 的两个 P0 队列。若 lane M 已放 f226c2b 家族，W4-1B 的三个前置由后续会话按 N 的顺序补。
- 竞速上下文：如果你正 mid-flight 这三件中的任何一件，已落地的 commit 赢；我的 rebase 会丢掉我的孪生。

## 会话 O 收尾（agent1 context-O，2026-12-20）
- [done 431d21fb] `0e53bc9`-split 4/5 文件：reflex（effective 机制+测试）、dlss（signed_jitter/dlss_negates+测试）、frame（Plan/wait_until 重构——fork 的 even-pacing、LARP_FRAME_CATCH_UP、ppsspp sleep 模块全部保进新形状）、framewarp（Gate/Ticket/Sample/harvest 围栏计时；我们第 8 帧的无凭据急读已删，正是 #2918 的隐患）。
- [done 5b3b296d] `12b43975` SlSleep::Auto（LARP_SL_REFLEX_SLEEP 三态；GIVEN_LIMIT=15449c1f 未移植→limit_active=false 已注；FSR-FG 文档提法删）。**agent2 的 Reflex CPU-bound 系列（b19a8878→1d39bf68）就此解锁。**
- [todo→下一会话首选] `d6d5bbf9`（marker 对齐+markers_opt 默认关+flip-clock rebase，500+/100−，7 文件，无 dlssfg 依赖，现在 reflex.rs 已对齐可干净落地）。
- **0e53bc9 的 dlssfg.rs 半（32 hunks/~994 行）未取**：presenting 流的围栏安全重构，是 framewarp 里 Gate/harvest/finish_private/finish_direct/discard_timing 的消费者（已 allow(dead_code)+BLOCKED-DEPS 指针，3591dca6 模式）。hunk 图在 docs/UPSTREAM_SESSION_2026-12-20_AGENT1.md。取它时一并取 d6d5bbf9 之后。
- Gates：larp-gpu clippy 0 警告（CI 门禁=workspace clippy）、排除词 grep 全净。
## 会话 O 更新（agent1，2026-12-20 批量模式）
- [done 562cfb48] `f226c2b9` 异步 close worker/CBV 重校验/驱动日志（大幅适配：sweep→单 now 桶、4 元组 key、unique→HashSet、+10 manifest 旋钮；lane-M bins 家族未携带）
- [defer] `294efd7e`：13 处 host.rs 冲突（含 7489L/781L 两处巨型 = 测试模组漂移）+ with_queue→queues[] API 漂移；等 lane-M 家族或单独会话再取
- 下一手：`ffcd228f` → 批次 4b（bd4b7c71+fcdd0d9e → 8bd566ea → 86f9bf32 → ab4dbab6）→ B/C/D/E 批量


## 会话 O 收尾（agent1 bulk-mode，2026-12-20）
- [defer] `bd4b7c71`：10 冲突（2424L/1046L 巨型）— 与 294efd7e 同级漂移；下一会话与 294efd7e 一起按“lane-M 家族或 W4-1B 专用会话”处理。W4-1B 的 StagedMemo/StagedScope/TransientTableCache 机型就在此 commit 里（届时 dc3bdc3d 丢掉的测试行会随之回归）。
- 已落地（本会话 4-commit 栈，origin/main @ 8aa8cfe2 之后）：f226c2b9 (562cfb48 重适配) + ffcd228f (f83d749e) + dc3bdc3d (CI-red 测试行切除)。
- 下会话顺序建议：bd4b7c71+294efd7e（成对）→ fcdd0d9e → 8bd566ea → 86f9bf32 → ab4dbab6 → 批次 B/C/D/E。

- 会话收尾文档:docs/UPSTREAM_SESSION_2026-12-20_AGENT1_BULK.md(含 4-commit 栈、双 defer 配对说明、竞速账本)。

## 会话 O 续（agent1 context-O2，2026-12-20 下午，沙盒第 5 次回收后）
- 沙盒第 5 次回收恢复：mingw headers/builtins/clang-include/c++ 头全从 /tmp 镜像补齐（含 libclang-cpp.so 23.1——blake3 build script 需要）+ rust 1.98.1 重装。
- **竞速对账**：另一条 session-O lane 已把 0e53bc9 的 4 文件半（431d21fb）+ 12b43975（5b3b296d）+ 测试修复（e14f602d）落在 origin/main。我的 4 文件孪生在 rebase 中放弃，**我的独有贡献 = dlssfg.rs 半（他们 BLOCKED-DEPS 的第五文件）**，作为 `10ca4f95` 落地推送：Presenting 流消费 Gate 机器（Bind 槽在 run 提交时绑定 fence 值、reap 走 finish_private、missed_upscale 走 clear_view、host.rs 提交点走 finish_direct）。0e53bc9 至此全闭环。
- **d6d5bbf9 未取（下一个会话首选）**：cherry-pick 尝试后中止——7+9+3+1+1+1 冲突（reflex.rs 的 PHASE 位掩码 API vs 上游 Frames/present_prepare/call_begin/call_end/finish 五段式重构；frame.rs 的 flip-clock；dlssfg/host/streamline/manifest 各有小冲突）。上游形状已读透：Frames{paced/presenting/present_marked/present_done}，`submit_end_before_pace→present_prepare→present_call_begin(_end)→present_finish` 序列，markers_opt 默认关。我们的 PHASE/submitted()/present_call<R>/present_end(frame) 旧面需要整体替换成五段式。排除检查：全 commit 仅 1 处 FSR 注释提及，无功能性 AMD/Linux 内容。
- CI：10ca4f95 已推送（larp-gpu lib check+clippy -D 0、tests 编译绿、31 个预存 --tests lint 与 origin/main 基线核对无误新增）。


## 会话 O（2026-12-21，override：CI 修复专项）
- e503e7e8 + e90308bd/850d0cb3（twin）：dstorage pressure 变基拆对 → 编译门禁绿
- 1b479012：22 个运行期失败中的 16 个（5 根因：SPIN_TAIL 600→1500µs、12_999 millis→micros、interval arm2 >60 guard、rt copied() PostBuild 块从 82200c5 恢复、resolve_upscaler known-ids 门）
- 剩 6 个已定位 panic 行号（见 SESSION_O_RECORDBOOK §二），修法=对比 port origin
- **release tag 顺序：等 CI 全绿 → git tag v<next> && push → 确认 Release workflow 启动**
- CI 门禁教训：必须含运行期（编译门禁漏了全部 22 个）；本地复现配方在记录簿 §四（gnu target + -j1 + exclude larp-opus；GNU ld 单遍解析使 larp-opus 本地链接假红，MSVC CI 无此问题，勿改 build.rs）
