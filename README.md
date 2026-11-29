# HelixPlay

把生物信息学的经典算法**一格一格地放给你看**：先看表怎么被填满，再看结果怎么被回走。

比序列是生物学的日常：新测到一条 DNA，第一件事是去数据库里找最像的已知序列——像，往往
意味着功能也像。下面这些表，就是把「像」算成一个数。

按 `G` 打开画廊选场景，`T` 看这一屏的讲义。画廊分七段：**遗传密码子**（生物学起点：怎么读、从哪读起，和为什么是二十）、
**基础**（两个网格热身）、**图谱与重排**（不用表格，靠搜索、翻转和走图）、**双序列比对**（同一张表，
从最小表走到打分、价目表，再加一屏种子索引）、**聚类**（UPGMA、邻接法与 k 均值）、**多序列比对**（几条序列
拼成一块）、**结构预测**（一条序列自己跟自己配）：

- **遗传密码**：NHGRI 那张密码子轮。四层同心环依次读第一、第二、第三个碱基，最外圈落到
  氨基酸——同一个氨基酸的相邻密码子合成一块，所以 `Leu`、`Ser`、`Arg`、`Stop` 各出现两次；
  播放键就是读码顺序，一圈一圈点亮。点任意扇区可以直接换密码子，右上角摊开整张氨基酸卡片：
  三字母与中文名、化学性质、侧链类别、分子式、分子量、等电点、极性指数、体积、组成比、必需性。
- **六种读框**：上一屏只回答"一个三联体读什么"，没说从哪里开始切。DNA 里没有标点，同一条链从
  第一个、第二个、第三个碱基起都能切，反链再三种，一共六行。六行共用一根纵轴，所以一列是同一个
  碱基——变的是切法，不是字母。按 → 一框一框读：大多数切法一上来就撞终止密码子，或整框没有起始
  密码子；末拍圈出唯一从 `ATG` 读到终止的那行，它通常就是基因。`E` 换成反链重写，答案跟着跳到另一框。
- **为什么是二十**：上一屏只教怎么读，这一屏问它为什么长这样。1953 年只知道两头——DNA 四个
  字母、蛋白二十个字母，中间怎么映射是空白。屏幕把能分组的 60 个三联体排成 20 列，每列三个
  互为循环移位的码字；AAA/CCC/GGG/UUU 自己拼自己读不出边界，先单独扔在下面。一组只能留一个，
  上限正好 20——Gamow 的菱形码、组成码、Crick 的逗号自由码，三条路都走到这里，Golomb 还证明了
  这个上界取得到。最后两拍是实验：poly-U 测出来是苯丙氨酸，可理论刚把 UUU 扔掉；真实密码几乎
  用满 64 格，靠同义密码子换容错。同一张表，前五拍是"理论"，后两拍是"实验"。
- **换零钱**：一维的动态编程，也是全项目最好懂的第一个场景。金额 0…目标排成一行，每个金额
  只算一次：`f(n) = min(f(n-c)+1)`。线下的横线表示"这个金额由哪个更小的金额凑出来"：填表时
  几个候选一起画、选中的那枚变成箭头，回溯时同一个位置逐枚揭出硬币，落到下面的托盘里。
  右上角一直把最优枚数和"先拿最大硬币"的贪心枚数摆在一起，`1/3/4` 凑 `6` 那组贪心多花一枚。
- **曼哈顿游客**：网格上的最长路——每个路口取"上面来的"和"左边来的"两个分数里的较大者。
  填表时两个候选来源各画一条线，胜出的变成箭头；回溯时实线是走出来的最优路线，红色虚线是
  "只挑眼前最宽街道"的贪心路线，两条路的分数一起给出来：讲义那张 3×3 网格里贪心 8、最优 10。
- **动态编程**：在 4×3 的最小表上把"子问题 / 转移 / 顺序"三条讲一遍。每一步的旁白直接由
  轨迹算出（三个候选值、选了谁、为什么），不是手写的字幕。
- **编辑距离**：单位代价（插入、删除、替换各记 1）。表格显示代价而不是得分，右下角就是距离，
  结束时给出替换 / 删除 / 插入的计数。
- **序列比对**：Needleman–Wunsch（全局）、前缀比对（两端可不用完）与 Smith–Waterman
  （局部），控制条上的「模式」依次切换。每一格显示得分，当前格的三个候选来源（对角 / 上 / 左）用箭头
  标出，右上角实时显示当前最高分、一致度、匹配 / 错配 / 空位。回溯阶段逐格揭示路径与最终
  对齐结果。控制条上的「空位价目」轮换三档：逐格 1、开 3 续 1、开 2 续 1。仿射档里一段先付开段钱、之后
  每格只付 1，旁白逐格报出 M / X / Y 三张表的值与谁赢，统计里多一行空位段数；`dna-indel` 那
  一例开 3 把两处缺失并成一段，退到开 2 又拆回两段——并还是拆由价钱决定。
