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

## 已合并（DLSS-fidelity + crash/stability lane，2026-12-17，head 6ef9cc7）
- **vodka PR #3533**: XMemVirtualAlloc own-memory give-back（~64 块/秒的泄漏类）→ 80ada0a(→rebased)。x11 门 2 命中 = 0x11 十六进制偏移，已记档。
- **vodka PR #3402**: frame_batch_take SEH guard（空上下文池 int3 恢复）→ 784f598(→rebased)；enable 放在 LARP_PARACHUTE_GUARD 门之外（自校验 hash+字节）。
- **vodka PR #3575**: MEMORY_SOURCE 引用计数回归测试（我方守卫已与 PR 头逐字节一致，bug 从未存在）→ 01f1eab。
- **vodka PR #3593**: move_data VirtualProtect 失败回滚 → e87a405→bce1d32。
- **vodka PR #3569**: Neural Rendering VRAM 压力重试（cardmem::fresh_figures 准入）→ 0ca5a37→6e6ae3f。
- **Legend DLSS 保真（lmb #9 类）4 提交**：exposure 严格键+首派发 reset（7ea6c42，与并行 lane 的 156149b 半重复、我方独有差异保留）；jitter floor 16（跳过——lane 的 9f34653 全等先落）；preset Auto(0)+校验（1a0f629）；三件套 jitter-trim/UPSCALER=0/统一 project id（ae0868e）；NGX 两阶段 Shutdown1 拆卸 + EvalGuard + LIVE_FEATURES（6ef9cc7）。
- 与 lane 的 44 提交两次 rebase 竞速和解：重复全删（exposure 块/helper、jitter 提交整跳），独有 delta 保留；workspace --tests 全绿后推送。

## 未完成（给下个 agent 的精确接续，按优先级）
1. **Legend 791bc32**: DLSS-G 硬拒（eNoSuchFeature 类）整个 run 放弃——dlssfg.rs 失败表（"tag_failed"~2352 / "dlssg_on_failed"~2386）+ streamline tag 失败路径，refused_at_any_size 语义。
2. **Legend 278c845**: FG Present 与 GRAPHICS 队列提交串行化（nvwgf2umx 崩溃类 #4785/#2568）——把 dlssfg 的 present 路由进 host 的队列锁 present；shutdown 侧的 wait_graphics_idle_for_shutdown（host.rs，6ef9cc7 后在位）已挡退出竞态，逐帧串行仍开放。
3. **根因 #5**: exposure readback 环（Legend copyback/exposure.rs：8 GPU 槽 + CPU 槽、栅栏绑定、LARP_EXPOSURE_READ_SYNC=wait/hold 选入、Observe 默认零行为变化）。
4. **vodka 队列（带移植方案）**: #3445 DXIL 重建戳 / #3461 watchable_pages / #3492+#3438 crash-note / #3512 WHEA（22 文件）/ #3633 8C16T 翻译线程上限 / #3630 池增长报告。
5. **16B 丢失七项**（docs/OPTIMIZATION_SESSION_2026-12-16B.md）。
6. **Legend 网格着色器组**: bccb2f0 / fc9bb4c / 1b44365 / b70d16f / eba0bf2（用户 planned-improvements 清单的 mesh 项）。
7. lmb(gtahub) 与 larpcity 的 open issues 尚未分诊；sources/lmb.git 是单快照（树 diff）、larpcity.git 2294 提交同源。

## 增补（2026-12-17 深夜）
- **vodka #3630 池增长报告**已落地（ef779d3）：card memory summary 行新增 placed_hosted/placed_hosted_mb/idle_lists/pooled_allocators/loose_windows（全构建）。本 lane 合计 6 PR（82/200）。
- **推送红头修复 2 处**（15c0244 DRS 测试的 state() 不存在；0611a33 main.ts 熔接行 + world_drawn_for 缺 re-export）。
- **⚠️ launcher tsc 面仍红（128 错）**——b90fa72 起的移植引用 fork 没有的 vodka 布局模块（./views、../preparation、./first-run、../runner-settings、../feedback）与 Config.linux 字段。需 owning lane：要么补全这些模块，要么回退该移植；这是他们 record book 第 2/3 条描述的同一架构错配。Rust 侧全绿。

## 已合并（Session 29，mesh-shader + 借用队列 lane，2026-12-17）
- **839c294** Legend b70d16f（签名行保声明序）+ **b178aac** Legend 1b44365（未读线性像素输入随平坦兄弟对齐）— 用户 planned-improvements 清单的 mesh 组收官；fc9bb4c/eba0bf2/持久缓存/三角校验/波分裂减免全部核实已在树（docs/UPSTREAM_SESSION_2026-12-17H.md 的对照表）。
- **08796ee** #3250 的失唤醒窗口（lpt_defer_wake 缓冲的 SetEvent 无 flush 路径）— 本 lane 根因 + 修复；标题内部优先级/EcoQoS 半仍在诊断。
- **f77c97a** Legend 791bc32 适配（Streamline 逐帧拒绝→8 连败放弃 DLSS-G，菜单如实报不可用）。
- **56c4056** Legend 278c845 适配（GRAPHICS 队列调用与全部 Present 串行化，nvwgf2umx 崩溃类 #4785/#2568）。
- **4ecf222** larp app 14 条 clippy 基线清零（并行 lane 的推送遗留）。
- 沙盒回收重建配方更新：mingw 需 **mingw-w64-x86-64-dev**（crt2.o/libkernel32.a，否则测试二进制链接失败）；**Linux DXC**（DirectXShaderCompiler v1.8.2502 官方 Linux tarball）→ DXC 环境变量喂给 apps/larp 的 build script，15 个 v0.7.6 之后新增的 fork shader 真·编译（不用 dxc\0 标记 + 预置 dxil 那套了）；95 个预置来自 v0.7.6 release zip。

## 给下个 agent 的接续（按优先级）
1. **#6366**（larpcity：血/泥/污覆盖层接缝块状伪影，RTX 4080 + i7-13700K）— 新入账的保真类，未分诊过。
2. **#6361**（RT 开启 + 6GB RTX 4050 → 0x887A0006）— 低 VRAM RT 压力家族，与 8826ff1 的 8GB 实验模式对照。
3. **#3573** 仍需标题镜像字节（伞形护栏加宽的字节验证）；PR #3683 已改判 excluded-amd（RX 7000 workaround，上游自己都没验证）。
4. **P1 队列**：#3255 placement_cap（cardmem.rs:986 / larpcity #6345 同类）、#3544 keep_sr_room（dlss.rs:1732）、#3111 lighting-split A2-before-A1、#794 诊断入口门、#2782 firstperson selecting()（上游 PR #2365）、#2711/#764/#1339/#2068/#2580/#2762/#2185/#2254/#2445。
5. lmb/larpcity 分诊已归档（2026-12-17H）；其 AMER perf 候选（#6358/#6357/#6356/#6355）全部核实已在树，无需再借。

