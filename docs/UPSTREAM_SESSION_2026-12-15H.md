# Session H 报告 — CI 红修复 + PR 移植 + Issue 处置 (2026-12-15)

## 1. CI 红修复（最高优先级，main 恢复绿色路径）

并行通道的 `684bb02` 在真实 Windows CI 上红：三个 xmem late-commit 测试失败（沙盒只能编译检查，这些测试只在真机跑）。**逐个断言对照上游 #6901 原版（API 拉取 1154 行补丁）核实**：我们的生产代码与上游逐字节一致 —— 失败的是移植时的测试改编，其构造在真机上不成立：

| 失败测试 | 根因 | 修复（`504405a`+`3932aa8`） |
|---|---|---|
| a_late_commit_failure_rolls_the_placeholder_back | 全新 2 页保留区是**单个**占位符 → 整段一次提交，注入器的逐页故障永不触发（CI 实测 Some(Ok(()))） | 换成上游 `late_commit_restores_a_joined_gap...` 形态：placeholders_cut 造独立占位符 + 新增 commit_ranges 包装器逐 gap 提交；带主机宽容回退 |
| a_release_preserves_the_placeholder_the_title_split_out | `VirtualFree(.., 0, RELEASE\|PRESERVE_PLACEHOLDER)` 真机需要精确尺寸，0 必失败 | 换成上游 `late_commit_keeps_the_physical_page...`：物理页映射 + late commit + 别名可见性全栈测试 |
| late_commit_rejects_an_ordinary_allocation... | `forgotten` 在释放前计算且 release_parts 漏掉 other | 上游原版断言逐条移植（first.State==MEM_RESERVE；释放两者后 intact&&forgotten） |

## 2. #6847 半吸收补全（`3135323`）— 真正的每帧 CPU 优化

发现树里 **emit 侧已解码 place bits**（lower.rs heap_bytes + buffer_tests 覆盖）但 **HostHeap 从未命名它们** —— 快路径一直是死的。补上 host 侧（heap_offset 拆分 + heap_bytes + placed_units + bytes_word 按 entry 类型选字），off-16 绑定不再每次造 per-frame 视图（上游计数：每帧 1.8-2.4 ms CPU）。

## 3. 两个完整 PR 移植

| PR | 提交 | 内容 | 验证 |
|---|---|---|---|
| #3033 | `8a35806` | **RR 拒绝请求的 guide 跳过**：NGX 拒绝后缓存了决定，但后续帧仍准备输入纹理+记录 guide 转换才发现拒绝。gather 增 refused 闭包（一次非阻塞锁尝试/帧）；guide_layout 给出与提交给 NGX 的纹理一致的 roughness 布局；converted 臂的 Guides 从硬编码改为推导值 | check+clippy clean；两个 PR 测试保留（精确请求+空槽+忙锁+驻留特性全覆盖；guide_layout 与 NGX 纹理一致） |
| #3028 | `e5f3d12` | **发现过程跳过嵌套输出缓存**：便携安装把翻译出的 DXBC 写回输入树下会被重新读入。scan 按"每根解析一次、按 walk 原始拼写比较"修剪缓存目录（filter_entry，depth 0 永远保留） | 沙盒无法构建 apps/larp（build.rs 需 Windows dxc.exe，CI-only，PROVENANCE 有记录）；形态与上游补丁逐行对照，Windows CI 构建验证 |

**已核实被并行通道吸收**（未重复移植）：#3020（RAM 压力释放 idle arena，两侧都在）、#3001、#2954、#2983、#3009、#2964、#2976、#2967、#2946。

## 4. Issue 通道：+95（perf 桶前 95 个；累计 **305/100**）

主台账：[ISSUE_LEDGER_SESSION_FGH.json](ISSUE_LEDGER_SESSION_FGH.json)。分布：189 in-diagnosis / 50 无日志 / 32 fixed-by-merge / 16 非代码 / 9 重复 / 5 排除。

**本批新增高价值跟踪项**：
- **#576** 单个替换 shader 的失控管线构建（RAM 持续增长）— 记录收缩+变体装箱已缓解，根因需该 shader
- **#539** 医院过场 45ms/帧的卡等待（量化报告）
- **#811** Series S 1080p 延迟列表提交的驾驶 hitch（量化）
- **#815** 旧 CPU 上 0xC000001D 非法指令（准备 shader 时）— CPU 基线缺口
- **#832** subrenderWorkers 固定 8 不随 CPU 核数 — 配置缺口
- **#822** 21:9 地图光标偏移 ~640px（量化）
- **#871** 并入 #2700 医院确定性崩溃族（章节 1 医院结尾已两次独立报告）

## CI 状态（最终裁决）

**Windows CI 在 `729849a` 上 SUCCESS** —— 该提交包含本会话全部代码（xmem 三测试修复 `504405a`/`3932aa8`、#6847 补全 `3135323`、#3033 `8a35806`、#3028 `e5f3d12`）加并行通道的全部合并负载。Game-test harness 同样 success。xmem 三个测试在真机上的通过由此裁决确认（并行通道的 Session-14 文档亦记录 "Windows CI green on 729849af"）。**Token**：仅一次性 URL 使用，未存储未提交 —— 请轮换。

## 下一 session 队列

perf 桶剩余 ~352 个待处置；#815/#832 可直接编码（CPU 基线探测 + worker 自适应）；a6e488f 全量 RingCore（整 session）；#2878 dstorage 输出空间第三类错误核对。
