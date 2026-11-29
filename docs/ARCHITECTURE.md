# 架构：可回放的算法演示

一句话：**core 产出轨迹，app 只做"按 tick 回放"。**

## 1. 为什么是轨迹，不是状态机

教学演示要能暂停、单步、后退、跳转、在任意一帧截图。增量状态机做不到后退；
每帧重算又会让"暂停在中途"变得昂贵且不可重复。

所以每个算法跑一次就产出完整轨迹：有序的分步数据 + 少量终态快照。数据规模小
（最长的内置样例是 21×20 的表格，六物种的树），内存可以忽略；换来的是：

- **视图零算法知识**：`app` 不知道 DP 递推式，只知道"第 k 步长什么样"。
- **可离线验证**：`helixplay-core` 的 `examples/trace.rs` 能把同一条轨迹打成文本，和画面逐格对得上。
- **可测试**：不依赖窗口和 GPU，CI 上就能跑完整逻辑。

代价是轨迹必须**语义完整**——如果某一格的状态需要视图自己推算，那就是 core 漏了东西。
补一个纯函数，不要补一段渲染逻辑。

## 2. crate 边界

| crate | 依赖 | 职责 | 进发布包 |
| --- | --- | --- | --- |
| `helixplay-core` | 无 | 序列、打分、比对、距离、聚类、内置样例 | 是（编译进去） |
| `helixplay-app` | `bevy`、`clap`、core | 2D 视图、HUD、输入、回放时钟、截图 | 是 |

`core` 不依赖 Bevy 是硬约束：物理/算法的正确性不能靠"跑起来看看"。

只有两个 crate。离线工具（`core/examples/trace.rs`）不再单独成包：它要的只是 core 加上
一个参数解析器，而同一个包里的 example 只链接该包的依赖，所以"不碰 Bevy"照样成立，
`clap` 走 `[dev-dependencies]`，`core` 的 `[dependencies]` 仍是空的。反过来，把工具塞进
`app` 当第二个 bin 会让它连 Bevy 一起编，这正是当初分家想避免的。

## 3. 数据模型

### 3.1 比对：`AlignTrace`

| 字段 | 含义 |
| --- | --- |
| `a` / `b` | 两条序列（行 / 列） |
| `rows` / `cols` | 表尺寸，`a.len()+1` / `b.len()+1` |
| `steps` | 按填充顺序排列的每一格：坐标、得分、来源；线性模型带三个候选值（`candidates`），仿射模型带 M / X / Y 与"是否开新段"（`affine`） |
| `table` / `order` | 终态得分矩阵；每格的填充序号（渲染时判"是否已填"） |
| `best_cell` / `best_score` | 回溯起点；全局比对固定在右下角，前缀与局部比对取全表最大格 |
| `path` | 回溯链，从比对起点到 `best_cell` |
| `columns` | 比对结果的列（`Option<u8>` 表示空位） |
| `stats` | 匹配 / 错配 / 空位 / 空位段数 / 列数，以及一致度 |
| `gaps` | 空位计费方式：`Linear` 或 `Affine { open, extend }` |

`StepFrom` 决定这一格从哪来：`Diag`（残基对残基）、`Up`（第二条序列空位）、
`Left`（第一条序列空位）、`Zero`（局部比对归零）、`Border`（首行首列，累积空位罚分）。

仿射模型下 `from` 仍然只说方向（`M` → `Diag`、`X` → `Up`、`Y` → `Left`），所以回溯、
列、时间轴三样一个字都不用改；但 `candidates` 是 `None`——可见表的上、左两格并不是这个格
的候选（`X` 的候选是上一格的 `M` 和 `X`），拿它们画箭头会把递推讲错。三张表的数在
`step.affine` 里，旁白照它念。

**列是从每一格自己的 `from` 推出来的**，不是从相邻格坐标差推的。后者在局部比对上
会漏掉第一对残基（因为回溯链停在零值格，而第一对残基就在零值格之后那一格）。

### 3.2 单位代价：编辑距离复用比对轨迹

编辑距离不需要第二套算法：`Scoring::edit()` 给出 `匹配 0 / 错配 -1 / 空位 -1`，
表里存的是**代价的相反数**，取最大就等于取代价的最小（`AlignTrace::cost` 取反显示）。
好处是回溯、时间轴、渲染全复用；代价是"编辑距离"和"打分比对"只差一个 `Scoring`，
这一点在 `docs/BASICS.md` §5 里讲透。`AlignTrace::is_edit()` 标记这份轨迹该按代价显示。

### 3.3 聚类：`TreeTrace`

节点放在一个 arena 里，叶子在前、合并节点按出生顺序追加：

| 字段 | 含义 |
| --- | --- |
| `nodes` | `left` / `right` / `leaf` / `height` / `size` / `born`（第几步产生） |
| `steps` | 每次合并：合并的两个节点、距离、高度，以及**合并前的整张距离矩阵快照** |
| `initial` | 初始 p 距离矩阵，用于热力图归一化 |

快照让"上一步的矩阵"不需要重算，也让视图能直接画出"矩阵在缩小"。`n ≤ 6` 时这点
内存根本不是问题；真要支持上百个物种，再改成按需重算。

合并规则是 `Linkage` 的一个枚举：平均（`size` 加权）、单链（两行取 `min`）、全链（两行取
`max`）。三种只差一行，所以 `cluster()` 里那一个 `match` 就是全部差异——不要再复制一份递推。

### 3.4 邻接法：`NjTrace`

同一张距离矩阵，换判据：`Q(i,j) = (n−2)·d(i,j) − r_i − r_j`，挑最小的那一对，两根枝各算
各的（`l_i = d/2 + (r_i − r_j)/(2(n−2))`，`l_j = d − l_i`）。轨迹比 `TreeTrace` 多存两样：

| 字段 | 含义 |
| --- | --- |
| `steps[].q` / `q_matrix` | 选中的 Q 与整张 Q 表（画面上要指出"为什么是这一对"） |
| `steps[].left_limb` / `right_limb` | 两根枝各自的长度；相加等于被替换掉的那个距离 |
| `nodes[].limb` / `depth` | 从父节点进来的枝长、到根的累加距离（phylogram 的横坐标） |

