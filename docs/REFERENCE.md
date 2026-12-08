# 参考：文献清单与章节映射

与 `docs/ARCHITECTURE.md`（架构决策）、`docs/BASICS.md`（教学正文）分工不同：本文只回答
**"这个演示依据的是哪份材料、对应哪一章、我们改了什么"**。每份来源用同一模板：是什么 →
它讲哪些内容 → 我们取用了什么、放弃什么 → 深入阅读指路。

八份**内容来源**：一份主参考（讲义，算法正文的依据），一份副参考（另一门课把动态规划
从一维讲到二维的讲法；那门课一共 19 讲，完整目录见 §2.5），一份图源（密码子轮的版式依据），
一份数据源（氨基酸的理化数值与备选密码表），一份博客（把序列比到图上这条思路，§8），
两份同作者的工程代码：k-mer 频谱与 GenomeScope（§9）、分类树的遍历与查询（§10）；
另有三块同作者工具里的算法模块：距离（§11）、链化（§12）与波前（§13），
以及一份教程样例：HMMER 手册里的球蛋白比对（§28）。
另有三份**写法依据**（§5），只解释讲义卡为什么这样写，不提供算法内容。

| 来源 | 许可 | 形式 | 给了我们什么 | 详见 |
| --- | --- | --- | --- | --- |
| [Bioinformatics lecture notes](https://mpop.gitbook.io/bioinformatics-lecture-notes)（Mihai Pop，马里兰大学） | 站点未声明开放许可 | 在线 GitBook，7 部分约 70 节；每页可加 `.md` 取 Markdown | 编辑距离、动态规划、比对打分、局部比对、层次聚类、距离法建树的定义与递推式 | §1 |
| *Dynamic Programming: Edit Distance*（D. Lopresti，CSE 308-408 Lecture 10，2007） | 公开领域（作者声明） | 84 页幻灯片 PDF；同一门课共 19 讲，全系列见 §2.5 | 找零问题（一维 DP）、曼哈顿游客（网格最长路）、LCS、编辑距离的引入顺序与贪心反例 | §2 |
| NHGRI 遗传密码轮（`genome.gov` 的 `Genetic-code.jpg`，讲义站点内嵌引用） | 美国政府作品，通常视为公有领域 | 一张圆形密码子轮 JPEG | 四层环的层序、`U/C/A/G` 的顺时针顺序、外圈氨基酸的排布 | §3 |
| *The Genetic Code*（A. R. O. Cavalcanti，2006，Flash 7 课件，用户个人收藏） | 未声明许可，按个人学习用途解析 | `Genetic_Code[0].swf`，44 帧、343 条文本 | 20 种氨基酸的分子量 / 等电点 / 极性 / 体积 / 组成 / 必需性，17 套 NCBI 密码表 | §4、`docs/AMINO-ACIDS.md` |
| *Understanding Partial Order Alignment*（J. Simpson，Simpson Lab blog，2015-05-01） | 博客未声明许可，按个人学习用途引用 | 一篇带图与 Python 实现的博文 | 部分序图的三条性质、图上 DP 只有"斜/左"遍历前驱、先拓扑排序、写回时复用节点 | §8 |
| `pgr`（Practical Genome Refiner，与 helixplay 同一位作者，MIT） | MIT | Rust CLI 工具箱，`src/libs/{kmer,hash,chain}/` 三块 | 直方图的桶语义、用峰位定覆盖度且先跳过错误堆、负二项混合的四段形状 | §9 |
| `nwr`（NCBI 分类树命令行工具，与 helixplay 同一位作者） | 作者本人代码，未声明许可 | Rust CLI：单表存节点、递归 CTE 查 lineage、子树过滤与缩写 | 单父指针的树存法、lineage 与最近共同祖先的算法、名字回退（`sp.` / `cf.` / `nom. inval.`） | §10 |
| HMMER 3 用户手册的 `globins4.sto`（S. Eddy 等） | BSD-3-Clause | 4 条球蛋白、171 列的 Stockholm 比对，863 字节 | profile HMM 的建表样例：取 18 列 × 4 条，每列五档价目 | §28 |

**本仓库不收录第三方全文。** 需要离线副本时放 `ref/`（`/ref` 已在 `.gitignore` 里，
现有的一份见 §2.5），不要把 PDF / 抓取页面提交进来。

---

## 1. 讲义站点（`POPNOTES`）

### 1.1 是什么

Mihai Pop（`pop-lab.org`）在 UMD 讲授本科与研究生生物信息学课程的讲义合集。
绪论里写明本科部分主要受 Pevzner 与 Compeau 的 *Bioinformatics Algorithms* 启发，
序列比对统计与模体发现几节基于 Stephen Altschul 的报告。站点提供三件对机器友好的东西：

- 目录：`https://mpop.gitbook.io/bioinformatics-lecture-notes/llms.txt`
- 单页 Markdown：任意页面 URL 加 `.md` 后缀
- MCP 服务：`/~gitbook/mcp`（可检索全文）

### 1.2 我们用到的章节

| 章节 | 用在哪 | 取用的是 |
| --- | --- | --- |
| [Introduction to inexact alignment](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/introduction-to-inexact-alignment) | `docs/BASICS.md` §3、场景 `edit` | 编辑距离的定义、三种操作、为什么需要比对 |
| [Inexact alignment calculation with dynamic programming](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/inexact-alignment-calculation-with-dynamic-programming) | 场景 `dp`、`edit`；`BASICS.md` §4 | 递推式、边界（`E[i,0]=i`、`E[0,j]=j`）、按行填表 |
| [Example: filling the dynamic programming table](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/example-filling-the-dynamic-programming-table) | 内置样例 `dp-lecture` | 逐步填表的讲法：先边界，再逐格取最小 |
| [Modeling alignment as a graph](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/modeling-alignment-as-a-graph) | `BASICS.md` §4.5 | "表里的每个格子是图上一个点，最优比对是最短路径"这个视角 |
| [Backtracking through the DP table](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/backtracking-through-the-dynamic-programming-table) | 回溯阶段、`BASICS.md` §4.6 | "当前格最优则每一步都最优"；多解时任意一条都是合法最短路 |
| [From edit distance to alignment scores](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/from-edit-distance-to-alignment-scores) | 场景 `align`（NW/SW）、`BASICS.md` §5 | 用打分函数 `f(a,b)` 取代单位代价；改 `min` 为 `max`；转位操作会让问题变 NP-hard |
| [Local alignment](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/local-alignment) | 场景 `align` 的前缀 / 局部模式（控制条上的「模式」切三档）、`BASICS.md` §5 | 负分归零的重启规则；前缀比对只从"最高分格"起回溯，边界罚分照付 |
| [Gap penalties](https://mpop.gitbook.io/bioinformatics-lecture-notes/advanced-inexact-alignment/gap-penalties) | 场景 `align` 的「空位价目」按钮、`BASICS.md` §5.1 | 仿射空位：一段只开一次价，再按格延伸；三张表互相不能串 |
| [Introduction to biology (for computer scientists)](https://mpop.gitbook.io/bioinformatics-lecture-notes/introduction-to-biology-for-computer-scientists) | `BASICS.md` §0、场景 `codon` 讲义 | 为什么是三个碱基（4² = 16 不够 20，4³ = 64 够）；简并性；起始/终止密码子与读框 |
| [Introduction to phylogenetic inference](https://mpop.gitbook.io/bioinformatics-lecture-notes/phylogenetic-analysis/introduction-to-phylogenetic-inference) | 场景 `tree` 讲义、`BASICS.md` §6.4 | 叶子是现存样本、内部节点是共同祖先、二叉、枝长是进化量；树本身不给簇，要按高度切 |
| [Models of evolution](https://mpop.gitbook.io/bioinformatics-lecture-notes/phylogenetic-analysis/models-of-evolution) | 场景 `tree` 的「规则」按钮（p 距离 / JC 修正）、`BASICS.md` §6.1 | 观察到的差异会饱和到 75%，JC 用同一替换率反推距离 |
| [Hierarchical clustering](https://mpop.gitbook.io/bioinformatics-lecture-notes/data-clustering/hierarchical-clustering)、[Distance-based phylogenetic analysis](https://mpop.gitbook.io/bioinformatics-lecture-notes/phylogenetic-analysis/distance-based-phylogenetic-analysis) | 场景 `tree`、`BASICS.md` §6.2 / §6.3 | 距离矩阵、逐次合并、按簇大小加权平均、树高与聚类顺序 |
| [Distance-based phylogenetic analysis](https://mpop.gitbook.io/bioinformatics-lecture-notes/phylogenetic-analysis/distance-based-phylogenetic-analysis)（同页后半） | 场景 `nj`、`BASICS.md` §7 | 邻接法的 Q 判据、两根枝各算各的、叶深不齐 |
| [Introduction to multiple sequence alignment](https://mpop.gitbook.io/bioinformatics-lecture-notes/multiple-sequence-alignment/introduction-to-multiple-sequence-alignment)、[Scoring systems for multiple alignments](https://mpop.gitbook.io/bioinformatics-lecture-notes/multiple-sequence-alignment/scoring-systems-for-multiple-alignments) | 场景 `msa`、`BASICS.md` §8 | 为什么不能填高维表、sum-of-pairs 的代价、启发式做法 |
| [Introduction to exact string matching](https://mpop.gitbook.io/bioinformatics-lecture-notes/exact-string-matching/introduction-to-exact-string-matching) | 场景 `kmer`、`BASICS.md` §9 | 逐字匹配的用途；我们只取了最简单的"建索引 + 滑窗查"，KMP / Z / Boyer-Moore 没做。容错一位用"枚举单碱基变体再查表"，不是近似匹配算法。屏上那四档（`k` 与容错）是照这个取舍排的，不是原书的讲解顺序 |

讲义里还有后缀结构、组装、profile HMM、motif 发现等部分，与当前十一个场景无关，只登记不取用。

### 1.3 我们与讲义不同的地方

这些差异是**有意的**，改代码前先读这一节：

1. **下标从 0 起。** 讲义写 `E[i+1, j+1]`（1-based 前缀），屏幕上写 `D[i][j]`，其中
   `i`、`j` 是"已经吃掉多少个字符"。两者是同一张表，只是编号差一。
2. **代价以负数存。** 比对的核心只认"取最大"，所以单位代价方案写成
   `匹配 0 / 错配 -1 / 空位 -1`（`Scoring::edit()`），显示时再取反成代价。
   这样编辑距离和 NW 走同一条代码路径，不需要第二套回溯。
3. **不做 BLOSUM/PAM。** 打分只有 `+1 / -1 / -1` 三个整数，界面上的算术才好跟。
4. **仿射空位只画最大值那张表。** 讲义写三张表 `E/I/D`（我们叫 `M/X/Y`），屏幕只显示它们
   的最大值——三张并排在 1600×900 下每格只有四十来像素，数字读不清。三张表的数由旁白逐格
   报出；`X` 只能从 `M` 开或从 `X` 续，这一点靠旁白和讲义讲，不靠画面。
5. **建树只有距离法。** p 距离与 Jukes-Cantor 修正，UPGMA（平均 / 单链 / 全链）与邻接法
   两屏；没有最大似然、没有自举支持度。

### 1.4 许可与引用

- 站点没有标注 CC 之类的开放许可，因此本仓库**只引用链接与事实性内容**（定义、递推式、
  样例序列与数值），不复制原文段落、不搬运图表。`docs/BASICS.md` 的正文是按自己的理解
  重写的。
- 引用格式（按站点首页作者信息）：

  > Pop, M. *Bioinformatics lecture notes*. University of Maryland.
  > https://mpop.gitbook.io/bioinformatics-lecture-notes

- 讲义本身受 Pevzner & Compeau 的 *Bioinformatics Algorithms*（Active Learning
  Publishers）启发；若要把内容用于课程材料，建议同时引原书。

---

## 2. 第二门课的讲法（`LOPRESTI-L10`）

### 2.1 是什么

D. Lopresti 在 Lehigh 的 CSE 308-408（Fall 2007）第 10 讲，标题就叫 *Dynamic Programming:
Edit Distance*。84 页幻灯片，一路从"找零问题"这种一维问题推到"编辑距离"这种二维问题，
中间用曼哈顿游客和 LCS 做桥。作者在课上声明材料属公开领域，用户从网上找到这份 PDF。
同一目录下还有整门课的其余 18 讲，一并列在 §2.5。

### 2.2 我们取用的

| 幻灯片里的推进 | 用在哪 | 取用的是 |
| --- | --- | --- |
| Change Problem：`f(n) = min(f(n-c)+1)` | 场景 `change`、`BASICS.md` §1 | 一维 DP 的递推、从小到大填、按 `choice` 回溯；`1/3/4` 凑 `6` 的贪心反例 |
| Manhattan Tourist Problem | 场景 `tour`、`BASICS.md` §2 | 网格最长路的两个候选、贪心只看下一段街道会输、3×3 那张网格的权重 |
| LCS：格子之间加对角边 | `BASICS.md` §2.6（只是对照，没有单独场景） | "同一张表，换一组边和权重"的说法 |
| Edit Distance（Levenshtein 1966） | 场景 `edit` / `dp`、`BASICS.md` §3、§4 | `min` 版本的三候选；与"最长路"只差一个符号 |

具体到数据：`change-coins`（`1/3/5` 凑 `10`）、`change-seven`（`1/3/7` 凑 `9`）与
`tour-lecture`（3×3，贪心 8、最优 10）都直接照幻灯片上的表抄。`change-greedy`
（`1/3/4` 凑 `6`）是同一页上说明"贪心不是最优"的标准反例，`tour-wide` 是自制的一张
4×3，用来让"贪心在哪一步走岔"更明显。

### 2.3 我们改的

1. **贪心的答案也存进轨迹。** 幻灯片只在黑板上比较，我们把贪心路线（`CoinTrace::greedy`、
   `TourTrace::greedy`）算进同一份轨迹，画面才能把两条路线叠在一起，右上角并排给出两个分数。
2. **一维场景不叫 "DPChange"。** 幻灯片把一维版本叫 `DPChange`，这里按教学顺序放在
   "动态规划"之前，函数名就叫 `change()`，文件名 `core/src/change.rs`。
3. **平手规则写死。** 幻灯片说"并列时随便挑一个"，这里固定成"硬币按给入顺序、格子优先
   走上"，因此同一个样例每次都得到同一条轨迹（截图和测试才能稳定）。
4. **LCS 不做场景。** 见 `BASICS.md` §2.6：它和 `align` 场景几乎是同一张表。

### 2.4 许可与引用

作者在课堂上声明为公开领域材料；本仓库仍然**不收录 PDF** 进版本库，只取事实性的递推式、
样例数值与讲述顺序，正文按自己的理解重写。唯一放 PDF 的地方是 `ref/`（被 `.gitignore` 排除），
那里存的是从公开地址取回的原始件，见 §2.5。引用格式：

> Lopresti, D. *Dynamic Programming: Edit Distance*. CSE 308-408, Lecture 10, 2007.

### 2.5 全系列 19 讲

第 10 讲不是孤零零的一份：这门课 2007 年秋共 19 讲，全部公开在同一目录下，取一次就能把
整个学期的讲法都拿到。下面按**已用 / 可补 / 备查**分档，省得以后又从头找一遍。

目录页：<https://www.cse.lehigh.edu/~lopresti/Courses/2007-08/CSE308-408/Lectures/>
单份地址：`lecture%20N.pdf`（`N` = 1–19；URL 里的空格必须写成 `%20`）

| # | 标题 | 页 | 与项目的关系 |
| --- | --- | --- | --- |
| 1 | Course Introduction | 38 | **已用**：p. 35 的**六种读框**做成了 `frames` 场景（§2.15）；前半的课程行政与转录/翻译细节只作背景 |
| 2 | Introduction to Molecular Biology | 35 | 备查：DNA / RNA / 蛋白的层次，`codon` 与 `msa` 讲义的生物背景 |
| 3 | Introduction to Algorithms | 41 | 备查：复杂度与递归，`dp` "为什么要记忆化"的铺垫；另含 `USCHANGE` / `BETTERCHANGE` 与 20 分硬币那个贪心反例，是 `change` 屏思路的前身（§2.15） |
| 4 | Introduction to Unix & Perl Programming 1 | 41 | 备查：与项目无关 |
| 5 | Perl Programming 2 | 50 | 备查：同上 |
| 6 | Perl Programming 3 | 32 | 备查：同上 |
| 7 | Restriction Mapping | 36 | **已用**：部分酶切图谱做成了 `digest` 场景（§2.7）；双酶切没取 |
| 8 | Finding Regulatory Motifs in DNA Sequences | 68 | **已用**：穷举 + profile 打分做成了 `motif` 场景（§2.13）；Gold Bug 类比、Median String 与搜索树遍历没取 |
| 9 | Greedy Algorithms and Genome Rearrangements | 48 | **已用**：反转排序做成了 `reversal` 场景（§2.8），断点那一段正是 `change` 贪心反例的正统讲法 |
| 10 | Dynamic Programming: Edit Distance | 84 | **已用**：§2.2 那四张表全部出自这里 |
| 11 | Dynamic Programming: Variations | 51 | **部分已用**：PAM250 那张表做成了 `matrix` 场景（§2.9）；带状比对与 BLOSUM 没取，局部对齐早就在 `align` 的「模式」里 |
| 12 | Divide and Conquer | 49 | 备查：Hirschberg 线性空间比对 |
| 13 | Graph Algorithms in Bioinformatics | 68 | **已用**：最短超串做成了 `sbh` 场景（§2.11）；SSP→TSP 的对照是那屏的第二个按钮（§2.15） |
| 14 | Genetic Pattern Matching 1 | 43 | 备查：重复序列与后缀树，`kmer` 的上位 |
| 15 | Genetic Pattern Matching 2 | 40 | **已用**：点阵、种子与延伸做成了 `dotplot` 场景（§2.14），它的 BLAST 统计显著性单独做成了 `evalue`（§16）；近似匹配的 Landau-Vishkin 没取 |
| 16 | Clustering Techniques | 55 | **已用**：k-means 做成了 `cluster` 场景（§2.10）；层次聚类那一半早就在 `tree`（UPGMA = 平均距离的凝聚）；团图 / CAST 没取 |
| 17 | Tools, Datasets, and Applications | 40 | 备查：ClustalW、BLAST 等实际工具，`msa` 的落点 |
| 18 | RNA and Protein Structure Prediction | 45 | **已用**：Nussinov 区间 DP 与最小环规则做成了 `rna` 场景（§2.6）；蛋白质那半（threading、分支限界）没取用 |
| 19 | History of the Genetic Code | 45 | **已用**：`magic` 屏（三次二十与一次实验）；只画逗号自由码那条路，菱形码与组成码在讲义里（§2.12） |

第 15、18 讲的页眉写的是 *Spring 2007*，是上学期留下来复用的，内容仍然对得上。
2008-09 与 2009-10 两年也开过这门课，但课程目录里只有 flyer 与 syllabus，讲义放在
Blackboard 上没公开；2010 年之后没再开。**公开能拿到的完整一套就是这 19 份。**

离线副本在 `ref/lopresti-cse308-408/`，命名 `lecture-NN-<slug>.pdf`，另有一份
`syllabus.pdf`（课程大纲与阅读进度）。这个目录被 `.gitignore` 的 `/ref` 排除，不进仓库；
上面的地址才是可信来源，副本只是省去每次重抓。

### 2.6 第 18 讲：RNA 折叠取了什么

`rna` 场景只取这一讲的前半段（pp. 1–20 左右），后半段的蛋白质结构预测整段跳过：

- **不许交叉**：二级结构是序列上的一组配对，任意两对不能交错，否则叫假结
  （pseudoknot）。这条约束是 Nussinov 递推成立的全部理由——有了它，一对 `(k, j)` 才能把
  序列干净地切成 `i..k-1` 与 `k+1..j-1` 两段。
- **`j - i > 4`**：环里至少留四个碱基，否则每个序列都会从两头一路配死。我们的
  `MIN_LOOP = 4` 就是这一条，屏幕上叫"最小环"。
- **递推**：讲义写 `E(i,j) = min{ E(i+1,j-1) + e(i,j), min_k{ E(i,k-1) + e(k,j) + E(k+1,j-1) } }`。
  屏上两条路都在：数对（`e` 记 1、求 `max`）与能量（`e` 按 GC −3 / AU −2 / GU −1、求 `min`），
  控制条上的「目标」在两者之间切，因为 p.7 自己就把这两条并列摆着——"忽略环、最大化对数，简单但能出算法"
  与"用每对的能量，更真实但更复杂"。
- **`e` 不依赖堆叠与环**：这是 p.8 的原话（"energy of each base pair is independent of all
  other base pairs and of loop structure"），也是屏上那几个整数的来历。真实值主要来自相邻
  两对的堆叠，p.14 用它来说明"modeling loops 会更准"；屏上不接那一层。
- **`O(n³)` 时间 / `O(n²)` 空间**：按长度递增填的是那张上三角，讲的正是"为什么这个顺序
  能保证两半都已算好"。

**没取的**：`e(i,j)` 的堆叠项与环惩罚（`BASICS.md` §10 记了这一条）；讲义的圆形图、
hairpin / bulge / interior / multi-loop 的术语表（画面上用弧线，不用那套名词）；后半段的
threading + 分支限界——那是一棵搜索树，和 `tour` 的网格只是形似，屏幕上讲不清。

---

### 2.7 第 7 讲：部分酶切图谱取了什么

`digest` 场景取的是 Skiena 那套递归 + 分支限界，从第 12 页左右的 `PartialDigest` 伪代码
开始，到第 20 页的完整分支树为止：

- **最长的片段是整条链**：所以 `width = max(ΔX)` 一确定，两个端点就都知道了，这条长度也从
  多重集里划掉。剩下 `n − 2` 个位点要靠搜索放。
- **每个候选只有两个位置**：剩下的最大长度 `y` 要么离左端 `y`，要么离右端 `width − y`。
  讲义据此把分支树画成二叉，右子树其实是左子树的镜像。
- **判定用 `delta(y, X) ⊆ ΔX`**：新位点到每个已知位点的距离都得还在池子里。缺一条就剪掉，
  而且不必再往下——它下面所有放法都要用这条距离。屏幕上红色的那条括号就是它。
- **放完要撤销**：把位点拿掉、把距离还回池子，再试另一个候选。讲义的分支树里能直接看到
  这条"往回走"的边；我们的 `Undo` 也是单独一拍，不藏在 `Place` 里。
- **解不唯一**：镜像永远是一组解；homometric 集合还会给出真正不同的第二组。讲义里
  `{2,2,3,3,4,5,6,7,8,10}` 同时对应 `{0,2,4,7,10}` 与 `{0,3,6,8,10}`，我们的
  `digest-twin` 用的就是这组数。

**没取的**：完全酶切（只能定出两两间距的加法顺序，没有搜索）与双酶切——两套酶交叉切出
二维的片段表，搜索空间和画法都要另起一屏；讲义末页的 `O(M^{n−2})` 复杂度推导（屏幕上的
剪枝已经把上界打得没什么意义）。

---

### 2.8 第 9 讲：反转排序取了什么

`reversal` 场景取第 20–30 页的贪心与断点两段：

- **`SimpleReversalSort`**：从位置 1 开始，把该位置的数翻过来，一路做到 `n − 1`。讲义的
  `6 1 2 3 4 5` 走五步，而两步就够（先整条翻，再翻前五格）——屏上那三个"一个断点也没消掉"
  就是这个例子的原样。
- **断点与 `0` / `n+1` 的补位**：讲义在第 36 页明说"补完两端会多出断点"。
- **相邻的定义是"编号相邻"，不分正反**：递减的一段整个翻过来就成递增，所以 `6 5` 算相邻。
  这一条决定了"每个反转最多消两个断点"，进而决定 `反转距离 ≥ b/2`。我们第一版把它写成了
  `next == prev + 1`，单个反转就能消三个断点，`b/2` 直接失效——`LESSONS.md` 记了这一条。
- **`ImprovedBreakpointReversalSort`** 与它的 4 倍保证只写进了 `BASICS.md` §12，没有实现。

**没取的**：有符号排列（`+i` / `−i`）与它那套多项式精确算法；讲义后半的断点图
（breakpoint graph）与 Hannenhalli–Pevzner 理论——那是另一门课的量，屏上讲不清；也没有做
`ImprovedBreakpointReversalSort`，因为它的价值在"保证"，不在"看得见的每一步"。

### 2.9 第 11 讲：替换矩阵取了什么

`matrix` 场景只取第 15–22 页那一段——**打分矩阵**：

- **第 21 页的 250-PAM 全表**原样抄进 `crates/helixplay-core/src/matrix.rs`，上三角按行
  排好、编译期镜像成对称表。对角、`R/K = +3`、`C/W = -8`、`C/C = +12` 四个数在测试里钉死。
- **第 15 页"矩阵要比序列多一行一列"**：多出来的那行那列是"残基对空位"。屏上它就是表的
  最右一列与最下一行，`matrix-gap` 样例专门读它一次。
- **第 17–18 页"为什么 `R` 换 `K` 是正分"**：屏上那一行判词（同类 / 跨类）用它给的例子——
  同带正电、同属非极性、侧链长得像。判词用的是密码子轮那套四分类，读者不用学第二套词汇。
- **第 19–20 页的 PAM 来历**（1-PAM 矩阵、`k` 次幂）只写进了 `BASICS.md` §5.2 的旁注，
  没有做成动画：那是"表怎么算出来的"，屏上讲的是"表怎么用"。

**没取的**：带状比对（第 6–12 页）。它的做法是"只算主对角线附近 ±k 的一条带，`k` 从 1
倍增到够用为止"，确实漂亮，但屏幕上要多一个"带宽在涨"的维度，还得解释"凭什么说这条带
够宽"（`c_match·(n−k−1) + c_indel·2(k+1)` 那个判据）。要做得先想清楚这两件事。
BLOSUM 也没接：它和 PAM 的差别是"数出来的方式"，屏上多一张 20×20 的表只会让人对着两堵
数字墙比较，得不偿失。

### 2.10 第 16 讲：k 均值取了什么

`cluster` 场景取第 22–44 页，也就是"微阵列数据 → 点 → 距离 → k 均值"这条主线：

- **第 23–25 页的"强度矩阵 → 成对距离 → 三维点"**：屏上的点就是"一个基因在两个条件下的
  表达值"，两轴写着"条件 1 / 条件 2"，刻度 0–5 与讲义那张示例图一致。
- **第 26–28 页的同质性与分离性**：讲义先用一张"好聚类"和一张"坏聚类"对照。屏上没有做
  对照图，而是让换 k 时自己显形——三团给 k=2 必然合、给 k=4 必然拆。
- **第 35 页的平方误差**（`d(V,X) = Σ d(v_i,X)² / n`）：屏上右侧那条阶梯画的是它的分子
  （平方误差和 SSE），比均值好读，单调性也一样。
- **第 40 页的 Lloyd 算法**：原样照做——任意摆 k 个中心、归最近、重算均值、重复。屏上把它
  拆成"分配 / 重算"两种动作各占一拍，因为讲义那句"注意这只给出局部最优"要让人亲眼看见。
- **第 45–46 页的 conservative / greedy k-means**：没做。它每轮只搬一个点、且只在总代价
  下降时才搬，拍数由"能改进的移动"决定，和现在的固定两步不是同一条时间轴。

**没取的**：第 47–55 页的团图、corrupted cliques 与 CAST。它们是"先把距离阈值变成一张图、
再找团"的另一条路，屏幕要画的是图而不是散点；而且阈值 θ 本身没有好坏，讲清楚要另开一屏。
层次聚类（第 29–34 页）也没有在这一屏做，但 `tree` 就是它——UPGMA 是 `d_avg`，「规则」按钮里的
单链 / 全链对应 `d_min` / `d_max`。

---

### 2.11 第 13 讲：最短超串取了什么

`sbh` 场景取第 17–33 页这条线：先把"拼回基因组"摊成最短超串（NP-complete），再把点换成
(l−1)-mer、把读串换成边，问题于是变成线性可解的欧拉路径。

- **第 17 页的最短超串**：给定一堆串，求最短的、把它们全包进去的串；幻灯片自己标了
  NP-complete。这是屏幕上"为什么不能直接拼"的全部依据，也写进了讲义第一段。
- **第 19–22 页的 SSP → TSP**：把每条读串当点、按重叠长度连边，找"每点只过一遭"的最长路，
  也就是哈密尔顿路/TSP，同样 NP-complete。**屏幕上没有画这张图**：和下一张图并排，读者会
  以为有两张要读的图；它只在讲义第二段当一句话出现。
- **第 29–31 页的哈密尔顿做法**：`{ATG AGG TGC TCC GTC GGT GCA CAG}` 拼成 `ATGCAGGTCC`；
  `{ATG TGG TGC GTG GGC GCA GCG CGT}` 有两条路，`ATGGCGTGCA` 与 `ATGCGTGGCA`。后一组是
  `sbh-two` 的原样数据，两个答案在测试里钉死。
- **第 32–33 页的欧拉做法**：点 = (l−1)-mer（`{AT, TG, GC, GG, GT, CA, CG}`），边 = l-mer，
  要求每条边走一次。同一张图的两条欧拉路径正好对上上面两个答案——屏上换「走法」按钮走另一条，
  底下的串跟着换。这就是"重复序列让拼装不唯一"的可见证据。
- **第 22 页的 `{ATC, CCA, CAG, TCC, AGT} → ATCCAGT`** 是第一组样例：六点五边的一条直链，
  手算得出来，先让人看清"读串 = 边"。

**没取的**：第 15–16 页的 Sanger 法与打碎基因组的流程（讲义第一段一句带过）；第 23–25 页的
芯片历史与杂交原理（属于设备，不是算法）；第 18 页的近似算法（屏幕上没有"近似"这一维）；
第 28 页"不同序列可以有同一个 spectrum"那句只落在 `sbh-two` 的数据里，没有单独一屏。
测序错误（第 17 页末尾 "does not take into account sequencing errors"）也没进界面：容错要
另一套定义，和 `kmer` 的容错不是一回事。

### 2.12 第 19 讲：三次二十与一次实验（`magic` 屏）

第 19 讲把"为什么三格、为什么二十"讲了三遍：`4³ = 64 ≥ 20`（p.12）；重叠码与组成码各凑出
20（pp.16–20），组成码那 20 就是 `C(6,3)`；逗号自由码也凑出 20（pp.25–31），Golomb 的上界
`(4³ − 4)/3` 还是 20（p.31）。p.32 一句 "`UUU` 编码 Phe" 把三条全推翻——自然码优化的不是
密度，是容错（pp.37–39），这一层正好接住轮盘上 `Leu/Ser/Arg` 各两格。

**屏上取了什么**（七拍，`timeline_len = 7`，不是算法轨迹）：

1. 空表 + 设问——`4 种 / 16 种 / 64 种` 那道数放在旁白，不占画面；
2. 64 个三联体全亮，成为候选；
3. `AAA`、`CCC`、`GGG`、`UUU` 剔掉（p.27：自己拼自己，切在哪都一样）；
4. 剩下 60 个按循环移位分 20 组，每列套一个框（p.28）；
5. 每组留一个，上限 20；旁白给 Golomb 的式子与 408 个极大码（p.31）；
6. poly-U 一击（p.32）；
7. 换成真实密码的着色——同一列三个移位的码字往往编码完全不同的氨基酸（pp.37–39）。

布局是 **20 列 × 3 行**（一列一个移位类），四个自身重复的码字单独一行放在下面，配一句
"周期 1"的说明。**没画**菱形码与组成码：它们的 20 类分法在按字母序排的网格上会散成噪声，
二十种颜色读不出"一类一组"，所以只在讲义里一句话带过。p.40–43 的随机码比较（自然码比
绝大多数随机码更耐错）也没画——那是统计，不是画面。

屏上那 20 个码字是 408 个极大码里挑的一组，刻意避开了三个终止密码子，否则"被选中的行"里
会同时出现"终止"：

```
AAC AAG AAU CAC CAG CAU CUA CUC CUG GAC GAG GAU GCC GCG GUA GUC GUG UUA UUC UUG
```

逐对校验过（`core/magic.rs` 的 `the_listed_set_is_comma_free`）。它**没有**简洁的封闭式
规则——"首位最小""首位 < 次位""有序三元组"等五种写法都到不了 20，最好的一种只有 16 枚；
能凑满的是"按类序贪心 + 换序重启"。所以屏上只说"存在这样一组"，不说"按某条规则必得"。

### 2.13 第 8 讲：共同 motif 取了什么（`motif` 屏）

这一讲先把问题摊开：不知道图案、也不知道位置（pp.18），于是只剩"把窗口的所有搭配都试一遍"
一条路。屏上取的就是这条路的**穷举那一半**，而且只取到"能看见分数"这一步。

- **p.36、p.41 的 profile 与 Score**：把 t 条序列按起点 `s = (s1, …, st)` 对齐、每列数四种
  碱基各几个，`Score(s, DNA)` 是**每列最大计数之和**（p.41 那张 4 行 × 8 列的表就是这个
  意思）。屏幕上的 4 行 × l 列表格、每列把最大的那个数点亮，照的是这两页。
- **p.43–p.45 的 BruteForceMotifSearch**：起点从 `(1,…,1)` 走到 `(n−l+1,…,n−l+1)`，
  组合数 `(n−l+1)^t`，每个组合算一次 `lt`，总复杂度 `O(l·t·n^t)`。**屏上的时间轴就是这段
  伪代码的循环**：一拍一个组合，最后一拍报出最优起点。
- **p.56 的进位写法**：`a = 1, c = 2, g = 3, t = 4`，"就像不写 0 的 4 进制数数"——屏幕上的
  里程表进位（第一条序列变化最快）是同一件事。
- **p.35、p.39 的记号**：`t` 条序列、`n` 每条长度、`l` 图案长度、`s` 起点数组，统计面板直接
  用这四个量（序列 3 · 长度 7 · 窗口 4 · 组合 64）。

**没取的**：

- **pp.19–31 的 Gold Bug 类比**（爱伦·坡的密码、字母与 l-tuple 频次）。它是这一讲最漂亮的
  开场，但那需要另一屏：一段密文 + 一张频次表 + 逐字映射，和 motif 的网格不是同一张画面。
  讲义第一段只用一句话说"位置和图案都不知道"，没有借这个类比。
- **pp.46–55 的 Median String 重述**（Hamming 距离 `dH`、`TotalDistance`、`Score +
  TotalDistance = l·t`、`4^l` 比 `(n−l+1)^t` 小）。它是同一件事换个方向说，屏幕上再摆一份
  只会让"到底在最大化还是最小化"变糊。`kmer` 的讲义里已经有一句"数错几个"的读法。
- **pp.58–67 的搜索树与遍历**（`NextLeaf` / `AllLeaves` / `NextVertex` / DFS）。屏上走的是
  `AllLeaves` 那样的顺序，但**没画树**：这棵树不剪任何东西，画出来只是把同一串组合换个顺序
  走一遍，形状还会和 `digest` 那棵搜索树撞车。真正会剪枝的分支限界（optimistic score）不在
  这一讲里，也就不在屏上。
- **样例规模**：讲义的挑战题是 20 条 600 nt 的序列、`(15,4)` motif（p.12），组合数是
  `586^20`。屏幕用 3 条 7 nt、`l = 4`，因为 `4³ = 64` 刚好能一拍一格走完，而且
  `(n−l+1)^t` 这个数在旁白里一念就懂——讲义要的正是这种"能算清"的小例子（p.43 的文字版
  也是先讲 8 条 1000 nt 有多可怕，再回头教穷举）。

---

### 2.14 第 15 讲：点阵与种子延伸取了什么

`dotplot` 场景只取这一讲里"点阵 → 过滤 → 延伸"这条线，也就是 pp. 6–8 与 pp. 18–19，再加
p. 22 那三行 BLAST 的算法描述：

- **点阵**（p. 6）：两条序列当两轴，短串完全一致处打点。讲义那张 12×15 的图用的是**一个
  碱基**的种子，并特意说明"in this case, one nucleotide"——不是为了省事，而是要让点密到
  只有对角线能看出来。屏幕上 `k = 1` 那一档照抄这个选择，80 个点的噪声是这一屏的开场。
- **对角线**（p. 7）：够长的对角线才表示一段真相似。`MIN_SPAN = 4` 是屏幕上的门槛，不是
  讲义的常数——讲义的例子没有给阈值，它用"above threshold length"一笔带过。
- **延伸**（p. 18）：把一段精确匹配往外扩，允许少量错配，直到扩不动。屏幕把"少量"写死成
  `BUDGET = 2`，用错配计数代替 BLAST 的分数阈值，理由写在 `BASICS.md` §17.5。
- **算法骨架**（p. 22）："keyword search of all words of length w … local alignment
  extension for each found keyword … output all local alignments with score > threshold"。
  `dotplot` 实现的就是这三句，只是把 `w` 摊成「种子」的三档（1/2/3）、把"score above
  threshold"换成"mismatches within budget"。

**没取的**：Landau-Vishkin 的 O(kn) 近似匹配（p. 11）、FASTA 的 `ktup` 与 diag 打分
（p. 12–17）、BLAST 的统计部分（Karlin-Altschul 的 E 值，pp. 26 之后），以及 p. 23 那张
用 BLOSUM62 邻域词表做的种子示例——它需要一张 20×20 的打分表在屏幕上轮转，`matrix` 那屏
已经用它讲别的了。

### 2.15 第二轮通读（2026-11-29）：复核与口径

十九讲又从头过了一遍（逐页标题 + 重点段落）。**§2.5 的判断不变**，但有两点措辞要更准、
一处口径与讲义的公式字面不一致，另有四个教学点当时没进屏——用户随后说"全都做"，四个都落了
地，最后一节记的是它们各自落在哪里。

**两处措辞**（已改进 §2.5 表）

- 第 1 讲不是"只有行政"。后半段是分子生物学主干：中心法则、密码子表、转录与翻译、内含子，
  p. 35 还有**六种读框**与"通常最长的那一个开放读框才是基因"。当时只有 `BASICS.md` 用文字
  讲过读框；现在有独立的 `frames` 屏，正文重写在 `BASICS.md` §0.4。
- 第 3 讲除复杂度与递归，还含 `change` 屏的前身：`USCHANGE`（能整除就整除）→
  `BETTERCHANGE`（推广到任意面额）→ **20 分硬币反例**（40¢：贪心 25+10+5 三枚，最优
  20+20 两枚）。我们屏上那个样例（1/3/5 凑 10）取自第 10 讲 pp. 22–24，两者出处别混。

**一处口径**：讲义 p. 49–50 把仿射罚分写成 `w(k) = h + gk`，长度 1 的一段付 `h + g`；我们
`GapCost::run` 算的是 `open + (k − 1) · extend`，首格就付 `open`。两者数值等价当
`h = open − extend`——屏幕上的"开 3 续 1"对应讲义的 `h = 2, g = 1`，所以拿 PDF 的递推手算
会差一个常数。知道这一层再看 `BASICS.md` §5.1 的三档价目表，就不会以为哪里算错了。

**四个教学点与它们各自落在哪里**

1. **过滤法界**（第 15 讲 pp. 16–19）。要容忍 `k` 个错配，把长 `n` 切成 `k + 1` 段，`k` 个
   错配最多毁掉 `k` 段，所以**至少有一段完全对得上**，种子长度 `l ≤ n / (k + 1)`。`dotplot`
   有"种子长度 × 容错预算"这个旋钮，却没写这条界——它正是"为什么 BLAST 用 11 个字、这里用
   1 个"背后的定理。**已进屏**：`dotplot` 讲义第三段（一行算式），第四段留给旋钮与 BLAST。
2. **中位串的恒等式**（第 8 讲 pp. 46–53）。每一列 `Score + TotalDistance = t`，整张表
   `Score + TotalDistance = l · t`。所以 `motif` 数窗口分数，与"找一条到所有窗口距离和最小
   的串"是同一件事（一求最大、一求最小）。讲义顺势指出：枚举 `4^l` 个模式比枚举
   `(n − l + 1)^t` 组窗口小得多——`motif` 这一屏正好站在大的一边。**已进屏**：恒等式写进
   `motif` 讲义第二段（"每列分数 + 距离等于 t，所以分数最高就是离所有窗口最近的那条串"）；
   "换去枚举候选串"这一层没写，屏上没有这个动作。
3. **六种读框**（第 1 讲 p. 35）。同一条 DNA 三个正向、三个反向共六种读法，通常只有最长的
   开放读框是真基因。`codon` 只演示一个三联体怎么读，没有"换个起点就整段错位"的那一下。
   **已进屏**：新场景 `frames`（`core/frames.rs` + `app/scene/frames.rs`，`BASICS.md` §0.4），
   样例是人 β-珠蛋白基因开头 + `TAA`，第二个样例是同一段分子的反链写法。
4. **SSP → TSP 与欧拉路径的对照**（第 13 讲 pp. 17–22、第 2 讲 p. 24）。同一堆读串，一条路
   是"读串当点、重叠当边"的哈密顿 / TSP（NP-hard，讲义用 `ATC, CCA, CAG, TCC, AGT` 举例），
   另一条是"`(l−1)`-mer 当点、读串当边"的欧拉（线性）。**已进屏**：`sbh` 的控制条上多了
   「顶点」按钮，两张图共用一条时间轴——读串当点时有 n 个点、n−1 条重叠边，同一条走法就成
   了哈密尔顿路。讲义的"最直白的错办法"因此有了画面，不再只是一句话。

## 3. 遗传密码轮（`NHGRI-CODE`）

### 3.1 是什么

美国国家人类基因组研究所（NHGRI）出的那张圆形遗传密码图，把 64 个密码子摊在一个圆上：
三层碱基环加一圈氨基酸，读法是"从圆心向外沿同一条射线"。这张图被大量教科书和课程页
转引，讲义站点内嵌的也是它。

### 3.2 我们取用的

- **四层结构**：内圈 4 格（第 1 碱基）、中圈 16 格（第 2 碱基）、外圈 64 格（第 3 碱基）、
  最外带按氨基酸分段。层数与内三圈的格数照搬；最外带**照原图把同一氨基酸的相邻密码子
  合并成一块**，64 个密码子因此只画 25 段（`Leu`/`Ser`/`Arg`/`Stop` 各被切成两段，
  名字出现两次），段与段之间才画分隔线。
- **字母顺序**：每一圈都按 `U → C → A → G` 顺时针排列，起点在 12 点。这个顺序决定了
  "内圈 `A` 在哪、`AUG` 那条射线指向哪"，改顺序等于换了一张表。
- **外圈排布**：同义密码子挨在一起（`UUU/UUC` 都是 Phe，`UUA/UUG` 都是 Leu），
  所以外圈天然成块——最外带就是按这些块画的。
- **事实性内容**：64 个密码子到 20 种氨基酸加终止的映射，以及 `AUG` 兼作起始。

### 3.3 我们改的

- **配色**：原图是浅底粉彩、一格一色。本项目是深色主题，改成按**化学性质**分五组
  （非极性 / 极性 / 酸性 / 碱性 / 终止）着色，组内再按成员微调明度。这样能看出
  "同一片色块里的密码子常常可以互换"，比一格一色多一层教学信息。
- **字母拼法**：按 mRNA 的 `U` 画（和原图一致），但输入接受 DNA 的 `T`，`--example ATG`
  等价于 `--example AUG`。
- **交互**：原图是静态图。这里用播放键逐圈点亮（第 1 → 第 2 → 第 3 → 氨基酸），
  点任意一圈的扇区直接换那一位碱基；点最外带的一块则跳到**光标所在的那一格**密码子
  （合并后的块含 1～4 个密码子，不取块首）。最外带写三字母代码而不是全名，全名与中文名
  放在右上角的统计面板里：块宽从 1 格到 4 格不等，`Phenylalanine` 这样的长单词放不下。
- **没有做的**：线粒体与其他遗传密码变体、硒代半胱氨酸（`UGA` 的例外读法）、
  读码框与开放阅读框（ORF）扫描。

### 3.4 许可

原图是美国联邦政府的作品，按惯例属公有领域；本仓库仍然**不搬运原图像素**，只用代码
重画结构，正文按自己的理解写。图源页面的链接不写进代码，统一用引用键 `NHGRI-CODE`。

---

## 4. 收藏的 Flash 课件（`FLASH-CODE`）

### 4.1 是什么

*The Genetic Code*，André R. O. Cavalcanti（Princeton）2006 年做的 Flash 7 交互课件：
64 格密码子表按化学性质或 aaRS 分类着色，点任一氨基酸进详情卡，另有 17 套 NCBI 备选
密码表、碱基配对与核苷酸两页。用户手里是 `Genetic_Code[0].swf` 与同名投影器 exe（exe 内
嵌的就是这同一个 SWF，偏移 `987136`、长度 `553656`）。

Flash Player 在 2020 年底停止支持、Win11 已移除，原文件双击打不开；文字数据靠解析 SWF 的
`DefineText` / `DefineFont2` 并按 44 帧时间轴重建得到，图片靠 Ruffle（WASM）+ 无头 Edge
截图得到——SWF 里没有任何位图，结构式与三维模型都是矢量画的。过程与全部数值见
`docs/AMINO-ACIDS.md`，机器可读版 `docs/data/genetic-code.json`，图在
`assets/amino-acids/`（编译时嵌进二进制，密码子场景右上角直接显示）。

### 4.2 我们取用的

- 20 种氨基酸的**分子量、等电点、极性、体积、组成、必需性**，以及化学类别
  （Aliphatic / Aromatic / Imino / Acidic / Neutral / Basic）——比 `AminoAcid` 现有字段细。
  已落进 `core/amino.rs`（`AminoAcid::details`），显示在密码子场景右上角的统计面板里。
- 64 格密码子表与 17 套变体的 64 字符对照，可当 `codon.rs` 的自检数据。
- 界面组织方式：详情卡左侧纯文本、右侧结构式，一张卡一屏，不滚动。

### 4.3 我们没取用的

- **PDB 侧链结构图**：原课件是位图化的矢量原子标注（`O` / `N` / `H2` 逐个摆位），
  重画成本高于收益，暂不做。
- 备选密码表的**动画**（改动格子飞入箭头）与颜色渐变。
- 原文的 aaRS 分类页：与当前十一个场景无衔接。

### 4.4 许可

课件未附开放许可，按个人学习用途解析，不搬运原始素材、不重新分发 SWF；仓库里只存
**数值与表格**，并按 §3.3 的惯例注明出处。

---

## 5. 讲义文本的写法（`MAYER-MULTIMEDIA`、`MUSEUM-LABEL`、`DISTILL-IA`）

### 5.1 为什么单列一节

讲义卡不是论文摘要，也不是科普稿，是贴在展品旁边的说明牌：读者只肯给它几十秒、一百来字，
读不懂就按 `Esc`。这类文本有自己的经验证据，和"把知识写成段落"是两件事。**语域按教材，
不按公众号**（2026-12-05 用户："AI 味实在太重"）：设问自答、拟人对仗、宏大比喻收尾、
"猜猜 / 试试 / 点一下"这类第二人称祈使，是四种被点名的病症，见 `LESSONS.md` §121。§5.4 的三份材料分别管
认知负荷、展签措辞、交互阅读里的自我解释；下面六条是我们从中挑出来、并且真的落进
`scene/<场景>.rs` 的。

**不设固定小节。** 第一版给每屏套了"看什么 / 规则 / 画面怎么读 / 动手试"四个小标题，
结果是简单的屏被撑成和难的一样重，难的那屏又被四个框压得每节只剩一句。现在只分段、不
立标题：查表和两个热身场景两段，表格场景三段，比对和建树四段。段数由内容决定，不由
版式决定。

### 5.2 六条写作规则

| 规则 | 出处 | 落到卡片上 |
| --- | --- | --- |
| 一段只说一件事，先说要紧的；不描述读者已经看见的东西，说它为什么重要 | Powerhouse 展签指南、Getty 导览指南（一件展品 1–3 个要点） | 段数随场景（2–4 段），第一段第一句就给出"这一屏在算什么" |
| 每个记号都要定义：颜色、线型、数字的位置、缩写 | 图注规范（图注必须自足，读者不必回正文找符号） | 颜色、线、数字、描边都要在某一段里交代，但不单独开一节 |
| 删掉与理解无关的修饰；用分段做结构线索 | Mayer 一致性原则（效应量 0.86）、信号原则（0.69） | 不写比喻段子，不介绍历史；用段距分层，不立小标题 |
| 先让读者猜，再给他看结果；问题要聚焦到"为什么这一步" | POE（预测—观察—解释）、自我解释研究、Distill 的"先猜后揭晓" | **只落在课堂动线上，不写进讲义**：预测由讲的人在按 → 之前口头提出，卡上只写陈述句与核对位置（2026-12-05 改；旧写法"末段以先猜开头"是 AI 味的来源之一） |
| 陈述句、术语先行、主动语态 | Mayer 一致性原则、Powerhouse 展签法、教材语域 | 定义、符号、递推、复杂度；不写"你"，不写"这一屏"，不设问答，不给对仗收尾 |
| 有硬上限 | 展签 25–75 词、单屏 ≤100 词 | 单段 ≤100 汉字 / ≤300 字符（英文），测试会拦 |

### 5.3 一份讲义的验收问题

按阅读顺序问，不要求每屏都开四个小标题：

1. **首段**：遮住标题，只读这一段，能不能说出"这一屏在算什么"？
2. **公式**：里面每个符号，是否在出现处或前一段定义过？没定义就是没写完。
3. **画面**：遮住所有文字，只看画面，还有哪个颜色 / 线型 / 数字位置猜不出来？补进任何
   一段都行，不必单开"画面怎么读"。
4. **末段**：有没有给出可核对的结果与核对的位置（哪个数、哪一格、哪个键）？预测是
   课堂动作，不必印在卡上。

### 5.4 出处

- Mayer, R. E. *Multimedia Learning*, 2nd ed., Cambridge University Press, 2009。十二条原则
  与 2021 年效应量汇总见 [National University 的综述](https://www.nu.edu/blog/multimedia-design-principles/)
  与 [中文逐条整理](https://www.coursebox.ai/zh/blog/mei-er-si-duo-mei-ti-xue-xi-ren-zhi-li-lun)
  （一致性 0.86、信号 0.69、空间邻近 0.82、分段 0.67）。
- Powerhouse Museum, *Write and produce your exhibition labels*：单屏不超过约 100 词、
  先具体后一般、主动语态、解释术语。
  <https://d55epuxr7x6s9.cloudfront.net/maas.museum/uploads/2018/06/How-to-write-and-produce-your-exhibition-labels.pdf>
- J. Paul Getty Museum, *Quick Guide to Adult Audience Interpretive Materials*：一件展品 1–3 个
  要点、从可见细节写起。 <http://www.getty.edu/education/museum_educators/downloads/aaim_quickguide.pdf>
- Hohman, Conlen, Heer, Chau, *Communicating with Interactive Articles*, Distill, 2020：
  "先猜后揭晓"、自我解释、details-on-demand。 <https://distill.pub/2020/communicating-with-interactive-articles/>
- 图注自足与符号定义：[Wordvice 的 17 条](https://blog.wordvice.com.tw?p=923/)、
  [FigureCheck 的图注结构](https://figurecheck.app/science/scientific-figure-caption-examples)。
- POE（预测—观察—解释）在课堂上的用法：见各地教研室的经验文章，例如
  <http://www.sxjybk.com/2020/0421/22476.html>。

---

## 6. 引用键

代码与文档里需要指到出处时用这些键，别写裸 URL：

| 键 | 指向 | 出现在 |
| --- | --- | --- |
| `POPNOTES` | 讲义站点首页 | 本文、`BASICS.md` |
| `POP-DP` | 讲义的 DP 递推一节的相对路径 `/inexact-alignment/inexact-alignment-calculation-with-dynamic-programming` | `crates/helixplay-core/src/align.rs` 顶部注释 |
| `POP-SCORE` | `/inexact-alignment/from-edit-distance-to-alignment-scores` | `crates/helixplay-core/src/score.rs` |
| `POP-CLUSTER` | `/data-clustering/hierarchical-clustering` | `crates/helixplay-core/src/tree.rs` |
| `LOPRESTI-L10` | Lopresti 的 Lecture 10（见 §2） | `crates/helixplay-core/src/change.rs`、`src/tour.rs` |
| `LOPRESTI-L18` | Lopresti 的 Lecture 18，RNA 折叠部分（见 §2.6） | `crates/helixplay-core/src/rna.rs`、`docs/BASICS.md` §10 |
| `LOPRESTI-L7` | Lopresti 的 Lecture 7，部分酶切图谱（见 §2.7） | `crates/helixplay-core/src/digest.rs`、`docs/BASICS.md` §11 |
| `LOPRESTI-L9` | Lopresti 的 Lecture 9，反转排序与断点（见 §2.8） | `crates/helixplay-core/src/reversal.rs`、`docs/BASICS.md` §12 |
| `LOPRESTI-L11` | Lopresti 的 Lecture 11，替换矩阵那张 PAM250 表（见 §2.9） | `crates/helixplay-core/src/matrix.rs`、`docs/BASICS.md` §5.2 |
| `LOPRESTI-L16` | Lopresti 的 Lecture 16，Lloyd 的 k 均值与平方误差（见 §2.10） | `crates/helixplay-core/src/cluster.rs`、`docs/BASICS.md` §13 |
| `LOPRESTI-L8` | Lopresti 的 Lecture 8，motif 的 profile、Score 与穷举（见 §2.13） | `crates/helixplay-core/src/motif.rs`、`docs/BASICS.md` §16 |
| `NHGRI-CODE` | NHGRI 的遗传密码轮（见 §3） | `crates/helixplay-core/src/codon.rs`、`app/scene/codon.rs` |
| `FLASH-CODE` | Cavalcanti 的 Flash 课件（见 §4） | `docs/AMINO-ACIDS.md`、`docs/data/genetic-code.json` |
| `MAYER-MULTIMEDIA` | Mayer 的多媒体学习原则（见 §5.4） | 各 `app/scene/<场景>.rs` 的 `HANDOUT_n` 与统计/旁白文案 |
| `MUSEUM-LABEL` | Powerhouse / Getty 的展签写法（见 §5.4） | `docs/LESSONS.md`、`scene/mod.rs` 的讲义长度测试 |
| `DISTILL-IA` | Distill 的交互式文章综述（见 §5.4） | 讲义"动手试"段的"先猜"写法 |
| `POA-POST` | Simpson Lab 的 POA 博文（见 §8） | `crates/helixplay-core/src/poa.rs`、`docs/BASICS.md` §18 |
| `PGR-KMER` | 作者本人的 `pgr` 项目，k-mer 频谱与 GenomeScope（见 §9） | `crates/helixplay-core/src/spectrum.rs`、`docs/BASICS.md` §19–§20 |
| `NWR` | 作者本人的 `nwr` 项目，分类树的遍历与查询（见 §10） | `crates/helixplay-core/src/taxonomy.rs`、`docs/BASICS.md` §21 |
| `PGR-SKETCH` | 同一个 `pgr` 里的 `dist` 命令族，FracMinHash 与 Mash 距离（见 §11） | `crates/helixplay-core/src/sketch.rs`、`docs/BASICS.md` §22 |
| `PGR-CHAIN` | 同一个 `pgr` 里的 `chain` 命令族，把命中块串成链（见 §12） | `crates/helixplay-core/src/chain.rs`、`docs/BASICS.md` §23 |
| `PGR-WAVE` | 同一个 `pgr` 里的波前模块（`libs/pgi/wave.rs`），按编辑次数推进的比对（见 §13） | `crates/helixplay-core/src/wave.rs`、`docs/BASICS.md` §24 |
| `JONES-FITCH` | Jones & Pevzner 第 10 章的最大简约（最大简约、Fitch 两遍），见 §15 | `crates/helixplay-core/src/fitch.rs`、`docs/BASICS.md` §26 |
| `JONES-HMM` | Jones & Pevzner 第 11 章，隐马尔可夫、公平赌场与 CpG 岛（见 §14） | `crates/helixplay-core/src/hmm.rs`、`docs/BASICS.md` §25 |
| `DURBIN-HMM` | Durbin et al. 的赌场例子，HMM 的通行讲法（见 §14.4） | `docs/BASICS.md` §25 |
| `CPG-1987` | Gardiner-Garden & Frommer 的 CpG 岛判据（见 §14.4） | `crates/helixplay-core/src/hmm.rs` 的发射概率 |
| `KARLIN-BLAST` | Karlin & Altschul (1990) 与 Altschul et al. (1990)：E 值与 BLAST（见 §16） | `crates/helixplay-core/src/evalue.rs`、`docs/BASICS.md` §27 |
| `GELFAND-SPLICE` | Gelfand, Mironov & Pevzner (1996)：带剪接约束的比对（见 §17） | `crates/helixplay-core/src/splice.rs`、`docs/BASICS.md` §28 |
| `BREATHNACH-1981` | Breathnach & Chambon (1981)：`GT`…`AG` 规则（见 §17.4） | `crates/helixplay-core/src/splice.rs` 的 `sites()` |
| `GENEWISE` | Birney & Durbin (1997)、Birney et al. (2004)：GeneWise 与它的 DP 编译器（见 §17.4） | 同上，未搬 |
| `BURROWS-WHEELER` | Burrows & Wheeler (1994)：块排序变换与反变换（见 §18） | `crates/helixplay-core/src/bwt.rs`、`docs/BASICS.md` §29 |
| `FERRAGINA-MANZINI` | Ferragina & Manzini (2000, 2005)：FM-index、`Occ` + `C` 的后向搜索（见 §18.4） | `Index::search()` 与屏上的两个计数 |
| `BWA` | Li & Durbin (2009)：BWT 索引在测序里的实际用法，`kmer` 与 BWT 的分界（见 §18.4） | 未搬；判断依据 |
| `UCSC-NET` | Schwartz et al. (2003)、Kent et al. (2003)：chain/net 两级结构（见 §19） | `crates/helixplay-core/src/net.rs`、`docs/BASICS.md` §30 |
| `NET-FORMAT` | UCSC "Net Format"：`fill` / `gap` 的字段与缩进规则（见 §19.4） | 缩进树由 `trace net --steps` 打印 |
| `RSEM` | Li & Dewey (2011)：RSEM、EM 与 θ/τ 的换算（见 §20） | `crates/helixplay-core/src/quant.rs`、`docs/BASICS.md` §31 |
| `EM-1977` | Dempster, Laird & Rubin (1977)：EM 算法本身（见 §20.4） | `crates/helixplay-core/src/quant.rs` 顶部注释 |
| `WHATSHAP` | Patterson et al. (2015)：定相、MEC 与覆盖度作参数的 DP（见 §21.4） | `crates/helixplay-core/src/phase.rs` 顶部注释、`docs/BASICS.md` §32 |
| `MEC-2001` | Lancia et al. (2001)：MEC 的提出与 NP 困难性（见 §21.3） | 同上，只在讲义里提一句 |
| `PHRED-1998` | Ewing & Green (1998)：Phred 的质量分与错误概率（见 §22.4） | `crates/helixplay-core/src/phred.rs` 顶部注释、`docs/BASICS.md` §33 |
| `LI-2011` | Li (2011)：位点模型与 `QUAL`，`samtools`/`bcftools` 的依据（见 §22.4） | 同上，`q_score` 与四个后验 |
| `HENIKOFF-1992` | Henikoff & Henikoff (1992)：BLOSUM 的计数与 `2·log2` 取分（见 §23.4） | `crates/helixplay-core/src/blosum.rs` 顶部注释、`docs/BASICS.md` §34 |
| `DAYHOFF-1978` | Dayhoff, Schwartz & Orcutt (1978)：PAM 的"1% 分歧自乘"那套（见 §23.4，屏上不做） | `docs/BASICS.md` §34.4、`docs/PLAN.md` §5 |
| `LANDER-1988` | Lander & Waterman (1988)：随机克隆的覆盖度与 `e^-c`（见 §24.4） | `crates/helixplay-core/src/cover.rs` 顶部注释、`docs/BASICS.md` §35 |
| `BENJAMINI-1995` | Benjamini & Hochberg (1995)：FDR 与升线程序 `k·α/m`（见 §25.4） | `crates/helixplay-core/src/fdr.rs` 顶部注释、`docs/BASICS.md` §36 |
| `NEI-1986` | Nei & Gojobori (1986)：同义位点数法、路径平均、`dN/dS`（见 §26.4） | `crates/helixplay-core/src/dnds.rs` 顶部注释、`docs/BASICS.md` §37 |
| `NEI-1973` | Nei (1973)：`Ht` / `Hs` 与 `Gst = (Ht − Hs) / Ht`（见 §27.4） | `crates/helixplay-core/src/fst.rs` 顶部注释、`docs/BASICS.md` §38 |
| `WRIGHT-1949` | Wright (1949)：`Fst` 的方差定义（见 §27.4） | 未落地：屏上算的是 Nei 的 `Gst`，两点群体双等位时两者同值 |
| `WRIGHT-1978` | Wright (1978)：0–0.05 很小 / 0.05–0.15 中等 / 0.15–0.25 很大 / 0.25 以上极大（见 §27.4） | 只在 `fst.rs` 注释里点了一句，屏上不引这套档 |
| `HEDRICK-2005` | Hedrick (2005)：`Fst` 的上限 `(K−1)(1−Hs)/(K−1+Hs)`（见 §27.4） | `fst.rs` 的 `Summary::ceiling()` |
| `JOST-2008` | Jost (2008)：`Gst` 随 `Hs` 变小、不衡量分化（见 §27.4） | 讲义与屏下那句 note，未搬成屏上的数 |
| `MEIRMANS-2011` | Meirmans & Hedrick (2011)：`Fst` / `F'st` / `D` 的综述（见 §27.4） | 同上，只在文档里引 |
| `WEIR-1984` | Weir & Cockerham (1984)：修样本量的 `θ`（见 §27.4） | 不做，理由写在 §27.3 |

---

## 7. 加一份新参考时

1. 在开头的表格里加一行：来源、许可、形式、给了我们什么。
2. 在对应小节的映射表里写清"哪一章 → 哪个场景 / 哪段文档 → 取用了什么"。
3. 与来源不一致的地方单独写一节，并说明为什么。
4. 全文不入库；需要时放 `ref/<来源>/`（`/ref` 已在 `.gitignore` 里），并在正文里写清命名
   规则与重抓方式，像 §2.5 那样——副本可能被清掉，地址和文件名得留在仓库里。

---

## 8. 部分顺序比对（`POA-POST`）

### 8.1 是什么

Jared Simpson 的博文 *Understanding Partial Order Alignment for Multiple Sequence Alignment*
（2015-05-01，`simpsonlab.github.io`）。讲 nanopolish 调 poaV2 做 read 纠错时用到的
部分顺序比对：为什么不把多序列比对压平成两条字符串，而是把已有序列画成一张图，然后
把新 read 比到这张图上。带一张图、一段伪代码和一份 Python 实现。

博文没有许可声明，按个人学习用途引用；正文不入库，离线副本放 `ref/simpsonlab-poa/`。

### 8.2 我们取用的

- **压平的歧义**：`CCGCTTTTCCGC` / `CCGCAAAACCGC` 这一对，文章说"同一条路径有几十种
  写法，选哪种取决于空位价目"。这是 `poa-runs` 的原样数据，也是这一屏的入口：屏上
  `ties 70` 是代码数出来的，不是抄来的（算式见 §8.4）。
- **图的三条性质**：节点是一个碱基；一个节点可以有**多个前驱**；有向无环，不许绕回。
  讲义第二段就是这三句，`poa-third` 的首帧就摆着一个双前驱节点。
- **图上 DP 只有两处变了**：斜（对齐）与左（跳过图里的节点，文章叫 insert）要遍历所有
  前驱，  上（跳过查询里的碱基）仍然只有一个邻居。这是 `poa::align` 里唯一的不对称，
  也是讲义第三段；文章在这三种移动里点明"只跳过查询的碱基那一种不变"。
- **先拓扑排序**：节点没有固有顺序，得先排出一个"每个节点都在其所有前驱之后"的序，
  才能按列填表。文章说 Kahn 与重复 DFS 都行；我们用 Kahn，`BinaryHeap<Reverse<usize>>`
  让小索引先出队，序是确定的（截图可复现）。
- **写回**：对上的碱基字母相同就复用节点，否则新建；每步连一条边，边记"哪些序列走过"。
  边的权因此等于走过它的序列数，屏上第三幕的橙色边与数字就是它。
- **文章的 `CGCTTAT` + `CGATTACG`** 我们照着重算过一遍，确认递推给出的对齐是
  `CGATTACG / CGCTTAT-`（与文章一致），但**没有**做成样例：这条数据在 `+1/−3/−1`
  下只有一条最优路径，屏上无事可看。样例换成 `poa-third`（两条已排好的 read，再加第三条）。

### 8.3 我们加的

**第四幕：共识。** 文章写到"图建好、边上记着谁走过"就停了，没讲怎么从图里取出一条序列。
我们按 POA 一贯的定义做：每个节点选**最大权的入边**，从起点走到终点的最大累计分就是
最大权路径——也就是走过它的序列最多的那条碱基序列（`heaviest_path`，三十来行）。
屏上末幕把它画在节点下方，权重和写成一行"共识 CCGCTTTTCCGC · 19"。

**四段式时间轴**：填表 → 回溯 → 写入 → 共识，四幕共用一条 `Playback` 时钟，
`Demo::phase` 按 `cells` / `walk` / `inserts` 的长度切段。

### 8.4 与文章不一致的地方

- **并列最优的条数**：文章写的是 "8 choose 4 = 105"，但 C(8,4) 是 **70**。屏上的 `ties 70`
  是 `poa::build` 枚举出来的（价目 `+1/−3/−1`，分母相同只比分子），测试
  `the_article_pair_has_seventy_optimal_alignments` 钉住这个数。别按文章把它改成 105。
- **两个移动的名字**：文章用 align / insert（站在查询的角度看"插入"）；我们的
  `Move::Align` / `Move::GapInGraph` / `Move::GapInQuery` 名字跟着表的两个轴走
  （行 = 图，列 = 查询），因为屏上要能一眼看出"哪一边多了空位"。递推是同一件事。

### 8.5 重抓

```sh
mkdir -p ref/simpsonlab-poa
curl -sL https://simpsonlab.github.io/2015/05/01/understanding-poa/ \
  -o ref/simpsonlab-poa/post.html
```

正文去掉标签后存成 `ref/simpsonlab-poa/post.txt`（`ref/README.md` 里记了抽法）。

---

## 9. k-mer 频谱与基因组大小（`PGR-KMER`）

### 9.1 是什么

`pgr`（Practical Genome Refiner）是同一位作者的另一个项目，命令行工具箱，MIT 协议。它处理
序列、比对、泛基因组，其中 `src/libs/kmer/` 这一块负责 k-mer 计数与频谱估计：canonical
计数表（`.pkt`）、FastK 兼容的 `.hist` 直方图、基因组大小与覆盖度的快速估计、以及
GenomeScope 那套负二项混合拟合。

这两屏不是照搬它的命令，而是取它背后的模型——**一张 k-mer 计数直方图，横轴是出现次数、
纵轴是有多少种 k-mer，基因组大小写在峰的位置上**。两屏共用一个模型文件：单倍体那屏把
`hetero` 固定成 0、重复只有 2%，于是图上只剩错误堆与全深峰，先把"谷在哪儿、除以谁"讲完；
二倍体那屏再打开杂合与重复。模型本身不知道有几屏。

### 9.2 我们取用的

- **直方图的语义**：`Histogram::hist[i-1]` = 出现 `i` 次的 k-mer 种数（`libs/kmer/hist.rs`）。
  屏上 `Spectrum::bins` 是同一件事，只是箱数从 32767 缩到 120。
- **用峰位当覆盖度**：`GenomeEstimate` 的 `genome_size = total_kmers / peak_cov`，且
  `peak_cov` 要"跳过主导直方图的错误 k-mer"（`estimate()` 的注释原话）。屏上三根候选线
  里只有 `Guess::Peak` 这么做，另外两根就是为了错给你看。
- **混合模型的形状**：GenomeScope 把直方图拆成错误、杂合（λ/2）、纯合（λ）、重复（2λ）
  几个成分的负二项混合（`genomescope.rs` 的 `ModelParams`：`kmercov`、`d`、`bias`、`r1`）。
  屏上的 `add_negative_binomial` / `add_error_pile` 是同一套形状的解析版。
- **负二项的方差**：`σ² = μ + μ²/r`，`bias` 越大越接近泊松。屏上 `Params::bias` 直接用它，
  这也解释了为什么峰宽约 `√λ`、杂合峰在 h 小时立不起来（`BASICS.md` §20.4）。

### 9.3 我们加的

- **不抽样，直接算概率质量**。pgr 是从 reads 数出来的；屏上没有 reads，所以按参数算负二项
  的 PMF 再按成分加权。好处是按钮一按图立刻重画，且同参数同输出（测试可钉）；代价是它
  不是"数"出来的，屏上**不给杂合度数值**。
- **单倍体那屏的深度下限是 25 倍**，二倍体那屏是 10 倍。这不是口味：谷能不能看见取决于
  错误堆比峰的左坡高多少，20 倍时两者只差不到一倍，在对数轴上是一条平的 U，标出来的"谷"
  就成了指着空气的旗子。二倍体的左半边另有杂合肩可读，所以可以更浅。
- **三条候选线并排**。pgr 只输出一个估计；屏上把"平均覆盖度""最高柱""峰位"三个分母
  同时画出来，让前两个错在哪里一眼可见。
- **错误堆从一个物理量推出来**。屏上错误 k-mer 的种数是 `ε·λ·(G−k+1)·k`：一个碱基读错，
  跨过它的 k 个窗口一起作废。早期版本写的是"错误种数 = 0.6 × 位置数"，那是我为了把左边
  那根柱子调到"看起来像"而凑的常数，既不是错误率，也不随深度变——深度拨到 45 倍它还是
  那么高，而真实的错误堆会跟着长。现在 ε 是滑块，深度加深它自动变高。
- **峰位取峰顶抛物线的顶点**，不是最大那一格的编号。负二项的众数比均值小 `(r−1)/r`，
  再取整又丢一格；15 倍时一格就是 6.7%，所以整数列号会把同一个基因组算出偏大 5%。
- **这两屏不播放**。`pgr` 算完就把表打出来，没有"过程"可演；屏上的直方图同理，柱子同时成立，
  第一帧就是整张图，读者动的是三个滑块（判据见 `LESSONS.md` §25）。第一版照着其余场景做了
  74 拍的扫描，用户当场否掉。

### 9.4 与 pgr 不一致的地方

- **不做拟合**。pgr 的 `genomescope.rs` 是 Levenberg–Marquardt 迭代 + 负二项，能同时解出
  重复率、杂合度、测序偏差与基因组大小。屏上只用解析混合造曲线，一个参数都不拟合，
  所以"杂合度"只标位置、不给数。想读那个数，去用真正的 GenomeScope 或 pgr。
  反过来也一样：pgr 从直方图反解参数，屏上是从参数正算直方图，所以它能做到"峰位当分母
  只差百分之几"（拟合出 `kmercov` 再除），屏上只差 0.5%–4%。
- **箱数**。`pgr` 写 FastK 的定长 32767 箱（`HIST_FILE_LEN = 28 + 32767 × 8`），屏上只有
  120 列，因为一屏要能看清每一根柱子。
- **样例参数是挑过的**。5 Mb、30 倍、三成重复、1% 杂合：为了让"重复的肩"能看见而抬高了
  重复率（细菌通常只有几个百分点）。讲义里说的数字都从这套参数算出来，不是实测值。

### 9.5 出处

- 项目：`pgr`（`Cargo.toml` 写的是 `authors = ["wang-q"]`，与 helixplay 同一位作者），MIT 协议。
- 相关模块：`src/libs/kmer/{hist,genomescope,nbinom,count,estimate}.rs`、`src/cmd_pgr/kmer/`。
- 方法出处：Vurture et al., *GenomeScope: Fast reference-free genome profiling from short
  reads*, Bioinformatics 2017；FastK / Histex 的直方图约定。

---

## 10. 分类树（`NWR`）

### 10.1 是什么

`nwr`（与 helixplay、`pgr` 同一位作者）是一个围着 NCBI Taxonomy 转的命令行工具：`download`
拉 dump，`txdb` 建 SQLite 表，`get lineage` 打印一个名字到根的一串节点，`common` 求几个名字的
共同祖先，`member` / `restrict` 在一棵子树里筛序列，`abbr` 给每个名字一个全局唯一的缩写。
它回答的正是这一屏要教的问题：**树不在你手里，你怎么在里面走**。

### 10.2 我们取用的

- **单父指针的存法**：`node(tax_id, parent_tax_id, rank, division_id, comment)`，一张表一棵树。
  `core/taxonomy.rs` 的 `Taxon { name, rank, parent }` 就是这一行的三列，`NODES` 按"父在子前"
  排，于是不用建 children 数组也不用递归。
- **lineage**：从物种往上走 parent 到根。`trace.rs` 的第一幕逐格点亮的就是它；`nwr` 用递归
  CTE 走同一件事。
- **最近共同祖先**：`nwr` 把几条 lineage 建成一棵 phylotree、`compress()` 掉单孩子节点、
  再 `to_newick()`，共同的根就是答案。屏上换了写法但用同一个判据——一片叶第一次**落到已经
  上屏的爬升链**上的那个节点，就是它和主角的共同祖先。
- **子树过滤**：`member` / `restrict` 取"某个节点以下的所有叶子"。屏上反过来用：先给定叶集，
  只留它们的路径并集（`Trace::kept`，41 个节点留 38 个），这正是"一次查询"的形状。
- **名字回退**：`get_tax_id` 在整名对不上时剥掉 ` sp.` / ` sp.` 与 `nom. inval.` 再试一次，
  而 `cf.` / `aff.` 故意不剥——它们表示"疑似 / 亲近"，剥掉就把不确定说成了确定（`BASICS.md`
  §21.5）。

### 10.3 我们改的、没搬的

- **数据手写，不接 dump**。屏上 41 个节点覆盖细菌一支、植物一支、后口动物两支，够画"三次
  汇合"就停。真实库两百多万节点，搬进来只会变成一张看不动的图。
- **SQL 换成内存**。`nwr` 的价值有一半在"这条查询在库里怎么写才不慢"（CTE、索引、批次），
  这一点屏上没有对应物：没有数据库，也没有性能可看。搬的是**查询的形状**，不是实现。
- **工程脚手架不搬**：`download` / `txdb` / `ardb` / `seqdb` / `template` / `kb` 这些子命令与
  分类学教学无关，一屏也放不下。
- **加了 nwr 没有的东西**：逐拍的回放（爬升、汇合、横切、剪枝四幕）、按 rank 横切的尺、以及
  "收掉一段链"这个动作本身。`nwr` 的 `compress()` 是一步到位的，屏幕上把它拆成九拍，因为
  "纸上那棵树被剪过"正是初学者最容易误解的地方。

### 10.4 出处

- 项目：`nwr`（作者本人的仓库，未声明许可，按个人参考引用）。
- 相关模块：`src/libs/taxonomy.rs`（`get_lineage`、`get_tax_id` 与名字回退）、`src/libs/abbr.rs`、
  `src/cmd_nwr/{common,member,restrict}.rs`（子树压缩与过滤）。
- 数据形状：NCBI Taxonomy 的 `nodes.dmp`（`tax_id | parent tax id | rank | ...`）。

---

## 11. sketch 距离（`PGR-SKETCH`）

### 11.1 是什么

同一个 `pgr` 里的另一半：`dist` 命令族（`mash` / `frac` / `mini`）用 k-mer 集合估两条序列的
距离，一次比对都不做。三套采样方式各有一个子命令——`frac` 是 FracMinHash（每个 k-mer 独立
以 1/scale 的概率保留，无偏），`mini` 是 minimizer（每个窗口取哈希最小的那个，快但有偏），
`mash` 是经典 Mash 的 bottom-sketch。三条命令输出同一个格式：距离、Jaccard、containment。

这一屏搬的是 **FracMinHash 那一条**，因为它是三者里唯一能讲"为什么可比"的：阈值是哈希函数
的性质，不是序列的性质，所以两条序列留下的子集来自同一把尺子。

### 11.2 我们取用的

- **距离公式**：`mash_distance(jaccard, k) = -ln(2j/(1+j)) / k`，与 `src/libs/hash.rs` 同一行
  式子，连 `min(1.0)` 的截断也照抄——小 k、弱重叠时原式会越过 1，距离大于 1 没有意义。
- **抽样语义**：`hash < u64::MAX / scale`，也就是"哈希分位小于 1/scale"。屏上的阈值线画的
  就是这个分位，`SCALES` 是 32 / 16 / 8 / 4 / 1。
- **canonical k-mer**：正链与反链取字典序小的那个再哈希，`pgr` 的 `--hasher mod` 就是这个
  意思。屏上三条序列都是正链，但代码照样取 canonical，否则同一条链从两个方向读会算出两堆
  不同的 k-mer。
- **Jaccard 与 containment 的分工**：`SetDistances` 里两个都算了。屏上只用 Jaccard：
  containment 回答的是"这一条被那一条包含多少"，在小片段上容易被长序列带偏。
- **无偏与有偏的分界**：`mini` 的 `--help` 自己写着 "minimizer Jaccard estimates are biased
  and inconsistent (Belbasi et al. 2022)"，建议只用来粗筛。这一句是 §22.3 整段的依据。

### 11.3 我们改的、没搬的

- **数据手写**：三条 300 bp 序列由固定种子生成，真值（0.9700 / 0.8800 / 0.8567）是造它们时
  的替换数，不是量出来的。真实基因组几百万个 k-mer，屏上放不下也画不出。
- **抽样率压了三十倍**：`pgr` 默认 `--scale 1000`，屏上用 32 到 1。300 bp 只切得出 289 个
  k-mer，1/1000 会一个点都不剩；把 1/32 到 1 走一遍，同样的"抽得少就跳"照样看得见。
- **哈希函数自己写**：`pgr` 用 `rapidhash` / `fxhash` / `murmur3` 三选一，`helixplay` 不能加
  依赖，所以是 FNV-1a 加一段 splitmix64 终混（`sketch::hash`）。均匀性够用——阈值抽样只要求
  哈希在 `[0, 1)` 上铺平，不要求密码学强度。
- **没搬的**：`--ci` 的 95% 置信区间（`ani_ci_from_jaccard`，Hera et al. 2023）、`.msh` sketch
  文件格式、按文件并行、`--merge` 的集合合并、蛋白质模式、`hv.rs` 的超向量近似。

### 11.4 出处

- 项目：`pgr`（作者本人的仓库，MIT）。
- 相关模块：`src/libs/hash.rs`（`mash_distance` / `set_distances` / `ani_ci_from_jaccard`）、
  `src/cmd_pgr/dist/{common,frac,mini}.rs`。
- 方法出处：Ondov et al., *Mash: fast genome and metagenome distance estimation using
  MinHash*, Genome Biology 2016；Irber et al., *lightweight FracMinHash sketching*, 2022；
  Belbasi et al., 2022（minimizer 的偏）。

---

## 12. 链化（`PGR-CHAIN`）

### 12.1 是什么

`pgr` 里接在种子后面的那一步。前面的步骤（点阵、k-mer 索引）交出一堆**命中块**——每块知道
自己在两条序列上的起止位置；这一步决定哪些块属于同一条同源区、按什么顺序走。`chain` 命令族
里，`chain_psl` 把 PSL 的块读出来，`chain_blocks`（`libs/chain/connect.rs`）求出总分最高的
若干条链，`stitch_chains` 把相邻的链拼起来，`sort_chains` 按分数重排。它照着 UCSC 的
`axtChain` 写：同样的块分、同样的间隙价、同样的剥链顺序，产出的 `.chain` 文件与 `axtChain`
通用。

这一屏搬的是 `chain_blocks` 的核心一句：**一条链的总分 = 这一块的分 + 前驱那条链的总分 −
接上去的间隙价**。它不是贪心——选谁当前驱，看的是"走到这儿为止谁最赚"，不是"谁分高"。

### 12.2 我们取用的

- **"严格向后"**：`ChainableBlock { t_start, t_end, q_start, q_end, score }`，能接上的条件是
  前一块的 `t_end <= next.t_start` 且 `q_end <= next.q_start`（两条轴都不许回头）。
  `core/chain.rs` 的 `Block::precedes` 就是这一个判据，`gap_to` 返回两轴各要跳过的碱基数之和。
- **递推**：`total = block.score + max(pred.total − gap)`，只有 `total > block.score`（比
  自己单干更赚）时才认这个前驱。`chain_pass` 逐块枚举全部可行前驱，`Step::candidates` 把
  候选与各自的总分都留着——屏幕第三幕列的正是这张表（`D` 的候选是 `C+46 E−5 B−8 A−56`）。
- **剥链**：把每一块按总分从高到低排一遍，沿 `best_pred` 往回走，走过的打 `hit`，于是同一
  块不会被两条链共用；走出来的链若总分为负就丢掉。`peel` 照这个顺序剥两条：主链 `A B C D`
  （净 46），第二条 `E F`（净 29）。
- **间隙按数量级插值**：`GapCalc` 不是线性的。`loose` 那张表的锚点是
  `1, 2, 3, 11, 111, 2111, 12111, …` 格，对应 `325, 360, 400, 450, 600, 1100, 3600, …` 分，
  中间线性插值——**一格很贵、一百一十一格不算贵**。"一段同源区内部的小缺失不该把整条链
  拆掉"就是这张表在算法里的表达（屏上没有搬，见 `BASICS.md` §23.4）。
- **两轴同时空更贵**：`b_gap` 在位置 1 是 625 而不是 325。同时空两条轴意味着这一段两边都
  不像，那更可能是两次独立的插入，而不是"某一条序列里少了一段"。

### 12.3 我们改的、没搬的

- **价目换成一分一碱基**。`GapCalc` 的两张表是给长基因组调的（一块 5 kb 的命中值几千分，
  一处 10 kb 的间隙要 1100 分），搬进 120×120 的演示格会变成"任何间隙都付不起"，屏幕上就
  没有两条可比的路。改成一块一分、空一格一分之后，`E` 那块横着跳 44 格正好是"挣 39、付 44、
  净 −5"——判据还在，单位换了（那段算术在 `BASICS.md` §23.2）。
- **没有重叠**。真实块会互相压一段（同一段序列既算进 A 又算进 B），`axtChain` 用
  `chainRemovePartialOverlaps` → `chainMergeAbutting` → `chainCalcScore` 三步削掉，`pgr` 的
  `clean_input_overlaps` / `trim_overlaps` / `merge_abutting_blocks` 是同一套。样例里的七块
  互不相交，这一整套都没搬，`Chain::price` 因此也不必按覆盖率折算。
- **KD 树换成两重循环**。`pgr` 用 KD 树找可行前驱（几百万块时必需），屏上只有七块，两重
  循环直接枚举反而更好读，而且候选能全列出来——这正是这一屏要教的东西。
- **只剥两条链**。真实运行会一直剥到分数为负为止，一条查询对目标可以有很多条链。屏上第二
  条就够讲"重复带自己成一条链"，再多会盖住主对角线。
- **没搬的**：`.chain` 文件的读写（`record.rs`）、`stitch_chains` 的拼链、`anti_repeat` 的
  重复序列过滤、`pre_net` 的 haplotype 预处理、以及块分按替换矩阵算（`calc_block_score` 读
  真实序列查 HOXD55 矩阵）——屏上的块是"完全相同的片段"，一分一碱基就是它的上限。

### 12.4 出处

- 项目：`pgr`（作者本人的仓库，MIT）。
- 相关模块：`src/libs/chain/connect.rs`（`chain_blocks` / `clean_input_overlaps` /
  `calc_block_score`）、`src/libs/ds/gap_calc.rs`（`GapCalc::loose` / `medium`）、
  `src/libs/ds/kdtree.rs`（`best_predecessor`）、`src/libs/chain/sort.rs`。
- 方法出处：UCSC `axtChain`（`chainConnect.c` 的 `chainConnectCost`、`gapCalcFromSize` 的
  插值表）、Kent et al. 2003 的 BLAT / axtChain 工作流。

---

## 13. 波前（`PGR-WAVE`）

### 13.1 是什么

`pgr` 在做种子延伸时用的比对器。它不在整张表上从头 DP，而是从一个**锚点**出发，按"已经
付了几次编辑"一圈圈往外推：第 `d` 圈（wave）只处理付得起 `d` 次编辑的对角线，每条对角线
只记一个"走得最远的点" `V[k]`。这就是 Myers 的波前（wavefront），也是 WFA 那一族算法的
核心。文件头写得很清楚：`ported from FastGA align.c forward_wave`。

`pgr` 的用法是**双向**的：从锚点向右推一次（`forward_wave`），在镜像序列上再推一次当作
反向，两个结果在中点接起来，得到一段局部比对；随后用 Myers 的分治（`split_nd` /
`dandc_nd`）在两端之间补出精确的编辑脚本。

这一屏搬的只有单向那一半，但搬全了它的三件事：**三支更新**、**匹配蛇**、**逐波回溯**。

### 13.2 我们取用的

- **`V[k]` 与 `c` 编码**。`pgr` 存的是 `c = 2x − k`（因为 `x + y = c`，`k = x − y`），
  屏幕换成 `(x, y)` 两个整数，读起来更直接；两者一一对应，测试里两个方向都验过。
- **三支更新**。同对角线（替换）`c + 2`、`k − 1`（删除）`c + 1`、`k + 1`（插入）`c + 1`，
  取最大。**并列时的先后是 `k + 1` > `k − 1` > 同对角线**（`pgr` 的 `ap > am > ac`），
  这个顺序决定回溯出来的路径，抄的时候不能改。
- **匹配蛇**。选中候选之后 `while q[x] == t[y] { x += 1; y += 1 }`——匹配不要钱，所以一个点
  不是一格，是一段沿 45° 的滑行。屏幕上的格子因此是"滑到的位置"，不是"算过的位置"。
- **逐波存 trace**。`pgr` 每格存 `Trace { pred, pre_x }`（前驱对角线 + 进入时的 `x`）；
  屏幕存成 `Head { k, x, y, from, entered }`，末拍沿它回走，走出来的段序列就是
  `Trace::path()`。测试直接拿这条路径重拼两条序列，拼回来要和原文一致。
- **`d` 与 `k` 的连续**。因为替换算一次编辑，`k` 不要求与 `d` 同奇偶，所以第 `d` 波正好
  `2d + 1` 条对角线、累计 `(d + 1)²` 个位置。屏上右栏那两个数就是这么来的。

### 13.3 我们改的、没搬的

- **单向**。`pgr` 的 `wave_extend` 是"锚点 → 两边各推一次 → 中点接起来"，锚点来自种子的
  tube。屏上没有种子，就从原点推到底；`WaveAlign` 的 `q_aln` / `t_aln` 也没搬——屏幕只画
  路径和格子，不给比对串。
- **没有剪枝**。`pgr` 在"最优点落后 250 个编辑"处收手（`TRIM_MLAG`），另有 `band` 与序列
  边界一起裁。屏上序列只有 16 / 17，`d` 一路推到右下角为止，`MAX_WAVES` 只是个防跑飞的
  上限。
- **没有分治**。真实的回溯要么存全部 V（内存 `O(d · 带宽)`），要么用 `split_nd` 分治成
  两半。屏上 `d = 5`，36 个 head 全留着。
- **单位代价，没有仿射**。`pgr` 这里也是单位代价（它的注释写明"a substitution counts as
  one edit"），但真实比对器通常还叠一层打分 / 仿射，`pgr` 是在 `banded_edit_ops` 里用另一
  套 DP 补的（`selfie` 模式）。屏上没有这一层。
- **没搬的**：`split_nd` / `dandc_nd` 的分治脚本、`WaveHistory` 的扁平数组布局（`width`
  定长、越界为 −1 的那套）、`DUB_TRIM` 与 `fshort` / `rshort` 的双向裁剪逻辑。

### 13.4 出处

- 项目：`pgr`（作者本人的仓库，MIT）。
- 相关模块：`src/libs/pgi/wave.rs` 的 `forward_wave`（主循环三条支与蛇）、
  `forward_wave_mid`（带边界的版本）、`traceback_forward`（沿 trace 回走）、
  `split_nd` / `dandc_nd`（分治）。
- 方法出处：Myers 1986 的 O(ND) 差分算法；FastGA `align.c` 的 `forward_wave`
  （`pgr` 的移植源）；WFA（Marco-Sola et al. 2020）把"按 d 分层 + 每条对角线只存最远点"
  这套说法定型，屏幕上的两个计数（`2d + 1` 与 `(d + 1)²`）也来自它。

## 14. 隐马尔可夫（`JONES-HMM`）

### 14.1 是什么

Jones & Pevzner 第 11 章用两个例子讲同一件事。先是"公平赌场"：庄家有两颗骰子，公平的一颗
每面 1/6，灌铅的一颗出 6 的概率是 0.5，每次投完以 0.1 的概率换一颗；你只看到点数，要猜他
什么时候换了骰子。然后是 CpG 岛：背景里 C/G 少、岛上 C/G 多，状态看不见，字母看得见。

书上把两件事写成同一个模型——状态转移矩阵加发射概率，解码用 Viterbi。这一屏只做解码，
不做参数学习。

### 14.2 我们取用的

- **两状态、停留 0.9**：转移矩阵 `[[0.9, 0.1], [0.1, 0.9]]`，初始各 0.5。赌场与岛共用这套
  转移，只换字母表与发射概率。
- **赌场的发射**：公平 1/6；灌铅 P(6) = 0.5、其余各 0.1。
- **岛的发射**：背景 A/T 0.35、C/G 0.15；岛上 A/T 0.10、C/G 0.40。两套都是"AT 多、CG 少"
  与反过来，差别够大到 23 bp 就能读出来。
- **Viterbi 与 `psi`**：`δ[i][s] = max over p (δ[i−1][p] + log P(p→s)) + log P(x_i | s)`，
  每格记下 argmax 的 `p`，回溯从最后一列走回第一列。

### 14.3 我们改的、没搬的

- **序列是造出来的**：12 次投掷与 23 bp 都按"边界清楚、又不要一眼看穿"调过，不是书上的原例。
  赌场样例的判定恰好落在第一个 6 上（第 6 列换手），岛的判定落在第 9–18 列，两条都有测试钉住。
- **概率是教学值**：真实 CpG 岛的判据是观测/期望比值 > 0.6、GC > 50%、长度 > 200 bp
  （Gardiner-Garden & Frommer 1987）；屏上把三维压成两套发射概率，只讲"从字母反推状态"。
- **只做解码**：Baum–Welch、前向-后向、profile HMM、多状态（外显子 / 内含子 / UTR）都没搬。
- **没有数值稳定化**：格子里是 log10 直接相加，样例长度用不到 log-sum-exp。

### 14.4 出处

- 教材：Jones & Pevzner, *An Introduction to Bioinformatics Algorithms*, MIT Press 2004，
  第 11 章（中译本《生物信息学算法导论》第 11 章）；§11.1 的"CG 岛与公平赌场"就是这一屏的
  两个样例。
- 赌场例子的通行讲法：Durbin, Eddy, Krogh & Mitchison, *Biological Sequence Analysis*,
  Cambridge 1998, §3.2。
- CpG 岛的定义：Gardiner-Garden & Frommer, *J. Mol. Biol.* 196, 261–282 (1987)。
- 解码：Viterbi, *IEEE Trans. Inf. Theory* 13, 260–269 (1967)。

## 15. 最大简约（`JONES-FITCH`）

### 15.1 是什么

Jones & Pevzner 第 10 章把系统发育拆成两半：一半从距离建树（UPGMA、邻接法，已经在 `tree`
与 `nj` 两屏），另一半是**最大简约**——不压缩成距离，直接问"哪棵树需要的替换次数最少"。
Fitch 的贡献是把这件事变成一次向上、一次向下的两遍扫描：向上每个节点留一个"可能的字母
集合"，交集空就取并集并记一次替换；向下按父节点的字母挑一个，挑不到就是这条边上的替换。

### 15.2 我们取用的

- **固定拓扑**：四个叶子的平衡树（（1,2）,（3,4）），节点 0–3 是叶、4–5 是内节点、6 是根。
  不搜拓扑——教材的完整问题要评估所有候选树，一屏讲不完。
- **Fitch 的两遍**：向上取交集 / 并集并计费，向下从集合里挑字母（父的字母在集合里就挑它，
  否则挑集合里最小的）。
- **成本的两个定义都要对得上**：向上"付"的次数，与向下所有边（含叶边）上的替换数。这两者
  相等才是算法对了；测试里逐列断言，另有一条把三个内节点的字母组合穷举一遍。

### 15.3 我们改的、没搬的

- **序列是挑出来的**：`fitch-apes` 的六列按"全同 / 单突变 / 夹心 / 单突变 / 根上分裂 /
  夹心"排，让两种算法在夹心列上分手（树 7 次、数种类 5 次）。不是某个基因的真实片段。
- **第二个样例是反例**：`fitch-four` 第一列 `A C G T` 四个字母全不同，数种类法恰好算对
  （3 次）——用来表明"数种类不是永远错，它错在特定的列"。
- **没搬的**：Sankoff（加权替换，要动态规划而不是交集）、拓扑搜索、自举支持度、氨基酸与
  空位、Dollo 简约。
- **没有多序列比对**：输入是手工对齐的六列，不是比对算出来的。

### 15.4 出处

- 教材：Jones & Pevzner, *An Introduction to Bioinformatics Algorithms*, MIT Press 2004，
  第 10 章（中译本《生物信息学算法导论》第 10 章）；最大简约在 §10.9–10.11。
- Fitch 原文：Fitch, *Systematic Zoology* 20, 406–416 (1971)。
- 加权版本（Sankoff）：Sankoff, *SIAM J. Appl. Math.* 28, 35–46 (1975)。

## 16. 比对显著性（`KARLIN`）

### 16.1 是什么

一个局部比对的原始分是 `m·n` 个起点里挑出来的最大值，所以它的分布不是正态，而是极值
分布：Karlin 与 Altschul 证明，在无空位、打分期望为负的条件下，最高分的尾部近似
Gumbel，于是"至少到这个分数"的期望命中数有一个闭式：

```
E(S) = K · m · n · e^(−λ S)
```

`λ` 是方程 `Σ p_i p_j e^(λ s_ij) = 1` 的正根，`K` 与打分系统的细节有关。两个常数一旦
打分系统选定就是常数，BLAST 把它们打表存起来。

### 16.2 我们取用的

- **闭式，不模拟**：屏上二十根柱子是这条公式在每档分数上的取值，不是随机打乱后统计出来的
  直方图。拖库大小时整排柱子按同一个倍数平移，正是 `E ∝ n` 的意思。
- **只动 `n`**：查询长度固定 300 bp，打分固定 BLASTN 默认（`+1/−3`、空位 `5/2`，
  `λ = 1.37`、`K = 0.711`），所以滑块只改一个变量，读数就能一一对上。
- **分数由比对算出来**：样例给的是"60 bp、85% 一致"，匹配数与错配数由它推出（51 与 9），
  分数再由 `+1/−3` 推出（24）。屏上没有手写的 24。
- **门槛分**：`E ≤ 1e-3` 的最小整分，靠两遍收敛确定边界，不用 `ceil` 猜。

### 16.3 我们改的、没搬的

- **不算 bit score**：BLAST 报 `S′ = (λS − ln K) / ln 2`，屏上用原始分，好处是它和柱子的
  横轴是同一个数；换算写进了 `BASICS.md` §27.6。
- **不做长度校正**：真实 BLAST 用有效搜索空间（扣掉序列自身可重叠的部分），要解一个方程；
  300 bp 对 3 Gb 时差得不多，屏上省略。
- **不做成分校正、不做 gapped λ**：带空位的打分系统 `λ`、`K` 要数值估，无空位那套参数
  在带空位时偏乐观。
- **没有多次检验**：一次搜索报五百条命中，每条仍按单次搜索算 E。
- **没有真实库**：库大小是滑块上的一个数（1 Mb–1 Tb），不连任何数据库。

### 16.4 出处

- Karlin, S. & Altschul, S. F., "Methods for assessing the statistical significance of
  molecular sequence features by using general scoring schemes", *PNAS* 87, 2264–2268
  (1990)：`E = K·m·n·e^(−λS)` 与两个常数的估计。
- Altschul, S. F., Gish, W., Miller, W., Myers, E. W. & Lipman, D. J., "Basic Local
  Alignment Search Tool", *J. Mol. Biol.* 215, 403–410 (1990)：BLAST 本身，E 值的报告
  方式出自这里（引用键 `KARLIN-BLAST`）。
- Altschul, S. F. & Gish, W., "Local alignment statistics", *Methods in Enzymology* 266,
  460–480 (1996)：有效搜索空间、长度校正与"为什么短查询要扣分"。
- 参数表：NCBI BLAST 的默认打分与对应常数（`+1/−3`、空位 `5/2` → `λ = 1.37`、
  `K = 0.711`）。
- **讲义没有这一课**：Lopresti 第 15 讲讲到 BLAST 的种子与延伸就结束了（`ref/text/l15.txt`
  p.20–22），没有极值分布。`PLAN.md` 里记的 "Jones §9.8" 是当时随手记的位置，`ref/` 里
  没有可核对的副本，所以这一屏以论文为准。

---

## 17. 剪接联配（`GELFAND-SPLICE`）

### 17.1 是什么

真核基因的外显子在基因组里被内含子隔开，cDNA（拼好的 mRNA）里它们是挨着的。把 cDNA
对回基因组，等于找出"这条 cDNA 由哪几段基因组拼成"——每一段是一个外显子，段与段的
边界就是剪接位点。

Gelfand、Mironov 与 Pevzner 1996 年把这件事写成一个**带约束的比对问题**：允许的动作
除了配对与空位，还有"从供体位点跳到受体位点"，跳这一步付固定代价、与内含子长度无关。
他们用动态规划在多项式时间里解它，并给出正确性证明（论文的核心是证明"最优剪接比对
一定由最优子结构拼成"，因此可以直接 DP）。

约束的那四个字母来自实验：Breathnach 与 Chambon 1981 汇总了当时所有已知的内含子边界，
指出 5′ 端几乎总是 `GT`、3′ 端几乎总是 `AG`（"GT-AG 规则"）。

### 17.2 我们取用的

- **动作集合**：对角（配对）、上（cDNA 多一个字母）、左（基因组多一个字母）、
  剪接（`GT` 跳到 `AG`）。前三种按列收 −2，剪接收固定的 −1。
- **约束在字母上**：只有 `genome[j-2..j] == "AG"` 且起跳点是 `GT` 时才有剪接候选；
  内含子最短 `MIN_INTRON = 8`（`GT` + 4 + `AG`）——比真实下限短得多，是为了让表放得下。
- **两幕对照**：同一对序列跑两组动作。普通比对（没有剪接）是"显而易见的错办法"，
  剪接是正确答案；数字与两幕的读法写在 `BASICS.md` §28。
- **局部比对**：两幕都是局部。理由是真实做法（BLAST 一路）就是局部的，而且全局比对里
  空位的总数由长度差定死，"按列收费"根本改不了路径——这条弯路记在 `LESSONS.md` §40。

### 17.3 我们改的、没搬的

- **不是基因预测器**。论文的后续（以及 GeneWise）还要判"这一段是不是编码的"，靠开放读框、
  密码子偏好、同源蛋白；屏上只演"动作换了，答案就变了"。
- **不认其他剪接信号**。`GC-AG`、`AT-AC` 与大量变体都没做，`GT-AG` 一处也不放宽。
- **不收紧内含子下限**。真实下限是几十到上百个字母（否则剪接体分不清真假位点），
  屏上 8 只是为了"表里看得见"。
- **不按位点概率加权**。真实的剪接位点打分（如 MaxEntScan）会把 `GT` 前后几个字母也算进去；
  屏上只认两个字母，因为它要讲的是"约束 vs 价钱"，不是位点预测的精度。

### 17.4 出处

- Gelfand, M. S., Mironov, A. A. & Pevzner, P. A., "Gene recognition via spliced sequence
  alignment", *PNAS* 93(17), 9061–9066 (1996)：剪接比对的问题定义、动作集合与 DP 解。
  会议版是 CPM'96（LNCS 1075, 37–48），结论与期刊版一致。
- Breathnach, R. & Chambon, P., "Organization and expression of eucaryotic split genes
  coding for proteins", *Annu. Rev. Biochem.* 50, 349–383 (1981)：`GT`…`AG` 规则的出处。
- Birney, E. & Durbin, R., "Dynamite: a flexible code generating language for dynamic
  programming methods used in sequence comparison", *ISMB* 1997, 56–64：把剪接模型写成
  递推的那套工具，GeneWise 就建在它上面。
- Birney, E., Clamp, M. & Durbin, R., "GeneWise and Genomewise", *Genome Research* 14,
  988–995 (2004)：工具本身的做法与用法（`HANDOFF.md` 里原先记的"Birney & Durbin 1997"
  指的是 Dynamite 那篇，正式描述是这一篇）。
- **讲义没有这一课**：`ref/text` 的十九讲里 `l17`／`l18` 只顺带提 exon，没有剪接比对；
  `pgr` 里也没有对应模块。这一屏与 `evalue` 一样，素材全是论文。

---

## 18. Burrows–Wheeler 与区间（`BURROWS-WHEELER`）

### 18.1 是什么

把一条序列的**每一种轮转**写出来、按字典序排好，只保留最后一列——这一列就是
Burrows–Wheeler 变换（BWT）。排序把"同一个前缀"的行聚成连续的一段，于是"这个模式出现
几次"变成"这段有多宽"；模式从右往左读，每读一个字母就在最后一列里数两次，把这段切窄。

Ferragina 与 Manzini 2000 年把这件事做成了索引（FM-index）：最后一列配上 `Occ` 与 `C`
两张表，任意长的模式都能在"与序列长度无关、只与模式长度有关"的时间里定位，而且
**不需要读原文**。原文本身也能从最后一列走回来（LF 跳转），所以压缩与索引是同一份数据。

### 18.2 我们取用的

- **排序轮转 + 哨兵**：样例末尾补 `$`（比任何字母都小），使"轮转排序"等价于"后缀排序"，
  每一行都能唯一地对应原文的一个起点。
- **最后一列 + `Occ` / `C`**：屏上的两个计数就是在最后一列上数的 `Occ(c, top)` 与
  `Occ(c, bottom)`；`C(c)` 是比 `c` 小的字母总数。没有别的数据结构。
- **倒着读模式**：后向搜索，一次一个字母。这是 BWT 唯一反直觉的地方，也是最该逐拍看的地方。
- **反推原文**：`Index::reconstruct()` 只用最后一列走一圈。屏上不画这一步（放不下了），
  但离线工具会打印它，测试也钉住"最后一列能重建原文"。
- **两个样例**：`GATTACAGATTA` 里找 `GATTA`（两处：0 与 7）、`ATGCATGCATG` 里找 `ATG`
  （三处：0、4、8）。

### 18.3 我们改的、没搬的

- **只有精确匹配**。后向搜索允许错配的那一套（backtracking / 双向索引）没做：这一屏要立的是
  "区间怎么缩"，近似匹配是它的工程后果。
- **没有压缩表示**。真实索引的 `Occ` 是**采样 + 小波树**，`L` 还会走 run-length 与熵编码；
  屏上 13 行，直接数。BWT 的压缩能力只在长序列上看得出来，13 个字母上硬讲就是讲空话。
- **没有多序列 / 基因组级索引**。真实工具（BWA、Bowtie）用双向索引加后缀数组的混合结构，
  还要处理重复序列与多条染色体；屏上一条序列、一个方阵。
- **没画 LF 箭头**。最后一列既能反推原文、又能跳一步，这件事只用文字与工具输出交代，
  屏上留给区间收缩。

### 18.4 出处

- Burrows, M. & Wheeler, D. J., "A block-sorting lossless data compression algorithm",
  Technical Report 124, Digital Equipment Corporation (1994)：变换本身与反变换。
- Ferragina, P. & Manzini, G., "Opportunistic data structures with applications",
  *FOCS* 2000, 390–398：FM-index，`Occ` + `C` 的后向搜索。
- Ferragina, P. & Manzini, G., "Indexing compressed text", *J. ACM* 52(4), 552–581 (2005)：
  期刊版，含复杂度与空间界的完整证明。
- Li, H. & Durbin, R., "Fast and accurate short read alignment with Burrows–Wheeler
  transform", *Bioinformatics* 25(14), 1754–1760 (2009)：BWA，这套索引在测序里真正被用起来
  的样子（`HANDOFF.md` 里"与 `kmer` 是否重叠"那个判断，对着这一篇读最清楚：
  BWA 的种子也是 k-mer，但它查的是 BWT 上的区间，不是另一张 k-mer 表）。

## 19. net 层级（`UCSC-NET`）

### 19.1 是什么

两条基因组的比对跑完，得到的不是"一张对齐"，而是成千上万条链（chain）。这些链在参考序列上
互相重叠，同一段可能被十条链分别主张。UCSC 的 net 就是把它们**组织成一棵树**：按分数从高到低
把链插进参考序列的空位里，先插的占住一段，剩下的空位——它两边的、以及它自己两块之间的——
留给后面的链，落一次深一层。最后留下的是"这一段由谁解释、下一层又是谁"的层级记录。

格式就是这段说明本身：`net` 一行给染色体与长度，下面 `fill` 与 `gap` 交替缩进，**缩进几格就是
第几层**。一条 `fill` 带查询侧的染色体、起点、链号、分数、对齐碱基数与一串注释（`type`、
`qDup`、`qFar`、`tN`、`qR`……），`gap` 说明它跳过的范围。

### 19.2 我们取用的

- **按分数降序逐个插入**（`pgr` 的 `ChainNet::add_chain` → `add_chain_core` → `fill_space`）：
  每一步只做一件事——找出现在哪些空位还覆盖着这条链，把它放进去，再把腾出来的部分登记成新空位。
- **空位的三种来源**：链左边剩下的、右边剩下的（与父空位同层），以及链**自己两块之间**的缝
  （深一层）。屏上的三层就是这么来的。
- **装不下就拒**。这是 net 与 chain 最不一样的地方：`chain` 的产物里每条块都被用上，net 的
  产物里必然有链被丢掉。
- **两个样例**：`net-three-levels`（五条进网、三层、一条被拒）、`net-one-level`（一条占满全段，
  其余全被拒，层数停在 1）。

### 19.3 我们改的、没搬的

- **只做参考一侧**。真实 net 有 target net 与 query net 两份（`add_chain` 与 `add_chain_as_q`），
  屏上只画参考那一侧；查询侧的坐标、方向、反号处理全部拿掉了。
- **一条链不跨空位**。真实构建器对一条落在多个空位上的链按边界切开，逐段填；这里整条拒掉。
  样例保证不会出现这种情况。
- **一个块 = 一个连续对齐段**。真实链的块之间还带 `dt` / `dq` 的间隔记录，屏上只用参考侧的
  间隔，查询侧不管。
- **没有分数重算、没有过滤**。真实工具按 subchain 重新打分（`finalize.rs`）、按 `minSpace` /
  `minFill` / `minScore` 剪枝（`filter.rs`）、按 `qDup` 分同源层级（`syntenic.rs`）；屏上分数
  进队时是什么就是什么，只有一个最小空位长度（2）。
- **没画 UCSC 文本格式**。屏上是条形图，`trace net --steps` 打的才是缩进树——两者一一对应，
  但一屏放不下两份。

### 19.4 出处

- Schwartz, S. et al., "Human–mouse alignments with BLASTZ", *Genome Research* 13(1), 103–107
  (2003)：`axtChain` 与 `axtNet` 的出处，chain/net 两级结构的工业来源。
- Kent, W.J. et al., "The Human Genome Browser at UCSC", *Genome Research* 13(6), 996–1006
  (2003)：net 作为浏览器里的比对层级表示。
- UCSC, "Net Format"（`genome.ucsc.edu/goldenPath/help/net.html`）：字段定义与缩进规则，
  `fill` 与 `gap` 的每一列都在这里。
- 本地实现：`pgr/src/libs/chain/net/`（`builder.rs` 的 `find_spaces` / `fill_space`、
  `types.rs` 的 `Gap` / `Fill`、`writer.rs` 的缩进输出）。讲义没有这一课。

---

## 20. 转录本定量（`RSEM`）

### 20.1 是什么

RNA-seq 测的是一管片段，短 read 落在转录本的某个外显子上。同一个基因的几个转录本共享外显子，
一条 read 因此能对上好几个转录本；"每个转录本各占多少"这个问题没有直接答案，因为：
不知道丰度就分不了 read，不知道 read 归谁就算不出丰度。

EM 的解法是把两件事轮流当已知：先给一组丰度，按比例把每条 read 分下去（E 步）；再按分到的
条数重算丰度（M 步）；反复到丰度不再变。它求的是极大似然——让这批 read 出现概率最大的那组
丰度。真实工具在这个循环外面还挂着有效长度、片段长度分布与测序错误模型。

### 20.2 我们取用的

- **兼容集来自序列本身**：一个转录本把它的外显子按顺序拼起来，read 的碱基是它的子串就算能
  解释。跨拼接点的 read 因此只认带着那个拼接点的转录本——屏上 `E1|E2`、`E1|E3`、`E3|E4`
  三条就是这么定的。
- **E 步按 θ 比例分配**：一条 read 分给某个转录本的份额是 `θ_i / Σ θ_j`（分母只数能解释它的
  那几个）。所有兼容位置等权，没有比对质量。
- **M 步按条数重算**：`θ_i = 分到 i 的条数 / 总条数`。
- **从均分出发**。第一轮的结果正好是"把共享 read 平分"，屏上把它单独列成"平均分"作对照——
  这是这一屏的教学点：那个答案看着合理，但它不会回头修正。
- **收敛判据**是每轮最大的丰度变化小于 `0.005`；样例 7 轮停下（`A 0.53`、`B 0.16`、`C 0.30`）。
- **对数似然只升不降**由单测盯着，这是"这确实是 EM"的最小证据。

### 20.3 我们改的、没搬的

- **没有有效长度**。真实模型里丰度 `θ` 是"片段来自转录本 i"的概率，报告的是
  `τ_i = θ_i / ℓ_i`（`ℓ_i` 是有效长度），因为长转录本在同样丰度下给出更多片段。屏上不分
  θ 与 τ：样例的三条转录本长度接近，分了只会多一层换算。
- **没有片段长度分布、链特异性、质量分数、测序错误模型**。read 是"能"与"不能"，不是"多像"。
- **没有比对**。真实流程先用 Bowtie / kallisto 之类把 read 放上去（多映射会带权重），再对
  "每条 read 的候选集合"跑 EM；屏上直接从读串的包含关系得到候选集，跳过了上游。
- **没有先验与区间**。RSEM 另有 Gibbs 采样给出的后验均值与 95% 可信区间；屏上只有点估计。
- **只有两个样例、十二条 read**：一个共享外显子、一个每条 read 都能认人。真实数据动辄上千万
  条 read、几万个转录本，但循环的形状一样。

### 20.4 出处

- Li, B. & Dewey, C.N., "RSEM: accurate transcript quantification from RNA-Seq data with or
  without a reference genome", *BMC Bioinformatics* 12:323 (2011),
  doi:10.1186/1471-2105-12-323。§"Expectation-Maximization" 给了 θ、τ 与停止条件
  （相对变化小于 `10^-3`），§"Results" 讲多映射 read 的处理。
- Dempster, A.P., Laird, N.M. & Rubin, D.B., "Maximum likelihood from incomplete data via the
  EM algorithm", *Journal of the Royal Statistical Society B* 39(1), 1–38 (1977)：EM 的出处。
- （另一条路，未搬）Bray, N.L. et al., "Near-optimal probabilistic RNA-seq quantification",
  *Nature Biotechnology* 34, 525–527 (2016)：kallisto 用伪比对跳过逐条比对，EM 只跑在
  k-mer 兼容集上。屏上没讲伪比对。
- 本地没有实现，讲义也没有这一课；教学用的样例是本仓库自己设计的（四个外显子拼三个转录本）。

---

## 21. 单倍型定相（`WhatsHap` / MEC）

### 21.1 是什么

人的常染色体有两条，同一位点上两条各带一个碱基。测序读到的每一个位点都只有一份字母，
测序仪不记录它来自父方还是母方。"把每个杂合位点分给两条染色体之一"就是**定相**
（phasing），分出来的两组位点叫两条**单倍型**（haplotypes）。

光看位点本身没有答案：`m` 个杂合位点有 `2^m` 种分法，数据一条也排除不了。真正提供信息的
是 read：一条 read 跨两个位点，它读到的两个字母就说明了这两格是不是同相。把这些关系连起来，
位点被分成若干**定相块**（phase blocks）；没有 read 跨过的两处之间，先后无从知道。

### 21.2 我们取用的

- **read 只给相位关系，不给来源**：屏上的 `Join` 只有"同相 / 反相"，没有"这条属于 H0"。
  归属是从关系里推出来的，而且推不出一个绝对答案——整块翻转一次，所有 read 仍然成立。
- **连通分量就是块**：实现是带奇偶位的并查集（`Sets`），`join(a, b, same)` 把两格并起来并
  记下它们的相位差；两者已在同一集合、而相位差与新 read 说的不一致，就报冲突。
- **取向由第一个到达的 read 定**：`alleles` 里存的是"第一条单倍型在该位点的读数"，锚点是
  首个覆盖该块的 read 的首位。这是一个约定，屏上不明说"哪条是父方"。
- **冲突 read 不并**：`join` 返回 false 时不改任何关系，只把这条 read 标红、冲突计数加一。
- **时间轴是"一条 read 一拍"**：`tick 0` 摆位点与 read 清单，之后每条 read 一拍，末拍报
  块数与冲突数（`PhaseTrace::timeline_len` = read 数 + 2）。
- **两个样例**：`phase-two-blocks`（7 位点、7 条 read、2 块、1 条冲突）与 `phase-long-read`
  （6 位点、3 条长 read、1 块、0 冲突）。后者的用处是说明块的长度由 read 的跨度决定。

### 21.3 我们改的、没搬的

- **不做最小错误纠正**。真实工具要解的是 MEC：把 read 分成两组，改最少的字母让两组各自
  自洽。WhatsHap 用覆盖度作参数的动态规划把加权 MEC 解到最优，运行时对位点数线性；屏上
  只做"能连就连、打架就报"，一条冲突 read 会让那一格的信息完全丢掉。
- **没有权重**。真实数据每个碱基带 Phred 质量分，MEC 按权重算，错的碱基代价低。屏上每条
  read 的每一格等权。
- **没有重复区与读段配对信息**。重复序列会产生"看起来矛盾"的 read，真实定相器要么丢弃要么
  靠配对距离判定；屏上的 `R7` 只是被标红。
- **没有人群参考**。HapMap / 1000 Genomes 那条路是拿参考单倍型当先验去补长块，与 read 定相
  是两套方法；屏上只讲后者。
- **只有 7 个位点、7 条 read**：真实数据是几十万位点、几十倍覆盖，块可以跨几兆碱基。循环的
  形状一样，只是一屏放不下。

### 21.4 出处

- Patterson, M., Marschall, T., Pisanti, N., van Iersel, L., Stougie, L., Klau, G.W. &
  Schönhuth, A., "WhatsHap: Weighted Haplotype Assembly for Future-Generation Sequencing
  Reads", *Journal of Computational Biology* 22(6), 498–509 (2015),
  doi:10.1089/cmb.2014.0157。§1 讲二倍体与 `2^m` 种分法，§2 给 MEC 的形式定义与
  "覆盖度作参数"的 FPT 动态规划。
- Lancia, G., Bafna, V., Istrail, S., Lippert, R. & Schwartz, R., "SNPs Problems, Complexity,
  and Algorithms", *ESA* 2001：MEC 的提出与 NP 困难性。
- （另一条路，未搬）The International HapMap Consortium, "A haplotype map of the human
  genome", *Nature* 437, 1299–1320 (2005)：人群参考单倍型与统计定相。
- 本地没有实现，讲义也没有这一课；两个样例是本仓库自己设计的（7 个位点、7 条 read）。

## 22. 碱基质量分与位点共识（`Phred` / 位点模型）

### 22.1 是什么

测序仪给出的不是一个字母，而是"字母 + 一个分"。分是 **Phred 质量**：

```text
Q = -10 · log10(p)        p 是这个碱基判错的概率
Q30 = 0.001（千分之一）    Q10 = 0.1（十分之一）    Q20 = 0.01
```

同一个位点上有几条 read，它们说的话分量不同。把每条 read 的话当成一次观测、按错率算似然，
乘起来就是"这一格到底是什么碱基"的后验：说中的那个碱基留下 `1 − p`，说错的三个平分
`p/3`（四个碱基等可能地错成别的，这个"除以三"是简化的错误模型）。四份后验归一化之后，
最大的那个是共识，它的错率 `1 − p_max` 再换回成 Q，就是这个共识自己的分。

**一条 Q30 顶得住两条 Q10**：两条 Q10 的 A 合起来把 G 压到 `0.1/3` 的平方（约 1e-3），
一条 Q30 的 G 把 A 压到 `0.001/3`（约 3e-4）——乘起来 G 是 A 的 4 倍。而结论只有 **Q7**：
一个高置信的字母压不完两个低置信的反对票，所以覆盖度仍然重要。

### 22.2 我们取用的

- **四个碱基、均匀先验**：没有 read 时每一格都是 0.25，屏上四条柱子等高——"还没有证据"和
  "证据打平"看起来一样，这是模型的实情，不是画面的省略。
- **逐条 read 折进去**：`observe` 把一条 call 乘进后验并归一化。乘法可交换，所以 read 的
  到达顺序不影响结果（有测试钉住这一点）——屏上演的是"一条条加"，不是"顺序有讲究"。
- **只用出错的三种碱基平分错率**：这是最常见的简化（`p/3`），真实碱基替换有偏向
  （transition 比 transversion 常见），屏上不建模。
- **只报争议位点**：一致的位点合起来会到 Q100 以上，那个数读者没法手算核对，屏上只更新
  共识字母，把四个后验留给争议那一列。
- **数票是反例，不是算法**：`Step::vote` 只数条数，用来和证据对照。它是"显而易见的错办法"。
- **时间轴是"一条 read 一拍"**：`tick 0` 只摆位点与 read 清单，末拍报结论与 Q
  （`Trace::timeline_len` = read 数 + 2），与 `phase` 公式相同、语义不同。
- **两个样例**：`phred-poll`（5 位点、6 条 read，争议列 2×Q10 对 1×Q30，参考 A、判成 G）与
  `phred-single`（争议列只有一条 read 覆盖，结论就是它自己的 Q30）。

### 22.3 我们改的、没搬的

- **没有比对质量、没有重复区、没有读段配对**：真实 caller 会按 mapping quality 降权、
  丢掉重复区的 read；屏上每条 read 都一样可信，只按碱基质量算。
- **没有基因型**：真实流程在这一步之后还要问"这是杂合还是纯合"（`0/1` 还是 `1/1`），
  那要把二倍体放进似然（两个等位各一半）。屏上只判"这一格是什么字母"，二倍体留给
  `phase` 那一屏。
- **只有一个位点有争议**：真实数据每个位点都要算，`bcftools` 的 `QUAL` 是几十万行的输出。
- **不做 indel**：插入删除会让 read 的坐标错位（要 CIGAR 才能对齐到参考），屏上只有替换。
- **Q 封顶 60**：`q_score` 把错率夹在 1e-6 以上，再大的数在屏上没有意义。

### 22.4 出处

- Ewing, B. & Green, P., "Base-calling of automated sequencer traces using phred. II. Error
  probabilities", *Genome Research* 8(3), 186–194 (1998)：Q 值的定义与"错率是概率"这件事。
  同期的 I（8(3), 175–185）讲碱基判读本身，屏上不涉及。
- Ewing, B., Hillier, L., Wendl, M.C. & Green, P., 同上 I：`Q20` 是当年"可用"的门槛。
- Li, H., "A statistical framework for SNP calling, mutation discovery, association mapping
  and population genetical parameter estimation from sequencing data", *Bioinformatics*
  27(21), 2987–2993 (2011)：位点模型与 `QUAL` 的算法，`samtools`/`bcftools` 的实现依据。
- 本地没有实现，讲义里也没有这一课（`spectrum` 只把 Q30 当成一个输入参数）；两个样例是
  本仓库自己设计的。
## 23. 对数几率与替换计分（`BLOSUM` / `HENIKOFF-1992`）

### 23.1 是什么

`matrix` 那一屏读的是 250-PAM，讲义末句说"表是数出来的"。数这张表的办法叫**对数几率**
（log-odds）：

```text
s(X,Y) = 2 · log2( q(X,Y) / e(X,Y) )
e(X,X) = q(X)²            同类对子的期望
e(X,Y) = 2·q(X)·q(Y)      跨类对子的期望
```

`q(X,Y)` 是这一对在比对块里出现的频率，`q(X)` 是字母 `X` 自己的频率（从同一块数出来）。
除出来的比值再取对数：比值 1 表示"跟随机一样"，得 0 分；2 是 `+2`，一半是 `-2`——`2·log2`
的半比特标度，就是 BLOSUM 印在表上的那种。

BLOSUM62 的名字里那个 **62** 是另一个数：Henikoff 夫妇先把相似度高于 62% 的序列聚成一簇、
只在簇之间数对。不聚类的话，一块里只要有几条几乎相同的序列，对角就被它们灌满——屏上第二个
样例 `blosum-copies` 演的就是这件事。

### 23.2 我们取用的

- **四个字母**：`L`、`I`（脂肪族疏水）与 `D`、`E`（酸性）。真实的表是二十种残基，屏上四乘四
  是为了让"一百五十对落进十六个格子"能用手核对。样例挑的是疏水核心那一族——`L`/`I` 互换不
  罚分，正是 `matrix` 屏讲过的"同类替换"。
- **无序对、每列十五对**：一列六条序列配 `6×5/2 = 15` 对，十列一百五十对。对角线只数一次，
  不重复计——这条有测试钉住（第一版把对称的两半都写了一遍，对角翻倍）。
- **`2·log2` 而非 `log2`**：与 BLOSUM 的标度一致，也让四档分数在屏上分得开。
- **没数到的对子不给分**：0 对 → 比值 0 → 对数是负无穷，屏上印 `-inf`。真实的表用下限兜住
  （BLOSUM62 最低 `-4`），屏上不兜，因为"这一格一次也没出现"本身就是第二个样例的全部内容。
- **时间轴是"数完再算"**：一列一拍，之后份额一拍、取对数一拍、报账一拍
  （`timeline_len` = 列数 + 4）。两件事分两拍，是因为它们各自是一个概念。

### 23.3 我们改的、没搬的

- **不是二十乘二十**：真实 BLOSUM62 是 20×20 加一个空位行/列，屏上是 4×4、没有空位。
- **没有熵权、没有相对熵**：真实建表要报 `H`（每列的熵）与 `H*`（相对熵）来说明"这块数据
  能分辨多少"，屏上不涉及。
- **没有 PAM 的自乘**：PAM250 是 PAM1 连乘 250 次，屏上不做——每一步都是同一张表乘同一个数，
  没有一步需要读者核对（`PLAN.md` §5 记了判过的理由）。
- **没有伪计数**：真实流程会给 0 次的格子加小量再取对数；屏上让它发散。
- **两个样例是本仓库自己设计的**：`blosum-core`（六条各不同，四种字母各占 0.25，跨类期望
  18.75）与 `blosum-copies`（同样三条各数两遍，`I–E` 一次也没数到）。

### 23.4 出处

- Henikoff, S. & Henikoff, J.G., "Amino acid substitution matrices from protein blocks",
  *PNAS* 89(22), 10915–10919 (1992)：BLOSUM 的计数、`2·log2` 取分，以及 62% 聚类这个门槛。
  屏上的三步与它一致，只是把残基表缩到了四种。
- Dayhoff, M.O., Schwartz, R.M. & Orcutt, B.C., "A model of evolutionary change in proteins",
  *Atlas of Protein Sequence and Structure* 5(3), 345–352 (1978)：PAM 的"1% 分歧矩阵自乘"，
  屏上不做，`PLAN.md` §5 记了理由。
- 讲义里没有这一课：Lopresti 第 11 讲（`LOPRESTI-L11`）只给表和"分数怎么用"，`matrix` 那一屏
  用的就是它；"表怎么数出来"要去论文里找。
## 24. 测序深度与覆盖度（`Lander-Waterman`）

### 24.1 是什么

测序仪从基因组上随机切一段来读，所以每条 read 要回答两件事：读了哪一段，和从哪读起。
把「读到的总碱基数 ÷ 基因组长度」叫**深度** `c`；把「每一处被几条 read 盖住」叫**覆盖度**，
它是逐位的，不是平均的。

两者不等，因为起点是随机的。某一处被几条 read 盖住服从泊松分布、均值 `c`，于是它一次也没被
读到的概率是 `exp(-c)`：

```text
P(某处 0 条 read) = e^-c
P(某处至少 1 条) = 1 - e^-c
```

`c = 1` 时三分之一强没读到，`c = 3` 是 5%，`c = 10` 是 0.0045%。这就是每个测序项目都要报一个
深度（「30×」）的原因：那个数不是习惯，是把 `e^-c` 压到可以忽略。

### 24.2 我们取用的

- **只问起点，不问碱基**：这一屏的基因组不印字母，只有位置。要讲的是「read 落在哪」，加一条
  序列只会多一列噪声（字母的比较在 `phred` 与 `phase` 里已经讲过）。
- **起点写死、顺序打乱**：两个样例的起点数组是手挑的，好让读者能数；但数组的顺序是**测序产出
  顺序**，不是坐标顺序。真实测序仪不会按坐标出 read，屏上若按坐标排，就会画出一条谁也没见过的
  阶梯（`crates/helixplay-core/src/cover.rs` 里 `starts` 的注释）。
- **两个样例各讲一件事**：`cover-thin`（6 条、1 倍）演「以为是每处一遍，实际漏三分之一」；
  `cover-deep`（18 条、3 倍）演「深了三倍仍会漏一格」。
- **空洞画成红块**：`Step::coverage == 0` 的位置染成暖红，与旁边的灰色格子形成对比；同时柱子
  高度为 0 是第二个通道，不靠颜色也能看出来。
- **时间轴是「设问 + 每条一拍 + 报账」**（`timeline_len` = read 数 + 2）：与 `phase` 的逐条连边、
  `phred` 的逐条更新信念同一个公式、第三种语义。

### 24.3 我们改的、没搬的

- **没有模拟**：真实的覆盖度研究要跑成千上万次蒙特卡洛来给置信区间，屏上只有一次确定的落位。
  这一次恰好是 66.7%，模型说 63.2%——差 3.5 个百分点，正是「一个样本不等于期望」，讲义里写明。
- **不做双端、不做 GC 偏好、不做重复**：真实测序里这三件都会让覆盖度偏离泊松，`spectrum` 那屏
  提过其中一件。屏上全按理想随机处理。
- **不画理论曲线**：`e^-c` 只在文字行里出现一次数字，画成曲线就把这一屏变成 `spectrum` 的复本。
- **起点没有重复**：真实数据里两条 read 起点相同是可能的，屏上让每条起点不同，方便读者指着数。

### 24.4 出处

- Lander, E.S. & Waterman, M.S., "Genomic mapping by fingerprinting random clones: a mathematical
  analysis", *Genomics* 2(3), 231–239 (1988)：随机克隆的覆盖度、`e^-c`，以及「要多少克隆才够」
  这套算法。屏上的 `1 - e^-c` 与它一致，只是把单位从克隆换成了 read。
- 没有讲义可依：Lopresti 的十九讲里没有覆盖度这一课（`REFERENCE.md` §2.5 的表），`pgr` 与
  `ref/` 里也没有——`spectrum` 用的是 k-mer 谱，不是逐位覆盖。这是「去读论文另找一屏」走通的
  第四次。

## 25. 多重检验与假发现率（`FDR` / `BENJAMINI-1995`）

### 25.1 是什么

一次检验的 p 值回答「若什么都没发生，看到这么大差异的概率」。一批检验就不一样了：两万个基因
各查一次，每个都要求 p 小于 0.05，单子里必然混进约一千个什么都没发生的。Benjamini & Hochberg
把控制对象从「犯一次错的概率」（FWER）换成了「单子里假货占的比例」（FDR）：把 p 从小到大排，
第 k 名与 `k·α/m` 比，收到**最后一个**越线的名次，前面的一律收下。

### 25.2 我们取用的

- **升线是主角**：屏上一条斜线从 `α/m` 走到 `α`，两个现成规则（不校正、Bonferroni）正好是它
  的两头。这不只是画法——名次越靠后允许的错越大，就是「按比例」这三个字的几何形状。
- **一段前缀**：收的是「第 1 到最后一个越线的名次」，不是「所有越线的点」。一般数据里两者会
  分家（某个名次越线、后一个没有、再后一个又越过去）；两个样例都没触发这件事，所以讲义只说
  前缀、不举例，`verdict` 也按前缀数。
- **真假两列**：两个样例是写出来的，所以知道真值。真值只在报账那一拍露面——第一帧就填上，
  等于把答案写在问题前面。
- **时间轴是「设问 + 排序 + 每个名次一拍 + 报账」**（`timeline_len` = 检验数 + 3）。排序单独
  占一拍：`tick 0` 那一列是测量顺序，id 换位而 p 值不变的那一下正是「排序不改任何数」。

### 25.3 我们改的、没搬的

- **只有二十个检验**：真实的差异表达有两万个。二十个是为了「一行一个点、一帧能验算」；倍数的
  威力靠 `α × m` 那句话给（0.05 × 20 = 1，两万就是 1000），屏上不画一万行。
- **p 值是手写的，不是算出来的**：真实流程要从计数与方差算 p（负二项、t 检验……），那是另一门
  课。这一屏的输入就是 p——测序、比对、定量三步项目里都已经有了。
- **不做 q 值、不做 Storey 的 π0**：真实工具（`qvalue`、DESeq2）会把 π0 也估出来，门槛更松。
  屏上只有 α，因为 π0 是同一个故事的第二集。
- **不画火山图**：fold change 对 p 的那张散点图是同一批数据的另一种读法，会和这一屏的「名次
  对 p」抢版面，也会把「显著不等于效应大」混进来。

### 25.4 出处

- Benjamini, Y. & Hochberg, Y., "Controlling the false discovery rate: a practical and powerful
  approach to multiple testing", *Journal of the Royal Statistical Society B* 57(1), 289–300
  (1995)：FDR 的定义与升线程序。屏上的 `k·α/m` 就是文中的 `(k/m)·q`，取 `q = α`。
- 没有讲义可依：`ref/` 的十九讲与 `pgr` 里都没有多重检验这一课（§2.5 那张表的结论），这是
  「去读论文另找一屏」走通的第五次。

## 26. 同义与非同义速率（`dN/dS` / `NEI-1986`）

### 26.1 是什么

两条编码序列差了几个碱基，不等于它们差了几个「蛋白」。Nei 与 Gojobori 1986 年给出了一个不用
建进化模型的做法：逐个密码子数它能同义地变几个位点（三种可能替换里有几种不改氨基酸，除以三，
三位相加），逐个密码子把差异分成同义与否（一个密码子有两处差异时按两种先后顺序各走一遍再
平均，经过终止密码子的那条不算），两两相除得到比例，最后用 Jukes–Cantor 把「同一处变了两次」
补回来。比值 `dN/dS` 小于一是净化选择，约等于一是近乎中性，大于一是正选择。

### 26.2 我们取用的

- **同义位点数到小数**：这是这一屏唯一反直觉的地方，也是不能省的地方。`GGU` 有一个同义位点，
  `GAA` 只有三分之一，`AUG` 一个也没有；四十五个位点里只数出 8.17 个。不这么数，分母就成了
  密码子数，比值会大五倍。
- **路径平均**：一个密码子两处差异时，先动哪一位是不知道的，两条顺序都是可能的历史。屏上把
  两条都写出来（`CCU -> CAU -> CAA` 是 0/2，`CCU -> CCA -> CAA` 是 1/1），卡片上的 `0.5 / 1.5`
  就是它们的平均。
- **`S + N` 等于序列长度**：账本自带验算。读者一帧就能把四个数字加起来对账，不必相信代码。
- **时间轴是「设问 + 一个密码子一拍 + 除法 + 校正 + 报账」**（`timeline_len` = 密码子数 + 4）。
  三步收尾各占一拍：除、校正、报账是三件不同的事——合成一拍，读者只看见结果，看不见哪一步
  动了哪个数（`blosum` 的「份额 / 取对数」是同一条规矩）。

### 26.3 我们改的、没搬的

- **只有十五个密码子**：真实基因是几百上千个，`S` 与 `N` 都是上千的数。十五个是为了能在屏上
  逐格验算；公式与因子都是对的，量级靠文字交代。
- **两条序列直接给，不对齐**：真实的 `dN/dS` 前一步是密码子比对的核糖体路径（`pal2nal` 那样的
  活），那是 `align` 与 `msa` 的地盘。这一屏的输入已经对齐、也没有终止密码子。
- **只做 Nei–Gojobori**：后面还有 Yang 的 `codeml`（GTR 类的密码子模型、`ω` 沿枝变化、似然比
  检验），那是同一门课的第二学期。这一屏的路径平均已经把「模型」挡在外面了。
- **`dN/dS` 只说平均值**：真实分析还要报「哪些位点在被选择」（`FEL`、`MEME` 那一类），这一屏
  的分母是整段序列，一个数说完。

### 26.4 出处

- Nei, M. & Gojobori, T., "Simple methods for estimating the numbers of synonymous and
  nonsynonymous nucleotide substitutions", *Molecular Biology and Evolution* 3(5), 418–426
  (1986)：同义位点的三分之一计数法、多碱基差异的路径平均、`dN/dS` 的定义。屏上的 `S`、`Sd`、
  `pS`、`dS` 都是文中的记号。
- Jukes, T. H. & Cantor, C. R., "Evolution of protein molecules", in *Mammalian Protein
  Metabolism* III, 21–132 (1969)：`d = -3/4·ln(1 - 4p/3)`，多命中的校正。
- 没有讲义可依：`ref/` 的十九讲与 `pgr` 里都没有分子进化这一课（§2.5 那张表的结论），这是
  「去读论文另找一屏」走通的第七次。

## 27. 群体分化（`Fst` / `Gst` / `NEI-1973`）

### 27.1 是什么

一个物种分成若干亚群，总体的遗传多样性可以拆成「群内」与「群间」两部分。Nei 1973 用期望杂合度
来拆：`Ht` 是把各亚群合并之后的期望杂合度，`Hs` 是各亚群期望杂合度的平均，`Gst = (Ht − Hs)/Ht`
就是被「分成两群」解释掉的那一份。Wright 更早的方差定义（`var(p) / p̄(1 − p̄)`）在双等位位点上
与它等价。这个数有几个众所周知的毛病：上限不是 1、会随群内多样性一起变小、多个位点怎么平均
没有唯一答案——这三条恰好是这一屏要讲的东西。

### 27.2 我们取用的

- **两个样本、每点十条染色体**：`p` 只能是 0.1 的整数倍，屏上那两条横条的右端就是 `p`，读者
  能一眼对上「十条里几条」。
- **`Ht` 与 `Hs` 都用 `2p(1 − p)`**（两点群体、双等位）：一个位点的分子是 `Ht − Hs`，账本把
  分子与分母**各自累加**再相除，这是 Nei 的 `Gst`，不是「逐位点比值再平均」。
- **上限 `(1 − Hs)/(1 + Hs)`**：Hedrick 2005 的 `Fst_max` 在 `K = 2` 时的样子（`K − 1` 约掉）。
  屏上用来说明 0.14 已经走到 0.43 的三成四。Wright 1978 那四档（0.05–0.15 中等、0.15–0.25 很大）
  是拿 1 当满格写的，而两个样本的满格只有 0.43——刻度与顶不是一回事，这是这一屏唯一一句劝读者
  别照档读的话。
- **时间轴是「设问 + 一个位点一拍 + 除法 + 报账」**（`timeline_len` = 位点数 + 3）：一拍加的是
  两个杂合度，不是计数；除法与报账各占一拍，因为「除出来是多少」和「这个数怎么读」是两件事。

### 27.3 我们改的、没搬的

- **十二个位点、每群十条**：真实数据是上万个 SNP、几十个个体，还要报取样方差与置信区间。
  屏上只保留「分子分母各自累加」这一条，量级靠文字交代。
- **只做两点群体、双等位**：多等位、多群体的 `Gst` 是同一公式的求和形式，画在屏上不添新意。
- **不算 Weir & Cockerham 1984 的 `θ`**：它修的是样本量与不等取样，属于估计量问题；屏上的
  频率是「真频率」，没有抽样误差可修。
- **不做 Jost 2008 的 `D`**：那句批评（`Gst` 不衡量分化）放进了讲义与屏下那句 note，没有做成
  屏上并列的第二个数——两个统计量并排，读数就变成两难，这一屏要的是一个数怎么读。
- **单点 `Fst` 的方差、离群位点筛选**（`BayeScan` 那一类）不做：那需要几百上千个位点才谈得上。

### 27.4 出处

- Nei, M., "Analysis of gene diversity in subdivided populations", *PNAS* 70(12), 3321–3323
  (1973)：`Ht` / `Hs` 的定义与 `Gst = (Ht − Hs)/Ht`。
- Wright, S., "The genetical structure of populations", *Annals of Eugenics* 15(1), 323–354
  (1949)：`Fst = var(p) / p̄(1 − p̄)`。**年份是 1949**，DOI `10.1111/j.1469-1809.1949.tb02451.x`
  与 PMID 24540312 都记在 1949 年 1 月；文献里常见的「Wright 1951」是误引（这一卷跨年装订，
  容易记错）。
- Wright, S., *Evolution and the Genetics of Populations*, Vol. 4（University of Chicago Press,
  1978）：`Fst` 的四档口语刻度——0–0.05「很小」、0.05–0.15「中等」、0.15–0.25「很大」、0.25
  以上「极大」。这一屏的错办法就是照着它读；它的问题不是这四档写错了，而是它拿 1 当满格，
  而两群内部的多样性一高，满格就不是 1。常被转引作 p. 85。
- Hedrick, P. W., "A standardized genetic differentiation measure", *Evolution* 59(8), 1633–1638
  (2005)：`Fst_max = [(K − 1)(1 − Hs)] / (K − 1 + Hs)`，`Summary::ceiling()` 就是它的 `K = 2`。
- Jost, L., "GST and its relatives do not measure differentiation", *Molecular Ecology* 17(18),
  4015–4026 (2008)：`Gst` 必然随 `Hs` 趋零，所以它不单调、不能当分化读。
- Meirmans, P. G. & Hedrick, P. W., "Assessing population structure: FST and related measures",
  *Molecular Ecology Resources* 11(1), 5–18 (2011)：上面几条的综述，也是「换个 `Hs` 就是另一个
  意思」这句的出处。
- Weir, B. S. & Cockerham, C. C., "Estimating F-statistics for the analysis of population
  structure", *Evolution* 38(6), 1358–1370 (1984)：修样本量与不等取样的 `θ`，§27.3 说明为什么
  这一屏不算它。
- 没有讲义可依：`ref/` 的十九讲与 `pgr` 里都没有群体遗传这一课（§2.5 那张表的结论），这是
  「去读论文另找一屏」走通的第八次。

## 28. profile HMM（`DURBIN-PROFILE` / HMMER `globins4`）

### 28.1 是什么

Durbin、Eddy、Krogh、Mitchison 1998 年第 5 章把「一串比对」变成「每列一张价目表」的模型：
每个位置有 match / insert / delete 三个状态，发射概率与转移概率都从比对里数出来。
HMMER 3 手册的 tutorial 拿 4 条球蛋白当第一个例子——人 α、人 β、鲸肌红、七鳃鳗——
`tutorial/globins4.sto` 就是那份比对：4 条、171 列，863 字节。

### 28.2 我们取用的

- **第 36–53 列，共 18 列（屏上编号 1–18，与文件列号差 35）**：这一段是文件里最长的无空位
  区间（31–57），四票每列都在，所以「n 票」的算术不用为空位另设分母。段里既有四票全同的列
  （屏上第 1、5、13 列，即文件第 36 的 `G`、40 的 `L`、48 的 `P`），也有四票各不相同的列
  （第 2、6、10、12、14 列，即 37 `G A Q V`、41 `G E I V`、45 `V L K T`、47 `Y F H T`、
  49 `W T E A`），「位置特异性矩阵」的正反两面都在一屏里。
- **拉普拉斯 +1、背景 1/20 的 log2 优势**：`p = (n+1)/24`、`q = 1/20`，价目只有五档：0 票
  −0.26、1 票 +0.74、2 票 +1.32、3 票 +1.74、4 票 +2.06。以「百分之一比特」的整数存
  （−26 / 74 / 132 / 174 / 206），账目用整数加，屏上除 100 打印——一帧的数因此加得起来
  （`LESSONS.md` §43）。
- **手算的五个数**：参考行（HBB 那一段）自评 22.18（18 列，满分 37.08）；第 13 列 `P→A`
  罚 2.32，落到 19.86；第 14 列 `W→A` 一分不掉（仍是 22.18，那一列本来就有一票 `A`）；第二个
  样例两条 query 都改成 16/18——改在两个四票全同的列上是 17.54，改在两个四票各异的列上是
  20.18。

### 28.3 我们改的、没搬的

- **171 列只取 18 列**：整条球蛋白画不进一屏，取的是中间那段无空位的螺旋；屏上的列号重新
  从 1 开始，与文件里的列号差 35——`core/profile.rs` 的样例注释里写明了这一条，否则旁白说
  「第 13 列」读者在文件里找不到。
- **只做发射，不做 I / D 与 Baum–Welch**：插入与缺失状态、前向-后向、参数学习都留着，
  屏上只说一句「真模型还有两个状态」，空位沿用 `align` 的仿射价目。`BASICS.md` §41 那条空白
  因此只补了一半——补的是「从比对建表」，不是「训练模型」。
- **不用 Plan7 架构**：局部 / 全局、多 hit、E 值都是搜索器的事，与「位置特异性矩阵」无关。
- **不用 HMMER 实际跑出来的分数**：屏上的数按上面那条公式手算，谁都能在纸上核对；HMMER 的
  分数带 Plan7 的长度校正与转移先验，对不上账。

### 28.4 出处

- Durbin, R., Eddy, S., Krogh, A., Mitchison, G., *Biological Sequence Analysis: Probabilistic
  Models of Proteins and Nucleic Acids*, Cambridge University Press (1998)：第 5 章 profile HMM，
  发射与转移的定义，以及 Viterbi 在模型上的走法。
- HMMER 3 用户手册（`hmmer.org`，tutorial 一节）：`globins4.sto` 与 `globins45.fa` 两个文件，
  以及 `hmmbuild` / `hmmsearch` 的用法。HMMER 的许可是 BSD-3-Clause。
- 文件：<https://github.com/EddyRivasLab/hmmer> 的 `tutorial/globins4.sto`；离线副本在
  `ref/hmmer-globins/`（863 字节，MD5 `91e43c465d7be149ec4e8cac10a9ebec`），重抓命令写在
  `ref/README.md`。
- 没有讲义可依：`ref/` 的十九讲里 HMM 只到 Viterbi 与 CpG 岛（§14），profile 这一半没有；
  `pgr` 与 `nwr` 里也没有。这是「去读论文另找一屏」走通的第九次。

## 29. 多模式匹配（`AHO-CORASICK`）

### 29.1 是什么

Aho 与 Corasick 1975 年那篇的任务不在生物学里，在书目检索：一堆关键词、一篇文本，找出所有
关键词的每一次出现。做法是把关键词建成一台状态机——先按共同前缀并成一棵树，再给每个节点补
一条"失败指针"，指向"还是某个关键词前缀的那条最长后缀"——然后文本从头到尾只过一遍。

原文摘要里有两句话值得抄在屏幕上：构建代价正比于关键词长度之和；扫文本时的转移次数
**与关键词个数无关**。

### 29.2 我们取用的

- **三幕的结构就是论文的三段**：建树、补失败指针（按宽度优先，父的失败指针是子的起点）、
  扫一遍。三幕缺一条都讲不通：只看树，读文本时每错一个字符就得回根；只看失败指针，不知道
  它指向谁。
- **六个模式、19 个碱基的文本**：文本是 `GATTACA` 重复两次加半个（`GATTACAGATTACAGATTA`），
  模式是 `GAT` / `GATT` / `AT` / `ATTA` / `TAC` / `CAG`。故意留下两种结构：前缀包含
  （`GAT ⊂ GATT`、`AT ⊂ ATTA`，所以 19 个字符只长 14 条边）和后缀撞车（`GAT` 的失败指针
  指向 `AT`，于是第 3 个碱基同时报两个模式；`ATTA` 读完落到 `TA`，再读 `C` 报出 `TAC`，
  中间没有回根）。
- **两种做法都精确数**：朴素法按"每个起点 × 每个模式，逐字符比到失配"真数一遍字符比较次数；
  自动机记的是文本长度加失败跳转次数。屏幕把两个数并排摆着，不写"快很多"。
- **命中数**：`GAT` 3、`GATT` 3、`AT` 3、`ATTA` 3、`TAC` 2、`CAG` 2，合计 16 次。

### 29.3 我们改的、没搬的

- **不做输出链接（output link）**：原论文里失败链上的多个命中要靠输出链接串起来；屏上只有
  六个模式、最深四层，直接沿失败链走一遍就够了，屏幕上也不多一条线。
- **不做完整转移表 / 自动机的持久化**：那是工程实现（AC 的常见变体是补成 DFA，查表 O(1)），
  教学上没有新东西，屏幕上反而看不见"失败"这件事。
- **不接真实工具**：接头裁剪、多模体扫描的工程细节（双端、错配容错）都不在屏上；这一屏只
  讲"多个模式、一遍扫完"。

### 29.4 出处

- Aho, A. V., Corasick, M. J., "Efficient string matching: an aid to bibliographic search",
  *Communications of the ACM* 18(6):333–340 (1975)，DOI 10.1145/360825.360855。
- 没有讲义可依：`ref/` 的十九讲里没有多模式匹配（第 14 讲的后缀树是另一条路，且判了不做），
  `pgr` 与 `nwr` 里也没有。这是「去读论文另找一屏」走通的第十次。

## 30. 溯祖（`KINGMAN-COALESCENT`）

### 30.1 是什么

Kingman 1982 年那篇把"一个样本的祖先"写成一个连续时间的马尔可夫链：现在的 n 条谱系往回
看，任意两条以每代 1/N 的概率合并（N 是单倍体有效群体大小），所以 k 条谱系每代的合并速率是
C(k,2)/N。合并到一条，就是这一样本的共同祖先（MRCA）。

它的用处不是"造一棵树"，而是回答"这棵树有多不可靠"：同一样本、同一段序列，换一个群、换
一段染色体，树的形状就不一样，而它们是同一个物种。

### 30.2 我们取用的

- **8 条谱系、7 次合并、一组固定的等待时间**（以 N 为单位：0.07 / 0.11 / 0.03 / 0.19 /
  0.06 / 0.31 / 0.42）。这一棵是**一次实现**，不是期望：深度 1.19N，比期望的 1.75N 浅——
  中位数本来就低于期望，这一点讲义里点一句。
- **三个可以核对的数**：E[MRCA] = 2N(1 − 1/n) = **1.75N**；期望总枝长 = 2N·H_{n−1} =
  **5.19N**（H₇ = 2.5928…）；同样 θ 下样本的期望多态位点数 = θ·H_{n−1}，n = 2 时是 θ、
  n = 8 时是 2.59θ——样本翻四倍，位点只涨 2.6 倍。
- **来历的条数**：n 条谱系的"标号历史"共 n!(n−1)!/2^{n−1} 种，n = 8 时是 1,587,600。
  这一棵只是其中一种，屏幕上把它当末拍的落点。
- **每次合并等多久是记在 core 里的常数**，不靠随机数：屏幕要能重放，且相邻两拍的数字要能
  加起来（`LESSONS.md` §43）。

### 30.3 我们改的、没搬的

- **不做突变、不做重组**：谱系边的长度换成序列差异要再过一层突变模型（无限位点下 π = θ），
  这一屏只到"树有多深"，把"差异 = 分歧时间"这个误读留在讲义里点破。
- **不做溯祖模拟器**：不画分布、不重复抽样；期望值以文字给出，画面上只有一次实现。
- **不做不完全谱系分选（ILS）**：那需要"物种树 + 群内溯祖"两层，是另一屏的事；这里只讲
  一个群内部。
- **时间轴是倒着的**：这是全项目第一次让 tick 往早走，讲义与旁白都得说清"上一拍是更近的
  现在"，否则读者以为是建树。

### 30.4 出处

- Kingman, J. F. C., "The coalescent", *Stochastic Processes and their Applications*
  13(3):235–248 (1982)，DOI 10.1016/0304-4149(82)90011-4。
- 期望值用的是同一套定义（单倍体、Wright–Fisher、每代合并概率 C(k,2)/N）：E[T_k] = 2N/(k(k−1))，
  对 k = 2..n 求和得 2N(1 − 1/n)；总枝长 Σ k·E[T_k] = 2N·H_{n−1}。
- 没有讲义可依：`ref/` 十九讲与 `pgr` / `nwr` 都没有群体遗传的祖先过程。第十一次。

## 31. 树上的似然（`FELSENSTEIN-LIKELIHOOD`）

### 31.1 是什么

Felsenstein 1978 年那篇算的是一个很尖锐的问题：给越来越多的数据，简约法会不会**收敛到错的
树**？结论是"会"——只要谱系之间的进化速率差得够多，并行变化就会多过"有用的"变化，于是
"变化最少"的树稳定地不是真树。这不是"数据不够"，是方法本身不一致（inconsistent）。

1981 年那篇给出可算的做法：把每个位点看成沿树做的一次马尔可夫过程，内部节点的每种取值各留
一个部分似然（"若这里取 A，下面的叶子有多像"），叶子上就是观测，根上按先验加权求和，得到
这一位点的概率；各位点独立，乘起来（或对数加起来）就是整份数据的似然。这就是剪枝算法。

### 31.2 我们取用的

- **四个分类群、两态字符**：把 A/G 与 C/T 各压成一类（嘌呤 / 嘧啶）。两态让每个内部节点只有
  两个数，屏幕上放得下；Felsenstein 1978 自己用的就是二态性状。
- **枝长挑成 `e^{−t}` 的整数分数**：长枝同则 3/4、短枝同则 7/8，所以每个节点的部分似然都是
  几百几千分之一，纸上核得动，屏幕上也不会出现一屏小数。
- **两条无根拓扑**：T1 = ((A,B),(C,D))，T2 = ((A,C),(B,D))。A 与 C 走长枝、B 与 D 走短枝。
- **八个位点，分两半**：四条写成 A 与 C 同态（看着像一对），四条写成 A 与 B 同态。于是两种
  分组的变更数都是 12 —— 数变更分不出来，似然差 0.676 纳特。第二个样例位点一字不改，只把
  长枝抹平，似然差正好变成 0。
- **对数似然按千分之一奈特累加**：一帧的数加得起来（`LESSONS.md` §43），显示的差就是两个
  整数之差，不是浮点尾巴。

### 31.3 我们改的、没搬的

- **不演示 1978 那条结论本身**。真正的"一致地选错树"要三样东西一起上：四态字符、每棵候选
  树**重新拟合**自己的枝长、数据量足够大。这一屏的枝长是给定的、字符是二态的——在这种设置
  下可以算出来，两种方法对"哪棵树更好"的排序**总是一致**（简约法其实是"支持某分组的位点数
  最多"，似然是同样这些位点按枝长加权求和，两者同号）。所以我们不印"简约法选错了"，只印
  这一屏真能兑现的那句：**数变更打平的地方，似然还有话说；枝长抹平，似然也哑**。
- **不估枝长、不搜树**：枝长是给定的（这正是一屏能讲完的原因），"最大似然"四个字里**最大**
  那一半没做——那是搜索，屏幕上是另一件事。
- **不做 GTR / Γ 速率变异**：一个参数都没有的 JC 二态模型已经把"变更的价钱由枝长决定"讲透；
  多参数只会把注意力挪到参数上。
- **不做统计检验**：似然比检验、自举支持度都不画（自举另有判语，见 §1.1）。
- **不做插入缺失**：位点对齐是给定的，与 `align` 那套价目无关。

### 31.4 出处

- Felsenstein, J., "Cases in which parsimony or compatibility methods will be positively
  misleading", *Systematic Zoology* 27(4):401–410 (1978)，DOI 10.1093/sysbio/27.4.401。
- Felsenstein, J., "Evolutionary trees from DNA sequences: a maximum likelihood approach",
  *Journal of Molecular Evolution* 17(6):368–376 (1981)，DOI 10.1007/BF01734359
  （PMID 7288891）——剪枝算法与似然比检验都在这一篇。
- 没有讲义可依：`ref/` 十九讲里讲树的是距离法与字符法，没有似然；`pgr` / `nwr` 也没有。
  第十二次。

## 32. 差异表达的噪声（`ROBINSON-SMYTH-NB`）

### 32.1 是什么

RNA-seq 的结果是一张计数表：几列样本、几百上千行基因。最自然的检验是"两组均值差多少"，
最自然的噪声模型是 Poisson（方差等于均值）。这条路上有两个坑，Robinson & Smyth 2007 处理
的是第二个。

第一个坑是**每个基因的计数比 Poisson 抖得多**。同一样本做三遍，计数的方差往往远大于均值：
生物学重复之间个体差异、建库效率、捕获偏差都会进来。把方差写成 `V = m + φm²`，`φ` 就是
离散度（dispersion），`√φ` 是生物学变异系数 BCV；`φ = 0` 就退回 Poisson。这个模型叫负二项。

第二个坑是**`φ` 估不准**。三个重复每个条件，一个基因只有四个自由度，它自己的 `φ` 抖动得
比信号还大。论文的做法是把各基因的 `φ` 向一个共同值**收拢**（条件加权似然，本质上是一个
经验贝叶斯的先验），于是每个基因借了邻居的信息，检验的自由度没变、稳定性大增。

### 32.2 我们取用的

- **6 个基因 × 2 条件 × 3 重复**。计数写成对称三元组 `m−d, m, m+d`：均值是 `m`，组内方差
  正好是 `d²`——读者拿三个数就能在纸上核对，不用套公式。
- **矩估计而不是加权似然**：`φ = Σ(V_g − m_g) / Σm_g²`，分子是"比 Poisson 多出来的那部分"
  逐基因累加，分母是各基因均值的平方累加（等价于按自由度加权，因为每个基因的自由度相同）。
  这是 `estimateCommonDisp` 的矩估计版；论文的加权似然在屏上无法一步一步看，见 32.3。
- **算出来的三个数**：`Σ(V − m) = 1479`、`Σm² = 9396`、`φ = 0.157`（BCV = `√0.157` ≈ 0.40）。
  六个基因各自的 `φ` 从 0（`V = m`，恰好 Poisson）到 0.24（差得离谱）——这正是"必须收拢"的证据。
- **一个基因的两次判决**：两组均值 10 与 20（差 10 次）。按 Poisson，均值的标准差是
  `√((10+20)/3) = 3.16`；按 `φ = 0.157`，是 `√((25.7+83.0)/3) = 6.02`，同一个差只剩 1.66。
  3.16 过 1.96、1.66 不过——同一份数据、两个噪声模型、两个结论。
- **恰好 Poisson 的那个基因**（两组都是 `(6,9,12)`，方差 9 等于均值 9）贡献 `V − m = 0`，
  屏上留着它，是为了让"有的基因真的不抖"看得见。

### 32.3 我们改的、没搬的

- **不做加权似然的收拢**：论文把各基因的 `φ` 按条件加权似然向共同值收，权重取决于每个基因
  的精度。屏上用的是矩估计的**硬收拢**（所有基因用同一个 `φ`），因为加权似然每一步都在算
  一个看不见的权重，读者只能看结果。差别在讲义里点一句。
- **不做检验、不给 p 值**：屏上只到 z（差除以标准差），p 值与多重校正是 `fdr` 那一屏的事，
  两屏分工写在讲义里。
- **不做 GLM、不做多因子设计**：论文后来的推广（2012 年那篇）支持多因子与协变量；这一屏是
  两组、三个重复，最小可讲的样子。
- **不画原始计数分布**：右栏是"均值 vs 方差"的散点，不是计数的直方图。理由是散点上一眼能
  看出"全在 `y = x` 之上"，直方图要逐个基因比。

### 32.4 出处

- Robinson, M. D., Smyth, G. K., "Moderated statistical tests for assessing differences in
  tag abundance", *Bioinformatics* 23(21):2881–2887 (2007)，DOI 10.1093/bioinformatics/btm453
  （PMID 17881408）——负二项、`φ` 的收拢、以及"重复很少时也能用"这三点都在这篇里。
- 没有讲义可依：`ref/` 十九讲没有表达量的统计模型，`pgr` / `nwr` 里也没有计数模型。第十三次。

## 33. 连锁与重组（`HALDANE-LINKAGE`）

### 33.1 是什么

同一条染色体上的两个位点，在一次减数分裂里会不会被拆开？会，只要两者之间发生一次交叉
（chiasma）。**重组率 θ** 就是"被拆开"的频率：0 表示从不分开，1/2 表示与"毫不相干"没有
区别——所以 1/2 是 θ 的天花板，不是 1。

麻烦在于 θ **不能相加**。A–B 之间 0.3、B–C 之间 0.3，A–C 不是 0.6：两条区间里各发生一次
交叉时，两端的等位基因又回到原来的组合（双交换），配子在 A–C 上是**非重组**的。Haldane
1919 给的办法是把 θ 换算成"平均交叉次数" `d`（摩根）：

```
d = −½·ln(1 − 2θ)          θ = (1 − e^{−2d})/2
```

`d` 可以相加（交叉沿染色体按 Poisson 分布、互不干扰），加完再换回 θ，永远落在 [0, 1/2) 里。
这个假设叫"无干扰"；真实数据里一次交叉会压低邻近再一次的概率（干涉），所以 Haldane 的 `d`
在长距离上会略微高估。

**LOD** 是另一件东西：`log10[L(θ̂) / L(θ = 1/2)]`，即"数据支持连锁"比"数据支持无关"强多少
个数量级。Morton 1955 定的门槛 3 至今还在用（1000 : 1）。

### 33.2 我们取用的

- **100 个配子、三个位点、四类**：非重组 49 / 左段重组 21 / 右段重组 21 / 双交换 9。
  `θ1 = (21+9)/100 = 0.30`、`θ2 = 0.30`、双交换率 0.09。
- **两个数并排**：相加得 0.60（不可能），按双交换修正 `0.30 + 0.30 − 2×0.09 = 0.42`。
  0.42 与"把两段分子相加再除以总数"（60/100）也差 18 个配子——那一处正是双交换被数了两次。
- **Haldane 来回一趟**：`d = −½·ln(0.4) = 0.458` 摩根，两段相加 0.916，换回
  `θ = (1 − 0.16)/2 = 0.420`，与直接修正的结果一致。这一步是这一屏的收口：距离能加，θ 不能。
- **LOD = 3.57**：`30·log10(0.6) + 70·log10(1.4) = −6.66 + 10.23`。刚好过 3 那条线，所以
  "一个家系勉强够"这句话是数出来的，不是感觉。
- **双交换率恰好等于两段之积**（0.09 = 0.3 × 0.3）：样例按"无干扰"造的，所以屏上两条路
  给出同一个 0.420。真实数据会略低于这个乘积（干涉），这一点写进讲义而不画。

### 33.3 我们改的、没搬的

- **不做家系、不做似然曲线**：真实连锁分析要从谱系里数信息量（相已知还是未知、外显率），
  屏上直接给"100 个配子、多少重组"，把统计那一层剥掉。LOD 只算区间 1，不重拟合。
- **不做干涉**：Kosambi 的映射函数、四点交叉的模型都不画；`d` 与 `θ` 的往返只用 Haldane
  一个函数。
- **不做连锁不平衡（LD）**：那是群体里两个位点的**关联**，与家系里的重组是两件事，且与
  `fst` 的位点表容易混。判语记在这里，免得下一个人再想一遍。
- **不给基因型矩阵**：`phase` 那一屏已经有 read × 位点的矩阵，这一屏再摆一张会让人以为
  是同一件事。

### 33.4 出处

- Haldane, J. B. S., "The combination of linkage values, and the calculation of distances
  between the loci of linked factors", *Journal of Genetics* 8:299–309 (1919)。这一卷没有
  逐篇 DOI，卷期页以印度科学院（IAS）的扫描页为准（Volume 8, Issue 4, September 1919）。
- Morton, N. E., "Sequential tests for the detection of linkage", *American Journal of
  Human Genetics* 7(3):277–318 (1955)，PMID 13258560（PMCID PMC1716611），亦无 DOI。
  LOD 3 那条门槛出自这一篇。
- 没有讲义可依：`ref/` 十九讲没有连锁分析；`pgr` / `nwr` 里也没有遗传图谱。第十四次。

## 34. 打分表的标定（`KARLIN-ALTSCHUL`）

### 34.1 是什么

`blosum` 那一屏把"同一列里两个字母互换了多少次"数成对数几率，得到一张表。可是那张表还
不能直接拿去算显著性：分数加得越大，随机序列也越容易攒出高分，需要一个尺度把"分数"换成
"概率"。

Karlin & Altschul 1990 给了这个尺度：设字母的背景频率是 `p_i`、矩阵是 `s_ij`，则存在唯一
正数 λ 满足

```
Σ_i Σ_j p_i p_j e^{λ s_ij} = 1
```

高分段的分数就服从 `P(S > x) ≈ K·e^{−λx}`，`K` 是另一个常数（与矩阵、背景有关）。**这个方程
有正根的前提是矩阵的期望分数为负**：`Σ p_i p_j s_ij < 0`。期望分数不为负，随机序列的平均
分数就不降反升，攒高分变得平常，`e^{−λx}` 这条尾巴就不存在。

### 34.2 我们取用的

- **四个字母、均匀背景、`+1 / −1` 的表**：`f(λ) = 0.25e^λ + 0.75e^{−λ}`。令 `t = e^λ`，
  `0.25t + 0.75/t = 1` 化成 `t² − 4t + 3 = 0`，`t = 1` 或 `3`——`t = 1` 即 `λ = 0`，
  是"什么都没发生"的那个平凡根；要找的是 `λ = ln 3 = 1.0986`。纸上一行就能核。
- **曲线从 (0, 1) 出发**：因为 `Σ p_i p_j = 1`，`f(0)` 恒等于 1，与矩阵无关。它在 0 处的
  斜率是 `Σ p_i p_j s_ij`，也就是期望分数。这一条把"期望分数为负"翻译成了一句看得见的话：
  **曲线先扎到 1 以下，才可能再回到 1**。
- **能乘不能加**：整体乘 `c > 0`，方程变成 `f(cλ) = 1`，根就是 `λ/c`（`×2` 后 `λ = ln3/2`）；
  给每格加一个常数就不一样了——`+1` 使表变成 `+2 / 0`，`f(λ) = 0.25e^{2λ} + 0.75 ≥ 1`，
  在 `λ > 0` 上再不下探，无根。BLAST 的 BLOSUM62 之所以是 `×2` 取整的版本，正是因为它只
  乘了一个正数、换了个单位，λ 与 K 跟着换而已。
- **期望分数 −0.5**：`0.25×1 + 0.75×(−1)`。这就是曲线在 0 处的斜率，也是"这张表能用"的
  唯一凭据。

### 34.3 我们改的、没搬的

- **不算 K、不算 E 值**：`K` 要解另一个积分（高分段的对数修正），E 值是 `evalue` 那一屏的
  事。这一屏只到"λ 存在不存在"。
- **不接 BLOSUM62 的 20×20**：四百格在屏上放不下，而且 λ 会变成一串要查表的小数；四字母
  均匀背景能把方程化成一元二次，读者自己能解。
- **不做真实背景频率**：按标准的氨基酸背景算 λ，数值会依赖具体背景表，屏上核不动。
- **不做空位罚分**：带空位的 λ 只能数值求解，且 BLAST 实际用的是"先算无空位、再按经验修"。

### 34.4 出处

- Karlin, S., Altschul, S. F., "Methods for assessing the statistical significance of
  molecular sequence features by using general scoring schemes", *PNAS* 87(6):2264–2268
  (1990)，DOI 10.1073/pnas.87.6.2264（PMID 2315319）。λ 的方程与"期望分数必须为负"都在
  这一篇；`K` 与 E 值的形状见同作者的后续工作。
- 没有讲义可依：`ref/` 十九讲没有打分矩阵的统计基础；`pgr` / `nwr` 里也没有。第十五次。

## 35. 置换检验（`PHIPSON-SMYTH-PERMUTATION`）

### 35.1 是什么

置换检验回答一个比"显著吗"更靠前的问题：**这 12 个数分成两组，差 45，这个 45 算大吗？**
零假设只有一句——两组标签可以互换。所以把 12 个标签重新分给两组、再算一次统计量，
得到的那些值就构成"如果没有组别这回事，这个统计量会长什么样"。观察值落在这堆值的哪一头，
就是 p。

有两种算法，差别只在分母：

```
所有分法都枚举一遍        p = (比观察值更极端的种数) / (全部种数)
只随机抽 B 次            p = (k + 1) / (B + 1)      k = B 次里 ≥ 观察值的次数
```

**分子分母同加 1 的理由**：观察值自己那一份分法也在零分布的种数里，它必然被算作"至少这么
极端"的一次。抽样做 B 次，加上原样不动的那一次，一共 B+1 个等可能结果，其中至少 1 个达标。

### 35.2 我们取用的

- **12 个数、两组各 6 个**：`C(12,6) = 924` 种分法。这个规模小到可以**穷举**，所以屏上的抽样
  结果有一条独立的对照线——这正是它值得做成一屏的原因：抽样与穷举并排放着，误差不是
  估出来的，是看得见的。
- **默认样例完全分开**（六个最小对六个最大）：和 92 与 137，差 45。45 是全部 924 种分法里
  最大的那一种（它自己的镜像也达标，所以穷举给出 `2/924 = 0.0022`）。24 次抽样一次都没追上，
  `k = 0`：`0/24 = 0.000`，而 `1/25 = 0.040`。
- **第二例两组交错**：和 100 与 106，差 6。24 次里 19 次达标，`19/24 = 0.792` 与
  `20/25 = 0.800`；穷举 `714/924 = 0.773`。抽样在 p 大的时候是准的——**失真只发生在小 p 处**。
- **分辨率**：能报出的最小 p 就是 `1/(B+1)`。24 次洗牌的下限是 0.040，所以默认样例的真实答案
  （0.0022）在这台"洗牌机"上根本印不出来；想报到 0.002 至少要 462 次。
- **洗牌序列固定**：core 里用固定种子的 xorshift32 做 Fisher-Yates，所以每次跑出来一样。
  这是**可复现**的要求，不是随机性——样例数据写死在代码里，若洗牌也随机，"屏幕上那个 0.040"
  就每次都不一样，测试无从钉住。真实程序里这一步当然是随机的。

### 35.3 我们改的、没搬的

- **不做多重检验**：这正是 `fdr` 那一屏，两屏的分工写在 `PLAN.md` §5。这一屏只有一个统计量、
  一个 p 值。
- **不做 t 检验对照**：屏上若并排放一个 t 检验的 p，读者会以为这屏在比较两种检验的优劣。
  它要说的只有一句——p 可以数出来，数的分母是 B+1。
- **不做"统计量换一个 p 就变"的样例**：中位数差与均值差在同一份数据上给不同的 p，这一点
  屏上只用一句旁白点到，因为真正演它要再加一幕、再换一套零分布。
- **不做置换对象的选择**（成对数据要按对洗、分层数据要在层内洗）：这是真实分析里最容易
  出错的地方，但每个都要单独一屏，且样例数据会复杂到屏上放不下。

### 35.4 出处

- Phipson, B., Smyth, G. K., "Permutation P-values Should Never Be Zero: Calculating Exact
  P-values When Permutations Are Randomly Drawn", *Statistical Applications in Genetics and
  Molecular Biology* 9(1):Article 39 (2010)，DOI 10.2202/1544-6115.1585（PMID 21044043）。
  `(k+1)/(B+1)` 与"少算约 1/m"都在这一篇；它同时把 Dwass 1957 与 Barnard 1963 里被忘掉的
  精确表达式重新提了出来。
- Fisher, R. A., *The Design of Experiments* (Oliver & Boyd, Edinburgh, 1935) —— 随机化检验的
  源头，那时还是"枚举全部排列"。
- Haig, D., Hurst, L. D., "A quantitative measure of error minimization in the genetic code",
  *Journal of Molecular Evolution* 33(5):412–417 (1991)，DOI 10.1007/BF02103132。**这是讲义里
  唯一一次真跑过置换检验的地方**（第 19 讲 p41–p43）：把密码子表在"保持每个氨基酸的简并度"
  的前提下洗一万次，看自然码的极性需求平均变化排第几。讲义写"比九千九百九十八个好"，论文
  写"比 99.98% 的随机码更小"——同一个数，也就是 `p = 2/10000 = 0.0002`；按这一屏的公式得
  `3/10001 = 0.0003`。**那多出来的一次就是"原样不动"那一份**，一个真实发表过的数字上能看见它。
- 方法本身不在讲义里（那一页只报结果、不给算法），所以仍然算"去读论文另找一屏"的第十六次。

## 36. 哈迪–温伯格（`HARDY-WEINBERG-WAHLUND`）

### 36.1 是什么

随机交配、无选择、无迁移、群体足够大，四条一起成立时，一个位点的三种基因型频率由等位频率
一步乘出来：

```
p = freq(A)   q = freq(a)   AA : Aa : aa = p² : 2pq : q²
```

这不是"定律"，是一个**乘法**：两条配子随机碰到一起。它的用处是给出一张**只有三个数、
一个自由度**的期望表——等位频率定了，三格就定了，所以偏离只能有一个方向：杂合子多了还是少了。
Wright 的 `F_IS` 就是把这个偏离写成一个比例：

```
F_IS = 1 − (观测杂合子) / (期望杂合子 2pq)     正值 = 少了，负值 = 多了
```

**同一种偏离有两个来源。** 近交让个体从同一个祖先拿两份等位，杂合子变少；群体分层（Wahlund
效应）合并不同频率的亚群，也让杂合子变少。后者有一个漂亮的恒等式：亚群内部各自完美 HWE 时，
合并群体的 `F_IS` 恰好等于亚群之间的 `F_ST`：

```
F_ST = Var(p) / (p̄ q̄)          H_T = 2p̄q̄,   H_S = 2(p̄q̄ − Var(p)) ,  F_IS = (H_T − H_S)/H_T
```

### 36.2 我们取用的

三个群体，**等位频率全是 0.6**、N 都是 200、期望都是 `(72, 96, 32)`：

| 群体 | `AA : Aa : aa` | 观测杂合子 | `F_IS` | `χ²` |
| --- | --- | --- | --- | --- |
| 随机交配 | 72 : 96 : 32 | 96 | 0 | 0 |
| 近交（`F = 0.5`） | 96 : 48 : 56 | 48 | 0.5 | 50 |
| 两个亚群合并 | 90 : 60 : 50 | 60 | 0.375 | 28.1 |

第三行拆开是 `(81, 18, 1)` 与 `(9, 42, 49)`，各 N = 100、各 p = 0.9 与 0.3，两行都**恰好**
落在 `p² : 2pq : q²` 上（`χ² = 0`）。合并的 `Var(p) = 0.09`、`p̄q̄ = 0.24`，`F_ST = 0.375`，
与合并表的 `F_IS` 一位不差。

这一组数选 p = 0.6 是有意的：`p² = 0.36`、`2pq = 0.48`、`q² = 0.16` 乘 200 都是整数，屏上
没有一个小数是为了取整凑出来的。

### 36.3 我们改的、没搬的

- **`χ²` 只当读数，不当判据**：`χ²` 在这里的角色是"偏离有多大"的一个刻度，而它的渐近分布在
  小样本 + 罕见等位基因下会膨胀（Wigginton 2005 的整篇就是这个）。屏上三个 `χ²` 都远大于
  临界值或恰为 0，所以取哪个判据都一样；真要做检验得换精确检验。
- **不做多位点**：`F_IS` 与 `F_ST` 在多位点上的合并（按 Nei 的 `G_ST` 或 Weir–Cockerham 的
  `θ`）没搬。`fst` 那一屏做的正是这个合并，两屏共用一句话："分子分母各自累加"。
- **不做 Wahlund 的连续版本**（地理渐变、距离隔离）：那要地图和距离矩阵，是 `fst` 与
  `coalescent` 的地盘。
- **不解释"偏离 = 有选择"**：偏离还能来自选择、突变、迁移，屏上只给了两个来源，因为只有
  这两个能在一张三格表里算出来。

### 36.4 出处

- Hardy, G. H., "Mendelian Proportions in a Mixed Population", *Science* 28(706):49–50 (1908)，
  DOI 10.1126/science.28.706.49。一页半，只说了一件事：随机交配一代之后频率就定住了。
- Weinberg, W., "Über den Nachweis der Vererbung beim Menschen", *Jahreshefte des Vereins für
  vaterländische Naturkunde in Württemberg* 64:369–382 (1908)。无 DOI（用卷期页）。
  与 Hardy 同年、各自独立，所以这个平衡有两个名字。
- Wahlund, S., "Zusammensetzung von Populationen und Korrelationserscheinungen vom Standpunkt
  der Vererbungslehre aus betrachtet", *Hereditas* 11(1):65–106 (1928)，DOI
  10.1111/j.1601-5223.1928.tb02483.x。合并亚群导致杂合子缺失，就是这一篇。
- Wigginton, J. E., Cutler, D. J., Abecasis, G. R., "A Note on Exact Tests of Hardy-Weinberg
  Equilibrium", *American Journal of Human Genetics* 76(5):887–893 (2005)，DOI
  10.1086/429864（PMID 15789306）。`χ²` 在罕见等位基因下膨胀的证据，以及精确检验的算法。
- 没有讲义可依：`ref/` 十九讲里检索 `hardy` / `weinberg` 都是零命中；`pgr` / `nwr` 里也没有。
  第十七次。

## 37. 连锁不平衡（`LEWONTIN-KOJIMA-LD`）

### 37.1 是什么

两个位点各两个等位，四条单倍型 `AB / Ab / aB / ab`。两个位点互相独立时，`AB` 的频率该是
两个边缘频率的乘积 `p_A · p_B`；差出来的那一点就是连锁不平衡：

```
D = f_AB − p_A · p_B
```

`D` 的量纲随频率走（`p_A = 0.5` 时最大 0.25，`p_A = 0.9` 时最大不到 0.1），所以有两种
标准化。一种除以"这个频率组合下 `D` 能取到的最大"（`D'`），一种除以两个位点各自的方差：

```
r² = D² / (p_A q_A p_B q_B)
```

`r²` 有一个很直白的读法：把两个等位状态当成两个取 0/1 的变量，它就是这两列的**相关系数的
平方**——于是"`r² = 0.6`"的意思是"知道一个位点的等位，能解释另一个位点的六成方差"。这也
解释了它为什么进关联分析：一个标记能替另一个标记作证，靠的就是这件事。

**关键是它的上限不是 1。** 四格都不能是负数，所以 `D` 有界，`D` 的最大值取决于两个边缘
频率：

```
D_max = max( min(p_A q_B, q_A p_B), min(p_A p_B, q_A q_B) )
r²_max = D_max² / (p_A q_A p_B q_B)
```

`p_B = p_A` 或 `p_B = q_A` 时 `r²_max = 1`（两个位点频率一样、或者一个正好是另一个的补，
两个格子可以同时清零）；其它组合都到不了 1。固定 `p_A` 画出来，`r²_max` 随 `p_B` 是一条
**M 形**的曲线：两个尖峰在 `p_B = p_A` 与 `p_B = q_A`，中间还凹下去一点。

VanLiere 与 Rosenberg 把这个上限摊开算过：两个位点频率各自独立均匀时，`r²_max` 的平均值
约 **0.43051**；整个频率空间里，只有约 **14.232%** 的位置能让 `r²` 超过 `4/5`。

### 37.2 我们取用的

100 条单倍型，三份样例：

| 样例 | `AB : Ab : aB : ab` | `p_A` | `p_B` | `D` | `r²` | 上限 |
| --- | --- | --- | --- | --- | --- | --- |
| 完全连锁（一个块） | 50 : 0 : 0 : 50 | 0.5 | 0.5 | +0.250 | 1.000 | 1.000 |
| 独立 | 25 : 25 : 25 : 25 | 0.5 | 0.5 | 0.000 | 0.000 | 1.000 |
| 频率卡住上限 | 0 : 60 : 30 : 10 | 0.6 | 0.3 | −0.180 | 0.643 | 0.643 |

第三行的 `AB` 一条都没有——四格里已经有一个空格，`D` 到了负方向的物理极限
（`D_max = 0.18`），`r²` 仍然只有 0.643。这不是"中等强度"，这是**这个频率组合的满格**。

上限曲线固定 `p_A = 0.6`，屏上标出当前位置：

| `p_B` | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `r²_max` | 0.375 | 0.643 | 1.000 | 0.667 | 1.000 | 0.643 | 0.375 |

### 37.3 我们改的、没搬的

- **只讲 `r²`，`D'` 只提一句**：`D'` 的定义就是"除以自己的顶"，所以它永远 ≤ 1，讲不了
  "这次到不了顶"这件事——那正是这一屏要讲的。两者在约 72.683% 的频率空间里满足
  `r² / r²_max = D'²`（VanLiere §5），屏上不画。
- **不做独立性检验**：四格表的 `χ²` 或 Fisher 精确检验能给一个 p，但 p 随样本量涨、`r²`
  不涨。这一屏要讲的是**强度**，不是显著性；p 值已经在 `permutation` 与 `fdr` 讲完。
- **不做多位点的衰减曲线与 haplotype block**：真实数据是一串位点两两 `r²`（Slatkin 图 1
  那张三角图），横轴是距离——那会与 `linkage` 撞车，而且一屏放不下。`Hill & Robertson`
  那篇给的是衰减的定律（`r²` 的期望由 `Nc` 定），不是一张能画在屏幕上的图。
- **不解释 LD 从哪来**：漂变、混合、选择、近交都会造出它。屏上只给"它是什么、往哪看它的
  上限"，来源留给 `fst`（分层）与 `coalescent`（历史）。

### 37.4 出处

- Lewontin, R. C. & Kojima, K., "The Evolutionary Dynamics of Complex Polymorphisms",
  *Evolution* 14(4):458–472 (1960)，DOI 10.1111/j.1558-5646.1960.TB03113.X（JSTOR
  10.2307/2405995）。"linkage disequilibrium" 这个词第一次出现的地方；文章本身讲的是两位点
  选择加上位，不是度量。
- Hill, W. G. & Robertson, A., "Linkage disequilibrium in finite populations", *Theoretical
  and Applied Genetics* 38(6):226–231 (1968)，DOI 10.1007/BF01245622（PMID 24442307）。
  `r²` 的期望几乎完全由 `Nc`（群体大小 × 重组率）与"过了多少代"决定——LD 会衰减的定量来源。
- VanLiere, J. M. & Rosenberg, N. A., "Mathematical properties of the r² measure of linkage
  disequilibrium", *Theoretical Population Biology* 74(1):130–137 (2008)，DOI
  10.1016/j.tpb.2008.05.006（PMID 18572214，PMC2580747）。`r²` 上限的频率依赖、M 形的
  `r²_max` 曲线，以及 0.43051 与 14.232% 两个数。
- Slatkin, M., "Linkage disequilibrium — understanding the evolutionary past and mapping the
  medical future", *Nature Reviews Genetics* 9(6):477–485 (2008)，DOI 10.1038/nrg2361
  （PMID 18427557）。综述；"LD is one of those unfortunate terms that does not reveal its
  meaning" 在开篇第一段，讲义第一段就引这句。
- 没有讲义可依：`ref/` 十九讲里 `disequilibrium` 零命中（`l15.txt` 里那个 `haplotype` 是
  BLAST 输出的序列名）。第十八次。

## 38. 拼装图上的岔口（`PEVZNER-EULER` / Velvet `bubble`）

### 38.1 是什么

`sbh` 屏讲的是同一张图的**走法**：每个 (l−1)-mer 一个点、每条读串一条边，基因组是一次走遍
所有边的欧拉路。这一格换问**形状**：这张图上有几处"没得选"，几处"不止一条"。

两个度就够了。设点 `v` 的入度为 `in(v)`、出度为 `out(v)`：

- `in(v) = out(v) = 1` 的点，走到这里只能沿唯一那条出边继续——**没得选**。
- `in(v) ≥ 2` 或 `out(v) ≥ 2` 的点是**岔口**：来路可能不止一条，或者去的方向不止一个。

把"没得选"的路串起来：

```
unitig：从一个岔口（或整张图的起点）出发
        沿 in = out = 1 的点一直走
        到下一个岔口（或终点）停下
```

每条边恰好落在一个 unitig 里，unitig 之间不共享边。拼装软件输出的 **contig** 就是
unitig 拼出来的那串碱基（严格说还要并上覆盖度与错误剪枝，但"哪里会断"这件事由岔口决定）。

一个岔口分出去、又在另一个岔口合回来的两条并行 unitig，拼装文献里叫 **bubble**（泡）——
Velvet 的论文用它指由重复造成的分叉，并用配对读串的距离约束去"解泡"：两条边等长时配对
帮不上，长短不同时配对能挑出对的那条。屏上只画泡的两条边，不谈怎么解。

### 38.2 我们取用的

三组样例各自压成骨架之后：

| 样例 | 读串 | `(l−1)`-mer 点 | 边 | unitig（段） | 岔口 | 欧拉路径（答案） |
| --- | --- | --- | --- | --- | --- | --- |
| `sbh-five` 一条直链 | 5 | 6 | 5 | 1 | 0 | 1 |
| `sbh-unique` 答案唯一 | 8 | 9 | 8 | 1 | 0 | 1 |
| `sbh-two` 两条走法 | 8 | 7 | 8 | 5 | 2 | 2 |

`sbh-two` 的 5 段明细（读串写作 `前点→后点`）：

| 段 | 边 | 起点 | 终点 |
| --- | --- | --- | --- |
| 1 | `AT→TG` | AT（入 0） | TG（出 2） |
| 2 | `TG→GG`, `GG→GC` | TG | GC（出 2） |
| 3 | `TG→GC` | TG | GC |
| 4 | `GC→CA` | GC | CA（出 0） |
| 5 | `GC→CG`, `CG→GT`, `GT→TG` | GC | TG（入 2） |

第 2、3 段是同一个泡的两条 side：从 TG 分出、在 GC 合回，一条两步一条一步。第 4、5 段是
GC 处的岔口分向两个不同的终点（CA 与 TG），不成泡——它们才是"两条欧拉路径"从哪儿分开的
地方。屏上因此有 2 个岔口、1 个泡、5 段 contig，而答案只有 2 条：**段数、岔口数、答案数
是三个不同的数**，这正是这一格要读者分清的东西。

### 38.3 我们改的、没搬的

- **不做 k 的扫描**：真实拼装先选 k（k-mer 长度），k 小则重复糊成一片、k 大则覆盖断掉。
  要演这个得从一条已知基因组上切不同 k 的 k-mer，等于换一份数据；`cover` 已经把"够不够
  覆盖"讲完，这里不再开一头。
- **不解泡**：Velvet 靠配对读串的距离约束在泡的两条 side 里挑一条。我们的样例是单端读串，
  没有配对信息，屏上只说"这里有两条"，不说"哪条对"。
- **不做图简化**：tip 剪除、错误泡合并、scaffold 连接都是拼装器的工程步骤，讲的是数据质量
  而不是概念。`sbh` 的样例是干净的无错读串，剪枝在屏上没有对象。
- **不给 contig 的碱基串**：默认视图已经把拼出的串逐拍长出来了；骨架视图再列一遍就是同一
  件事的第二次。骨架只给"断成几段""几个岔口"。

### 38.4 出处

- Pevzner, P. A., Tang, H. & Waterman, M. S., "An Eulerian path approach to DNA fragment
  assembly", *PNAS* 98(17):9748–9753 (2001)，DOI 10.1073/pnas.171285098（PMID 11504945）。
  把拼装归约成欧拉路的那篇；`sbh` 的默认视图与这一格的图都出自这里。
- Zerbino, D. R. & Birney, E., "Velvet: algorithms for de novo short read assembly using de
  Bruijn graphs", *Genome Research* 18(5):821–829 (2008)，DOI 10.1101/gr.074492.107
  （PMID 18349386）。bubble 这个词与"用配对读串解泡"的做法。
- Miller, J. R., Koren, S. & Sutton, G., "Assembly algorithms for next-generation sequencing
  data", *Genomics* 95(6):315–327 (2010)，DOI 10.1016/j.ygeno.2010.03.001（PMID 20211242，
  PMC2874646）。把 de Bruijn 与 overlap-layout-consensus 两条路线并排比的那篇综述；k 的
  取舍、重复与 contig 边界都在里面。
- 讲义：`LOPRESTI-L13`（pp. 17–33）只有欧拉路那半边，unitig 与泡不在讲义里，按论文记。