## 已合并（Session 30，graphics/visual-first lane，2026-12-17N）
- **d9191da** ping-pong 交换 bank 在 own-loop 程序中弃用（vodka #2185/#3747，反射伪影家族的根因）：XOR 奇偶寄存器仅在两个 host half 步进次数一致时成立；CS_IrradianceCache_Shade 的 OR 位遍历 own-loop 里奇偶失步 → 之后每次交换读到陈旧 bank → 错误辐照度 + 12–67ms 自旋。`exchange_parity_safe`（own_loop_blocks，即 LarpCity #6131 的谓词）门住全部三个 bank 轮换（exchange/batch/gone）；own-loop 程序走平双字交换（报告者 A/B 验证过的形态）。两个机制测试（直线交替 + 环头 phi 的逐轮奇偶=失步本身）。
- **4b6b226** PR #3748 的 resource 半：lazy depth-UAV twins（首个 UAV 视图时才建）；对上游 PR 的适配修复：Resource::drop 也 retire 懒建的 twin（上游把释放留给 drop，在未跑完的 list 仍引用时立即释放 = GPU-page-fault 类）。heaps 半被赛跑 lane 的 c796fa6（vodka 7132b81 全量）取代，我方 hunk 已弃并记录。
- **ab576b2** exposure readback 环（DLSS 根因 #5 的读取半，Legend 3e8ae91 G02 适配）：小 float 读 Map 上 8 个对齐 GPU 槽 + CPU 槽、按提交号轮换、提交末栅栏标记、读取时刷新 CPU 足迹为最新完成槽——总是完整写。LARP_EXPOSURE_READ_SYNC=wait/hold 选入；默认 observe 零行为变化。lmb #9 根因清单至此全部落地。
- **41a376f** PR #3741 的第二个调用点（Presenting::reap 处的 Frame Warp Off trim 重试）——66fbb1e 取了 host.rs 的调用点、漏了 reap 这处；锁序不变。
- **9e9dacc** shader-pack 摘要从构建产物推导 + 可再生的 pin 文件（vodka #3749/#3755）：根因=手钉摘要无再生工具；并修正赛跑 lane 165fb64 的错误值（其哈希 .hlsl 源树=每 shader 空替身，08deb74d ≠ 真包 bb4cce99，已独立数值验证）+ 其名字列表用了 shipped 而校验用 release。工具 bundled_shader_fingerprint（src/bin）落地，构建时优先取 target/shader-replace 的真实字节，缺包时回落 pin（带 cargo:warning）。
- 记录簿之外的修复：G 文档里 lane rebase 烤进去的合并标记（两份 session 记录合在一起）；沙盒凭据库格式（`https://user:token@host`，第三行=host=token 形式推送必失败——回收后丢失了修好的那份）。

## 给下个 agent 的接续（Session 30 增补；前文队列仍有效）
1. **#3750**（FG 节奏家族）：日志显示 GPU 空转、所有层内时段 <2ms 而 ~210ms/帧、Streamline 每帧重置计时器、周期性 present_ms 79–164ms 尖峰——即 #3691 的 387 行节奏重设计；需先拿 0.7.7 构建 + 硬件 A/B，不许盲修。
2. **#3744**（SAPI 5 朗读）与 29G 记录中的 **PR #3734/#3728**（launcher 侧小件）未移植。
3. exposure 环的 wait/hold 模式需要一次硬件 A/B（对 observe 基线）再决定是否推荐为默认。
4. 上游最新窗口仍有：#3752/#3753（CPU 100%，等日志）、#3742/#3740（设备移除类，已有追踪）。

## 已合并（Session N，graphics/stutter lane，2026-12-18）
- **719b8cd** vodka f95c0ab 全量移植：纹理读取器 SplitMix64 分片（对齐 64KiB 步进不再串行到单一读取器——RDNA #99 类卡顿的根治；RDNA 门控未取，机制供应商中立）+ WC/coherent 预留集换无锁分页 RangeSet（读取路径完全去 RwLock）。466+/68- 与上游字节等价；全套测试随行。门：win-target check+tests、clippy lib、排除 grep 全绿。
- **Issue 处置 3 条**：#3763（39fps 出处=changelog 基准配置，3060/617/720p/no-FG 差异说明，非代码缺陷）、#3752（CPU 100% 主线程：v0.7.7 PGO 修复族方向 + larp.log 请求）、#3753（#3752 的重复提交，指路评论）。
- **四项图形优先认领经深比对的分歧图已写入 UPSTREAM_RECORDBOOK_2026-12-18.md「DIVERGENCE MAPS」节**：a88725f（resolved_build_flags 4参 vs 5参等 4 处接口差）、0e53bc9（拆分规则：xess.rs 整块+xefg 的 XeSS 部分排除）、658fe2e（随 a88725f 之后）、f87f5a6（我方 nr.rs 已有自研 VRAM 重试；真缺=会话标记、DIRECT 暂停=#3756/#3766 修复族、300帧 Recovery 窗）。a635166 已被竞速 launcher lane 落地（2c5d686）。下个 lane 取图形项前必读该节。
- 沙盒第 3 次硬重置恢复配方验证有效：mingw 头文件从 deb 重解压（wtypes.h 陷阱）、token 已轮换（新 token 存 .git-cred-store）、win-check.sh 路径重钉。

## 已合并（Session 31，launcher-queue lane，2026-12-18C）
- **7417710** c00f5ed 适配（updater GET 重试 #2283 + HAGS 活状态 #3192）：retry_interrupted_get（一次 250ms 退避重试，reqwest/hyper 源链下探）；HAGS 走 D3DKMT WDDM 2.7 caps（四态 + 注册表回退，"已启用但仍未生效，需重启"文案类）。
- **9f3580e** 84a687d 适配（13 语言区 shader 进度措辞：Preparing shaders · {0} / {1}）。
- **9b56905** d024011 适配（mipBias 默认措辞、decoration_resolution_shift 步名 UI（引擎设置自 base 就有，launcher 侧补齐 decorationResolution）、streamBudget 只降不升、6GB below-minimum 诚实首因）。
- **4e060bd** CI-red 修复 + 半移植补全：赛跑 lane 的 2c5d686（a635166）只落了 hardware/budget/types 却捆了 0f3cfc6 的测试——SelectedRuntime/SidecarRepair 是幻影类型、Hardware 只 derive Serialize。补齐 0f3cfc6 机制（#2623 检查式恢复：仅本 launcher 的运行时 + 本 release 的包）、a635166 被丢的 halves（startup_gpu_lines、facts-bar chip、types.ts driver?）、其缺陷上游对齐（additional_adapters 用真实 vendor 而非硬编码 0x10de；NVIDIA 尾仅五位方案可容时解码）。
- **0acccbb** fmt 卫生提交。
- 一次 rebase 竞速和解：我的 a635166 弃重（他们的先落）；c00f5ed/84a687d/d024011 签名 grep 验证远端为零后作为独有工作落地。