`depth` 用一次反向遍历算：arena 里父节点总在子节点之后，所以从尾往头走一遍就够。
**负枝长一律夹到 0**——数据不可加时算法会算出负数，画出来是倒退的尖角；夹零之后
"子节点深度 ≥ 父节点深度"成为可测的不变量（`depth_never_shrinks_away_from_the_root`）。

三个簇时 Q 恒等（`Q(ij) = −(d_ij + d_ik + d_jk)`），判据退化。实现里"Q 相同就取距离更近
的一对、再相同取索引靠前"是**规则的一部分**，不是实现细节：去掉它，最后一步会随矩阵的
行顺序变，同一份输入能画出两棵树。

### 3.5 多序列比对与种子：`MsaTrace`、`KmerTrace`

渐进式比对与 k-mer 索引都比分对表小，共同点是"每一步都能在画面上指出一处变化"：

| 轨迹 | 字段 | 说明 |
| --- | --- | --- |
| `MsaTrace` | `names` / `initial` | 行名；任何合并之前的原始序列 |
| | `steps` | 每次合并：左右两块各是哪些序列、并后的 SP 得分、合并后的**全部行** |
| | `rows` / `columns` / `covered` / `conserved` | 终态块、列数、扫描到第几列、保守列掩码 |
| `KmerTrace` | `index` / `counts` | 去重后的 k-mer（按**首次出现顺序**）与各自出现次数 |
| | `probes` | 每个查询窗口：起点、它自己的 k-mer、逐字命中的位置、差一位命中的位置 |
| | `mismatches` | 容错几位（0 或 1）；`lookups_per_window()` 由它算出每窗查表次数 |
| | `lookups_until()` / `cells()` | 到 `tick` 为止花掉的查表次数，与逐格比对要填的格子数 |

引导树不进轨迹：`align_many` 每轮挑"成员平均相似度最高的两块"（UPGMA 的规则，量的却是
得分），合并顺序由 `steps[].left` / `right` 表达，视图照着念即可。两块对齐时一列就是**整列**
——这一列的残基对另一块每一行逐一计分再相加，空位按那一块的行数计价，所以已经并好的块是
整体移动的，不会被拆开。

`steps` 存的是**整块快照**而不是增量：每次合并都会撑开块内所有行，存增量得让视图自己重放
撑开逻辑，那正是"视图不许反推算法"要避免的。行数只有几条、列数几十，快照便宜得很。

索引是"键 → 出现位置"的哈希表，建一次、查多次：`trace_with` 每探一个窗口只做一次查表，
位置直接取出来。容错不是"再扫一遍目标"，那等于放弃索引：它把窗口的每个单碱基变体
（`k=4` 时 12 个）各查一次，命中记进 `Probe::near`。于是"每窗查表 13 次"（`1 + 3k`）
是运行里真花掉的次数，`lookups_until()` 与 `cells()` 把它和 21 × 10 = 210 个格子并排报在
统计面板上——这一行只有在查表真是哈希查找时才成立，所以索引**必须**被查，不能只用来上屏。
`Probe::is_seed()` 把两类合并，`exact_seeds()` 与 `near_seeds()` 给视图分开上色。

`k` 与容错是这屏的**两个旋钮**，`Params` 把它们绑在一起：控制条上的按钮沿 `Params::ALL` 那张四档表
往前走（k=4 严格 / k=4 容错 / k=5 / k=3），一次只动一个；`E` 换样例时把旋钮拨回该样例自己
的定义（`kmer-sloppy` 是容错，`kmer-short` 是 `k=3`），否则样例名会撒谎。`--k` 是启动时的
临时覆盖，点过按钮就交还给按钮——`Params::next()` 对"表外组合"返回第一档，而不是猜相邻档。

### 3.6 换零钱与游客：`CoinTrace`、`TourTrace`

两节课件里的一维版与网格版，形状都比分对表小，但同样"一条轨迹看完所有状态"：

| 轨迹 | 字段 | 说明 |
| --- | --- | --- |
| `CoinTrace` | `best` / `choice` | 每个金额的最少枚数、这一步用的硬币（`u32::MAX` / `0` 表示凑不出） |
| | `steps` | 每个金额的候选硬币与对应枚数，填表顺序 |
| | `path` | 回溯得到的硬币序列（`10 → [5, 5]`） |
| | `greedy` | 最大面值优先的贪心答案，只为了对照 |
| `TourTrace` | `east` / `south` | 两组街道权重，行优先 |
| | `table` / `froms` | 终态分数与每个路口的来源（`Start` / `Up` / `Left`）；私有，经 `value()` / `from_of()` 读 |
| | `steps` | 按填充顺序排列的路口，含"上""左"两个候选值 |
| | `path` / `greedy` | 最优路线（**汇点回源点**，与回溯顺序一致）与贪心路线（源点起）；`route()` 给出源点在前的正序 |

两者的 `revealed_*` 语义与 `AlignTrace` 对齐：填表阶段一个 tick 一个格子，回溯阶段一个
tick 一步。区别只在名字：`CoinTrace` 的 `revealed_count(tick)` 返回**枚数**（不是切片），
因为硬币序列是 `Vec<u32>` 而不是坐标对。

**贪心答案存在 core 里**，不在视图里现算：`greedy_count()` / `greedy_score` 是 HUD 与
旁白唯一的数据来源，否则"贪心输了多少"就会有两个版本。

### 3.7 时间轴（最容易出错的地方）

`tick` 是**状态的编号**，从 0 开始。比对场景：

```
tick:   0 ........... fill-1 | fill .......... fill+path_len-1
相位:        填表（逐格）      |      回溯（逐格揭示）
最后一格: 表格填满，尚无回溯      |  回溯链全部揭示，结果行完整
```

因此：

- `timeline_len() = fill_steps + path.len()`
- `revealed_path(tick) = clamp(tick + 1 - fill_steps, 0, path.len())`
  —— 填表最后一步（`fill_steps-1`）必须看到 0 个回溯格，否则它会和回溯第一格
  共用同一个 tick，末态永远差一格。
- `revealed_columns(tick)` 由 `marks` 给出：全局与前缀比对退回首行或首列（`Border`）
  时那一格不产生列，所以列数可能比揭示的格数少 1；局部比对从被填过的格起步，不少。