- **k-mer 种子**：整条序列比一遍太慢，先找"几乎一定对得上"的短串。目标序列的每个 k-mer
  连出现位置做成一张表（右上那张索引），查询序列从左往右滑窗，每格查一次表，查到就在下方
  画出下划线——那些就是种子。右上角的统计面板并排报"查表 7 次 / 逐格 210"：筛子省下的就是
  这些格子。
  控制条上的 k 换四档，一次只动一个旋钮：先在同一 `k` 上打开容错，再把 `k` 调大、调小。同一段读长
  的种子数是 5、7、3、7——`k` 大则少而可靠，`k` 小则多而容易碰巧。`E` 换样例（严格 / 差
  一位 / 短 k），`--k 5` 直接开到长窗口那一档。
- **点阵与种子延伸**：两条序列当两根轴，凡是 `k` 个字完全一样的地方打一个点——**对角线就是
  相同片段**。`k = 1` 时 20×16 的格子有 80 个点，看着全是噪声；按对角线把它们读成"段"，54 段
  里只有 3 段够长（≥ 4 格），其余都是碰巧撞上的单个碱基。留下的段再沿对角线往外走，允许 2 个
  错配，几截就接回一整段（末拍那段 13 格：11 个一样、2 个不一样，`11 − 2 = 9` 分）。
  控制条上的「种子」把长度从 1 个字换到 3 个：点从 80 掉到 13，答案一个没变——种子省的是查找，不是结论。
  种子能有多长也有定数：要容忍 `k` 个错配，就把长 `n` 切成 `k + 1` 段，`k` 个错配最多毁掉 `k` 段，
  总有一段全对，所以 `l ≤ n/(k+1)`——BLAST 只敢用 11 个字就是这个界在管。
  `E` 换样例，第二个样例的目标里有两份同一段，点阵上会出现两条平行的强斜线。
- **打分矩阵**：比对屏每格加的分从哪来？这张 21×21 的表（二十种残基加空位）就是答案。
  PAM250 的数是数出来的：R 换 K 两个都是碱性，`+3`；C 换 W 差得远，`-8`；同一种残基对
  自己最好看，所以对角线永远是这一行最大的数。右边一条比对逐列回表：字母按"同一个 / 同类 /
  跨类"上色，走过的格子被框住，分就这么一格一格加上去。控制条上的「价目表」换成统一打分那张表——对角线
  `+1`、其余全 `-1`，同一屏就能看出它把化学差别全丢了。
- **系统发生树**：UPGMA 聚类。左边是距离矩阵热力图，每次合并后矩阵缩小一格；右边是
  树在长高；当前合并的一对被高亮，右侧显示合并距离与节点高度。控制条上的「规则」在"平均 /
  单链 / 全链"三条合并规则与 p / JC 两个距离模型之间循环：单链只取两行里的最小值，会拉出长链；全链取
  最大值，簇会被挤成球。
- **邻接法**：UPGMA 假设每条枝的突变速度一样，画出来叶子都在一条横线上。邻接法先扣掉
  "这一行离别人有多远"（`Q = (n−2)·d − r_i − r_j`），再把距离分给两根枝——叶子于是停在
  不同深度，这就是系统发生树（phylogram）与树状图（dendrogram）的差别。左边给出每一轮
  的矩阵与行和，右边那棵树随合并逐步长出来。
- **k 均值聚类**：左边一堆点，只有两个坐标、没有标签；右边一条阶梯记着"平方误差"随拍数
  怎么下降。一拍做一件事：每个点归最近的中心，然后每个中心挪到本组的平均位置，交替到
  "一个点都不换组"为止。橙色箭头是这一拍中心挪的方向；淡线只在分配那一拍出现，说明
  "这个点归它"。控制条上的 k 换组数（3 / 2 / 4），`E` 换点集：第三个样例里初始中心没落进上面那团，
  于是一直没有中心——停住了，却没分对。
- **多序列比对**：渐进式。先用两两得分定一棵引导树，每轮把最像的两块并成一块；已经并好的
  那一块按整体参与下一次比对（profile），不再逐条插到中间去。合完之后逐列扫一遍，
  标出保守列（同一列全是同一个残基）。
- **部分序比对**：上一屏的毛病是"早期的空位一旦定下就被后面所有序列继承"。这一屏不压平：
  把已经排好的序列画成一张图，一个节点一个碱基，边记着哪些序列走过。`CCGCTTTTCCGC` 与
  `CCGCAAAACCGC` 这对序列，四个空位放进八个槽里、`C(8,4) = 70` 种摆法全部并列最优——表只能
  挑一条，图上却可以"要么 T 要么 A"两条都留着（分叉那个节点有两个前驱，方框外多一圈就是它）。
  表还是那张表，只有一处变：斜和左要遍历**所有前驱**，上仍然只有一个邻居。写回时对上的碱基
  字母相同就复用节点，不然新建，每步连一条边并记下"这个序列走过"——边上的数字就是走过它的
  序列数。末幕每节点选权最大的入边，走出来的那条路就是共识（`CCGCTTTTCCGC`，权重 19）。
  第二个样例里两条老 read 各走一条支路、各一票，第三条 read 上来给它那条支路加票，共识才有
  主——另一条支路仍留在图上，只是没被选。`E` 换样例，`T` 讲义。
