# 会话记录簿 — 平行代理共享台账 (2026-12-16 Session J)

> **用法**：其他代理开工前先读本表，跳过已处置条目；完成新条目后在对应分区追加一行（提交 SHA + 一句话）。

## 一、本会话已推送的提交（勿重复）

| SHA | 内容 | 来源 |
|---|---|---|
| `7680f62` | CI 红修复：-Od 守卫测试的 621.00 边界行 | 内部 |
| `c05c9ce` | LARP_D3D12_BACKGROUND=off：FG 开启时 95-100% CPU 的根因（D3D12 后台再优化池） | vodka #3464 |
| `ecc6435` | RR 活跃时释放空闲 DLSS SR（≤10GiB，3s+15s 回退，LARP_DLSS_KEEP_SR 三态） | vodka 90aeb8f |
| `74ae029`+`8c15b8d` | detile 批处理默认开 + 查询块池化 + 预热 | vodka 3f1f5ef W2/W2b |
| `5f50a75` | held-copy 快缓存 64×2 路、used 32 | vodka 3f1f5ef W3 |
| `6747a7d` | CopyBatch：拷贝队列每相位一个列表 | vodka 3f1f5ef W3 |
| `932f72b` | promoted-stage 缓存 64 组 MRU 活前缀写 | vodka 3f1f5ef W4 |
| `41ca986` | 异步日志器（帧线程不等日志 I/O，LARP_SYNC_LOG 回退） | vodka 3f1f5ef W1 |
| `1292fad` | 两个移植测试的探针状态修复（CI 抓出） | 内部 |
| `156149b` | **DLSS 用标题曝光纹理**（重构 vs 纯放大的差异，严格 feature key） | **Legend G02 / lmb #9** |
| `ae4463f` | **NVIDIA 上拆分融合乘加**（16×16 阴影块修复，LARP_FMA_SPLIT，入缓存键） | **Legend G06** |
| `7cbf809` | **十个浅水 set-A 纹理 GPU 清零**（LARP_WATER_CLEAR=0 退出） | **Legend G03** |
| `82e0861` | **显示级别需切片已读**（上传尾部验证 + 只前进不回退，LARP_LEVELS_AFTER_COPY） | **Legend G05** |

## 二、Legend G 系列移植状态

| Legend 提交 | 状态 | 说明 |
|---|---|---|
| G02 曝光 (3e8ae91) | ✅ 已移植 `156149b` | lmb #9 的核心 |
| G03 浅水 (f097f56) | ✅ 已移植 `7cbf809` | 含 Ghidra 验证过的偏移 |
| G04 别名边界 (4e39374) | ✅ **已在树中**（早期会话） | allowed_overlap + shoreline 对已存在，勿重做 |
| G05 级别发布 (dedf8e4) | ✅ 已移植两处增量 `82e0861` | cullfirst 半段未取（我们的更丰富） |
| G06 FMA 拆分 (4fca146) | ✅ 已移植 `ae4463f` | 入 SWITCHES 缓存键 |
| G07 阴影分类器 (35699f9) | ⏳ **未移植** — shader-replace 大树（615 行，9 文件），下一个会话候选 | wave 分类器 + ballot |
| G09 阳光叶面 alpha (2188da1) | ⏳ **未移植** — 1038 行 27 文件，含 atlas 变体 | LARP_SUN_LEAF_ALPHA |
| G10 GI/Q3 (1d9684a) | ⏳ **未移植** — 2625 行 16 文件 | 全分辨率反射 + Q3 NaN 守卫 |
| 29b7cee 灯影 atlas | ⏳ 未移植 | lamp shadow |
| d382253 载具深度边缘 | ⏳ 未移植 | shadow work 保留 |

## 三、vodka 最近 2 小时 issue 分诊（17 个）

