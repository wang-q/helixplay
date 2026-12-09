# necom 与教学候选

> **状态：2026-12-04 修订。`necom 0.5.0` 已发布到 crates.io。** 原先那份“把 `src/libs`
> 切成共享 crate”的计划不需要了：发布版本身就是一个 stable 的纯算法库。本文现在回答三件事：
> 发布版长什么形状、要不要依赖它、那边还有哪些算法值得做成教学场景。最终取用与出处仍写进
> `REFERENCE.md`；本文不替代它。

## 0. 结论先行

- **发布事实（2026-12-04 10:52 UTC）**：crates.io `necom 0.5.0`，MIT，edition 2021，
  `rust-version = 1.89`，纯 lib（`bin_names` 为空，CLI 不过河），docs.rs 有全量文档，
  主页 `wang-q.github.io/necom`。九个模块：`clust` / `cut` / `error` / `eval` / `feature` /
  `linalg` / `pairmat` / `phylo` / `scan`。
- **“不能直接依赖”已经不成立**。0.5.0 不带 `portable_simd`，`linalg` 走 `wide`（stable 上的
  SIMD）；正常依赖只有 `fixedbitset` / `indexmap` / `log` / `nom` / `petgraph` / `rand` /
  `regex` / `wide`，没有 `clap` / `rayon` / `cmd_lib`。
- **剩下的问题只是“该不该依赖”**，而三条理由都不在 necom 一侧：① 本仓库 `helixplay-core`
  现在零依赖（`[dependencies]` 是空的），加它会带进八个传递依赖，与 `AGENTS.md`
  「不引入新依赖」冲突；② **回放契约**——`linkage` 给 `Vec<Step>`，但 `nj` / `upgma` 仍只返回
  `Tree`，`cut` 只返回 `Partition`，要上屏还得自己编中间状态；③ 教学数据是手写的，要的是
  “给定数据 → 逐拍状态”，不是“读文件 → 终态”。
- 所以当前的独立是**刻意的**：六个树/聚类屏（`tree` / `nj` / `fitch` / `likelihood` /
  `cluster` / `taxonomy`）的算法都在 `helixplay-core` 里重写过，`necom` 在本仓库只出现在本文。
  `sketch` 不算这一类——它讲的是距离估计，不建树、不聚簇。
- 教学候选按“新概念 + 能逐拍回放”排序，最值得做的是：层次聚类、树切割、聚类评估、
  树的比较（RF）、MCL（或 DBSCAN / k-medoids 三选一）。

## 1. 文件需求（2026-12-02 清点，路径按仓库）

这一节保留当初的清点，用途变成“核对 crate 覆盖了哪些能力、哪些留在 CLI 侧”。若真走依赖，
路径改叫 `necom::xxx`，不必再搬文件；`src/cmd_necom/**` 一律留在 necom 侧。
路径都相对 `necom/src/`。

### 1.1 Newick 与树模型（当初最急的一批）

`helixlang` 最终自己写了一份 `src/newick.rs`（只解析、不写回，只认布局要用的子集），没有取这批
代码；下面是它们各自管的事，留着是为了将来核对边界时知道该看哪个文件。

| 文件 | 用途 | 备注 |
| --- | --- | --- |
| `libs/phylo/node.rs` | 节点与枝长归一 | `finite_length()` 把 `None`/负数/`NaN` 读成 `0.0`；`add_property` 会拒绝含保留字符的键 |
| `libs/phylo/error.rs` | `TreeError` | 自带行/列/片段，不要换成 `anyhow` |
| `libs/phylo/parser.rs` | Newick 解析 | 单/双引号、注释在长度前后、NHX、多树、科学计数法枝长 |
| `libs/phylo/tree/mod.rs` | arena + `Tree` | `get_height(weighted)` 是 phylogram 的缩放基准 |
| `libs/phylo/tree/traversal.rs` | 前/后/层序 | 布局与统计都靠它 |
| `libs/phylo/tree/query.rs` | LCA、路径、高度 | 只要 `get_height` 也够，但拆不开 |
| `libs/phylo/tree/stat.rs` | `has_branch_lengths`、`compute_node_heights`、`tree_summary` | `has_branch_lengths` 决定 phylogram / cladogram |
| `libs/phylo/tree/io/mod.rs` | 入口重导出 | |
| `libs/phylo/tree/io/newick.rs` | 写回 Newick、NHX 转义 | 引号与转义规则要和解析器成对 |
| `libs/phylo/tree/io/util.rs` | 深度、子树高度、比例尺取档 | `compute_scale_bar` 是 1/2/5 取档的唯一实现 |