- **共同 motif**：这一屏两头都是空的——不知道图案长什么样，也不知道它在每条序列的第几位。
  每条序列各取一段窗口，把窗口按列摞起来数四种碱基各几个；每列最多的那个数加起来就是这组
  窗口的分，满分是"三条完全一样"。每列"分数 + 距离"恒等于 `t`，所以数分最高，也就等于找到离
  所有窗口最近的那条串——找 motif 与找中位串是同一件事。窗口像里程表一样从左往右进位，64 种搭配逐个走完，分数
  爬到 12 就停住。末拍标出的三个起点不在同一个位置——这正是"位置也不知道"的后果。
- **部分酶切图谱**：胶上只有一堆片段长度，切点在哪？最长的片段就是整条链，两端由此已知；
  此后每一步看剩下的最大长度 `y`，它要么离左端 `y`、要么离右端 `y`。放一个位点时，它欠的
  每个距离都得还在片段池里——缺一条，这一支立刻砍掉，然后往回撤。这是全项目唯一一条
  **搜索树**：屏幕上能直接看见候选被否掉（红括号），也能看见撤销。
- **排序反转**：基因组写成一串编号，一次反转把中间一段整个倒过来。显然的办法是一位一位修
  （把 1 翻到最前，再把 2 翻到第二格），`6 1 2 3 4 5` 这样要五步，而整体翻一次再翻一次
  只要两步。方块下面的红线是**断点**（相邻两块编号不相邻），一个反转最多消两个，所以步数
  不少于断点的一半。控制条上的「翻法」在"贪心 / 最优"之间切，同一行能并排看出差几步。
- **测序拼接**：芯片只报出一堆短串，顺序全丢了。直接拼是最短超串问题（NP-hard）；把每条读串
  当成一条边、它前后的 2 个碱基当成两端的点，拼装就变成"每条边走一次"——欧拉路径。屏幕上一排
  方框是那些点，弧线上写的是读串，按 → 一条边走一步，底下的串跟着长一个碱基。`sbh-two` 那组
  读数有两条欧拉路径（`ATGGCGTGCA` 与 `ATGCGTGGCA`），控制条上的「走法」换另一条：重复序列让拼装不唯一，
  这正是真实测序最怕的事。控制条上的「顶点」还能把同一堆读串改画成"读串当点、重叠当边"——那是
  最直白的图，走的却是一条哈密尔顿路，一样 NP-hard。
- **RNA 二级结构**：一条序列自己跟自己配，配上的碱基画成弧线，弧线不许相交。
  `E(i,j)` 问的是"从 i 到 j 最多几对"，按**长度从小到大**填——这是全项目唯一一张不按行、
  不按列读的表。每一格只有两个分支：`j` 不配（画成方框），或某个 `k` 配给 `j`（画成弧线）；
  候选都是虚线，选中的那条是实线。环里至少留四个碱基，所以 `GGGAAAUCCC` 只能配三档。
  控制条上的「目标」在三档计分表之间切：只认 A-U 与 G-C、加上 G-U、或者给每对标价（GC -3、AU -2、
  GU -1）求总能量最低。递推只差一个字——`+1` 变 `+e`，`max` 变 `min`。同一个
  `GGCAAAAGCCUUUU`，数对取 4 对（合起来 -6），按价只取 3 对（三条 GC，-9）：**能量宁可少配
  一对**，屏幕上那第四档弧线会消失。

双序列比对那一组从这张最小的表起步，讲义里逐格填的就是它（`ABBA → ACA`）：右下角的 `2`
是距离，回溯出来的编辑序列是 `A - C A`：

![动态编程：填完并回溯](docs/img/dp.jpg)

比它更简单的两个入口场景在这里。**换零钱**把金额 0…10 排成一行，每个金额只算一次；
线下的横线画出"这个金额由哪个更小的金额凑出来"，回溯时硬币逐枚落进托盘（`1/3/5` 凑 `10`，
最优 `5+5`，贪心也是两枚）：

![换零钱：回溯完成](docs/img/change.jpg)

**曼哈顿游客**在网格上求最长路：每个路口取"上面来的"和"左边来的"里较大的那个。实线是走出
来的最优路线，红色虚线是只挑眼前最宽街道的贪心路线——这张 3×3 网格上贪心 8 分、最优 10 分：

![曼哈顿游客：最优路线与贪心路线](docs/img/tour.jpg)