| # | 标题摘要 | 分诊 | 处置 |
|---|---|---|---|
| 3641 | 首启必崩、二启正常（5060 Ti, DLAA+MFG3x） | **ELIGIBLE-NVIDIA** | 已下载日志诊断：**3 个签名** — (a) 2× nvwgf2umx 驱动内读保留页（FG present 链：sl.dlss_g→NvPresent64→dxgi→驱动），(b) 1× larp-image（标题代码）在我们线程读未映射 0x7fff66bc…，冷缓存类。**下一步**：比对 0.7.5→0.7.6 FG present 路径改动；候选缓解 = FG 下启用 c05c9ce 的 D3D12 背景池关闭 + 检查 present 钩子的 swapchain 释放时序（本树已有 c6d66b1 defer-swapchain-changes） |
| 3639 | ExecuteIndirect 0x887A0006（4060 Laptop, RT on, 0.7.6.1） | **ELIGIBLE-NVIDIA** | 设备移除类；DRED 无页错误 → 提交了坏参数/状态。**下一步**：核对 0.7.6 的 ExecuteIndirect 参数转换改动（0f331e0 窗口） |
| 3627 | VRAM 耗尽+警告+卡顿（4080S 16GB, DLSS Q + MFG3x, 4K） | **ELIGIBLE-GENERAL** | 与 #989/#3622 同族（3622 已关 = 重复）。本树已落地：ecc6435（SR 释放）+ c05c9ce。**下一步**：核对 MFG3x 下的池外占用账目（cardmem pool-external） |
| 3634 | RB 键失效回归（0.7.5→0.7.6） | **ELIGIBLE-GENERAL** | 输入回归，窗口 0f331e0。**下一步**：diff 0.7.5..0.7.6 的 input/pad 钩子 |
| 3642 | 4050 Linux/Proton 移除 | **EXCLUDED-LINUX** | 跳过 |
| 3638 | RX 9070 XT 崩溃 | **EXCLUDED-AMD** | 跳过 |
| 3643/3631/3621/3612/3629 | 任务/灯光/方形阴影/镜面/视觉 bug | ELIGIBLE-GENERAL | 待复现日志；低优先 |
| 3637 | 显卡未上报 | ELIGIBLE-GENERAL | 启动器检测类，待日志 |
| 3623 | 未构建 BVH 被访问 | **ELIGIBLE-NVIDIA**（RT on） | **高价值**：shader-replace 与 RT 交互；待详细日志 |

## 四、vodka 最近 2 小时 PR（39 个）— 分诊快照

| PR | 标题 | 分诊/状态 |
|---|---|---|
| 3640 | formats: 3D depth_pitch 用逐切片字节跨度 | ELIGIBLE-SHADER，未移植 |
| 3636 | gpu: FSR 帧生成的 present 队列（opt-in） | **EXCLUDED-AMD**（FSR） |
| 3635 | shader: 负常量偏移的位域提取不折叠 | ELIGIBLE-SHADER，未移植 |
| 3633 | gpu: 8C/16T 上延迟列表翻译器上限 6 | ELIGIBLE-INTEL（我们的 Demand 模式或已覆盖 — 需 diff） |
| 3632 | hle: Tracy 时间线标 pad 输入 | ELIGIBLE-GENERAL（诊断），低优 |
| 3630 | gpu: 显存摘要报告增长池 | ELIGIBLE-GENERAL（诊断 #3627 族） |
| 3628 | mods: LARP_SCRIPT_HOOKS 各自文件夹 | ELIGIBLE-GENERAL |
| 3626 | gpu,hle: SRV 布局 + DirectStorage worker 上限后续 | ELIGIBLE-GENERAL |
| 3625 | launcher: 诊断模式开关 | ELIGIBLE-GENERAL |
| 3624 | loader: call_site 失败释放桩 | ELIGIBLE-GENERAL（泄漏修复） |

## 五、环境注意事项（沙盒回收后）