### 1.2 后续主题（聚类、矩阵、切割、评估）

| 文件 | 主题 | 依赖 | 教学用途 |
| --- | --- | --- | --- |
| `libs/pairmat/{mod,named,condensed,scoring,transform,output}.rs` | 距离矩阵与评分矩阵 | `anyhow` | 层次聚类的输入；矩阵变换与两矩阵比较 |
| `libs/clust/hier.rs` | 七种链接法 + `Step` 合并表 | `pairmat` | 层次聚类与树状图（**首选**） |
| `libs/clust/upgma.rs` | UPGMA | `pairmat`、`phylo` | **已被 `tree` 屏覆盖**，核实后不必重做 |
| `libs/clust/nj.rs` | Neighbor-Joining | 同上 | 已有 `nj` 屏，算法重复 |
| `libs/clust/dbscan.rs` | 密度聚类 | 无（读矩阵） | 噪声与任意形状，需要二维坐标才好画 |
| `libs/clust/k_medoids.rs` | k-medoids | 无（读矩阵） | 与 `cluster`（k 均值）对照：中心是真实点 |
| `libs/clust/mcl.rs` | 马尔可夫聚类 | 无（读矩阵） | 扩张/膨胀，矩阵热力图逐轮可回放 |
| `libs/clust/format.rs` | 扁平簇输出 | `pairmat` | 格式化，不是算法 |
| `libs/cut/{method,dynamic,hybrid,simple,clade,link,inconsistent,scan}.rs` | 12 种静态切割 + Dynamic Tree Cut + Hybrid | `phylo`、`pairmat` | 树状图切割（**首选**） |
| `libs/eval/{coordinates,distance,pairwise,partition,format}.rs` | 12 外部 + 6 距离 + 6 坐标指标 | `anyhow` | 聚类评估（**首选**） |
| `libs/phylo/cmp.rs` | splits、RF、加权 RF、KF | `fixedbitset`、`anyhow` | 两棵树的差异（**首选**） |
| `libs/phylo/tree/balance.rs` | cherries、Sackin、Colless | 无 | 树形平衡，可作 RF 那一屏的右栏 |
| `libs/phylo/tree/algo.rs` | ladderize、按名排序、OLO | `pairmat` | 同一棵树的叶序调整，视觉变化偏弱 |

> 表里“依赖”一列是 2026-12-02 仓库内的形态；0.5.0 的 crate 级依赖见 §0 —— `anyhow` 已经
> 不在依赖表里，crate 统一成自己的 `Error`。

### 1.3 明确不要

- `linalg`：0.5.0 **已经随 crate 发布**（走 `wide`，stable 能编）。不用的理由不是编不过，
  而是讲法不同：`sketch` 讲“怎么估”，`linalg` 给“怎么算”。SIMD 路线（`wide` 还是别的）
  由 necom 侧决定，不在本项目改动范围。
- `libs/par.rs`、`libs/pl/`、`libs/io.rs`：并行、流水线、文件读写，属于应用层，没进 lib。
- `feature`：`FeatureVector` **已随 0.5.0 发布**；我们用不到——`cluster` 屏的点是二维手写
  样例，不需要命名特征向量。
- `src/cmd_necom/**`、`src/necom.rs`：clap 样板。
- `libs/phylo/tree/io/{forest,svg,dot}.rs`：输出端。我们的画法在 `helixlang`，不搬 Forest 代码。
- `libs/phylo/taxonomy.rs`：`taxonomy` 屏已经用了 nwr 的那一套，重复。

### 1.4 发布版对这些要求的核对（2026-12-04）

下面六条是 2026-12-02 按“切共享 crate”写下的要求；0.5.0 发布后逐条对照：