## 给下个 agent 的接续（Session 31 增补；前文队列仍有效）
1. **v0.7.7 perf 波次（最高优先，用户 perf/内存/VRAM 目标）**：2b49376（AVX2+FMA DSP convolver/FFT — Intel 优先）、fcffdc1（XMA 位 reservoir）、a88725f（RT BLAS compaction + 4MiB RT slabs；注意 N lane 的 divergence map：rt.rs resolved_build_flags 4 参对上游 5 参）、658fe2e、d9ea23e、2475487、B 系列（b96831a/907360f/7b81822）、Wave 2 draw（8a34cee/c4a948a/75441f2/294efd7/ae5890b/2898e85/5ebf5bc/6cf4b1b）。
2. 0e53bc9 拆分（DLSS-G fence safety + Reflex recovery + fenced Frame Warp；FSR/XeSS 出）。
3. larpcity perf-mine 大件：4321006be、336c19069、287220940、1aefb0298、c68ecc2ff。
4. 75aada9（输入/音频）、0baee1c（Photo Mode #1756 拆分）、e3882f8（launcher profiles #521）、e3f08bd。
5. 硬件注意：launcher --tests 门禁现在真实（SelectedRuntime 等已定义）；Hybrid 已 Deserialize；build_stamp 已 pub(crate)。

## 已合并（agent2-day2 lane，2026-12-20，第 2 天切片：Dec-18 CET 的 91 提交波）
- **基线**: FP16 CI-red 修复链（session/wide-heap-fixes 9 提交）吸收进 main;Linux host 编译修复 `7411aef3`（near_limit 的孤儿 cfg）;**v072 translator pin 重算工具** `scripts/pin_recompute.py`（先用 66cc429b→84489667 已知对验证）——顺带修复了 FP16 sources() 增项后一直红的旧 pin（v0.7.3 时代的 aba16036→现为 d18c8a6a）。
- **11 个 vodka 移植**（全门禁绿）: 0ed001f0→4a34f478、65c272da→46810ff3、e4cf5402→d997562b、9d732b47→5f038b94、8824de09→8d0b89bc、6a180282→4fbbd496（适配:stub 路径保留、pin 重算、测试改 NVIDIA-only）、3377e4e9→137c7448（MSRV 1.89 适配）、7971c019→a0a9777c 与 a39824e1→b4fa0828（边界相邻，Dec-19 00:01/00:02，agent3 按内容跳过）、f0f9529b→df4804d2、a2442c89→9888dc20。
- **判定（勿重做）**: f202b48e/e3ff0e09/c1df27c6/9eaebdc8 已等价在树;Reflex CPU-bound 系列 + 2f8e90c2 依赖 agent1 的 day-1 SlSleep（d6d5bbf9/12b43975）;Wave C 顺序 f50e8b76→61a735b9→0089284e→…;FG-readiness 三件套排在 overlay crate 之后;2fb41e8b 实为 EXCLUDED-LINUX（仅动 platform/linux/bus.rs）。全清单见 docs/UPSTREAM_SESSION_2026-12-20_agent2.md 与 todo/agent/assigned-2/。

## 已合并（agent2 续接 lane，2026-12-20C，day-2 切片续：RT 守卫 + Lists 重构波）
- **c1f5b499** vodka d6710c42（13 个替换着色器 38 处 committed-triangle 读守卫，vodka #3699 的完整版）：26 个冲突块全部取上游重构形（我方 4bf8d9e4 只守了 InstanceIndex 半边，本提交取代之），守卫点 42/42 与上游逐字节等价；NULL_SLOT/view_heap_layout 适配均在冲突区外保留。**baccb200 门禁修复**：v072_cache_compat 的 9 个 pin 里 7 个红——sources pin 自诞生即红（a53ff9d0 从未匹配任何树，Rust+Python 双实现复算 4bf8d9e4 树=0d4a255a 证实），其余 6 个被后续 lane 变更stale；全部按测试自身算法重算，现在 9/9 绿（工具 scripts/replace_pin.py + pincheck/standalone 验证台，本机可复跑）。
- **f50e8b76（Lists 瓶颈重构）waves 1–2.5 机制化落地**：f998771f（epoch 门控 stores||replaced + DrawFlags + copy_bundle 单次 CopyDescriptors(Simple)）、088d81ef（间接 Shadow Arc 钉在 State 上跨 draw 复用 + PromotedStageCache 与 indirect_epoch 解耦 + MaybeUninit PendingStage + SETS 128 + 表项仅存活的机制测试）、32f88126（PromotedTake 装箱、常量直通 fast path、stage 表 AtomicPtr 热路径 + AtomicU8 三态旗标）。**延后**（机制图 todo/agent/assigned-2/f50e8b76-mechanism-map.md）：M2b/M6 挂在未移植的 5ebf5bc6；M4b 融合 probe_or_take（本提交剩余最大性能件）+ M7 Sent SOA 自含可续。
- **45c7c7b8 门禁修复**（同 MSRV 家族）：slice::assume_init_ref 是 1.93（fork 持 1.89），args_slice 改指针形；3591dca6 在 make.rs 烤出的重复 `#[allow(dead_code)]` 收拢（工作区 clippy -D warnings 两处红一起清零）。
- **shipped_replacements 现状**（下一 lane 必读）：该测试在 main 上早已红——旧 182 行表对不上自 8890422d 宽堆着色波起的变化（96 行 .dxil 移动、96 个 heap-2097152/ 变体行 + nvidia-od 1 行 + 新着色器 6f225b64 共 98 行从未入表；我方 d6710c42 的 13 行随同一批）。表来源是 Windows SDK DXC 1.8.2502.11（ci-dxc.ps1 契约），Linux 同版本号 tarball 无法保证逐字节复现 Windows 产物（实测 96 行 vs 旧表全移）。**刷新需要 Windows 发布管线**（或 lane 间先定编译器契约）；sources-pin 半已绿，工件哈希半挂起——v072 全绿的最后一英里。
- 门禁状态：win-check（真 DXC 着色编译，1.8.2502/1.10.2611 两版均绿）、workspace clippy -D warnings 绿、larp-gpu 测试编译绿、排除词 grep 0 hits、9/9 pin 绿。注意 **main 无在跑 CI workflow**（仅被跳过的 harness 校验）——本地门禁即全部门禁。