`change` 与 `tour` 用的是同一条规则：`timeline_len = fill_steps + path.len()`，
`fill_steps` 分别是 `target + 1`（金额个数）与 `rows * cols`（路口个数）。所以
"最后一个金额/路口填完"与"回溯第一步"仍然分居两个 tick——`revealed_count(填充末拍) = 0`。

树场景简单些：`tick = 已完成合并数`，取值 `0..=merge_count`。`tick` 时的画面是
"第 `tick` 次合并之前"的矩阵，加 `tick` 条已有枝条。

邻接法同为"每次合并一 tick"，但矩阵在最后一步退场：`timeline_len = merge_count + 2`，
`0` 是设问、`1..=merge_count` 是每一轮（矩阵 + 已长出的枝条）、`merge_count + 1` 是只剩
树的终态。**矩阵退场后树的横坐标换了一套映射**（`alone_x`，铺满整幅），否则终态会剩半个
空屏；两套映射都是 `NjLayout` 的纯函数，各有单测。

点阵与种子延伸走五步，但只有第一步按格数算：`timeline_len = rows + pairs + 3`，其中
`rows = 序列长度 − k + 1`（够一个种子的行数），`pairs` 是过筛后的段数。`0` 是设问，随后
`rows` 拍一行一行撒点，再一拍报过滤结果（54 段只留 3 段），然后每拍延伸一段，末拍是判定。
**换 `k` 时 `rows` 跟着变**（20 → 18 → 18），`pairs` 却不变，所以时间轴会缩短——和
`kmer` 一样，改的是步长不是进度条上的位置。

多序列比对是"先合并、再扫列"：`timeline_len = merge_steps + columns + 1`。前
`merge_steps` 拍每拍接进一行，之后每拍点亮一列，末拍无可再扫。k-mer 只有滑窗：
`timeline_len = windows + 1`，`0` 拍是设问，之后每拍挪一格窗口。窗口数跟着 `k` 走
（同一段读长在四档下是 7 / 7 / 6 / 8），所以换 `k` 时时间轴会缩或伸——改的是步长，
不是进度条上的位置。两者都没有回溯阶段。

密码子场景更简单：`tick` 就是读码的第几步，取值 `0..=3`（`READ_STEPS = 4`）——
点第 1 碱基、第 2 碱基、第 3 碱基、氨基酸。它没有回溯阶段，`timeline_len` 恒为 4，
换密码子只改 `Demo::codon`，不动时间轴。

六种读框是"一拍读一框"：`timeline_len = 框数 + 2`。`tick 0` 是设问（六行字母都在、一框都
还没切），`1..=6` 每拍把一框切成密码子并译出氨基酸，末拍是**答案**（圈出最长开放读框）。
这里也不能把"最后一框"与"答案"并成一个 tick：第六框读出来的时候，"哪一框最长"这个结论还
没落在画面上，和 `motif` 的末拍是同一条硬约束。换样例不改长度——六框恒为 6。

RNA 折叠也是"填表再回溯"，但 `fill_steps` 就是格数本身（没有空出第 0 拍）：`tick 0` 挖的
是第一个格子 `steps[0]`，`revealed_cells(tick) = min(tick + 1, 格数)`。这一条与
`change` / `tour` 的 `fill_steps = 格数 + 1` 不同——那两屏把"金额 0 已知"当成了第 0 拍。
两套都能满足同一条硬约束（填表末拍看到 0 个回溯格），RNA 这边不留空格子是因为它没有
"第 0 个格子已知"这回事；代价是 `timeline_len()` 要给短到没有格子的序列兜底成 1。

**没有表的三种场景**是后面几种形状，它们没有回溯阶段，但也不是"每拍推进一格"：

- `digest`：`timeline_len = 动作数 + 1`，`tick 0` 是"量到整条链、只放了两个端点"。
  之后每拍是一个动作——放置、砍枝、认下一组、撤销——**撤销也是动作**，占一拍。判据与
  填表类相同：末拍必须能看到全部动作的结果，所以 `+1`。
- `reversal`：`timeline_len = 翻转数 + 1`，`tick 0` 是原始基因组，第 `tick` 拍显示的是
  "第 `tick` 次翻转**已经做完**"的排列，翻转括号画在这一拍上（它解释的是眼前这一行是怎么
  来的）。翻到最后一拍时 `sorted_at(tick)` 必须为真，测试直接查这条。

`dotplot` 多一段"先扫后筛"：`timeline_len = 行数 + 段数 + 3`，行数 = 序列长度 − k + 1，
所以换 `k` 时行数会变（20 → 18 → 18），段数不变。前 `行数` 拍一行一行撒点，
接着一拍报过滤结果，之后每段一拍延伸，末拍判定。它的动作粒度不齐（一拍一行、一拍一段），
但硬约束还是同一条：末拍能看到全部延伸结果。

`cluster` 是"一拍一个动作"，但动作成对交替：`tick 0` 摆好 k 个中心、一个点都还没归组，
之后是分配、重算、分配、重算……停在**第一次没人换组**的分配上。所以
`timeline_len = 动作数 + 1`，与 `digest` / `reversal` 同族。最后一拍看到的是"什么都没变"，
这不是空拍，正是这一屏要讲的东西：循环的终止条件是一个空动作。收敛判据取"这次分配改属
0 个点"，而不是比较浮点中心坐标——分组是整数，比较它没有误差。

`magic` 是唯一**没有状态可回放**的一屏：`tick` 只表示"论证讲到第几步"，`timeline_len`
恒为 `STEPS = 7`，前五拍数数（64 个候选、剔掉 4 个、60 个分 20 组、每组留一个、上限 20），
后两拍是实验（poly-U 是苯丙氨酸、真实密码几乎用满 64 格），相位跟着分成 `Count` / `Test`。
它没有轨迹可编，也不该编一条：画面是**同一张表在改变含义**，所以 `fill` / `ink` 都是
`(格子, tick)` 的纯函数，跨拍不存任何状态。密码子轮是同一族的先例（`tick` = 读到第几个
碱基），区别在轮盘的格子含义不变、只是逐个点亮，这里连含义都会换。