密码子轮取自 NHGRI 的遗传密码图（`docs/REFERENCE.md` 有出处）。这里读的是 `AUG`：
内圈 `A`、中圈 `U`、外圈 `G`，最外圈落到 `Met`——它同时是起始密码子：

![遗传密码：AUG 读作甲硫氨酸](docs/img/codon-wheel.png)

读完之后自然会问：为什么恰好三个碱基、恰好二十个氨基酸？这一屏把能分组的 60 个三联体排成
20 列，每列三个互为循环移位的码字，一组只能留一个；末拍换成真实密码，同一列里三格往往
编码不同的氨基酸——它根本不是逗号自由的：

![为什么是二十：一组一个，末拍换成真实密码](docs/img/magic.jpg)

六种读框那屏把同一条链排成六行：竖着看一列是同一个碱基，变的只是切法和链的方向。末拍只圈出
唯一从起始读到终止的那一行：

![六种读框：只有一框读得通](docs/img/frames.jpg)

按 `G` 打开左侧画廊抽屉：分类、场景一行一条，选中行左侧有青色竖条，底部预览
"正在播放 / 名称 / 一句说明"。↑↓ 选择、Enter 打开，鼠标悬停即选中、点击直接进：

![画廊](docs/img/gallery.jpg)

![序列比对：填表阶段](docs/img/align.jpg)

填满之后逐格回溯，把路径重新走一遍，并在表格下方拼出对齐结果：

![序列比对：回溯阶段](docs/img/align-done.jpg)

![系统发生树](docs/img/tree.jpg)

邻接法那屏左边是每一轮的距离矩阵与行和（`Q` 就是拿这两样算的），右边那棵树按枝长画，
叶子停在不同的深度：

![邻接法：合并之后枝长各算各的](docs/img/nj.jpg)

k-mer 种子那屏：上面是 k-mer 索引，中间是查询窗口，命中的位置在下面画下划线：

![k-mer：命中即种子](docs/img/kmer.jpg)

点阵那屏把两条序列当坐标轴：点连成的斜线才是"像"的地方，够长的斜线延伸到两头，橙红格是
延伸时容许的那两个错配：

![点阵与种子：斜线延伸成一段](docs/img/dotplot.jpg)

多序列比对把那几条序列拼成一块，逐列扫过去标出保守列：

![多序列比对](docs/img/msa.jpg)

部分序比对把同一批序列画成一张图：节点是碱基，弧上的数字是"多少条序列走过这条边"，
多出来的一圈表示这个节点有两个前驱（图在这里分叉）。末幕那条橙色线是最大权路径，也就是
共识——它不一定最长，但走过的序列最多：

![部分序比对：图上的分叉与共识](docs/img/poa.jpg)

共同 motif 那屏，上半是三条序列（高亮的是当前取的那一段），下半是这组窗口的计数表，每列
最多的那个数点亮，加起来就是左下角那个分数：

![共同 motif：一组窗口的计数表](docs/img/motif.jpg)

测序拼接那屏读的是图：方框是 (l−1)-mer，弧线上是读串，绿的是走过的、橙的是这一步，
向下绕回去的那条说明图不是一条直链（控制条上的「走法」换另一条）：

![测序拼接：两条欧拉路径](docs/img/sbh.jpg)
## 每一屏都有一张讲义

按 `T` 打开**讲义卡**：这一屏在算什么、递推式长什么样、画面上的颜色和线分别读作什么、
先按哪个键才能看到最值得看的那一步。卡片只读，`Esc` 或 `T` 关掉，`G` 换场景，`L` 中英
切换；换场景后内容是下一个场景的。启动时默认不弹，底部提示行一直写着 `T 讲义`。

二十一屏二十一份，各写在自己那一屏的文件里（`crates/helixplay-app/src/scene/<场景>.rs` 的
`HANDOUT_n` 常量，中英各一句），按场景排成 2–4 段：密码子两段；游客、最小表、动态编程、排序反转、
部分酶切、测序拼接、六种读框、打分矩阵、k 均值聚类、邻接法、共同 motif、多序列比对三段；换零钱、
编辑距离、比对、k-mer、点阵与种子、建树、RNA、部分序比对四段。不设固定小节，
简单的屏不必凑满四节，难的屏也不会被四个框压成四句。写法照展签与图注的规矩：一段一件
事、先说要紧的、每个颜色和线型都有交代、末段先让你猜再看结果；依据见
[`docs/REFERENCE.md`](docs/REFERENCE.md) §5。`cargo test` 会查段数、不重复、中英不缺，
单段不超过 80 字（英文 240 字符），并确认二十一屏不是同一个段数。

![讲义卡：换零钱](docs/img/handout.jpg)

## 运行

```bash
cargo run -p helixplay-app                              # 全屏
cargo run -p helixplay-app -- --windowed                 # 窗口
cargo run -p helixplay-app -- --scene tree --windowed    # 直接打开树场景
```