| 要求 | 0.5.0 的实际 |
| --- | --- |
| stable 可编 | **满足**：`rust-version = 1.89`，无 `#![feature]` |
| 依赖分层（核心只留 `nom`） | **没做到**：`linalg` 的 `wide`、`petgraph`、`regex`、`indexmap`、`rand`、`log`、`fixedbitset` 都是正常依赖 |
| 纯函数、不碰路径 | **部分**：`Tree::from_newick` 在，`Tree::from_file` 也还在公开 API 里 |
| 自己的错误类型 | **满足**：`Error` + `phylo::TreeError`，`anyhow` 不在依赖表 |
| 可回放（返回中间状态） | **部分**：`linkage` 给 `Vec<Step>`；`nj` / `upgma` 返回 `Tree`；`cut` 返回 `Partition` |
| 每个 `pub` 一行英文 doc | **满足**：docs.rs 全量可查 |

### 1.5 数据与测试文件

`tests/newick/` 里值得共享的样例（每份配一句“期望的规范化结果”：叶顺序、名字、枝长、是否 phylogram）：

- `abc.nwk`、`abcde.nwk`：基本拓扑与多分叉。
- `abc.comment.nwk`、`catarrhini.comment.nwk`：NHX 与普通注释。
- `catarrhini.nwk`、`tetrapoda.nwk`：带内部标签与枝长的真实树。
- `bs.nwk`：bootstrap 支持值。
- `edge_root.nwk`、`root.nwk`：根边与单孩子根。
- `top_heavy_ladder.nwk`：偏斜树，能看出 cladogram 的 tip 是否对齐。
- `slash_and_space.nwk`、`plusminus.nwk`：标签里的特殊字符。
- `dist.nwk`：距离矩阵输入。

许可与出处：necom 是 MIT（crates.io 上同）。真取用时把版本与出处写进 `REFERENCE.md`；
只有把文件抄进 `ref/` 才动 `ref/README.md`。

### 1.6 引用方式（2026-12-04）

发布之后“三选一”不用选了，crates.io 是现成的：版本可钉、docs.rs 可查、离线构建靠本地缓存。
剩下的不是“怎么共享”，而是“要不要”：

| 做法 | 代价 | 适用 |
| --- | --- | --- |
| 加进 `helixplay-core` 的 `[dependencies]` | 带进八个传递依赖，破坏 core 的零依赖约定；而且只拿得到终态 | 不推荐 |
| 只做 `dev-dependencies` 的对照实现 | 测试里多一个依赖，正式产物不受影响 | 用来校 `tree` / `nj` 的终态 |
| 完全不依赖（现状） | 算法各自维护，正确性靠 `trace` 与手算样例 | 当前选择 |

若走第二条，先认下一件事：`linkage` 的 `Algorithm::Auto` 在“并列最近”时**不保证合并顺序**
（文档明说 NN-chain 与朴素法可能配出不同的对），所以对照只能比“树形与合并高度”，不能比
“第几拍合并了谁”。

## 2. 可教学算法清单

“重叠”指与现有屏的关系；“回放”指能否拆成逐拍状态。

### 2.1 聚类

| 算法 | 入口 | 教学点 | 回放 | 与现有屏重叠 |
| --- | --- | --- | --- | --- |
| 层次聚类（single / complete / average / weighted / centroid / median / ward） | `clust` → `linkage` / `linkage_with_algo` / `linkage_inplace` | 一次合并两簇；链接法只改“两簇距离怎么定义”；O(N³) 朴素 vs O(N²) 最近邻链 | `linkage` 返回 `Vec<Step>`，天然逐拍 | 与 `tree` 重叠：`avg / min / max` 已是那屏的旋钮；与 `cluster` 不重叠（那是划分式） |
| UPGMA | `clust/upgma.rs` | 等速率假设；树高即时间 | 0.5.0 仍只返回 `Tree` | **已被 `tree` 屏覆盖**，不必重做 |
| NJ | `clust/nj.rs` | 不等速率；Q 矩阵校正 | 0.5.0 仍只返回 `Tree`（根取末边中点） | `nj` 屏已有，算法重复 |
| DBSCAN | `clust/dbscan.rs` | 密度、核心点、噪声；无需 k | 需补扩展顺序 | 无；但需要二维坐标与半径圈 |
| k-medoids | `clust/k_medoids.rs` | 中心必须是真实样本；对离群点稳健 | 需补迭代步骤 | `cluster`（k 均值）的近亲，对照价值高 |
| MCL | `clust/mcl.rs` | 图上的随机流：扩张（矩阵平方）+ 膨胀（取幂）；不需要 k | 算法按轮次；0.5.0 只给 `MclOutcome`，逐轮状态要自己记 | 无；矩阵热力图是新的视觉 |
| 连通分量 | `clust/connected_components` | 图的连通性 | 一次算完 | `sbh` 有图，但讲的是欧拉路径 |