`sbh` 也是"一拍一个动作"，动作是**走过一条边**：`timeline_len = 边数 + 1`，`tick 0` 是
图摊开、一条边都还没走（读串都还躺在边上，串是空的），之后每拍走一条边、串尾长一个碱基。
走到第 `tick` 条边时，`string_at(tick)` 的长度正好是"第一条读串的长度 + tick − 1"。走法可以
换（切到另一条欧拉路径），但**每条欧拉路径都用全部边**，所以换走法不改 `timeline_len`；
节点在横线上的顺序取"这条走法第一次遇到它的次序"，因此换走法会重排布局（`revision` 加一）。

`motif` 是"一拍一个组合"：`timeline_len = 组合数 + 2`，`tick 0` 是设问（一张空表、一个窗口都
没取），`1..=组合数` 每拍走一格里程表并重算 profile，末拍停在最优那组、标出三条序列各自的
起点。这里**不能**把"末拍"和"最后一个组合"并成一个 tick：最后一个组合出现的时刻还没有"谁
最优"这个结论，而末拍要显示正是这个结论——和比对屏"填表末格与回溯第一格不能共用 tick"
是同一条硬约束。样例是 `4³ = 64` 个组合，所以 `timeline_len = 66`。

`matrix` 是"按列查表"，形状与 `change` / `tour` 相同：`timeline_len = 列数 + 1`，
`tick 0` 是表铺开、一列还没查；第 `tick` 拍读的是第 `tick` 列（`current(tick)` 取
`lookups[tick - 1]`），累计分等于前 `tick` 列之和。整条比对是 `align` 现成的全局递推
算出来的，这一屏只回放**它的分怎么加出来的**——所以它没有填表、没有回溯，只扫描一遍。

`poa` 是唯一**四段拼起来**的时间轴：

```
timeline_len = 1 + 格数 + 回溯格数 + 写入步数 + 共识步数 + 1
```

`tick 0` 是设问（表只有第 0 行、图只有起点），所以填表段仍是"格数 + 1"这种留空的写法
（与 `matrix`、RNA 同族）；`1..=格数` 逐格填表；接着每拍回走一格；再接着每拍把对齐写进
图（一个碱基一拍：复用节点或新建，再连一条边）；最后每拍在一个节点上取最大权入边，
末拍是答案（共识串 + 权重）。硬约束还是那一条：填表末拍必须看到 0 个回溯格
（`revealed_path(格数) == 0`），回溯的第一格因此落在 `格数 + 1` 上，测试
`fill_and_traceback_never_share_a_tick` 钉住它。

写入段一开始表格退场（`State::wide`），节点铺满窗口——**同一批节点换一套横坐标映射**，
和 `nj` 矩阵退场后的 `alone_x` 是同一个套路，两套映射都是 `PoaLayout` 的纯函数
（`column_x(col, nodes, wide)`），各有单测。写回期间图是逐拍长大的：`graphs[tick - 写入起点]`
是那一拍结束时的图，`topo` 快照与它同长，所以视图永远能拿到"这一拍的拓扑序与这一拍的图"。

## 4. 目录与模块