启动停在第一帧、不自动播放：按空格开始，或按 → 一格一格看。默认进**换零钱**（最好懂的那屏），
底部提示行第一项 `T 讲义` 是这一屏的读法。

命令行参数：

| 参数 | 说明 |
| --- | --- |
| `--scene codon\|frames\|magic\|change\|tour\|digest\|reversal\|sbh\|dp\|edit\|align\|kmer\|dotplot\|matrix\|tree\|nj\|cluster\|motif\|msa\|poa\|rna` | 打开哪个场景 |
| `--gallery` | 启动就打开画廊（截图用） |
| `--example <id>` | 内置样例 id（见下）；`--example AUG` 或任何三联体直接读那个密码子 |
| `--turn <槽位>` | 启动时把控制条上的按钮按一下，可重复：`--turn 1 --turn 1` 按两次。槽位从 0 数，最多两格 |
| `--mode global\|prefix\|local` | 比对递推式（树场景忽略） |
| `--k <K>` | k-mer 场景的窗口长度（2–8），容错仍取样例的；点过控制条上的 k 后由按钮接管 |
| `--distance p\|jc` | 树的距离模型：p 距离或 Jukes–Cantor 修正（邻接法同样认） |
| `--linkage average\|single\|complete` | 树的合并规则：平均（UPGMA）/ 单链 / 全链 |
| `--lang zh\|en` | 界面语言 |
| `--tick N` | 冻结在第 N 个状态（用于截图；超过末尾会被夹到末态） |
| `--windowed` | 窗口模式 |
| `--width / --height` | 窗口尺寸（逻辑像素），截图时有用 |
| `--screenshot <path>` | 截一帧 PNG 后退出（窗口是隐藏的：不盖桌面、不抢焦点） |
| `--help-card` | 启动就打开帮助卡 |
| `--handout` | 启动就打开讲义卡（等同开机按 `T`；截图用） |
| `--no-hud` | 启动就隐藏 HUD，只留画面（等于按了 Tab） |

`--mode` / `--distance` / `--linkage` / `--k` / `--view` / `--figure` 是"命名状态"，读起来
比"按几次"清楚，留着；**只有"按一下就换一档"的那种不再各占一个旗标**——仿射空位是
`--turn 1`，RNA 的能量目标是 `--turn 0`，k 均值的 2 组 / 4 组是 `--turn 0` / `--turn 0 --turn 0`。
拍非默认状态的图、或在脚本里复现某一档，都用这一条。
| `--figure 2d\|3d` | 密码子卡片的图：平面结构式（默认）或三维模型 |
| `--view edges\|vertices` | 测序拼接的画法：读串当边（欧拉，默认）或读串当点（哈密尔顿），等同点一次「顶点」 |

改界面或讲义文案后要重拍时，不要一屏一条命令手跑：

```powershell
powershell -ExecutionPolicy Bypass -File tools/shoot.ps1            # 二十一屏 + 讲义卡 + 画廊 → shots/review/
powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Set docs  # 刷新本文配图 → docs/img/
py -3 tools/shot_stats.py bands shots/review/msa.png                # 构图先看数字，省得读整图
```

## 键盘

顺序与帮助卡一致：控制条按钮、播放、开关、系统键、Esc。鼠标手势只写在能用它的地方，见下。

| 键 | 作用 |
| --- | --- |
| 空格 | 播放 / 暂停 |
| ← / → | 后退 / 前进一步 |
| Shift + ← / → | 跳 10 步 |
| ↑ / ↓ | 调慢 / 调快 |
| R | 从头重播 |
| G | 打开 / 关闭画廊（↑↓ 选择，Enter 打开） |
| E | 换下一个样例；密码子场景里是下一个三联体 |
| 控制条按钮 | 场景自己的设置，见下 |
| L | 中英切换 |
| T | 打开 / 关闭这一屏的讲义（两到四段，按场景复杂度） |
| H | 打开 / 关闭帮助（键位表） |
| Tab | 隐藏 / 显示整个 HUD（画面继续跑，方便干净截图） |
| F11 | 全屏 / 窗口 |
| F12 | 截图，存成工作目录下的 `helixplay-screenshot.png` |
| Esc | 先关面板（讲义卡、帮助卡、画廊）；都没开时退出程序 |

**场景设置都在控制条上**，不再各占一个快捷键。有设置的屏，控制条进度条右边会多出小按钮（暗色字
是它改什么，亮色字是当前值），点一下换一档、画面从头重放：

