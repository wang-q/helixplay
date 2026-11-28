# 参考：文献清单与章节映射

与 `docs/ARCHITECTURE.md`（架构决策）、`docs/BASICS.md`（教学正文）分工不同：本文只回答
**"这个演示依据的是哪份材料、对应哪一章、我们改了什么"**。每份来源用同一模板：是什么 →
它讲哪些内容 → 我们取用了什么、放弃什么 → 深入阅读指路。

三份来源：一份**主参考**（讲义，算法正文的依据），一份**图源**（密码子轮的版式依据），
一份**数据源**（氨基酸的理化数值与备选密码表）。

| 来源 | 许可 | 形式 | 给了我们什么 | 详见 |
| --- | --- | --- | --- | --- |
| [Bioinformatics lecture notes](https://mpop.gitbook.io/bioinformatics-lecture-notes)（Mihai Pop，马里兰大学） | 站点未声明开放许可 | 在线 GitBook，7 部分约 70 节；每页可加 `.md` 取 Markdown | 编辑距离、动态编程、比对打分、局部比对、层次聚类、距离法建树的定义与递推式 | §1 |
| NHGRI 遗传密码轮（`genome.gov` 的 `Genetic-code.jpg`，讲义站点内嵌引用） | 美国政府作品，通常视为公有领域 | 一张圆形密码子轮 JPEG | 四层环的层序、`U/C/A/G` 的顺时针顺序、外圈氨基酸的排布 | §2 |
| *The Genetic Code*（A. R. O. Cavalcanti，2006，Flash 7 课件，用户个人收藏） | 未声明许可，按个人学习用途解析 | `Genetic_Code[0].swf`，44 帧、343 条文本 | 20 种氨基酸的分子量 / 等电点 / 极性 / 体积 / 组成 / 必需性，17 套 NCBI 密码表 | §3、`docs/AMINO-ACIDS.md` |

**本仓库不收录第三方全文。** 需要离线副本时放 `ref/`（已在 `.gitignore` 里），不要把
PDF / 抓取页面提交进来。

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
| [Introduction to inexact alignment](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/introduction-to-inexact-alignment) | `docs/BASICS.md` §1、场景 `edit` | 编辑距离的定义、三种操作、为什么需要比对 |
| [Inexact alignment calculation with dynamic programming](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/inexact-alignment-calculation-with-dynamic-programming) | 场景 `dp`、`edit`；`BASICS.md` §2 | 递推式、边界（`E[i,0]=i`、`E[0,j]=j`）、按行填表 |
| [Example: filling the dynamic programming table](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/example-filling-the-dynamic-programming-table) | 内置样例 `dp-lecture` | 逐步填表的讲法：先边界，再逐格取最小 |
| [Modeling alignment as a graph](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/modeling-alignment-as-a-graph) | `BASICS.md` §2.4 | "表里的每个格子是图上一个点，最优比对是最短路径"这个视角 |
| [Backtracking through the DP table](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/backtracking-through-the-dynamic-programming-table) | 回溯阶段、`BASICS.md` §2.5 | "当前格最优则每一步都最优"；多解时任意一条都是合法最短路 |
| [From edit distance to alignment scores](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/from-edit-distance-to-alignment-scores) | 场景 `align`（NW/SW）、`BASICS.md` §3 | 用打分函数 `f(a,b)` 取代单位代价；改 `min` 为 `max`；转位操作会让问题变 NP-hard |
| [Local alignment](https://mpop.gitbook.io/bioinformatics-lecture-notes/inexact-alignment/local-alignment) | 场景 `align` 的局部模式 | 负分归零的重启规则 |
| [Gap penalties](https://mpop.gitbook.io/bioinformatics-lecture-notes/advanced-inexact-alignment/gap-penalties) | `BASICS.md` §5「我们没做的」 | 仿射空位罚分（我们只做线性） |
| [Hierarchical clustering](https://mpop.gitbook.io/bioinformatics-lecture-notes/data-clustering/hierarchical-clustering)、[Distance-based phylogenetic analysis](https://mpop.gitbook.io/bioinformatics-lecture-notes/phylogenetic-analysis/distance-based-phylogenetic-analysis) | 场景 `tree` | 距离矩阵、逐次合并、树高与聚类顺序 |

讲义里还有精确匹配、后缀结构、组装、HMM 等部分，与当前四个场景无关，只登记不取用。

### 1.3 我们与讲义不同的地方

这些差异是**有意的**，改代码前先读这一节：

1. **下标从 0 起。** 讲义写 `E[i+1, j+1]`（1-based 前缀），屏幕上写 `D[i][j]`，其中
   `i`、`j` 是"已经吃掉多少个字符"。两者是同一张表，只是编号差一。
2. **代价以负数存。** 比对的核心只认"取最大"，所以单位代价方案写成
   `匹配 0 / 错配 -1 / 空位 -1`（`Scoring::edit()`），显示时再取反成代价。
   这样编辑距离和 NW 走同一条代码路径，不需要第二套回溯。
3. **不做 BLOSUM/PAM。** 打分只有 `+1 / -1 / -1` 三个整数，界面上的算术才好跟。
4. **空位罚分是线性的。** 讲义的 `gap-penalties` 一节里的仿射罚分（开gap + 延伸）
   没有实现，状态里也没有 `E/I/D` 三张表。
5. **UPGMA 与两种距离。** p 距离与 Jukes-Cantor 修正，没有邻接法（NJ）、没有最大似然。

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

## 2. 遗传密码轮（`NHGRI-CODE`）

### 2.1 是什么

美国国家人类基因组研究所（NHGRI）出的那张圆形遗传密码图，把 64 个密码子摊在一个圆上：
三层碱基环加一圈氨基酸，读法是"从圆心向外沿同一条射线"。这张图被大量教科书和课程页
转引，讲义站点内嵌的也是它。

### 2.2 我们取用的

- **四层结构**：内圈 4 格（第 1 碱基）、中圈 16 格（第 2 碱基）、外圈 64 格（第 3 碱基）、
  最外带按氨基酸分段。层数与内三圈的格数照搬；最外带**照原图把同一氨基酸的相邻密码子
  合并成一块**，64 个密码子因此只画 25 段（`Leu`/`Ser`/`Arg`/`Stop` 各被切成两段，
  名字出现两次），段与段之间才画分隔线。
- **字母顺序**：每一圈都按 `U → C → A → G` 顺时针排列，起点在 12 点。这个顺序决定了
  "内圈 `A` 在哪、`AUG` 那条射线指向哪"，改顺序等于换了一张表。
- **外圈排布**：同义密码子挨在一起（`UUU/UUC` 都是 Phe，`UUA/UUG` 都是 Leu），
  所以外圈天然成块——最外带就是按这些块画的。
- **事实性内容**：64 个密码子到 20 种氨基酸加终止的映射，以及 `AUG` 兼作起始。

### 2.3 我们改的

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

### 2.4 许可

原图是美国联邦政府的作品，按惯例属公有领域；本仓库仍然**不搬运原图像素**，只用代码
重画结构，正文按自己的理解写。图源页面的链接不写进代码，统一用引用键 `NHGRI-CODE`。

---

## 3. 收藏的 Flash 课件（`FLASH-CODE`）

### 3.1 是什么

*The Genetic Code*，André R. O. Cavalcanti（Princeton）2006 年做的 Flash 7 交互课件：
64 格密码子表按化学性质或 aaRS 分类着色，点任一氨基酸进详情卡，另有 17 套 NCBI 备选
密码表、碱基配对与核苷酸两页。用户手里是 `Genetic_Code[0].swf` 与同名投影器 exe（exe 内
嵌的就是这同一个 SWF，偏移 `987136`、长度 `553656`）。

Flash Player 在 2020 年底停止支持、Win11 已移除，原文件双击打不开；文字数据靠解析 SWF 的
`DefineText` / `DefineFont2` 并按 44 帧时间轴重建得到，图片靠 Ruffle（WASM）+ 无头 Edge
截图得到——SWF 里没有任何位图，结构式与三维模型都是矢量画的。过程与全部数值见
`docs/AMINO-ACIDS.md`，机器可读版 `docs/data/genetic-code.json`，图在
`assets/amino-acids/`（编译时嵌进二进制，密码子场景右上角直接显示）。

### 3.2 我们取用的

- 20 种氨基酸的**分子量、等电点、极性、体积、组成、必需性**，以及化学类别
  （Aliphatic / Aromatic / Imino / Acidic / Neutral / Basic）——比 `AminoAcid` 现有字段细。
  已落进 `core/amino.rs`（`AminoAcid::details`），显示在密码子场景右上角的统计面板里。
- 64 格密码子表与 17 套变体的 64 字符对照，可当 `codon.rs` 的自检数据。
- 界面组织方式：详情卡左侧纯文本、右侧结构式，一张卡一屏，不滚动。

### 3.3 我们没取用的

- **PDB 侧链结构图**：原课件是位图化的矢量原子标注（`O` / `N` / `H2` 逐个摆位），
  重画成本高于收益，暂不做。
- 备选密码表的**动画**（改动格子飞入箭头）与颜色渐变。
- 原文的 aaRS 分类页：与当前五个场景无衔接。

### 3.4 许可

课件未附开放许可，按个人学习用途解析，不搬运原始素材、不重新分发 SWF；仓库里只存
**数值与表格**，并按 §2.3 的惯例注明出处。

---

## 4. 引用键

代码与文档里需要指到出处时用这些键，别写裸 URL：

| 键 | 指向 | 出现在 |
| --- | --- | --- |
| `POPNOTES` | 讲义站点首页 | 本文、`BASICS.md` |
| `POP-DP` | 讲义的 DP 递推一节的相对路径 `/inexact-alignment/inexact-alignment-calculation-with-dynamic-programming` | `crates/helixplay-core/src/align.rs` 顶部注释 |
| `POP-SCORE` | `/inexact-alignment/from-edit-distance-to-alignment-scores` | `crates/helixplay-core/src/score.rs` |
| `POP-CLUSTER` | `/data-clustering/hierarchical-clustering` | `crates/helixplay-core/src/tree.rs` |
| `NHGRI-CODE` | NHGRI 的遗传密码轮（见 §2） | `crates/helixplay-core/src/codon.rs`、`app/view/codon_view.rs` |
| `FLASH-CODE` | Cavalcanti 的 Flash 课件（见 §3） | `docs/AMINO-ACIDS.md`、`docs/data/genetic-code.json` |

---

## 5. 加一份新参考时

1. 在开头的表格里加一行：来源、许可、形式、给了我们什么。
2. 在对应小节的映射表里写清"哪一章 → 哪个场景 / 哪段文档 → 取用了什么"。
3. 与来源不一致的地方单独写一节，并说明为什么。
4. 全文不入库；需要时放 `ref/`，在 `.gitignore` 里已有该目录。