- 工具链重建配方：`toolchain/env.sh` 尾部注释（rustup 1.98.1 minimal + windows-gnu target + clippy + 两个 mingw deb 解包）
- **磁盘**：target/x86_64-pc-windows-gnu/debug/incremental 会涨到 3.7G 填满根分区 — 会话中定期 `rm -rf` 它（仅重建成本）
- harvest/ 四个克隆：larp(vodka)、lmb、legend、larpcity — 全部只读参考
- **cwd 漂移教训**：所有脚本用绝对路径；shell 的 cwd 会在 harvest 与 devil 之间漂移


## 六、会话收尾状态（追加）

- 本窗口（Session J 后半）推送：`1292fad`（探针修复）、`156149b`（Legend G02 / lmb #9 DLSS 曝光）、`ae4463f`（G06 FMA 拆分）、`7cbf809`（G03 浅水清零）、`82e0861`（G05 级别验证）、`a6726af`（记录簿 docs）、`74b2370`（并行通道遗留的 release 构建 cfg(test) 红修复）
- vodka 0f331e0（VRAM 警报压力门控）、bfc640e（F10 拆分）、164d9fa（启动器 GPU 架构）已由并行通道以 8536eb0/b90fa72/5882a08 落地 — 勿重做
- CI：74b2370 的 Windows 构建验证中（此前 a097a30 红于 rain.rs 的 cfg(test)，已修）
- #3641 三个崩溃签名已诊断（记录簿第三节）；下一步 = FG present 链的驱动内读保留页 + 冷缓存标题代码读，候选缓解已列
- 磁盘注意：windows-gnu debug/incremental 会涨满根分区（已清一次 3.7G）


## 七、CI 修复链（会话最末，勿重做）

- `74b2370` — rain.rs 的 query_mapped_region 被并行通道误留在 #[cfg(test)] 后（release 构建红）
- `b4ea280` — draw.rs 的 world_drawn_for/elapsed 唯一 release 调用方被编译掉（dead_code 红）；cfg_attr allow(dead_code) in release
- `1bb3c0b` — 记录簿 docs 提交
- 最后状态：b4ea280 已推送，CI 验证中（连续三个并行通道遗留红已逐一修复；若 b4ea280 仍红，按 red 日志法拉取，方法已验证多次）

## 八、下一会话最优先队列

1. **CI 取 b4ea280 裁决**（若红：拉 run logs，`grep -rhE "error|FAILED" ...`，五次修复经验都在本簿）
2. **Legend G07/G09/G10**（大 shader-replace 树，各 600-2600 行）— harvest/legend @ 35699f9 / 2188da1 / 1d9684a
3. **#3641 修复实施**（诊断已完成：FG present 链驱动内读保留页 ×2 + 冷缓存标题代码读 ×1）
4. **#3639**（ExecuteIndirect 0x887A0006）与 **#3623**（未构建 BVH 被访问）— RT-on 高价值
5. vodka PR 3640/3635/3633/3624 移植（分诊见第四节）


## 九、CI 修复链更新（最末批次）

- `242ae4b` — rain.rs 的 VAD MappedCache/VirtualQuery 仅测试接线，release 中 allow(dead_code)（0d35f74 红的修复；weather-tick 探针集成是归属 lane 的未完工作）
- 修复序列汇总：7680f62 → 74b2370 (cfg(test) 误留) → b4ea280 (world_drawn_for dead_code) → 242ae4b (MappedCache 族 dead_code)；每个都是拉 run logs → 定位 → 单行/单块门控 → 推送
- 最后推送：242ae4b，CI 验证中。**若仍红**：拉最新失败 run 的 logs，`grep -rhE "error\[|error:|FAILED" <log>` — 本会话已修五次同类，全部是并行通道遗留的 release-dead-code / cfg 门控类

## 十、本会话最终统计

代码提交（本窗口）：1292fad, 156149b (G02), ae4463f (G06), 7cbf809 (G03), 82e0861 (G05), 74b2370, b4ea280, 242ae4b = **8 个**
文档提交：a6726af, 1bb3c0b (+ rebases)
诊断完成：#3641（3 签名）、#3639/#3627/#3634 分诊、17 issue + 39 PR 台账