| 屏 | 按钮 |
| --- | --- |
| 序列比对 | `模式`（全局 / 前缀 / 局部）、`空位价目`（逐格 / 开 3 续 1 / 开 2 续 1） |
| k-mer / 点阵 / k 均值 | `k`（k-mer 的四档含容错，点阵 1–3 个字，k 均值 3 / 2 / 4 组） |
| 打分矩阵 | `价目表`（PAM250 / 统一打分） |
| 邻接法、系统发生树 | `距离`（p / JC）；系统树的按钮是 `规则`，连合并规则一起换 |
| RNA 二级结构 | `目标`（数对 / 加上 G-U / 能量） |
| 排序反转 | `翻法`（贪心 / 最优） |
| 测序拼接 | `走法`（这张图有几条欧拉路径就走几条；只有一条时灰掉）、`顶点`（前后缀 / 读串：换一张图看同一堆读串） |
| 密码子 | `结构图`（平面 / 三维） |

其余各屏没有按钮，控制条只留阶段、进度与播放倍速。

**两处鼠标手势不进键盘表**，因为它们只在一处有用，提示也就只出现在那一处。密码子场景点轮盘
改碱基：内三圈各管一位，其余两位不动；最外圈是氨基酸带，点一下跳到那一族的第一个密码子。
那一屏的讲义末段就是拿这件事收尾的（"再点那一圈"）。画廊里点一行直接进去，抽屉底行写着
`Enter 或点击 打开`。

## 内置样例

| id | 场景 | 内容 |
| --- | --- | --- |
| 任意三联体 | 遗传密码 | `--example AUG`、`--example uaa` 都行；DNA 拼法 `ATG` 同样接受 |
| `frames-gene` | 六种读框 | 33 nt：`+1` 框从 `ATG` 读到 `TAA`，十个氨基酸；其余五框连起始密码子都没有 |
| `frames-flip` | 六种读框 | 同一段分子的反链写法：答案跟着跳到 `−1` 框 |
| `change-coins` | 换零钱 | `1/3/5` 凑 `10`，讲义那张逐金额填的表（2 枚） |
| `change-seven` | 换零钱 | `1/3/7` 凑 `9`，讲义用来解释"先算小金额"的那张表（3 枚） |
| `change-greedy` | 换零钱 | `1/3/4` 凑 `6`：贪心 `4+1+1` 三枚，最优 `3+3` 两枚 |
| `tour-lecture` | 曼哈顿游客 | 讲义那张 3×3 网格：贪心 8，最优 10 |
| `tour-wide` | 曼哈顿游客 | 4×3，街道更多，可以看出贪心在哪一步走了岔路 |
| `dp-lecture` | 动态编程 | `ABBA` vs `ACA`，讲义里逐格填的那张表（距离 2） |
| `dp-tiny` | 动态编程 | `AC` vs `GC`，3×3，最小可读表 |
| `edit-dna` | 编辑距离 | `GATTACA` vs `GCATGCA`，三次替换，距离 3 |
| `edit-words` | 编辑距离 | `kitten` vs `sitting`，两次替换 + 一次插入，距离 3 |
| `dna-global` | 比对 | `GATTACA` vs `GCATGCA`，经典短例 |
| `dna-local` | 比对 | 两条 read 共享一段 `ACGT` 核心 |
| `dna-indel` | 比对 | 两处缺失：逐格拆成两段，开 3 并成一段，开 2 又拆开（拨「空位价目」看差别） |
| `protein` | 比对 | `HEAGAWGHEE` vs `PAWHEAE`（Durbin 书里的例子） |
| `dna-long` | 比对 | 21×20，用来看密集表格下的可读性 |
| `kmer-read` | k-mer | k=4，两条 read 共享一段核心，命中有间隔 |
| `kmer-sloppy` | k-mer | 同一对序列，允许差一位：7 个窗口全成种子（5 个精确 + 2 个容错） |
| `kmer-short` | k-mer | k=3，命中更多也更碎 |
| `matrix-swaps` | 打分矩阵 | `RKLAC` vs `KRDVC`：两处同类替换、一处跨类，表里 14 分，统一打分只有 -3 |
| `matrix-gap` | 打分矩阵 | `ACDEFGHIK` vs `ACDFGHIK`：少一个残基，表的最后一行要读一次空位 |
| `apes` | 树 | 四种人科序列，12 个位点 |
| `strains` | 树 | 六个菌株，16 个位点 |
| `nj-rates` | 邻接法 | 四条序列，速率不同：叶子落在三个不同深度 |
| `nj-strains` | 邻接法 | 六个菌株，枝长全为正，深度分五档 |
| `msa-reads` | 多序列比对 | 四条 read，中间有一段共同的 `ACGT` 核心 |
| `msa-protein` | 多序列比对 | 三条短肽，末尾长短不一：短的两条要垫空位 |
| `motif-clean` | 共同 motif | 三条 7 nt 序列，各取一段都是 `ATGC`：64 种搭配里唯一满分 12 |
| `motif-noisy` | 共同 motif | 第三条差一个字母：最优 11/12，第三列只有两条一致 |
| `poa-runs` | 部分序比对 | `CCGCTTTTCCGC` / `CCGCAAAACCGC`：一对序列 70 条并列最优，于是改画成图 |
| `poa-third` | 部分序比对 | 两条已排好的 read 里有一处 `TT / A` 分叉（各一票），第三条走上来给它那条支路加票 |
| `rna-stem` | RNA 二级结构 | `GGGAAAUCCC`：三档茎 + 四碱基环，两条规则下折法相同 |
| `rna-wobble` | RNA 二级结构 | `GGCAAAAGCCUUUU`：G-U 算不算决定折成哪一个（3 对 vs 4 对） |
| `rna-split` | RNA 二级结构 | `GGGAAAACCCAAAAUU`：一个发夹，外加右边一段独立的茎 |
| `rna-price` | RNA 二级结构 | `GAAAAAU`：数对只有 1 对（G-U），按价换成 A-U，-2 比 -1 稳 |
| `digest-hand` | 部分酶切图谱 | 四点六片段，手算得出来 |
| `digest-twin` | 部分酶切图谱 | 一组长度，两个互不为镜像的答案（homometric） |
| `digest-prune` | 部分酶切图谱 | 六点十五片段，多数分支被砍 |
| `reversal-lecture` | 排序反转 | `6 1 2 3 4 5`：贪心五步，最优两步 |
| `reversal-pairs` | 排序反转 | 三对倒着的邻居，贪心恰好也是最优 |
| `reversal-long` | 排序反转 | 七块两段下行：贪心五步，最优四步 |
| `sbh-five` | 测序拼接 | `{ATC CCA CAG TCC AGT}`：六点五边的一条直链，拼回 `ATCCAGT` |
| `sbh-unique` | 测序拼接 | `{ATG AGG TGC TCC GTC GGT GCA CAG}`：八条读串，答案唯一（`ATGCAGGTCC`） |
| `sbh-two` | 测序拼接 | 同一堆八条读串有两条欧拉路径：`ATGGCGTGCA` 与 `ATGCGTGGCA` |
| `cluster-chain` | k 均值聚类 | 15 个点排成一条斜带：没有显然的分法，循环要走四轮才停 |
| `cluster-blobs` | k 均值聚类 | 三团分得开：一分配就对，重算一次就停（k=3 时误差 4.69） |
| `cluster-trap` | k 均值聚类 | 同样三团，初始两个中心落进左边那团：顶上那团始终没中心，误差 31.64 |