### 2.2 树切割

`cut/method.rs` 的静态方法共 12 个：`k`、`height`、`root_dist`、`max_clade`、`avg_clade`、
`med_clade`、`sum_branch`、`leaf_dist_max`、`leaf_dist_min`、`leaf_dist_avg`、`max_edge`、
`inconsistent`；另有 `dynamic`（Dynamic Tree Cut）与 `hybrid`。

- 教学点：**同一棵树，切法不同，簇就不同**；“高度”切在等速树上才有意义；动态切割先按高度
  切小簇、再把小簇并回去，解决“切得太碎”。
- 0.5.0 的公开入口是 `cut_*` 一族（`cut_k` / `cut_height` / `cut_root_dist` / `cut_max_clade`
  等）加一个 `dispatch_cut`，`cut::scan` 单独一组。返回值都是 `Partition`，带 `NodeId` 归属。
- 回放：仍只有终态 `Partition`；要讲清楚必须自己补步骤（每次并入/切开的节点与高度）。
- 重叠：无。它与 `hier` 共用一棵树状图，两屏可以咬合。

### 2.3 聚类评估

| 类别 | 指标 |
| --- | --- |
| 外部（有真值） | `ari`、`ami`、`homogeneity`、`completeness`、`v_measure`、`fmi`、`nmi`、`mi`、`ri`、`jaccard`、`precision`、`recall` |
| 距离矩阵内部 | `silhouette`、`dunn`、`c_index`、`gamma`、`tau`、`davies_bouldin` |
| 坐标内部 | `davies_bouldin`、`calinski_harabasz`、`pbm`、`ball_hall`、`xie_beni`、`wemmert_gancarski` |

- 教学点：内部指标不需要真值、外部指标需要真值；`silhouette` 可以逐点算，正负一眼看出；
  `ARI` 可以用列联表讲“为什么不能只数对角线”。
- 回放：`silhouette` 逐点一拍；`ARI` 可以先摆列联表再算三个和。
- 重叠：无（`fdr` 讲的是多重检验，不是聚类好坏）。

### 2.4 树的比较与形状

| 算法 | 入口 | 教学点 | 重叠 |
| --- | --- | --- | --- |
| 无根 RF | `phylo/cmp.rs` → `robinson_foulds` | 只比较非平凡 split；“只在一边出现的 split”就是差异 | 无 |
| 加权 RF / KF | `weighted_robinson_foulds`、`kuhner_felsenstein` | 拓扑相同、枝长不同时，RF 为 0 而 KF 不为 0 | 无 |
| 平衡指标 | `phylo/tree/balance.rs` → `cherries` / `sackin` / `colless` | 树的形状是否偏斜 | 无 |
| 叶序调整 | `phylo/tree/algo.rs` → `ladderize` / `optimal_leaf_order` | 同一棵树的两种画法；OLO 靠距离矩阵减少交叉 | 无；视觉变化偏弱 |

### 2.5 矩阵工具

| 能力 | 入口 | 教学点 | 重叠 |
| --- | --- | --- | --- |
| 矩阵变换 | 仍只在 CLI（`mat transform`）；0.5.0 的 `pairmat` 只导出 `CondensedMatrix` / `NamedMatrix` / `MatrixView` | `log` / `exp` / `square` / `sqrt` 改变距离的读法 | 无。`sketch` 讲的是估计，不是变换 |
| 两矩阵比较 | `linalg`（距离、相似度、相关的原语） | 两个距离矩阵是否一致 | 无 |
| 向量距离 | `linalg` | 距离的定义 | 无。`sketch` 讲的是估计，不算覆盖 |