```text
crates/helixplay-core/src/
  lib.rs        模块入口
  seq.rs        Alphabet / Sequence / FASTA 解析
  score.rs      Scoring（match / mismatch / gap，可挂一张替换表）
  align.rs      AlignTrace、全局 / 前缀 / 局部递推、线性与仿射空位（M/X/Y 三表）、回溯、统计
  amino.rs      氨基酸卡片：分子式、分子量、等电点、极性、体积、组成、
                侧链类别与必需性（`AminoAcid::details`，止密码子为 `None`）
  codon.rs      遗传密码：Base / AminoAcid / Codon、64 格查找表、
                相邻同义密码子的合并段（`spans`，最外带按它画块）
  frames.rs     六种读框：正链三框 + 反链三框、逐框切密码子、
                最长开放读框（ATG → 终止）+ FRAME_EXAMPLES
  magic.rs      密码史：20 组循环移位、4 个自身重复、一组逗号自由码（含逐对校验）、
                Golomb 的上界 `(4³−4)/3`
  tree.rs       Matrix、p 距离与 JC 修正、UPGMA / 单链 / 全链、TreeTrace + TREE_EXAMPLES
  nj.rs         邻接法：Q 判据、两根枝、phylogram 的深度 + NJ_EXAMPLES
  msa.rs        渐进式比对：引导树、profile 两两合并、保守列 + MSA_EXAMPLES
  kmer.rs       k-mer 索引与滑窗命中（种子）、四档 k/容错 + KMER_EXAMPLES
  dotplot.rs    点阵与种子延伸：k 长种子、按对角线读成段、短段过滤、按错配预算延伸 + DOT 样例
  poa.rs        部分序比对：部分序图（节点 = 碱基、边记走过它的序列）、Kahn 拓扑序、
                斜 / 左遍历前驱的图 DP、写回时复用或新建节点、最大权路径当共识 + POA_EXAMPLES
  change.rs     换零钱：一维 DP、每金额的候选硬币、贪心对照 + CHANGE_EXAMPLES
  tour.rs       曼哈顿游客：网格最长路、每路口的两个候选、路线 + TOUR_EXAMPLES
  rna.rs        RNA 折叠：Nussinov 的区间 DP、每格两个分支、最小环、回溯 + RNA_EXAMPLES
  digest.rs     部分酶切图谱：最长片段先出场、逐点试放、砍枝与撤销、全部解 + DIGEST_EXAMPLES
  reversal.rs   排序反转：贪心逐步固定、BFS 求最短、断点计数 + REVERSAL_EXAMPLES
  sbh.rs        测序拼接：读串 → de Bruijn 图（点 = (l−1)-mer、边 = 读串）、
                全部欧拉路径、逐边拼串、重叠对（读串当点时的边）+ SBH_EXAMPLES
  motif.rs      共同 motif：profile 计数表、每列最大分之和、里程表式穷举 + MOTIF_EXAMPLES
  matrix.rs     替换矩阵：PAM250 与"统一打分"两张表、逐列查表的轨迹 + MATRIX_EXAMPLES
  cluster.rs    k 均值：种子规则、分配 / 重算交替的动作序列、SSE 与收敛 + CLUSTER_EXAMPLES
  dp.rs         最小表格的预设（PairExample + 单位代价 trace）
  edit.rs       编辑距离的样例与单位代价预设

  core 里每个场景都有且只有一个文件；`align.rs` 只留共用的递推与 `PairExample`。

crates/helixplay-core/examples/trace.rs   离线工具：把任一场景的轨迹打成文本

crates/helixplay-app/src/
  main.rs       CLI 装配、窗口、相机、键盘动作、时钟、截图
  keymap.rs     键位表：`Action`、`ROWS`（`KeyCode` → 动作 + 文案）、`pressed`
  knobs.rs      控制条上的场景旋钮：两个槽位、悬停色、点击转给 `Driver::turn`
  cli.rs        Options
  playback.rs   Playback（tick / 步进 / 调速 / 进度）
  theme.rs      调色板、玻璃常量、颜色插值
  loc.rs        语言、`Phrase`、界面外壳文案（帮助 / 画廊 / 提示行）
  scene/
    mod.rs      注册表：Scene / Category / Phase、Driver 契约、Demo 资源、
                重建系统、ViewPlugin、共享几何常量
    table.rs    三张表共用的网格绘制 + 表格词汇 + 表格旁白
    codon.rs    轮盘：几何、扇区网格、径向标签、氨基酸卡片、命中选择
    frames.rs   六行字母共用一根纵轴、每框的密码子框、末拍圈出最长开放读框
    magic.rs    20 列 × 3 行的分组表、每组一个 Gizmos 框、末拍按真实氨基酸上色
    change.rs   金额行、线下横线（候选 / 回溯共用一处）、硬币托盘
    tour.rs     街道与权重、路口分数、最优实线与贪心虚线
    dp.rs       小表格的统计与三段旁白（绘制走 table.rs）
    edit.rs     编辑距离的统计与单位代价词汇
    align.rs    全局 / 前缀 / 局部打分、模式与空位价目环、仿射旁白与统计
    tree.rs     距离矩阵热力图、树枝、叶标签
    nj.rs       下三角矩阵 + 行和、phylogram（矩阵退场后铺满整幅）
    msa.rs      比对块：行名、逐列扫、保守列方框
    kmer.rs     k-mer 索引表、查询窗口、种子下划线；按钮换四档（窗口长度与容错）
    dotplot.rs  两轴字母 + 方格矩阵（点 / 段 / 延伸后的色块）、矩阵下的字幕；按钮换种子长度
    rna.rs      碱基行、按长度递增的区间括号、候选虚线弧与选中实线弧、两个分支行
    digest.rs   数轴、每个位点欠的括号、片段筹码（划掉而非消失）、缺一格的空槽
    reversal.rs 方块行、断点红标与相邻绿线、翻转括号、断点计数行
    sbh.rs      节点横排（按走法首次遇到排序）、前向弧在上 / 回边弧在下、串逐字长出来
    motif.rs    三条序列的碱基行（当前窗口高亮）、4 行 × l 列的计数表（每列最大值点亮）、分数线
    cluster.rs  散点与坐标刻度、中心环与编号、分配淡线与位移箭头、右侧误差阶梯
    poa.rs      表 + 表上方按列对齐的节点链（分叉加一圈）、写入后铺满的图与边权、共识线挂在节点下方
  gallery.rs    G 键画廊：左侧玻璃抽屉、分类、键盘选择 + 鼠标悬停/点选
  hud.rs        标题块、统计面板、旁白行、进度条、帮助卡、讲义的排版
  figure.rs     20 种氨基酸的平面结构式与三维模型（PNG 内嵌、按 Style 取图）
  render/
    mod.rs      幕布特效模块入口
    glass.rs    毛玻璃合成：面板背后的模糊幕布（Core2d 全屏 pass）
    *.wgsl      下采样与合成着色器

docs/BASICS.md      基础正文：密码子、换零钱、游客、编辑距离、动态编程、打分比对、
                    系统发生树、邻接法、多序列比对、k-mer 种子、RNA 二级结构、
                    部分酶切、排序反转、k 均值聚类、测序拼接、密码史、共同 motif、
                    点阵与种子延伸、部分序比对
docs/REFERENCE.md   参考文献清单与章节映射
docs/HANDOFF.md      当前状态、剩余空白与下一轮优先级（唯一会滚动的状态文档）
docs/STATUS.md      第一波交付快照：有什么、欠什么、故意没做的
```

## 5. 渲染

**世界空间画场景，`bevy_ui` 画 HUD。** 两者不混：世界坐标（原点在窗口中心，`+y` 向上）
只出现在 `scene/`，UI 坐标只出现在 `hud.rs`。

- 矩形（单元格、节点）用 `Sprite`；带弧边的填充（密码子轮的扇区）用 `Mesh2d` +
  `MeshMaterial2d<ColorMaterial>`；线、箭头用 `Gizmos`；文字用 `Text2d`。
- 布局全是纯函数（`AlignLayout` / `TreeLayout` / `Wheel`），窗口尺寸变化时重算，
  不把像素写死。
- 每个 `sync` 用 `run_if` 绑定到自己的场景。没有门控的系统会拿默认几何去画别人的场景
  ——开发中真的发生过：比对场景上出现了一整棵树的枝条。三个表格场景（dp / edit / align）
  共用 `table::sync`，门控是"当前场景有表"（`demo.table().is_some()`），不要为它们各写一份。
- 单元格数值颜色按**正负分别归一化**，否则全局比对（大量负分）会糊成一片红。
- 覆盖层（帮助卡、画廊）必须带半透明遮罩，否则背后的亮字会透上来；画廊还要
  `GlobalZIndex`，否则会被后建的 HUD 节点压住。
- 面板的毛玻璃不是 `bevy_ui` 能做的：`render/glass.rs` 在 `Core2d` 的 tonemapping
  之后插一个全屏 pass，把面板矩形内的像素换成 1/8 分辨率的下采样模糊（圆角 SDF 遮罩），
  再由 UI 画填充和文字。**挂 `GlassSurface` 才有模糊**，只给背景色等于一块半透明色板。