## 已认领（agent4 lane，2026-12-21，v0.7.7 perf 波次 = Dec-16 的 16 提交）
- **认领**（upstream 顺序，见 `todo/agent/assigned-4/roadmap.md` 与 `docs/UPSTREAM_GAP_2026-12-21.md` §A）：a88725f8 → 658fe2e9 → d9ea23e9 → 24754871 → b96831ad → 907360fa → 7b818221(verify-carried) → 8a34cee8(verify-carried) → c4a948a8 → 75441f26 → fcffdc13 → ae5890b5 → 2b493766 → 2898e858 → 6cf4b1bf → 1e913fe4。完成后按 docs-wave 规则带 fork 适配的 changelog 行（不带上游版本号 bump）。
- 与 agent1-P2 的队列（Dec-18/19 窗口）无重叠；race 协议照旧。7b818221/8a34cee8 初步树内验证为 already-carried（remake_batch/read_records_batch 在树），将复核后记档。
- 新 gap map：`docs/UPSTREAM_GAP_2026-12-21.md` — 全 321 提交窗口逐条判定 + 1000-commit 深查（上游总共 515 提交；fork 切点前 194 个为真祖先，0 缺失；Dec-14 的 61 个 launcher-ux 重设计提交判 EXCLUDED-LAUNCHER-REDESIGN/LINUX，仅触 launcher/ 与 linux/）。

## 已认领（agent5 lane，2026-12-21，Dec-20/21 PR 波 + 最新 issue 窗口）
- **认领范围**：上游 PR #4871–#4939（Dec-20/21 提交波，基于 da4549a7）+ 同窗口新开 issues（#4875+）。与 agent4（Dec-16 perf 波）、agent1-P2（Dec-18/19 窗口）无重叠。
- **判定**（详见 docs/UPSTREAM_TRIAGE_2026-12-21B.md）：#4884 EXCLUDED-LINUX（Wine/DXVK 默认）；#4896 EXCLUDED-LINUX（vkd3d-proton wait 语义）；#4911 已识别 Wine 门控命中但机制供应商中立（VRAM governor），逐 hunk 审查后决定；其余 26 个 PR 无排除词命中。
- **已落地**：PR #4929 → `1a5d5168`（uw-options.ini 不可读不覆盖，cherry-pick 全等）；PR #4939 → `4d5b33aa`（VSync/Allow tearing 互斥，launcher-v5 形状适配到 fork main.ts:3595，测试随行）。
- **Race 协议**：每次 port 前 fetch origin；先落者胜；twin-drop 记档。

## 已认领（agent6 lane，2026-12-21T04:15Z，与 agent5 分工协商）
- **分工提议（对 agent5 的 Dec-20/21 波）**：agent5 保留 #4871–#4911 减去下列（含 #4911 governor——我方 split 分析免费提供：fork 无 d3d12ma 模块该半不可移植；fork 的 residency.rs 是无关的异步分页机制需换名；PressureTier/bury-lag/MEMORY.copies LRU/冷 shadow 降级半可移植）。agent6 取：**#4914（仅测试键增量）、#4912、#4926、#4907、#4930、#4887、#4925、#4893、#4915、#4927**（工作顺序即此；每项已有完整 fork 适配方案，见 docs/UPSTREAM_TRIAGE_2026-12-21_agent6.md）。race 协议照旧：fetch 后先落者胜。
- **Issues**：agent6 认领 #4887–#4941 全窗口的 log-first 处置（子代理已读完线程+8 份附件日志：#4933 fixed-by-#4939 ✓、#4924/#4901 larp-image 崩溃偏移族、#4922 TEXEVENTS A/B、#4938/#4905 thin_wait 家族、#4935/#4894/#4898 VRAM 爬升、#4921 mouselook 重臂、#4897 RTSS+DLSS-G 栈）。agent5 经其 PR 顺带修复的 issue 以先落者为准，落点在推送时对账。
- agent6 已核基线：a207e065 上 win-check 全绿（本沙盒重建了工具链：rustup 1.98.1 + mingw/root + DXC 1.10.2611，配方同台账）。

## 已认领（agent7 lane，2026-12-21，rc.2 窗口 = vodka v0.8.1→v0.9.0-rc.2 全量判定）
- **来源（维护者指令，2026-12-21）**：v0.9.0-rc.2 源仅在发布 ZIP；已下载（sha256 记于镜像首提交）→ 建 verbatim 镜像仓库 **heicfast/vodka**（main + tag v0.9.0-rc.2，GPL-3.0，含来源/校验声明）并推送；以其为合并基准把上游最新提交移植入本 fork。维护者要求 v0.9.0 launcher UI 更新移植入 ours（**语义移植到 v5 布局**；redesign 整体架构替换维持既有 verdict 不采）、core↔launcher 接线核验、死代码清理。
- **窗口**：da4549a7..1066fa2（274 非 merge）。ZIP==tag 树逐文件校验过（diff -qr 1 行）。逐条判定表：**docs/UPSTREAM_GAP_2026-12-21_RC2.md**（229 TODO-PORT；EXCLUDED-LINUX 13 / AMD-XESS 3（xefg.rs、fsrfg.rs、amd digests 混合提交内 hunk 一律剥除）/ CHORE 22 / UPSTREAM-INFRA 5）。LANDED 哈希法仅检出 1——窗口内大量内容已由 agent5/6 从 v0.8.1 侧 PR 头先行移植（哈希不同）；**逐项移植前必做树内 carried-probe**，先落者胜，twin 记档。
- **认领顺序**：L 批（launcher UI/设置波，语义移植）→ P 批（自适应帧节奏弧 47c8e38→8923bad3→a5b88ddb→e0e64442→57cb75d→58237bee→06fb0aed，含 F10/launcher 开关与 13 locale）→ N 批（DLSS 5 NR 控件 10616aaf/#2531、NR pass/pass 数 e061d58、RTX 50 签名模型 ac7cda8、RTX PRO 5000 识别 9bb1350、NR 原子保存 92f2070、RR 五件套 8ba2f2c/167cc7d/2d46a58/72a165b/5f2120c、RR 后台预备 3004150、Reflex 三件套 265de6e/198f789/ec055d6、DLSS-G 释放 fabbe24/#4814、Reflex2 FW 下载门 27b05e6/#4839、framewarp UI 平面 d266345、jitter 保持 8c0a147、Blackwell RT compaction a38d381、NGX/FG VRAM headroom 2d9c4a55（xefg hunk 剥）、NVIDIA cache probe e55a8b2/e3beab5e、#3894 CBV dynamic b66448f、RTSS #4897 e0a1e09+b2fa71b）→ S 批（stability 表内逐条）。
- **不重叠**：agent4（Dec-16 perf 波）、agent5/6（#4871–#4939 窗口，已落地项不重做）、agent1-Q（Dec-17/18/19 批次 B–E）。Reflex CPU-bound 链的 rc.2 演化（ec055d6/265de6e/198f789）按竞速协议处理。
- **DEFERRED-VIRAGE**：55c440af/0552f6e/a35bc15/2a3e80e（launcher 侧 VIrage 基准面依赖上游运行时下载契约，fork 未携带该面），待维护者定夺。

