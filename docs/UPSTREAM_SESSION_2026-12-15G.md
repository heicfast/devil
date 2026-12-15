# Session G Report — 双通道：PR 移植 + 优化队列 + Issue 处置 (2026-12-15)

## PR 通道：3 个 perf PR 移植落地（本通道；并行通道另落 8 个 → 全仓库累计 52/200）

| PR | 提交 | 内容 | 验证 |
|---|---|---|---|
| #2149 | 60d37f8 | GPU 描述符键哈希提速：KeyHasher::write 按原生字节序 64 位字混合（8+ 字节切片），长度先入混、余下一个 u32 槽位、尾字节收尾 | check+clippy clean；两个 PR 测试保留（0..64 长度逐位翻转全敏感；grown map 的 vec 键 vs 借用切片匹配） |
| #2134 | e6d803e | 可选 shader 变体按需分配：VariantSlot=OnceLock<Option<Box<Translated>>>；常规翻译保持内联；全局 UNPROMOTED 侧表（每次查找克隆 hash+锁）删除，unpromoted 变体归 shared shader 所有（quad 两个槽位）；timed 泛型化 | check+clippy clean（3 处测试构造点适配，含我们独有的 stores_any 字段） |
| #2066 | b97f8df | 打包 shader 不再临时复制 DXIL：container::build 直接在最后一个 part 后写 24 字节程序头+bitcode（共享一个偏移表项），两个分配不再同时存活于哈希期间；MD5 第二轮按四个循环分组 | **larp-shader 277/276+1 Linux**（stub 链接）；PR 测试保留（每种程序类型 0/1/2/5/13 的偏移表/头域/哈希覆盖逐一断言） |

PR #2044/#2048（Session F 队列余项）已被并行通道的 8-PR 批次（b5ac9b8、a141408）覆盖，未重复移植。

## Lane A 优化：pieces 上传内存的 fence 跟踪竞技场回收（cc55d3f）

**真实缺口**：pieces.rs 的所有上传都从单一 32 MiB 缓冲切出，`used` 从不复位——缓冲只在满时被替换，上传内存在会话内从不复用。这是 larp a6e488f（#6796）的核心价值。

- 移植 staging.rs 已验证的 Usage {waiting, sent_in, idle_since} 形状：State::cut 优先当前竞技场，否则回卷第一个可复用的（无等待片段且其最高提交已结束），否则 Want 新的
- go_up 把竞技场随拷贝入队（经并行通道新的 PendingUploads::push 扩展 arenas 参数），提交的 take() 标记 taken（heapfeed/staging 模式）
- settle() 回卷可复用竞技场并按 MAX_IDLE_ARENAS(2)/IDLE_MS(60s) 修剪闲置备用——与 staging.rs 同一策略
- **合并冲突如实解决**：与并行通道的 PendingUploads 重构（正交的预配/排队计数）冲突于 3 处——两侧形状都保留（pending 计数 + 竞技场列表共存；take() 返回二元组）；他们的两个测试更新到新签名
- a6e488f 全量形态（RingCore<B> 统一 + 无锁 RAII Pin，6 文件 1575 行）记录为后续完整 session 的候选
- 验证：check+clippy clean（lib+tests）；Usage 规则单元测试（等待片段持有竞技场；最高提交门控回卷；闲置窗口过期）

## Issue 通道：+60 处置（累计 210/100 — 目标达成并超额）

完整台账：[ISSUE_LEDGER_SESSION_FG.json](ISSUE_LEDGER_SESSION_FG.json)（210 条，每条带处置+根因笔记）
分布：120 in-diagnosis、39 not-actionable（无日志）、31 fixed-by-merge（对照树核实）、9 非代码问题、4 排除（AMD）、其余重复/外部。

**本批新增的高价值跟踪项**（下一 session 的具体入口）：
- **#2878** dstorage "insufficient output space"（anim.rpf 记录确定性复现）— 超出我们 oversized/truncated 区分的第三类：目标缓冲小于记录解码尺寸；对照 MAX_RECORD_BYTES 路径
- **#2883** VRAM 超预算后压力从不回落（2560x1440）— thinning 已落地但压力反馈回路需验证
- **#2897** 3 小时后 relay CardWait 卡死、14 个提交未完成 — 卡死恢复缺口的深析报告
- **#1999** 27 个 settings.ini 键被忽略（3440x1440）— 每个键都是可核对项
- **#2700** 章节一医院结尾确定性崩溃（轮椅资源在场）— 确定性+任务=最高价值复现族

## CI 状态（如实）

会话内全部提交已推送；因并行通道持续推送（0b7137c→045cc6c→04619f1…），中间构建被 GitHub 取消是**正常现象**——最终验证是最新提交上的构建（包含本通道全部提交）。沙盒内验证：三个 PR 全部 check+clippy clean，#2066 另有 277/276+1 Linux 权威测试，arenas 移植合并后 lib+tests clean。

## 未完成（下一 session 队列）

- a6e488f 全量 RingCore 统一（6 文件 1575 行，需整 session）
- 新跟踪项的根因定位（#2878 输出尺寸核对可先行——dstorage 记录尺寸可从日志推）
- 参考仓库（victory-bogdy、DarlingLucia、Revive）仍未克隆
- perf 桶剩余样本处置（210 之外）

## 文件

- [SESSION_G_REPORT.md](SESSION_G_REPORT.md) — 本报告
- [ISSUE_LEDGER_SESSION_FG.json](ISSUE_LEDGER_SESSION_FG.json) — 210 条主台账
- 仓库 main（含 60d37f8/e6d803e/b97f8df/cc55d3f/97b4fb9 + 并行通道提交）

**Token**：仅一次性 URL 使用，未存储未提交——请轮换。
