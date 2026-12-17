# 会话记录簿 M — 2026-12-17（第 5 次沙盒回收后，issue 驱动会话）

> 平行代理：开工前读此表，跳过已完成项。接续消息直接从"§四 队列"拿任务。

## 一、环境（第 5 次回收验证）
- cargo/rustup 存活，**deb extract 被清**（env.sh 配方步骤 4 重下即可，1 分钟）
- 磁盘陷阱不变：launcher/src-tauri/target 会涨到 3.4G；CARGO_INCREMENTAL=0
- 沙盒回收中 **git stash 有坑**：stash+误操作差点丢工作集，靠 stash commit SHA（66284d1）恢复 —— 教训：大改动直接 commit 到 wip 分支，别 stash

## 二、已完成（本会话推送 1 个大提交）
| SHA | 内容 |
|---|---|
| `bfb9a69` | **PORT 1：原生 SM 6.2 FP16 lowering**（larpcity 0a7a86b #232，上游实测 +7.7% FPS 植被密集像素程序）。3,350+ 行移植：emit/lower/fp16.rs（2291 行新文件）+ fp16_probe.rs（866 行，启动时 D3D12 compute dispatch 验证 half 舍入/FMA/次正规/符号零/13 个比较谓词/双 NaN 记录）+ bitcode 的 half 全表面（Ty::half=LLVM 类型 10、Const::Half、Cast::FpTrunc/FpExt、half_k/packed_half/guards/is_computed）+ Lower::half_phis + probe 挂 compute 队列（host 构造时）+ LARP_HOST_NATIVE16 覆盖 + Usage::native_16bit→SFI0 MIN_PRECISION/NATIVE_16BIT 特性位 + 离线翻译器 CLI 警告。**位冲突适配：NATIVE_F16=32768**（源树的 1024 撞我们 IDIOMS，16384 撞 CLASS_CONE_MUL，均已在 opt.rs 注释）。管线缓存键已含 shader_opt → 位自动分裂缓存。4 个跳过的源 hunk（f16native 路径的拓宽）按构造走 fallback。rebase 冲突 2 处（mod.rs/lower.rs，平行通道 0a6fe5c RT 退休表 + 0881aa3 PSO 日志），全部手工解决，双通道代码保留 |

## 三、会话开头建立的两份资产（后续会话直接用）
1. **vodka issue 全量清单**：566 open → 239 条合格性能类（排除 AMD/Linux 标题）→ **221 条 TO-DO**（编号存在 /tmp/gh/todo_nums.json，沙盒回收后需重跑分类脚本：API 分页拉取 + git log 里的 #编号去重 + 标题正则分类 crash/stutter/fps/mem/gfx）
2. **Harvest 扫描报告**（子代理完成）：15 个未移植候选排序 + 7 个 one-liner 队列 + 排除清单。**PORT 1 已做**，剩余按序：
   - PORT 2: legend 82e0179 — 闲置后预热 4×4MiB mip 读缓冲（渲染线程 28.7ms→0.027ms 停顿，0.1% low 24.5→26.1 FPS）
   - PORT 3: larpcity 0b890a9 — descriptor::read_slot 单次 seqlock 读 + VB 绑定停止全 32 槽扫描/512B 重拷（#195）
   - PORT 4: larpcity cb9f97d — indirect 空尾跳过 + 4 段记录（5K2R 收敛修复，#219，延伸我们的 #2652）
   - PORT 5: legend 22bfc96 — upload buffer 非 GPU_UPLOAD 清零（CBV 尾部垃圾）+ 合并 Held::Run 的 GPU 写危害拆分
   - PORT 6: larpcity 881f5ec — dstorage 去重挂起拷贝 + 空闲 scratch 裁剪（#244）
   - PORT 7: larpcity 7a13e44 — FG 资源保留到 fence 完成（FG 关/resize 崩溃类，#242）
   - PORT 8: larpcity c68ecc2 — RT/BVH 描述符批量读（24B 头/56B 几何/64 条栈缓冲，#200）
   - PORT 9: legend 29b7cee G08 — 路灯阴影图集布局（min(class,3)<<6 读成 /255 → 暗拖影）
   - PORT 10: larpcity aa41b84 — HDR10 交换链设 DLSSG.ColorBuffersHDR（#251）
   - 再后：larpcity 97b769c（shadow::Pending BTreeMap 区间集，#203）、d659cb9（预送上传合池，#149）、92a9e40（缓存写入 BLAKE3 尾代替每条 sync_all + 丢弃计数，#118）、81733f2（slot 维护线程，#150）、2872209（LARP_KEEP_COMPUTE 已派发 PSO 保留，#192）、196630e（wave 最小瀑布像素助手操作数，#221）、9d15af7（poolheap E_INVALIDARG 回退，#263）、40614d5（dstorage ERROR_NO_SYSTEM_RESOURCES 拆分读，#255）、86df00e（30s 守卫 DXIL 逐出，#185）、c772609（纹理排空 worker 重试，#241）、452bec4（SEC_RESERVE ≥64MiB 原生节，#157）、9310f16（IFFT 位反转融合，#236）、143d75f（多波描述符 join，#226）、legend d2a1e78（SYNC_NONE 跨 ExecuteCommandLists）、d382253 G20（车辆深度边缘阴影保留）、lmb 5c6340c（LDS wave 扫描/归约 + 计数循环折叠）、gimzzy fa3c0a6（按 hash 剔除 + 早期 settings.ini）

## 四、Issue 驱动对接（未完成，下会话优先）
- 顶部候选：#3829(0.7.7 小方块伪影——注意我们树在 d415d68 已修 stage 覆盖，需验证是否同根因)、#3821(0.7.7 性能回归 RTX 4060)、#3817(管线编译崩溃)、#3803(管线预备后仍有 hitch)、#3773/#3756(device removed + FG)、#3754(开地图 5 FPS)、#3750/#3743(极端卡顿)、#3746(VRAM 渐增——疑与 c796fa6 几何瓦片堆相关，验证)、#3774(8GB 不够——PORT 3/6/10 直接相关)
- 日志下载：`gh api repos/skuza-oss/vodka/issues/<N>/assets`（带 token），读两遍再动手

## 五、目标进度
- 会话目标 150+ 提交：本会话 **1 个巨型移植**（FP16，+7.7% FPS 里程碑）——步骤预算几乎全部消耗在 4,700 行移植的 9 轮编译门 + rebase 冲突 + stash 事故恢复上
- 累计（全 fork）：~112 PR/issue 处置 + FP16；**PORT 2-10 + one-liner 队列按 §三 顺序继续即可达 50+**