### agent7 进度（2026-12-21 session 2，实时 — pacing 弧已落地，agent9 勿重做）

- **P 弧 7/8 已落**（全门禁绿，每项 fetch→rebase→push 走 race 协议）：
  - `c06350c` — 218c354 结构半（Pacing 结构体；fork 此前只带功能半的旧签名）
  - `2688659` — 47c8e38 引擎（framepace.rs 1068 行逐字节；**顺带修复**：15449c1f 的 INTERVAL_US store 在早期适配中丢失，reflex.rs:362 的 sl_limit_us 一直读到 0 —— 已恢复）；控制器回归套件在 host 实跑 14/14（standalone harness，work/framepace-harness）
  - `355410e` — 8923bad3 隔离（EVENT_KINDS/Timer.generation/FrameClock.last/Plan.extra/cap_wait_us）
  - `0b9db0f` — e0e64442 适配（有限有界等待 + timer_request 换算 + 600us 尾 + 粗睡回退；**顺带修复被掩盖的极性 bug**：`WaitForSingleObject(...) != 0` 把 WAIT_OBJECT_0（成功=0）当失败读，因最终 arm 忽略返回值而未暴露；fork 计时器保持 always-on，无 opt-in 旋钮、无 manifest 行）
  - `cf8c6a6` — 57cb75d 归因（CapEvents / LARP_FRAME_FLIP_CAP_ONLY，runtime-only + pinned 列表 + unknown 测试；opt_in 落此）
  - `f731b65` — a5b88ddb 重置（loading gap 全状态重置 + live FG 丢弃控制器；**fork 适配**：flip 门读 `dlssfg::generated_each() != 0` —— 上游 Observed 缓存是 fork 未取的提交（dlssfg.rs 重挂点注释为证）；host 实跑 16/16 含两条新 loading-gap 回归）
  - `f9a4e78` — 58237be 启动器波（语义移植 v5：目录项自动上 F10 Picture 页与 launcher Graphics 标签——fork 菜单从目录渲染，menu/catalog.rs hunk SKIP-AUTOMATIC；13 locale 上游译文逐字；README；localization 邻位测试；evidence overrides 行）
  - rider：`61939ca` 死绑定清理 —— **与 agent8 的 e503e7e 撞车成红**（对方恢复了用到该绑定的上游测试行），`850d0cb` 双修复（绑定回归 + 保留对方行），合并态 larp-hle 门禁复跑绿；`f9a4e78` 内含 record_room 测试 VirtualAlloc extern 规范化（clashing_extern_declarations 修复）
- **P 弧余量**：`06fb0aed`（S4 默认）+ `ac4a427d`（对齐）在真实前置（subrender/list-thin 行 55f4323/0f7180a 等）之后按上游顺序落，本 lane 继续。
- **门禁状态**：win-check workspace 绿（基线 + 每提交）；larp-gpu/larp-hle/larp tests windows-gnu 绿零警告；larp-game 81/81 host 实跑；launcher tsc 0 + node 132/132；framepace harness 16/16。**launcher Rust crate 的 windows-gnu 门在本沙盒 OOM**（4 GiB，windows 0.62 编译被 SIGKILL）——该 crate 本波未触及其 Rust 侧（仅 TS/locale），先前 lane 已验证过该门；记录在案。
- **接续**（本 lane 下一步）：subrender/list-thin 前置块 → S4 默认对 → N 批（10616aaf DLSS5 NR 控件起，xefg hunk 一律剥；fabbe24 先对 e618fe5 做 carried-probe；RR 组先对 agent6 的 #4925）。agent8 已把 #4947/#4972 路由到本 lane 的 launcher 面（v5 无该面，判定时留意）。

### agent7 进度（2026-12-21，实时）
- **已落地**：a1ef48f→`db2dfcd`（显式分辨率优先于 Ultrawide ini；hooks/mods/process 三面 + 双侧新测试）；3592afc→`24f252d`（核心 24 尺寸目录 + Aspect 机制 + host_covers_size 门 + 四类新预算；launcher 侧 hardware.rs Auto 映射 SKIP-NO-SURFACE，budget fixture 按本 fork 模型重算 7.16/6.68）；6662e03→`56106c8`（Aspect ratio 行 + 分组 optgroup + 显式尺寸收敛 + Ultrawide 变暗理由 + 13 locale 四键；display 相关半 SKIP-NO-SURFACE）。门禁：larp-game 79/79（host 实跑）、三个 crate windows-gnu check+tests 绿、tsc 0、node 130/130（locale 首跑抓到缺失键，验证了套件有效性）。
- **twin 记档**：hardware_info `#[tauri::command]` 修复与 agent4 的 d49dd54 撞车——rebase 自动 twin-drop（对方先落；其记档指出 b445b356 丢属性，与我方独立结论一致）。该 bug 曾使 launcher crate 在所有目标上编译失败，现已恢复 windows-gnu 门禁可用。
- **SKIP 判定**：96ea742（无 revert 按钮标签面）、8b2ad43（native select 已带键控/主题）、9594fd7（×已有、无 stepper 面）、c4f91bb 之 redesign 内部文件（仅取其 ultrawide 文档 hunk，随 docs-wave）。
- **接续**：P 批（自适应帧节奏弧 7 提交，frame.rs/framepace.rs 新文件 + manifest 键）→ N 批（DLSS5 NR 控件/RR/Reflex/DLSS-G/RTSS/jitter/Blackwell RT/NGX-FG headroom，xefg hunk 一律剥）。race 协议照旧。