- 面板填充的 alpha 直接用 `GLASS_ALPHA`（0.22），不要再走 `linear_alpha`：合成 pass 用
  `alpha / GLASS_ALPHA` 反推模糊强度，过一道线性化只剩 18%，玻璃就变成了"透明确实透"。
  这一条踩过：抽屉的模糊看着没生效，实际是填充 alpha 被压到了 0.04。
- 表格里的数字：代价场景显示 `cost`（非负），得分场景显示 `value`；颜色始终按
  `value` 归一化，所以"越贵越红"和"越负越红"是同一套配色。
- 换零钱的"线下方"只有一种含义：这个金额由哪个更小的金额凑出来。填表时画候选、回溯时
  画走过的，两者共用同一段代码和同一组 y 坐标——**不要把候选画在格子上面**，那会横穿
  一整排数字（改过一次，退回）。
- 游客的两条路线靠**线型**区分而不是靠颜色深浅：最优是暖色实线，贪心是红色虚线。缩放
  到 1092 px 宽时，只靠 alpha 变淡的线会直接消失。

z 序：单元格 0，文字 1，光标框 2，回溯线用 gizmo（始终在精灵之上）。

## 6. HUD 与本地化

- 界面外壳（帮助、画廊、提示行、相位名）走 `loc.rs` 的 `Key`；场景自己的文案是场景文件里的
  `Phrase` 常量，中英写在一起。`Phrase::new` 是 `const fn`，少写一半直接编译失败；
  两边都有测试兜底（`both_languages_are_complete`、`every_scene_names_itself_in_both_languages`）。
- 字体内嵌 Noto Sans SC 子集，字符集来自 Rust 源码本身：
  `python tools/make_font_subset.py`。加文案后忘记重跑就会缺字。
- 第二套字体是等宽的，用于"一个字一个格"的内容：残基、分数、距离、k-mer 索引行。
  它是 Bevy 自带的 Fira Mono 子集（ASCII 全宽 600，`-` 与 `A` 同宽），靠 `default_font`
  特性注册在默认 asset id 上，`UiFont::mono` 就是那个 handle，仓库里没有第二份字体文件。
  它**没有汉字**：中文、混排文案、名字、旁白仍走 `UiFont::text`。
- 统计行由各场景的 `Driver::stats` 生成（`hud::stat_lines` 只是转发），纯函数，有单测，
  不依赖窗口。它返回 `Vec<String>`：
  表格与树场景 4 行（共同 motif 也是 4 行：序列 / 窗口 / 当前分 / 最优分），换零钱与游客 5 行
  （最优与贪心并排），k-mer 5 行（当前档 / 索引 / 窗口 / 种子 / 查表），密码史 5 行
  （候选 / 剔除 / 组 / 上限 / 实际），六种读框 5 行（碱基 / 已读 / 这一框 / 氨基酸 / 最长开放读框），
  密码子场景 12 行（整张氨基酸卡片）。右上角固定摆 `STAT_LINES` 行，
  空行 `Display::None`，所以切场景时面板会缩回去而不是留一排空洞。
- 卡片数值来自 `core/amino.rs`，出处是 Flash 课件（`docs/AMINO-ACIDS.md`、`FLASH-CODE`）；
  数字用 `trimmed` 去掉多余的零（`6.00` 写成 `6`），与原卡片一致。
- 卡片下面那张图来自 `figure.rs`：`assets/amino-acids/{2d,3d}/*.png` 用 `include_bytes!`
  编进二进制，`Image::from_buffer` 解码（要 bevy 的 `png` 特性）。控制条上的「结构图」在平面结构式与
  三维模型之间切（档位存在 `codon::State` 里，`--figure` 只设初值）；`Style::Skeletal` 垫一张 `theme::PAPER` 的浅色圆角纸，`Style::Model` 底板置空。
  尺寸 `min(240/宽, 160/高, 1.0)`，只缩不放。终止密码子没有图，整块跟着 8 行 `—` 一起消失。
- 面板语言抄自参考项目 starwhirl：标题 / 统计 / 传输条 / 帮助卡 / 画廊抽屉都是玻璃面板，
  圆角 18～20，边框 `GLASS_BORDER`（1px，8%～16% 白），正文三级色
  `TEXT` / `TEXT_SECONDARY` / `TEXT_DIM`，强调色 `ACCENT`，分类与回溯用 `WARM`。
- 画廊是左侧抽屉而不是居中弹窗：`Drawer::fit` 负责宽高（380 上限、贴内容高度、底部
  给传输条留 108px），`ROW_HEIGHT` 34、`HEADING_HEIGHT` 34，行内 14px、选中行
  左侧 3×14 的 `ACCENT` 竖条 + 13% 底色，footer 显示"正在播放 / 分类 + 名称 + 一句说明"。
- 抽屉打开时标题面板跟着淡出并向左滑（`1 - gallery.anim`），因为它俩占同一块位置。
- 帮助卡就是键位表本身：`keymap::ROWS`，十四行，顺序照 starwhirl——控制条按钮（唯一一条
  指针手势）→ 播放 → 开关 → 系统键 → `Esc`。每行是 `(KeyCode, Action)` 列表加一条 `loc::Key`
  文案，左格键帽由 `Row::caps` 从同一批 `KeyCode` 拼出（`Space`、`F11`、`← / →`，两语同形）；
  手势行没有键，只写 `点按钮` / `Buttons`。`main.rs` 与 `gallery_input` 一律查
  `keymap::pressed`。行高固定 18 px。
  场景自己的设置不在表里：它们是控制条上的按钮（`knobs.rs`），因为一个只在某一屏有用的键
  在其余二十屏都是假的。指针手势同理：密码子轮盘的点击只在那屏生效，写在那屏的讲义里
  （`codon::HANDOUT_2`"再点那一圈"），画廊的点击写在抽屉底行提示里。
- **开场停住**：`Playback::default()` 是 `playing: false`，裸跑停在 tick 0，场景先给问题再动。
  tick 0 的旁白（各场景的 `OPENING`，dp 是 `IDEA_STATE`）说这一屏在解决什么，表格三屏、两个热身
  场景、测序拼接与密码史都受 `scenes_that_compute_ask_their_question_first` 盯；密码子轮
  的首行是读码顺序、树场景的合并信息写在画面顶部，两者不设问题句。默认场景是**换零钱**
  （`Demo::new` 的 `unwrap_or`），不是最难的比对屏。
