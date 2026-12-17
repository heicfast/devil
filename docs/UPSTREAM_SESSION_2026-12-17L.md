# 会话记录簿 L — 平行代理共享台账 (2026-12-17, 第 4 次沙盒回收后)

> 用法：开工前先读本表，跳过已处置条目；完成新条目追加一行（SHA + 一句话）。

## 一、本会话已推送（8 个提交，全部在 main）

| SHA | 内容 | 来源 |
|---|---|---|
| `89cad3d` | **rainFix 开关接线**：UI 存了/显示了但从未设置 `LARP_RAIN_FIX`（F10 的"跟随启动器"是假的）— 现在作为受管键每次启动设置；**合约测试复活**（旧 610 行 tests_contract.rs 从未被声明为模块且已漂移，重写为针对当前 API 的 5 个测试并接入） | 启动器审计 #1+#2 |
| `f19b15b` | **Linux 泄漏清除**：mods.rs 的 renameat2 cfg(linux) 臂、updater.rs 的 linux/setup.sh 发布白名单、311 行不可编译的死 diagnostics.rs 全部移除 | 启动器审计 #3+#4 |
| `26a0eb5` | **wave32 两个静默错编译类**：v_fmac/v_mac/v_swap/v_dot 的隐式 dst 累加器未参与 lane_uniform 判定（被误标全波统一）；DPP row/bank 掩码用宿主 lane 而非 console_lane（下半波测错位） | Gimzzy 00ab1fc (larpcity #2096) |
| `be70b8f` | **GFX10 解码器两修**：_g16 导数双打包到 dword（2D sample_d_g16 从 6 个地址 dword 改为 4，NSA 不再越界读）；ds_wrap_rtn_b32 两个数据操作数 | Gimzzy 1fe93d3 |
| `5547fee` | **footprint 32 项 thread-local 缓存**（GetCopyableFootprints 纯布局算术，同帧重复调用免驱动调用；拒绝结果不缓存） | Gimzzy 331359d (LMB 0.5.0 CPU trial 的合规半段) |
| `71f88e6` | **零化 AsyncBlock 复用**：完成未取回的调用占据 CALLS 使 XAsyncBegin 永远 E_INVALIDARG；现在识别"done+未 retiring+块全零"形态，退役旧调用后放行 | Gimzzy e6ab125 (larpcity #6493) |
| `df30ed1` | **NVML 卡况分钟行**：独立线程每秒读卡（频率/温度/功耗/降频秒数与原因），每分钟一行日志，`LARP_CARD_STATE=0` 关闭；区分"卡降频"vs"场景变贵" | Gimzzy c8ea0dc (vcrr a2e38d6) |

## 二、审计结论（勿重做）

| 项 | 结论 |
|---|---|
| XSEmu e0244fc commit-at-map | **CLEAR**：我们的 pager 在 hand-out 时提交整页前缀（take_pages 1075/1104），地址返回前无未提交页；safecopy::copy_known 兜底 |
| Gimzzy af0a142 Reflex SubmitEnd | **CLEAR（已在我们树里）**：reflex.rs 已有 phase/submitted/present_call，host.rs:16896 在拷贝发送处 submitted()、16912 present_call 包 Present。K 簿 queue.rs:1211 的记录已过时 |
| Gimzzy 63dc7d6 poolheap evict | K 会话已由并行通道移植（096c651） |

## 三、启动器审计（子代理完整报告，本会话执行了前 4 项修复）

**架构**：Tauri 2（launcher/src-tauri，31 个命令），配置 → 环境变量（LARP_*）+ 少量 CLI；后端共认 ~450 个 LARP_*（注册表 pipeline/manifest.rs:260-356），启动器只接 ~63+5 → **~380 个隐藏旋钮**。

**前 10 接线修复（1-4 已做，5-10 排队给下会话）**：
5. 系统报告（sysreport.rs 的 commit/RAM/TDR/HDD 行）上 UI
6. DRS（LARP_DRS）开关 + drs::state() 实时读数进 frameMetrics
7. 缓存管理组：SHADER_CACHE_MAX_GB / PIPELINE_CACHE_MAX_GB / CACHE_MAX_AGE_DAYS（紧挨现有 dstorageCacheGb）
8. 音频延迟 LARP_AUDIO_BUFFER_MS（60-500，Troubleshooting 下）
9. 诊断捆绑：HITCH_MS / GPU_TIMING / SESSION_WATCH 一键
10. 回退开关组：WATER_CLEAR=0 / LEVELS_AFTER_COPY=0 / COLD_SKIP=0 / EVEN_PACING=1；VRAM 高级覆盖 KEPT_AGAIN / KEPT_FLOOR_MB / HOST_RAM_FLOOR_MB / TEX_BLOCK_MB

**其余发现**：LaunchOptions.rt 半死字段（存储/校验/迁移但无 UI 且 process.rs 忽略）；launch.dist 的 placeholder 坑（Tauri generate_context! 需要它存在，本地测试要先 mkdir + 占位 index.html）。

## 四、环境（第 4 次回收验证，配方在 toolchain/env.sh 尾部）

- 本轮差异：deb 只出 **posix** 后端（无 -win32 gcc），shims 全指 posix；binutils 无后缀
- 磁盘：launcher/src-tauri/target 一次涨到 3.4G 填满根分区 — 定期清；cargo 用 CARGO_INCREMENTAL=0
- larp-shader/larp-hle 测试套件**链接 LoadLibraryW**：Linux 跑不了，本地只能 windows-gnu 编译门，运行门 = CI
- larp-launcher 测试：`cargo test --bin larp-launcher --target x86_64-pc-windows-gnu`（先建 dist 占位）

## 五、下一会话优先级

1. **CI 裁决**：8 个提交在 main（df30ed1 顶），拉最新 settled run，红则照 J 簿 §IX 修
2. **启动器接线 5-10**（上表；每项 = UI 控件 + managed key + process.rs 设置 + 合约测试行）
3. **Gimzzy efeb417 bufobj WRITE_EARLY**（MED-HIGH：可写 UAV 视图的 uploaded 类对象先脱离 class）
4. **Legend G09（阳光叶面 alpha，2188da1，1038 行）/ G10（GI/Q3，1d9684a，2625 行）** — 大移植，单独会话
5. **XSEmu mesh.rs 单遍原生 mesh 规则表**（roadmap 1+3+4 合一：拒绝/剔除表、GS_ALLOC_REQ、barrier-pad、64-lane 限制、按像素程序读取剪除输出）
6. vodka 最新 perf PR 扫描（上会话队列：PRs 3640/3635/3633/3624）

## 六、统计

- 代码提交 8 个（正确性 4 + 性能 2 + 诊断 1 + 启动器 1）；审计 CLEAR 3 项；启动器全面审计 1 份
- 沙盒回收恢复 1 次（配方第 4 次验证，env.sh 已含完整版）