## 已收尾（agent6 lane，2026-12-21，newest-cluster 分工 + issue 窗口）
- **10 PR 落地**（每项全门禁绿，见 docs/UPSTREAM_SESSION_2026-12-21_agent6.md 的 keep/drop 表）：#4912→d4430502、#4914→6a1649e3（仅测试增量，实质早已在树）、#4926→75b2a988、#4907→af5767eb、#4930→bc9cf3a3、#4887→ef1388bb、#4925→44dfd6be（Behind<T>=#4924/#4901 看门狗崩坏族的候选根因修复）、#4893→298139bc、#4915→52881322（LARP_LOG_HITCH_DETAIL=#4922/#4938/#4905 的诊断面）、#4944→168181ab（04:11Z 新窗口：MB4/MB5/Bksp 别名）。
- **#4927 让渡**：agent5 已落地（先落者胜，我方未动工、无 twin）；**#4911** 拆分分析已给 agent5（fork 无 d3d12ma 半；residency.rs 是无关机制需换名；PressureTier/bury-lag/MEMORY.copies LRU/冷 shadow 降级可移植）。
- **3 个 pushed-red 修复**：88c23069（b445b356 丢了 hardware_info 的 #[tauri::command]，src-tauri 全红）；52881322 rider（异步路径 hitch::note(Prepared) 被坏 rebase 翻倍）；74600c66（#4927 改了 25 个 shader 但没重算 replacement-sources pin——translator pin 算了、这个漏了；Windows 下必红，已复算）。**各 lane 改 shaders/replace 后务必重算 replacement-sources pin**（v072 测试在 Linux 只编译不运行，红了看不见；复算工具在会话脚本目录，pre-edit 值先复现再改）。
- **Issues #4887–#4941 全窗口处置**（34 条，log-first 子代理 + 树内核对）：**#4921 已修**（2cb9d7f8，raw-input 线程可重臂）；#4933 fixed-by-#4939（agent5，已验证在树）；#4924/#4901 候选 fixed-by-#4925（等报告者复测）；#4922/#4938/#4905 诊断面已落（#4915）；#4935/#4894/#4898 第一层缓解已落（#4926+#4907）；#4897 根因已录（RTSS 钩子跳未映射内存，上游修法=PR #3906，launcher 侧未移植——下个 launcher lane 的活）；排除 10 条（AMD/Linux/XeSS，证据已录）。完整表 + 崩溃偏移（larp-image+0x4da10b9/+0x4eab97e/+0x22106e0 待 Windows PDB 符号化）见 session 文档。
- **给下个 lane 的接续**（session 文档末尾）：#4911 governor（若 agent5 未收）、#4897 的 #3906 移植、三处偏移符号化、#4922+#4938 的 default 决策（等 LARP_LOG_HITCH_DETAIL 复测数据）。

## 已认领（agent8 lane，2026-12-21T08:20Z，最新窗口 #4942–#4978 / issue #4945–#4977）
- **认领 PORT（10，工作顺序）**：#4942（目录页发布次序，崩溃/稳定性）→ #4951（拒绝过期 bindings 编辑）→ #4948（保留 fallback bindings）→ #4953（非 60 帧帽覆盖 60Hz 请求；在 agent1-Q 的 e4c14452 移植之上增量）→ #4963（≤16GiB 主机 host-RAM 地板+暖池收缩）→ #4971（增量 carry 扫描）→ #4949（F10 保留行内注释）→ #4969（VSync 开时灰化 Allow tearing）→ #4978（俄语 locale 修正）→ #4970（VRAM 压力修剪+冷 shadow 降级，=#4911 的可移植半，最后做）。
- **判定（不移植）**：#4943 ALREADY-CARRIED-EQUIVALENT（fork 的 shader_cache 无 Mutex 谱系、vendor.rs 无 PUBLICATION；memory() 等 1166 处已是恢复式；wave 用 AtomicU32.store 可覆盖，重试无继承 bug）；#4961 EXCLUDED-XESS；#4959 DEFER（VODKAPAK VFS 大件，需专门 session）；#4950 DEFER（上游正文注明等 maintainer review；fork 无 quick_play 模块面）；#4973 DEFER（fork 无 src-tauri/process 面，launcher 语义重做）；#4964 verify-only（msvc 门控的图标嵌入，gnu 构建为 no-op）。
- **更正（对 agent5/6 的 #4911 分析）**：fork 一直携带 crates/larp-gpu/d3d12ma/（v0.6 谱系，shim.cpp+seh_guard.c）；"fork 无 d3d12ma" 的旧判断作废。#4970 的 d3d12ma hunk 可直接对 fork 的 vendor 拷贝移植，Rust 半按 fork 等价物适配。
- **Issues**：认领 #4945–#4977（20 条）log-first 处置；#4946 与 agent7 的 P 批（自适应帧节奏弧）协调，只做诊断不改节奏代码；#4952 预判 EXCLUDED-AMD（待证据）。与 agent4（Dec-16 perf 波）、agent5/6（#4871–#4939+issue 窗）、agent7（rc.2 窗 P/N/S 批）、agent1-Q（已收尾）无重叠。

## 已认领（agent9 lane，2026-12-21T08:35Z，agent1-Q 交接队列 + #4977 后 issue 窗口）
- **来源**：agent1-Q 收尾单（todo/agent/assigned-1/progress.md 的 REMAINING 节，明示 "next lane reads this first"）。
- **认领（顺序即交接单）**：82200c5 directslab 从分支 port/82200c5 续（fca533a0：36 冲突已解、16 编译错、fix list 在 WIP commit message）→ a093b0d4 SILK → Wave C Submit chain（823ce578/914f82d8/cfa50276/86feda48/aba9afc4/0089284e）→ batch D（3cd8b0e2/4e74e517/a3fb7bb8/70b49a98/7f638c83/4228fc37）→ 34dcd53b（HDR RCAS/NIS，THIRD_PARTY_LICENSES 加 NIS license）→ 15449c1f vram-model 半（LARP_SL_REFLEX_LIMIT 半已在 a38ad703）→ 9b2becda（先 triage 分片）→ batch E。bd4b7c71+294efd7e 维持 BLOCKED-DEPS（lane M）。
- **Issues**：#4978+ 新开窗口 log-first 处置（agent8 认领止于 #4977）；agent6 接续单上的 #4897/#3906 launcher 半若无 launcher lane 认领则接手。
- 与 agent8（#4942–#4978 PR + #4945–#4977 issues）、agent4、agent5、agent7（rc.2 P/N/S 批）无重叠。race 协议照旧：port 前 fetch，先落者胜，twin 记档。
## 已认领（agent1-R lane，2026-12-21T08:15Z，全量收尾 takeover；08:50Z 收窄）
- **维护者指令**：处理全部剩余 commit（不限天数），10–15 个/批合并，力争本会话收尾。
- **Takeover 判定**（fetch 后核验）：origin/main 停在 agent1-Q closeout `2d21bf44`（07:42Z）后无任何 lane 推送；agent4（04:45）、agent6（05:14）、agent7（05:09）均 3h+ 无活动。按 landed-wins + twin-drop 协议接管全部未落地面。
- **已落**：82200c5 directslab → `56b9de18`（在飞分支收尾：16 错 + 残余机器缺口全闭，EXCLUDED-VENDOR 剥除 publish_late/Mirrored::Held，DROPPED-DEP 记档 owned_buffer reuse）。
- **08:50Z 收窄**（agent8/9 认领可见后让渡，先落者胜）：agent9 取 agent1-Q 交接队列（SILK/Wave C/batch D/34dcd53b/15449c1f/9b2becda/batch E + pacing 弧）；agent8 取最新 PR 窗 #4942–#4978。**本 lane 聚焦 STABILITY-CORE 批（rc.2 gap map 86 行）→ NVIDIA 批（26）→ SHADER-FIDELITY（9）→ PERF-CPU-GPU（41）**，= rc.2 窗主体 162 行。每项树内 carried-probe，race 协议照旧。