- 底部提示行拆成两段：`T 讲义` 用 `ACCENT` 打头，其余键位 `TEXT_DIM` 跟在后面。新人第一
  眼要的是那一张卡，不是整张键位表；toast 或画廊接管该行时前段置空。
- 讲义卡（`T`）是给初学者的正文：`scene::Meta::handout` 给出 2–4 段，段落是场景文件里的
  `HANDOUT_n` 常量。段数跟内容走——查表的密码子两段；游客、最小表、动态编程、排序反转、
  部分酶切、测序拼接、六种读框、打分矩阵、聚类、邻接法、共同 motif、多序列比对三段；
  换零钱、编辑距离、比对、k-mer、点阵、建树、RNA 四段。入口的换零钱也是四段，因为它是所有人
  第一眼看到的屏，要把"为什么要有后面这几张表"一并交代。**没有固定小标题**：套四个标题
  会把简单的屏撑成和难的一样重，难的那屏每节又只剩一句。它只读、跟着当前场景换内容，
  不含任何由 tick 算出来的字（那是旁白的事）。完整性由
  `handouts_vary_in_length_with_the_scene` 检查：中英都不空、不重复、不是一句占位、
  单段不超过 80 汉字 / 240 字符，且二十一屏不能全是一个段数。标题由
  `讲义 · <场景名>` 拼成，一眼知道这张卡在讲哪一屏。首段用亮色（`TEXT`）、其余用
  `TEXT_SECONDARY`，行高 1.45（`hud::prose`），读长段时不挤。文案照
  `REFERENCE.md` §5 的六条写（一段一事、记号全定义、先猜后看、对话语气、长度上限），
  改动前先读那一节。卡片默认 **关闭**：只有 `T` 与启动参数 `--handout` 能打开它，
  启动路径不再看参数组合猜意图。
- 两张卡都是"阅读面"，用 `reading_panel`（填充 alpha 0.96）而不是 `panel`（0.22）。玻璃
  pass 先把面板底下的像素换成 `blurred * 0.82`，UI 再把填充盖上去，所以填充越透、底下的
  亮格子越会像水印一样浮在正文里（0.22 时几乎读不了，0.90 仍有残影，0.96 才干净）。
- 讲义卡的显隐单独一个系统 `paint_handout`，不塞进 `hud::update`：后者已经有统计行、进度条、
  帮助卡、标题块四条 `Node` 查询，再加一条就要给每一条补 `Without`，而漏一个是 B0001 panic。
- 系统键各管一件事，拆在 `main.rs` 的四个系统里：`Tab` 用 `HudRoot` + `HudHidden` 把整个
  HUD 的根节点设成 `Display::None`；`F11` 改 `Window.mode`（窗口 ⇄ 无边框全屏）；
  `F12` 用 Bevy 的 `Screenshot::primary_window` + `save_to_disk` 写
  `helixplay-screenshot.png`，页脚靠 `ShotToast` 提示 2.5 秒。`Esc` 先关面板、都没开才退出，
  它必须排在 `gallery::gallery_input` 之前（原因见 `docs/LESSONS.md`）。

## 7. 新增一个演示（清单）

以"k-mer 谱"为例，按顺序做。整个场景只落在**两个新文件**里，其余都是注册：

1. `core/kmer.rs`：轨迹类型（有序状态 + 终态快照）、构造函数、`EXAMPLES` 与 `trace()`，
   边界测试同文件。
2. `app/scene/kmer.rs`：`State`（样例序号 / 参数 / 轨迹 / 布局 / revision）、`impl Driver`
   （`timeline_len` / `phase` / `stats` / `narration` / `example_name` / `next_example` /
   `knobs` / `turn` / `select_example` / `build`，需要点选再实现 `click`）、`META`
   （名字、副标题、分类、别名、`handout`）、布局纯函数、`render` 与 `sync`。文案作为
   `Phrase` 常量写在函数旁边，中英各一句；讲义 2–4 段，按这一屏的复杂度定。
3. `scene/mod.rs`：`Scene` 加变体、`Scene::ALL` 加一项、`META` 加 `&kmer::META`、
   `Demo::new` 的列表加一个 `Box`、`ViewPlugin` 里加 `kmer::sync.run_if(in_kmer)`。
   三处数组必须同序，`the_metadata_table_follows_the_gallery_order` 会查。**`Scene::ALL`
   还必须按类别连续排**：画廊在类别变化处插一条标题，同一类别被别的类别切开就会出现
   两个同名小节。归到既有类别只需在 `META` 里写 `Category::Pairwise` 之类；开新类别要
   `Category` 变体、它的 `label()`、`loc.rs` 的 `Key` 与 `Key::ALL` 四处一起加。
4. `helixplay-core/examples/trace.rs`：加子命令，能在终端打出同一条轨迹。加子命令时顺手
   用 `cargo run -p helixplay-core --example trace -- <子命令>` 跑一遍真实输出。
5. `cargo test --workspace`，再跑 `tools/shoot.ps1 -Scene kmer` 看一眼；若有新中文，
   `python tools/make_font_subset.py`。

`poa` 多一条：它有三个绘制系统，加上表与图的 `sync` 一共四个，塞进 `ViewPlugin` 那句
元组会超过 Bevy 0.20 的上限（20 个，超了连 `.in_set` 都没有），所以是单独一句
`add_systems(Update, (...).run_if(in_poa).in_set(Frame::Paint))`。再开新屏时同理：
系统多到一个元组放不下，就另起一句，别删别人的门控。

## 8. 已知限制

- 空位价目只有三档（逐格 1、开 3 续 1、开 2 续 1），键盘上不能把开段 / 延伸拨到任意值，凹形
  罚分（两个仿射段）也没做；替换矩阵只有 PAM250 一张
  （外加"统一打分"那张 +1/-1 的表做对照，按钮切换）。没有 BLOSUM，也没有带状比对：
  第 11 讲里"带宽 ±k、k 从 1 倍增到刚好装下最优路径"那一半还没做，`timeline_len` 与
  画法都要另设计（不是加一档开关）。