## 离线工具

不需要窗口也能看到同一条轨迹，用来核对算法改动。它是 `helixplay-core` 的一个 example，
所以只链 `clap`，不碰 Bevy，编译只要几秒：

```bash
cargo run -p helixplay-core --example trace -- examples       # 列出样例
cargo run -p helixplay-core --example trace -- codon AUG      # 一个密码子的读法
cargo run -p helixplay-core --example trace -- codon --all    # 64 个，按轮盘顺序
cargo run -p helixplay-core --example trace -- frames --example frames-gene   # 六种读框与最长开放读框
cargo run -p helixplay-core --example trace -- magic          # 20 组移位 + 一组逗号自由码
cargo run -p helixplay-core --example trace -- change --example change-coins --steps
cargo run -p helixplay-core --example trace -- tour --example tour-lecture --steps
cargo run -p helixplay-core --example trace -- align --example dna-global
cargo run -p helixplay-core --example trace -- align --example dna-local --mode local --steps
cargo run -p helixplay-core --example trace -- align --example dna-indel --affine  # 开 3：两段空位并成一段
cargo run -p helixplay-core --example trace -- edit --example edit-words   # 代价表 + 操作计数
cargo run -p helixplay-core --example trace -- pair GATTACA GCATGCA        # 临时比对两条序列
cargo run -p helixplay-core --example trace -- tree --example apes          # 距离矩阵 + 合并顺序
cargo run -p helixplay-core --example trace -- tree --example apes --linkage single
cargo run -p helixplay-core --example trace -- nj --example nj-rates        # Q 表 + 每次合并的两枝
cargo run -p helixplay-core --example trace -- kmer --example kmer-read     # 索引 + 每个窗口的命中
cargo run -p helixplay-core --example trace -- kmer --example kmer-sloppy   # 多一列差一位的命中
cargo run -p helixplay-core --example trace -- kmer --k 5                   # 换窗口长度，看种子变少
cargo run -p helixplay-core --example trace -- dotplot --example seed-hsp    # 点阵 + 最好的那一段
cargo run -p helixplay-core --example trace -- dotplot --k 2 --pairs         # 换种子长度，列出全部段
cargo run -p helixplay-core --example trace -- msa --example msa-reads      # 每次合并后的行
cargo run -p helixplay-core --example trace -- motif --steps                # 64 种窗口搭配逐个打分
cargo run -p helixplay-core --example trace -- matrix --example matrix-swaps --steps  # 每列查了哪一格
cargo run -p helixplay-core --example trace -- cluster --example cluster-trap          # 每拍的归属与误差
cargo run -p helixplay-core --example trace -- rna --example rna-stem       # 点括号行 + 配对
cargo run -p helixplay-core --example trace -- rna --example rna-wobble --wobble --steps
cargo run -p helixplay-core --example trace -- rna --example rna-wobble --energy  # 按价折法会少一对
cargo run -p helixplay-core --example trace -- digest --example digest-twin     # 每一次放置 / 砍枝 / 撤销
cargo run -p helixplay-core --example trace -- sbh --example sbh-two --path 1   # 图 + 每条边的拼串
cargo run -p helixplay-core --example trace -- reversal --example reversal-lecture --optimal
cargo run -p helixplay-core --example trace -- poa --example poa-runs --steps   # 填表 / 回溯 / 写回 / 共识
```

