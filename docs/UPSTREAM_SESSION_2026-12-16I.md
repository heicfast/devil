# Session I 报告 — 沙盒回收恢复 + 用户报告驱动修复 + PIX 优化移植 (2026-12-16)

## 0. 沙盒回收恢复（会话开始）

沙盒在会话间被回收：devil 工作树、rust 工具链二进制、harvest 克隆全部丢失。恢复：
- 仓库重克隆；**CI 红修复**（`7680f62`）：并行通道 `825d187` 打开了 Blackwell -Od 守卫到 616+ 驱动，但测试表留了旧边界行 `(2100, false)` — 代码正确，测试行改为 true
- rustup 1.98.1 重装 + mingw-w64 头文件包恢复（重建配方已写回 `toolchain/env.sh` 注释，下次回收可快速恢复）
- harvest 重克隆为 skuza-oss/vodka（原 larp 仓库 301 重定向消失）

## 1. 用户报告挖掘（issue mining）

2000 个 issue 全量拉取分类：**491 个开放+近期性能类**（低帧 358 / 卡顿冻结 256 / 内存 1647 交叠 / 100% 占用 37），108 个带量化数据。前五高信号报告全文精读：#3464、#3038、#2699、#2486、#989。台账：`issue_mine_sessionI.json`。

## 2. 本会话 9 个代码提交（全部推送，Windows 目标 check+clippy 干净）

| 提交 | 内容 | 用户报告对应 |
|---|---|---|
| `7680f62` | CI 红修复：-Od 守卫测试的 621.00 边界行 | 仓库健康 |
| `c05c9ce` | **LARP_D3D12_BACKGROUND=off**：帧生成开启时 95-100% CPU 的根因是 D3D12Core.dll 后台着色器再优化池（报告者线程级采样证明，A/B 数据：PC CPU 91.6→68.7%、卡顿 5.6→1.0 次/分、最差帧 860→154 ms） | **#3464** + 同类 100% CPU 报告 |
| `ecc6435` | **空闲 DLSS SR 在 RR 活跃时释放**（≤10 GiB 显存预算或 <1 GiB 余量，3 秒连续干净 RR + 15 秒回退 + 会话级禁用），LARP_DLSS_KEEP_SR 三态化 | **#989**（12 GB 卡 13 GB 占用、池外 3-4.5 GB） |
| `74ae029`+`8c15b8d` | **W2：GPU detile 批处理转默认**（kill 开关）+ 16 MiB scratch 预热 + **W2b：查询块池化**（32 块池，重置换创建，驱动分配在池锁外，8 块开局预热） | 卡顿/帧准备 |
| `5f50a75` | **W3 缓存扩容**：held-copy 快缓存 32×1 路 → 64 组×2 路（4 倍覆盖、同两次宽松加载），used-texture 缓存 8→32 | 帧准备 CPU |
| `6747a7d` | **W3 CopyBatch**：拷贝队列每提交相位一个开启列表（此前每次 copy_send 单独 ExecuteCommandLists），瓦片等待按相位合并 | 帧准备 CPU |
| `932f72b` | **W4 promoted-stage 缓存**：64 组 MRU（命中不再交换 160+ 字节条目），插入只写活前缀 | 翻译器 CPU |
| `41ca986` | **W1 异步日志器**：日志格式化+stderr/文件写移出帧提交线程到有界后台 drainer（1024 槽；满时丢弃 info 行带计数提示、错误走可回收缓冲+250 ms 兜底；SEH 崩溃路径无锁等待；退出路径排除日志线程防 stdout 锁悬挂）。LARP_SYNC_LOG=1 回退。larp-core 31/31 Linux 实测 | 卡顿（管道阻塞型） |

来源：vodka 3f1f5ef（PIX 驱动的 CPU 准备与帧节奏大修 W1-W4）、90aeb8f、#3464 报告者验证过的补丁；全部 GPL-3.0-or-later 同许可证移植，来源与适配差异记录在提交信息。

## 3. 诊断结论（未单独成码的验证）

- **#2486**（0.7.3 翻译器优先级卡顿）：我们的树已有 Demand 模式优先级继承（此前会话落地），报告的工作区已覆盖
- **#2699**（0.7.5 卡顿回归）：vodka 0.7.3→0.7.5 窗口的修复（19c68e6 驾驶流式卡顿 + 内存守卫）在我们的树中已有**更丰富**的形态（inflate_cache 带 generation shard-mask 释放 + remove_file 退休）
- **#3038**（管线编译只用 2 个 P 核）：此前会话已核实 fixed-in-tree（#2997 warm-start workers）
- **#539 类**（45 ms 卡等待）：并行通道同期落地了根因分析（见其 docs 提交）

## 4. 未完成 / 下一队列

- **3f1f5ef W4 剩余**：raw SRV 占位符缓存（PlaceholderSlot/bind_srv_snapshot）与 SmallVec bundle 键（我们的 BundleKey 已栈内联 8 词，增益较小）
- **3f1f5ef W3 剩余**：sendprep 诊断后置检查的门控 + LARP_DEFER_CLOSE 默认翻转
- **0f331e0**（VRAM 警报 180 秒压力门控）未移植
- perf 桶剩余 ~350 个 issue 处置（台账累计 305）
- CI 最终裁决：`41ca986` 构建排队中（此前 729849a 绿基线 + 全部本会话提交在此栈上）

## 文件

- [SESSION_I_REPORT.md](/home/z/my-project/download/SESSION_I_REPORT.md) — 本报告
- [issue_mine_sessionI.json](/home/z/my-project/download/issue_mine_sessionI.json) — 2000 issue 挖掘分类
- 仓库 main 至 `41ca986`；**Token** 仅一次性 URL 使用，未存储未提交 — 请轮换。


## 最终状态（会话收尾）

- 仓库 main 至 `6abc328`（并行通道的 handoff 文档之上）；本会话全部 9 个代码提交 + 2 个文档提交在其栈上
- Windows CI：本会话每次推送都取消了前一构建（多通道正常现象）；会话结束时刻 `3aaadda`（含**全部**本会话提交的合并尖）构建进行中，尚未定案 —— 下一次会话**第一件事**是取该裁决（命令：`curl -H auth …/actions/runs?per_page=30` 找最后一个 conclusion 非 cancelled 的 Windows build；红则拉 run logs，方法在 Session H 报告验证过）
- `issue_mine_sessionI.json` 已带 6 条 session-I 处置标注（3464 fixed / 989 partially / 2486 fixed-by-merge / 2699 in-diagnosis / 3038 fixed-in-tree / 539 root-caused）
- 下一会话队列（优先级序）：W4 剩余（PlaceholderSlot raw-SRV 缓存）、W3 剩余（sendprep 门控 + DEFER_CLOSE 默认）、0f331e0（VRAM 警报压力门控）、perf 桶剩余 ~350 个处置
- 沙盒若再回收：`toolchain/env.sh` 尾部注释有完整恢复配方（rustup 1.98.1 minimal + windows-gnu target + clippy + mingw-w64-common/x86-64-dev 两个 deb 解包）