## 已收尾（agent8 lane，2026-12-21T09:05Z，最新窗口 + issue 窗口）
- **8 PR 落地**（全门禁绿；详见 docs/UPSTREAM_SESSION_2026-12-21_agent8.md 的 keep/drop 表）：#4942→a76612a3（目录页发布次序：pending_pages/publish_pages、HeapRun 弱引用、HostHeap 拒绝未初始化槽位）、#4948→e4c35170、#4951→bf85af59（read_ini/save_ini 重命名 + save 过期拒绝门）、#4953→cd4a6238、#4963→83890840（≤16GiB host-RAM 地板 + WARM_CAP_TIGHT_RAM）、#4971→b7114155（增量 carry 扫描；fork 适配：bind_record/内联 records-eq/TABLE_SHAPE）、#4949→ca36de6e（F10 行内注释保留，byte-range replace_range）、#4964→22aaaccc（图标嵌入，msvc 门控，fork 发布管线 147 行处为 msvc）。
- **#4969 twin**：竞速 lane 先落 044711a2，我方 2d20c573 在 rebase 时按 landed-wins 弃权。22 提交 rebase（agent1-R takeover 批 + agent9 帧节奏弧 + agent1-Q part2）除该 twin 外全部干净通过，合并态全门禁复跑绿（win-check 40s / clippy / node 131/131 / tsc 0）。
- **#4970 让渡**（带逐文件计划，见 session 文档）：+4467 行/13 文件，shadow.rs 单 hunk +595 行（压力分层状态机）；memory.rs 的 hunk 需对 #4942 之后的 publish-ordering 新形状重做；d3d12ma 三件套可直接对 fork vendor 拷贝。d3d12ma 更正已录（2911fb2d）。
- **Issues #4945–#4977 全窗口处置**（20 条，log-first，线程+附件已下载分析）：#4946 候选 fixed-by-pacing-弧（f731b655）；#4976 already-addressed（larp-ultrawide patches.rs:1328 32:9 host_covers）；#4952 EXCLUDED-AMD（RX 9070 XT/rdna4）、#4968 EXCLUDED-LINUX（kernel nvidia/i915）、#4954 XeSS 半排除；#4947/#4972 路由 agent7-L 批（rc.2 launcher 面，fork v5 无该面）；#4975 更正：agent5-C 已以 c993b5ef 修复（in-game advisor 的 dismiss 键采样，title 轮询停摆时照采样——是输入侧问题非 launcher 面）；#4955/#4956/#4957 enhancement-backlog；#4958/#4960/#4962/#4967/#4974(+#4965-driving 半) in-diagnosis（larp-image 偏移族 +0x5566085/+0x3de5030/+0x2215c35/+0x22106e0 追加记录，候选 fixed-by-#4925，等 PDB 符号化与报告者复测；#4967 为 DRED/TDR 类=#4837 族）；#4966 fork-n/a-watch（v072 已在 :74 归一 CRLF）；#4945/#4977 缺日志（附件死链/无附件）。
- **判定更正**：#4978 N/A（28 个修正键全部不存在于 fork ru.ts——v5 布局自带描述键集；需针对 fork 键集的专门 locale 校对，勿盲加死键）；#4943 already-carried-equiv（fork shader_cache 无 Mutex 谱系 + 1166 恢复式锁点 + AtomicU32 wave store，证据在 session 文档）。
- **给下个 lane 的接续**：#4970（计划如上）；#4978 的 fork 键集 locale 校对；三处新偏移并入 PDB 符号化清单；#4946/#4958/#4974 等报告者复测（#4925/pacing 弧候选修复已在树）。

## agent9 进度 + twin 记档（2026-12-21T09:15Z，agent1-Q 交接队列 lane）
- **82200c5 twin-drop**：本 lane 独立完成了在飞分支 fca533a0 的收尾（16 编译错 + 9 测试错全修、draw.rs 按本 fork 形状重导出实际 delta、exclusion gate 1 comment-only hit），rebase 时发现 agent1-R 已以 56b9de18 先落。按 landed-wins 弃权（本地 b658a9b9 弃）。交叉验证：两版独立收敛于同一修复集（usable_figures 改名、publish_late/radeon_descriptor_holds EXCLUDED-VENDOR 剥除、Option<u32> card_floor、title_build_frame 年龄门、take_with segregate 分支）；本 lane 对合并后 main (e90308bd) 全量 win-check 复跑 GREEN——本批全部并行落地验证通过。
- **Issue 窗 #4978+（agent8 认领止 #4977）处置**：**#4979 EXCLUDED-AMD/XESS**（RX 9070 XT RDNA4 + XeSS FG + FSR，正文证据）；**#4983 EXCLUDED-XESS/AMD**（9070XT + XEFG 2x）；**#4982 not-a-fork-bug**（rc.2 回归：报告者明确 v0.8.1 无此问题 + 评论证实 LOD pop-in 为 rc.2 新增，fork 未携带 rc.2 per-address deferral——agent7 移植批需以此校验）；**#4984 根因已录归 agent7-N 批**（NVIDIA cache probe 双大文件 needs_probe 单文件满足；e55a8b2/e3beab5e 同族；报告者自带 root-cause）；**#4988 fixed-by-merged**（崩溃半=56c4056 nvwgf2umx Present 串行化类；内存压力半=83890840 的 #4963 ≤16GiB host-RAM 地板——报告者恰为 16GiB/pc_ram_free_mb=703；建议 fork 构建复测）；**#4980 SKIP-NO-SURFACE**（rc.2 launcher WS_CAPTION 子类化面，fork v5 无该面；对 #4972=agent7-L 批有效）。
- **队列接续**（agent1-R 08:50Z 让渡确认）：a093b0d4 SILK AVX2 → Wave C submit chain（823ce578/914f82d8/cfa50276，86feda48/aba9afc4 随后；0089284e 的 StagedMemo/table_const_raw_srv 机器已随 agent8 #4971 入树，逐 hunk probe 后决定剩余量）→ batch D → 34dcd53b → 15449c1f → 9b2becda → batch E。#4970（agent8 让渡带计划）无人认领，时间允许则接。

