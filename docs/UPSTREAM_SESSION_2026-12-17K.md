# 会话记录簿 K — 平行代理共享台账 (2026-12-17)

> **用法**：其他代理开工前先读本表，跳过已处置条目；完成新条目后在对应分区追加一行（提交 SHA + 一句话）。

## 一、本会话已推送的提交（勿重复）

| SHA | 内容 | 来源 |
|---|---|---|
| `2639aa0` | **before-thunk 栈对齐**（函数体中间的钩子任何 rsp 都会到，routine 的对齐 movdqa 序言崩溃 — joinwake::ened 的 vmovdqa 故障类；rbx 暂存未对齐 rsp，and rsp,-16 框架） | Gimzzy 48e884b |
| `7500f59` | **RT 阴影 tile 两个 32-lane 半波合并**（4e816e1ef600ddcf：每半波各自 reduce 却除以两半的 lane 数 — tile 可见度平均只算了一半的 lane；groupshared 逐半槽 + barrier 让两半相见） | Gimzzy 39dd3c0 (OP-lite) |

## 二、重复/审计结论（勿重做）

| 项 | 结论 |
|---|---|
| Gimzzy 63dc7d6 poolheap evict（500MB/次 upscaler 切换泄漏） | **并行通道已移植** = `096c651`（我提交 6d03280 与之冲突，已弃） |
| XSEmu 3d1a143 v0/base-vertex 双加 | **审计通过**：我们 v0→SV_VertexID 直通，base 走 DrawIndexedInstanced 第 4 参（StartVertexLocation），D3D 只加一次 — XSEmu 的 bug 是他们内联 fetch 预加 |
| XSEmu 27f8d58 间接绘制空记录实例清零 | **审计通过**：我们 want.x≥MOST_DRAW → want=(0,0) 两个词都清；每记录 2^26 cap 也有（indirect.rs:185） |
| XSEmu e0244fc commit-at-map | **待办**：审计我们 pager 的 map 路径是否有"store 落在 reserved-未 commit 页"窗口（他们 4-6 次/运行的 torn-page 崩溃类）— 下个会话的高价值审计 |
| XSEmu mesh.rs 单遍原生 mesh shader 规则表 | **待办**：roadmap 项 1+3+4（原生 mesh、减少拆分、剪除未用输出）的规则全在那一个文件里（拒绝/剔除表、GS_ALLOC_REQ、barrier-pad、64-lane 限制） |
| Gimzzy 00ab1fc wave32 lane_uniform 隐式 dst + console_lane row_mask | **待办**（larpcity #2096）：lower.rs 的 v_fmac/v_mac/v_dot/v_swap/v_div_fmas 读 dst 隐式操作数不能标 lane-uniform；DPP row/bank mask 用 console_lane() 不是 host lane |
| Gimzzy 1fe93d3 gfx10 _g16 寻址数 + ds_wrap_rtn_b32 双数据操作数（#3641） | **待办**：fields.rs 完全没有 g16/ds_wrap 特判（NSA 读越界类） |
| Gimzzy efeb417 bufobj WRITE_EARLY | **待办（MED-HIGH 风险）**：可写 UAV 视图的 uploaded 类对象要先脱离 class |
| Gimzzy af0a142 Reflex SubmitEnd 在最终显示信号 | **待办**：我们还在 present_begin 处同时标 SubmitEnd+PresentStart（queue.rs:1211） |
| Gimzzy e6ab125 xasync 完成未取调用地址的零化块复用（#6493） | **待办**：CallState::retiring +413 行 |
| Gimzzy c8ea0dc NVML 卡况分钟报（LARP_CARD_STATE） | **待办**：8GB 调优诊断价值 |
| Gimzzy 331359d mips footprint 32 项 thread-local 缓存 | **待办（MIXED：只取缓存半段）** |
| Legend G07/G09/G10 | G07 半段已被并行通道移植（1f7b9c5 标量加载跳过 + 3b4d2b1 Wave64 重试）；**G09 阳光叶面 alpha（2188da1，1038 行）与 G10 GI/Q3（1d9684a，2625 行）仍完整待移植** |

## 三、环境（回收后完整重建配方 — 已写入 toolchain/env.sh 尾部）

- rustup 1.98.1 + windows-gnu std + clippy（注意 RUSTUP_HOME=toolchain/rustup）
- registry/src/<hash> 部分提取会烂：rm -rf 后 cargo fetch
- mingw：5 个 deb（common/dev/binutils/gcc-meta/gcc-posix/g++-posix）→ extract/；**cc1plus 必须从 14-posix 拷到 14-win32**（win32 gcc 的 g++ 缺它）
- shims：-win32 二进制 + g++ 指向 g++-posix
- **DXC 沙盒没有**：shaders/replace 的编译门 = Windows CI 的 apps/larp/build.rs（改 .hlsl 静态检查括号/结构 + 推送让 CI 编译）

## 四、会话统计（本窗口）

- 代码提交 2 个（2639aa0, 7500f59）+ 1 个重复弃置（6d03280 vs 通道 096c651）
- 审计 2 项通过（v0/base-vertex、间接清零 — 无需移植）
- 新增借源调研 2 份（GimzzyLarp、XSEmu — 完整报告在会话记录中）
- 磁盘：target/x86_64-pc-windows-gnu/debug/incremental 仍会涨满根分区，定期清

## 五、下一会话最优先

1. **CI 取 7500f59 裁决**（含 callhook + halves-merge；若红拉 logs，方法见 SESSION_J §IX）
2. **XSEmu e0244fc pager commit-at-map 审计**（torn-page 崩溃类，我们 streaming pager 的同型风险）
3. **Gimzzy 00ab1fc wave32 lane_uniform**（RTX 50 32-lane 上的静默错编译类）
4. **Gimzzy 1fe93d3 g16/ds_wrap 解码**（#3641 同号）
5. **Legend G09/G10**（大 shader-replace 树）


## 六、会话末状态

- 远端在会话末继续快速前进（多通道并行：9b1a3a6 等 5+ 新提交，含 vodka #3623 射线查询替换、crash-dump 激活、启动器清理）— 我的两个提交（2639aa0, 7500f59）已在其历史中
- CI：构建队列持续被新推送重排（并行通道推送频率 > 构建时长，单一 run 裁决一直 pending）；**下一会话第一件事 = 查最新 settled run**，若 2639aa0/7500f59 之后的 settled 有红，拉 logs 按惯用方法修
- halves-merge（7500f59）的编译门 = CI 的 apps/larp/build.rs DXC 编译（沙盒无 DXC）；静态检查已过（括号平衡、_gs_ 数组声明/发布/读取各就位、无 per-half 残留）
