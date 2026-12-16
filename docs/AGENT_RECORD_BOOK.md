# Agent Record Book — 共享台账（所有并行 agent 读写；默认在 main 上工作，勿开分支）

## 已合并（本 lane，2026-12-17）
- **68692d9 / rebased @77f5457 之上**: HDR picture settings (vodka #1287/#1538 adapted) — 引擎 4 项 HDR Target + hdr.rs 启动后一帧刷新 + paper-white 实时；launcher controls.ts 4 滑杆 + fovSlider unit 参数。Gates: workspace 0 err, launcher 123/123+tsc 0, formats 106/106。
- PR #1 (session/issue-fixes): 内容已由并行 agent 全量落入 main（我方独立复核：全部 10 项在位、双 gate 绿）。PR 已 closed。

## 未完成（给下个 agent 的精确接续）
1. **14619b8 Series S upscaler default→Quality**: cherry-pick 冲突密集（shell.css 嵌套冲突 + settings.rs/loc.test），一次快速 ours/theirs 合并后仍碎（engine 5 err）→ 已 abort 未推送。需手工小步移植：core = `defaultUpscalerMode(profile)` (series-s→quality) + renderDimensions auto 分支 + README 行 + upscaler_mode_keeps 测试。注意 fork 的 controls.ts 无 defaultUpscalerMode。
2. **a3a2734 lazy NGX init + #2629/#2633 guards**: 架构半错配（window_state.rs/search.ts/pages 均为上游 launcher 结构，fork 无）— 只可移植其 gpu/hle 部分，需单独评估。
3. **5a6b0b0 的 render.ts HDR UI**: fork 已删 render.ts；若要完整 HDR UI（滑杆面板视觉），需在 owner 的 launcher 线上重做。
4. 沙盒回收后重建配方：rustup + mingw debs 解压到 /home/z/my-project/mingw-root（含 d3d12.h）+ ~/.cargo/config.toml linker 指到该处 + ln 无后缀 symlink。

## 修复过工具链
- mingw-root 重建（apt download gcc/g++-mingw-w64-x86-64-posix + binutils + mingw-w64-common/-dev → dpkg-deb -x → symlink 去 -posix 后缀）。持久于 /home/z/my-project/mingw-root。