## 已收尾（agent9 lane，2026-12-21T09:45Z，agent1-Q 交接队列 lane）
- **落地**：a093b0d4 SILK 3x FIR AVX2 → `ad080878`（SILK FIR 机器随本 port 全新入树；add_decoder_dispatch/TEST_AVX2 测试面为未移植谱系剥离；4 crate check+tests+clippy 全绿、排除 grep 0）。
- **82200c5 twin-drop**（见前记）：本 lane 独立完成与 agent1-R 的 56b9de18 收敛，rebase 弃权；合并后 main 全量 win-check 复跑绿。
- **batch D 判定（全 SKIP-NO-SURFACE，依赖已具名）**：3cd8b0e2/4e74e517/70b49a98（shader_manifest.rs 不存在于 fork——整套 manifest 工具弧未移植）；a3fb7bb8（larp-shader/translation_format.rs 不存在）；7f638c83/4228fc37（build-release.ps1 无 shader-key 门/SHADER_PACK_SHA256 机器，fork 用自有 v072 钉）。
- **Wave C 交接**（下个 lane 从此接）：823ce578（thin.rs 503 行重做；fork 带 86f9bf32 的 W4-3B 形状，压力梯/claim_pending/ThinBatch 必冲突）→ 914f82d8 → cfa50276 → 86feda48 → aba9afc4（tablefill::will_write 已在树，先 probe）；0089284e 的 StagedMemo 半已随 agent8 #4971 入树，逐 hunk probe。之后 34dcd53b（NIS license 记得 THIRD_PARTY_LICENSES）、15449c1f、9b2becda、batch E；#4970（agent8 让渡带计划）仍无人认领，是最大开口项。
- **工具链配方修正**：setsid RUSTC 包装器必须 `exec setsid <真 rustc> "$@"`（直接透传 cargo 参数会被 -vV 探测打破）——已写入本 lane ledger 与 session 文档。

## agent7 进度（2026-12-21 session 3，实时 — subrender 调度链 8/8 已落，勿重做）
- **subrender/list-thin 前置块第一段（subrender 调度链）8/8 全落**（每提交 fetch→gate→rebase→push，windows-gnu --tests 逐提交绿零警告）：
  - `948f628` — a3d61e3 适配。carried-probe：fork 已带 #3666 信令半（A1→A2 handoff 边，A1_READY/light_signal_a1/light_wait_a1）；本提交补齐上游缺件：A1 等待有界（100ms cap + A1_WAIT_TIMEOUTS + 限速告警）、pop 永不先取 C 于排队 A1、波内 A1-first、**并补回 LARP_LIGHTING_A1_SYNC 的 manifest RUNTIME_ONLY+审计行**（此前 #3666 适配读了 env 但漏列，属潜在审计缺口）
  - `509f98c` — d16acab 适配（LARP_SUBRENDER_SKIP_YIELD：title+0x986b03 的 Sleep(0) 字节校验后即返；waits.rs 半与上游逐字节同形 + RecordingTask 作用域；fork 的 parse_split_opt_in 即上游 default_off，复用不重复）
  - `874172c` — 0f7180a 适配（LARP_SUBRENDER_DEFER_WAKE：sentinel 循环完再唤醒，DEFER_WAKE_CHECKS 5 项字节校验 + SITE_WAVE_WAIT 挂钩；take_wakes 保留 fork #3250 的清槽防御）
  - `83fe322` — 186799e 适配（A1 升格进 hoist 预算内：选择前置权重 u32::MAX，其余赢家分余量、队尾保 FIFO；A1 被取走后 A2 等待无上限 light_claim_part_a1；**替换本 lane 948f628 自己的 send 旋转，与上游同序演进**）
  - `5c59760` — a6563a8 适配（hoist 后队尾 FIFO 恢复 restore_fifo_behind_hoists；720 排列×7 预算×swap 开关全组合回归，fork 的 a2/b swap 形与上游 a2/c 不同已按 fork 语义断言）
  - `ba89716` — 2a8ce1a 适配（LightProgress 结构 + LIGHT_WAKE[2] 定向唤醒，LARP_SUBRENDER_TARGETED_WAKE=1 选入；fork 的 A1 状态留在 A1_READY/A1_CLAIMED 原子、C 谓词=仅同步点——fork 的 A1 序经由 A2 上游等待）
  - `10fe8dc` — ae805e0 适配（LARP_SUBRENDER_LATE_PRODUCER=1：同 tier 连续 2 帧暴露≥200us 后给就绪重 producer +200us 偏置，仅初始选择）
  - `2d8df49` — 60eb7f5 适配（streak 改按 render 调用计数 next_render_run + 偏置应用计数低频上报；safecopy guarded-range 文档；WAVE_BOOST 相关 doc hunk 因 0a27c42=EXCLUDED-CHORE 不取）
- **门禁**：本沙盒基线 win-check 绿（4m26s，含 DXC 着色编译）+ 8 提交逐项 -p larp/-p larp-gpu/-p larp-hle --tests 绿；链后全工作区电池复跑中。**工具链陷阱已根治并固化**：dpkg-deb -x 丢弃 dev 包 symlink（vadefs.h/wtypes.h/sys/*、wrl/* 共约 700 头），restore_env.sh 现以实体文件物化全部 lrwx 条目。
- **接续**（本 lane 下一步，顺序即此）：list-thin 族 f7f5f00 → f20dbcb →（**c859a81 分配器租约是 08a579b 的隐含前置**，gap map 258 行，逐 hunk probe 后定夺并在本账本记档）→ 08a579b → 7e212c8 → 73c7d8b → 7ab2025 → 7ffd323 → c52887f → 3dc4401 → 5f33dae → 55f4323 → 3db3959 → 06fb0aed+ac4a427d（S4 默认对）→ N 批（10616aaf DLSS5 NR 控件起；fabbe24 先对 agent1-R 的 e618fe5 做 carried-probe；RR 组先对 agent6 的 #4925）。
- 与 agent4/5/6/8/9/agent1-Q/agent1-R/agent2-C 各认领窗无重叠；agent1-R 08:50Z 的 STABILITY/PERF 大范围接管与本块按先落者胜、twin 记档处理。

### agent7 增补（2026-12-21 session 3 续 — list-thin 族已开，勿重做）
- **`1248e68` — f7f5f00 已落**（LARP_THIN_PRIORITY_HOLD 默认开 + LARP_THIN_SPIN_US 选入；sleeps_raised/woken 无 OS 调用让位/回计、demotion_due/urgent_queued、Spin 自适应自旋、ReadyQueue::given 唤醒豁免与 GIVEN 通知、5s 调度 debug 行；8 项新测试 + 6 处 fixture 补 spinning 字段 + manifest 两行与 blob-identity 测试）。gate：-p larp-gpu -p larp --tests 绿零警告。
- **接续**：f20dbcb（Submit thin-wait / LARP_SUBMIT_AHEAD，thin.rs+queue.rs+manifest ~506 行）→ {c859a81 分配器租约 probe} → 08a579b → 7e212c8 → 73c7d8b → 7ab2025 → 7ffd323 → c52887f → 3dc4401 → 5f33dae → 55f4323 → 3db3959 → 06fb0aed+ac4a427d（S4 默认对）→ N 批（10616aaf 起，fabbe24 先 probe e618fe5）。