- 距离只支持 p 距离与 JC 修正；建树只有 UPGMA（含单链 / 全链）与邻接法，没有自举支持度。
- 聚类只有 k 均值（Lloyd 两步循环）：没有课上的团图 / corrupted cliques / CAST，也没有
  "怎么选 k"——SSE 随 k 单调降，拿它挑 k 是过拟合。点集上的层次聚类没有单独做，`tree`
  那一屏的 UPGMA 就是按平均距离的凝聚，只是它的输入是距离矩阵、画出来是树。
- 多序列比对是渐进式（平均相似度的引导树 + profile 合并）：没有迭代精修、没有替换矩阵，
  早期一次合错会被后面的步骤一路继承。
- 部分序比对只做**一条**共识：每个节点取最大权入边，从起点走到终点的最大权路径。真要把
  "并列的支路"都留成多条共识，得给边减权重再重跑，那是启发式，屏上没有。图是 DAG，
  重复与重排（文章里点名的两种生物相关情况）都没做；边只记"哪几条序列走过"，不记走过几次
  ——同一序列在同一条边上重复走过，这一屏的样例也造不出来。
- k-mer 最多容忍一位错配（枚举窗口的单碱基变体再查索引），没有成对种子、没有
  Aho-Corasick 之类的多模式匹配。那四档是写死的一张表（`Params::ALL`），不是连续可调的
  旋钮；`k` 只在 2..=8 有意义，档外状态只能由 `--k` 造出来。
- RNA 折叠是 Nussinov：不允许假结（交叉弧），环里固定至少留四个碱基。目标是可切的：
  数对（`+1`、`max`）或能量（GC −3 / AU −2 / GU −1、`min`），按钮在三档计分表之间循环。
  能量按讲义 p.8 的假设算——每对独立、不看堆叠也不看环，所以没有堆叠项与环惩罚；也
  没有共轴堆叠、伪结或三级结构。
- 测序拼接用的是**理想谱**：读串无测序错误、每条 (l−1)-mer 首尾对得上、图连通。真实数据里
  错误碱基会在图上造出小岔路（"tip"）和气泡（"bubble"），要画出来得先有一套纠错/化简步骤；
  屏幕现在只说"重复让答案不唯一"这一层。
- 点阵那屏的延伸只沿一条对角线走：插入或缺失会把后半段挪到相邻对角线上，讲义 p.8 的
  "link diagonals" 没做（加过 `LINK_GAP` 的合并，两个样例上一次都不触发，于是删了）。延伸
  用错配预算（`BUDGET = 2`）而不是 BLAST 的分数阈值与 X-drop，所以分不出"哪种错配更可惜"；
  也没有统计显著性（E 值）。
- 共同 motif 屏画的是**穷举**，没有剪枝：`(n−l+1)^t` 在讲义的挑战题里是 `586^20`，真实工具
  靠分支限界或启发式（贪心 + 局部重排、Gibbs 采样）才跑得动，屏上一个都没有。旁白的
  "目前最高"是已走过组合的最大值，不是上界。也没有统计显著性（p 值）与背景频率：分数只看
  "这一列几个一致"，与是哪个碱基无关。
- 密码史那屏只画了逗号自由码这一条路：Gamow 的菱形码与组成码在讲义里一句话带过，因为它们
  的 20 类分法在按字母序排的网格上会散成噪声，画出来读不出"一类一组"。屏上那 20 个码字是
  408 个极大码里挑的一组（避开三个终止密码子），屏上只说"存在"，不说"按某条规则必得"。
- 没有鼠标交互（不拖时间轴、不点格子），键盘之外只有密码子轮支持点击。
- 浏览器版不解析 URL 参数（`?scene=tree` 之类），默认从换零钱开始。
- 画廊没有搜索框和滚动条；列表超长时只靠滚轮和打开时自动居中。
- 样例都是内置短序列，还不支持导入 FASTA（`parse_fasta` 已实现且测过，但没接到 UI）。
- 网页版只有键盘，没有触摸或鼠标；手机上能打开但没法推进时间轴。

## 9. 网页构建与验收

**只用 WebGPU。** `web` 特性就是 `bevy/web` + `bevy/webgpu`，和 starwhirl 一致。
Bevy 0.20 里 `webgl` 的代码被 `not(feature = "webgpu")` 挡着，两者同时开启时编译
出来的只有 WebGPU，**没有运行时回退**，所以这里不再挂 `webgl2`：要么有
`navigator.gpu`，要么页面直接给出提示。目标浏览器是 Chrome / Edge 113+、
Safari 26+、Firefox 141+，不照顾老浏览器。

`Trunk.toml` 里 `inject_scripts = false`，`web/index.html` 自己 `import` 生成的
JS：这样浏览器不支持 WebGPU 时会先显示提示，不必先下载整个 wasm。探测放在
`load` 之后做——模块脚本执行前 `navigator.gpu` 可能还没挂上。

### 构建与打开

```bash
trunk serve                                                    # 开发：热重载
powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1 -Release
```

构建产物自带 `serve.cmd` / `serve.ps1`：进 `dist-web/` 双击 `serve.cmd` 就能打开。
浏览器拒绝 ES module 和 wasm 从 `file://` 加载，所以必须有 HTTP 源；脚本用
`TcpListener` 起一个回环静态服务器，不依赖 Python、不用管理员权限、不弹防火墙。

桌面端靠 `--screenshot` + `--tick` 做可重复验收，批量重拍走 `tools/shoot.ps1`（默认
`shots/review/`，`-Set docs` 写 README 配图）；网页端没有对应的 CLI 参数，验收标准
降到「编得过、打得开、键盘能用」，不额外维护无头浏览器脚本。

截图窗口用 `focused: false` 创建（winit 的 `with_active(false)`），只渲染、不激活：批量
重拍时用户可以去干别的，键盘和鼠标不会被夺走。这一条别改成"先激活再截"。

### wasm-opt 的特性开关

`wasm-bindgen` 的产物用了 bulk memory 等指令，wasm-opt 默认不认，会直接
`[wasm-validator error] ... require bulk memory operations`。`web/index.html` 的 rust
link 上因此带了一行：

```html
data-wasm-opt-params="--enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext"
```

去掉这行，release 构建一定失败；debug 构建不走 wasm-opt，所以不会暴露问题。