`--` 后面才是工具自己的参数（前面的 `--` 属于 cargo）。`--steps` 会按填充顺序列出每一格：
坐标、得分、来自哪一格、三个候选值。它和画面里的箭头是同一份数据；`change` 和 `tour` 的
`--steps` 列的是每个金额的候选硬币、每个路口的两个候选来源。

## 网页版

浏览器需要支持 WebGPU（Chrome / Edge 113+、Safari 26+、Firefox 141+）。没有
`navigator.gpu` 的页面会直接提示，不会去下载 wasm。

```bash
cargo install trunk                     # 只需一次
powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1 -Release
```

产物在 `dist-web/`（wasm 38 MB，gzip 后 12 MB），进入该目录双击 `serve.cmd` 即可
（`file://` 不能加载 wasm）。开发时直接 `trunk serve` 有热重载。这个数是 wasm-bindgen
之后、**没过 wasm-opt** 的体积：`[profile.release]` 里的 `strip = "symbols"` 会让
wasm-bindgen 丢掉 `target_features` 段，Trunk 于是跳过 wasm-opt。想再瘦一圈就去掉
`strip` 让它跑（桌面 release 的可执行文件会跟着变大，见 `docs/HANDOFF.md` §3）。

`web` 特性 = `bevy/web` + `bevy/webgpu`，和 starwhirl 同一套走法。Bevy **只能编译
一个 web 后端**，所以不要再叠加 `bevy/webgl2`——那等于白编译一份用不上的代码，
而且没有运行时回退。详见 `docs/ARCHITECTURE.md` §9。

## 测试

```bash
cargo test --workspace        # 算法 + 布局 + 文案 + 着色器校验，全部不需要 GPU
cargo run -p helixplay-app -- --screenshot shots/a.png --tick 45 --scene align
```

改了界面文案（新增汉字或符号）后要重跑字体子集：

```bash
python tools/make_font_subset.py
```

## 目录

```text
crates/helixplay-core/   纯算法：序列、打分、比对、距离、聚类、内置样例
  examples/trace.rs      离线工具：轨迹转文本（cargo run -p helixplay-core --example trace）
crates/helixplay-app/    Bevy 2D 视图、HUD、输入、回放
web/                     Trunk 的网页壳（canvas、引导、静态服务器）
assets/fonts/            内嵌的 Noto Sans SC 子集（等宽的 Fira Mono 来自 Bevy，无单独文件）
assets/amino-acids/      20 种氨基酸的平面结构式与三维模型（编译时内嵌）
docs/                    架构、状态、教学正文与文档图
tools/                   字体子集、网页打包脚本
```

文档分工：

| 文件 | 内容 |
| --- | --- |
| [`docs/BASICS.md`](docs/BASICS.md) | 基础正文：密码子与六种读框、换零钱、曼哈顿游客、编辑距离、动态编程、打分比对、替换矩阵、k-mer 种子、系统发生树与邻接法、多序列比对、聚类、测序拼接、密码史、共同 motif |
| [`docs/REFERENCE.md`](docs/REFERENCE.md) | 参考文献清单：讲义站点、章节到场景的映射、引用键 |
| [`docs/AMINO-ACIDS.md`](docs/AMINO-ACIDS.md) | 从 Flash 课件里解出来的 20 种氨基酸数值与 17 套密码表 |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | 架构决策、时间轴语义、扩展清单 |
| [`docs/HANDOFF.md`](docs/HANDOFF.md) | 当前状态、剩余空白与下一轮优先级（接手先读这篇） |
| [`docs/STATUS.md`](docs/STATUS.md) | 第一波交付快照：有什么、验到什么程度、故意没做的 |
| [`docs/LESSONS.md`](docs/LESSONS.md) | 工程教训：踩过的坑、验收判据、别再这么改 |
| [`AGENTS.md`](AGENTS.md) | 仓库工作准则 |

## 许可

MIT。字体为 Noto Sans SC 子集与 Bevy 内置的 Fira Mono 子集（均为 SIL OFL 1.1）。