## 3. 最值得做的五个场景（排序）

1. **层次聚类（`hier`）**：输入一个 10 个物种的距离矩阵；每拍合并两簇，右侧树状图长一枝，
   下方矩阵把两行两列合并。链接法做成旋钮。与 `cluster`（k 均值）构成“划分式 vs 层次式”的对照。
   但**先减重叠**，见本节末段。
2. **树切割（`cut`）**：复用同一棵树的终态；每拍在树状图上画一条切割线（或逐个并入小簇），
   颜色带随切割变化。静态方法选 `height` / `k` / `max_clade` 三档就够，动态切割作为第二样例。
3. **聚类评估（`eval`）**：同一批点给出两种分法；逐点算 `silhouette`（正负两色），
   再换到 `ARI` 的列联表。讲“没有真值时看什么、有真值时看什么”。
4. **树的比较（`cmp`）**：两棵树并排，split 用同一种颜色；差异的 split 高亮，右上角报 RF。
   同一拓扑、不同枝长时 RF = 0 而 KF ≠ 0，可以作为第二幕。
5. **MCL 或 DBSCAN 或 k-medoids（三选一）**：MCL 的矩阵热力图逐轮扩张/膨胀最有视觉新意；
   DBSCAN 需要二维坐标与半径圈；k-medoids 与 k 均值对照最直接，但新意最少。

前四个都能从 `hier` 的那份距离矩阵一路串起来：**建树 → 切树 → 评簇 → 比树**，是一条完整的教学线。

**第一条必须先减重叠。** `tree` 屏已经是“序列 → p/JC 距离 → 合并 → 树状图”，旋钮里就有
`avg / min / max` 三种链接法；`nj` 屏是同一套数据的邻接法版本。新屏若还讲“最近的一对先合并”，
只是把 `tree` 重拍一遍。要立得住，得把镜头对准 `tree` 没有的两件事：**同一份矩阵、七种链接法
长出七棵树**（分歧本身就是教学内容），或**质心 / 中位数法为什么会倒挂**（合并高度非单调，
树状图不再是“时间”）。

## 4. 依赖它要付的代价

- ~~工具链~~：**已消除**。0.5.0 是 stable 1.89，`linalg` 走 `wide` 而不是 `portable_simd`。
- **依赖面**：core 现在零依赖；加 `necom` 会带进 `fixedbitset` / `indexmap` / `log` / `nom` /
  `petgraph` / `rand` / `regex` / `wide`。这是现在唯一的硬障碍，而且属于仓库规矩，不是技术问题。
- **IO 耦合**：`Tree::from_file` 仍在公开 API 里；纯文本入口 `from_newick` 也在，够用，
  但“传路径”的形态没有清掉。
- **只给最终结果**：`nj` / `upgma` 返回 `Tree`，`cut` 返回 `Partition`；只有 `linkage` 给
  `Vec<Step>`。这条决定了它省得掉实现、省不掉回放。
- **合并顺序不唯一**：`linkage` 的 `Algorithm::Auto` 在并列最近时不保证顺序（文档明说），
  而教学屏要的是**一条确定的、能和手算对上的拍子**。这一条比依赖数量更致命：它让“用它的
  结果直接上屏”不可行，只能用来校验终态。
- ~~错误风格~~：已统一成 `Error` + `phylo::TreeError`，不再是障碍。
- ~~文件体量~~：crates.io 分发，不再是障碍。

## 5. 下一步

1. 先定“要不要”：依赖 / 只当对照 / 保持独立（§1.6 的表）。本文不替你决定。
2. 若做 `hier` 屏，先解决与 `tree` 的重叠：讲七种链接法的分歧，或讲非单调高度，
   不要再讲一遍“最近的一对先合并”（§3 末段）。
3. 若做 `cut` / `eval` / `cmp`，中间状态仍要自己算（0.5.0 不给步骤），可以拿 necom 的输出
   做终态校验。
4. 取用落地时把版本与出处写进 `REFERENCE.md`；只有 vendored 副本才动 `ref/README.md`。
