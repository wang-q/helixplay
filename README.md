<p align="center">
  <img src="docs/readme/hero.svg" width="100%" alt="HelixPlay：把生物信息学的经典算法逐步演示给你看。右侧是动态规划案例的动画：ABBA 与 ACA 的编辑距离表逐格填满，再从右下角回溯到左上角，得出编辑距离 2 和比对结果">
</p>

<p align="center">
  <a href="#快速开始">快速开始</a> ·
  <a href="#案例一览">案例一览</a> ·
  <a href="docs/SCENES.md">案例详解</a> ·
  <a href="#操作说明">操作说明</a> ·
  <a href="#网页版">网页版</a> ·
  <a href="#开发">开发</a>
</p>

HelixPlay 用动画讲解生物信息学中的经典算法，内容涵盖序列比对、构建进化树、基因组组装和概率模型。每个算法都被拆成一步一步的过程，画面会展示每一步做了什么、为什么这样做，而不只是给出最后的结果。比如：比对时得分表怎样填满，建树时哪两支先合并，组装时读段怎样连成完整的序列。

序列比对是生物学研究中最常用的操作之一。拿到一条新测得的 DNA 序列，通常第一件事就是到数据库里查找与它最相似的已知序列，因为序列越相似，功能往往也越接近。比对类的案例，做的就是把「有多相似」算成一个具体的分数。

项目共有 51 个案例，内容从遗传密码一直延伸到群体遗传。每个案例都可以播放、暂停、单步前进或后退，并支持中英文切换。

<table>
  <tr>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#codon"><img src="docs/readme/shots/codon.jpg" alt="遗传密码：在密码子轮盘上读取 AUG，对应甲硫氨酸"></a>
      <br><b>遗传密码</b><br><sub>由内向外读三个碱基，<code>AUG</code> 对应甲硫氨酸</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#tour"><img src="docs/readme/shots/tour.jpg" alt="曼哈顿游客：网格上的最长路：最优路线与贪心路线"></a>
      <br><b>曼哈顿游客</b><br><sub>最优路线 10 分，只顾眼前的贪心只有 8 分</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#align"><img src="docs/readme/shots/align.jpg" alt="序列比对：得分表填满后回溯，下方显示比对结果"></a>
      <br><b>序列比对</b><br><sub>先填满得分表，再沿箭头回溯出比对结果</sub>
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#dotplot"><img src="docs/readme/shots/dotplot.jpg" alt="点阵与种子：两条序列作坐标轴的点阵，斜线是相同片段"></a>
      <br><b>点阵与种子</b><br><sub>两条序列当坐标轴，连成斜线的就是相同片段</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#sbh"><img src="docs/readme/shots/sbh.jpg" alt="最短超串：把读段当作边，沿欧拉路径拼出原序列"></a>
      <br><b>最短超串</b><br><sub>读段当作边，走完一条欧拉路径就拼回原序列</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#fitch"><img src="docs/readme/shots/fitch.jpg" alt="最大简约：在给定的进化树上逐列计算最少替换次数"></a>
      <br><b>最大简约</b><br><sub>在进化树上逐列计算，求出最少替换次数</sub>
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#msa"><img src="docs/readme/shots/msa.jpg" alt="多序列比对：四条读段并成一块，标出保守列"></a>
      <br><b>多序列比对</b><br><sub>几条序列逐步并成一块，再标出保守列</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#spectrum"><img src="docs/readme/shots/spectrum.jpg" alt="k-mer 频谱：k-mer 出现次数的直方图与三个候选分母"></a>
      <br><b>k-mer 频谱</b><br><sub>峰的位置就是测序深度，据此估出基因组大小</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#hmm"><img src="docs/readme/shots/hmm.jpg" alt="隐马尔可夫：两行格子与判定带：公平骰子与灌铅骰子"></a>
      <br><b>隐马尔可夫</b><br><sub>只看到骰子点数，反推庄家何时换了骰子</sub>
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#evalue"><img src="docs/readme/shots/evalue.jpg" alt="比对显著性：E 值柱状图与显著性阈值线"></a>
      <br><b>比对显著性</b><br><sub>同样的分数，数据库越大，越可能只是巧合</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#phred"><img src="docs/readme/shots/phred.jpg" alt="碱基质量：按出错概率判断出真实的变异"></a>
      <br><b>碱基质量</b><br><sub>一条 Q30 的读段，比两条 Q10 的更可信</sub>
    </td>
    <td width="33%" valign="top">
      <a href="docs/SCENES.md#fst"><img src="docs/readme/shots/fst.jpg" alt="群体分化：两个群体在十二个位点上的等位频率"></a>
      <br><b>群体分化</b><br><sub>两群频率平均差 0.35，<code>Gst</code> 却只有 0.14</sub>
    </td>
  </tr>
</table>

## 为什么要逐步演示

算法的结论通常一句话就能说清，真正难理解的是中间的计算过程。HelixPlay 把这个过程完整地展示出来：

- **可以随时回看。** 程序会记录算法的每一步，而不只是最终结果，所以可以随时暂停、单步前进或后退。
- **解说随步骤生成。** 每一步的解说文字都根据当前这一步的数据生成，而不是预先写好的字幕。以动态规划为例，每一步都会说明三个候选值分别是多少、选了哪一个、为什么选它。
- **先提出问题，再开始演示。** 打开案例时不会自动播放，第一帧会先说明这个案例要解决什么问题。
- **每个案例都有讲义。** 按 `T` 打开讲义，可以了解这个案例在计算什么、用到了什么公式，以及画面中的颜色和线条分别表示什么。
- **把错误的做法也展示出来。** 贪心算法和最优解并排给出得分，「简单数票」和「按出错概率计算」并排给出结论，哪种方法在哪一步出错，一目了然。

在实现上，算法只负责记录每一步，画面只负责把每一步画出来。因此同一套画面既可以在桌面程序和网页中播放，也可以导出为 SVG 图片。

<p align="center">
  <img src="docs/readme/pipeline.svg" width="100%" alt="项目结构：helixplay-core 中的算法记录每一步，helixplay-scenes 把每一步画成图，同一套画面用于桌面程序、网页版和无需 GPU 的 SVG 导出">
</p>

## 案例一览

共 10 个主题、51 个案例。在程序中按 `G` 可以打开案例列表（界面上称为「画廊」）。每个案例的详细讲解、截图和内置示例数据，请见 [`docs/SCENES.md`](docs/SCENES.md)。

| 主题 | 案例 |
| --- | --- |
| 遗传密码子（3） | [遗传密码](docs/SCENES.md#codon) · [六种读框](docs/SCENES.md#frames) · [密码的由来](docs/SCENES.md#magic) |
| 基础（2） | [找零问题](docs/SCENES.md#change) · [曼哈顿游客](docs/SCENES.md#tour) |
| 双序列比对（14） | [动态规划](docs/SCENES.md#dp) · [编辑距离](docs/SCENES.md#edit) · [打分矩阵](docs/SCENES.md#matrix) · [对数几率](docs/SCENES.md#blosum) · [位置特异性矩阵](docs/SCENES.md#profile) · [序列比对](docs/SCENES.md#align) · [剪接联配](docs/SCENES.md#splice) · [k-mer 种子](docs/SCENES.md#kmer) · [BWT 与区间](docs/SCENES.md#bwt) · [多模式匹配](docs/SCENES.md#automaton) · [点阵与种子](docs/SCENES.md#dotplot) · [共线性链](docs/SCENES.md#chain) · [net 层级](docs/SCENES.md#net) · [波前](docs/SCENES.md#wave) |
| 图谱与重排（3） | [部分酶切图谱](docs/SCENES.md#digest) · [反转排序](docs/SCENES.md#reversal) · [最短超串](docs/SCENES.md#sbh) |
| 距离、树与聚类（7） | [sketch 距离](docs/SCENES.md#sketch) · [系统发生树](docs/SCENES.md#tree) · [邻接法](docs/SCENES.md#nj) · [最大简约](docs/SCENES.md#fitch) · [最大似然](docs/SCENES.md#likelihood) · [k 均值聚类](docs/SCENES.md#cluster) · [分类树](docs/SCENES.md#taxonomy) |
| 多序列与结构（4） | [共同 motif](docs/SCENES.md#motif) · [多序列比对](docs/SCENES.md#msa) · [部分顺序比对](docs/SCENES.md#poa) · [RNA 二级结构](docs/SCENES.md#rna) |
| 基因组调查（3） | [测序覆盖](docs/SCENES.md#cover) · [细菌的频谱](docs/SCENES.md#microbe) · [k-mer 频谱](docs/SCENES.md#spectrum) |
| 概率模型（7） | [隐马尔可夫](docs/SCENES.md#hmm) · [比对显著性](docs/SCENES.md#evalue) · [多重检验](docs/SCENES.md#fdr) · [转录本定量](docs/SCENES.md#quant) · [过度离散](docs/SCENES.md#dispersion) · [λ 从哪来](docs/SCENES.md#lambda) · [置换检验](docs/SCENES.md#permutation) |
| 变异与个体（3） | [碱基质量](docs/SCENES.md#phred) · [单倍型定相](docs/SCENES.md#phase) · [哈迪–温伯格](docs/SCENES.md#hwe) |
| 进化与群体（5） | [同义与非同义](docs/SCENES.md#dnds) · [群体分化](docs/SCENES.md#fst) · [溯祖过程](docs/SCENES.md#coalescent) · [连锁与重组](docs/SCENES.md#linkage) · [连锁不平衡](docs/SCENES.md#ld) |

## 快速开始

需要 Rust 1.97.1 或更高版本。在项目根目录下运行：

```bash
cargo run -p helixplay-app -- --windowed                 # 以窗口模式启动
cargo run -p helixplay-app                              # 以全屏模式启动
cargo run -p helixplay-app -- --scene tree --windowed    # 直接打开指定案例（这里是系统发生树）
```

启动后：

1. 程序会停在第一帧，默认打开「找零问题」，这是最容易理解的一个案例。按空格键开始播放，或按 → 键逐步查看。
2. 按 `T` 查看当前案例的讲义，按 `G` 打开案例列表切换案例，按 `H` 查看全部快捷键。
3. 右下角的提示行 `T 讲义 · E 样例 · G 画廊 · H 帮助` 列出了当前可用的按键。其中 `E` 用于切换示例数据，只在有多组示例的案例中出现。
4. 右上角的面板显示播放进度和速度。例如 `填表 · 6/25` 表示当前处于「填表」阶段，共 25 步，现在是第 6 步；`2×` 表示播放速度。

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/readme/shots/gallery.jpg" alt="案例列表：从左侧滑出，按主题列出全部案例"></td>
    <td width="50%" valign="top"><img src="docs/readme/shots/handout.jpg" alt="讲义：找零问题"></td>
  </tr>
  <tr>
    <td valign="top">
      <b>案例列表（按 <code>G</code>）</b><br>
      从左侧滑出，按主题列出全部案例。每次只展开一个主题，默认展开当前案例所在的主题。主题名称前的 <code>+ / -</code> 表示展开或收起，名称后的数字是该主题的案例数；列表底部会预览选中的案例。用 ↑↓ 选择，按 Enter 展开主题或打开案例，也可以直接用鼠标点击。
    </td>
    <td valign="top">
      <b>讲义（按 <code>T</code>）</b><br>
      说明当前案例在计算什么、用到什么公式、画面中的颜色和线条如何理解，以及先按哪个键能看到最关键的一步。讲义只能阅读，按 <code>T</code> 或 <code>Esc</code> 关闭。讲义打开时，仍然可以按 <code>G</code> 切换案例、按 <code>L</code> 切换语言，讲义内容会随之更新。程序启动时不会自动弹出讲义。
    </td>
  </tr>
</table>

## 操作说明

### 快捷键

| 按键 | 作用 |
| --- | --- |
| 空格 | 播放 / 暂停 |
| ← / → | 后退一步 / 前进一步 |
| Shift + ← / → | 后退 / 前进 10 步 |
| ↑ / ↓ | 加快 / 减慢播放速度 |
| R | 从头重新播放 |
| G | 打开 / 关闭案例列表（↑↓ 选择，Enter 打开案例或展开主题） |
| E | 切换到下一组示例数据；在「遗传密码」案例中，切换到下一个密码子 |
| 控制栏按钮 | 调整当前案例的设置：按钮每点一次切换一档，滑块可以连续拖动（详见下文） |
| L | 切换中文 / 英文 |
| T | 打开 / 关闭当前案例的讲义（按难度分为 2–4 段） |
| H | 打开 / 关闭帮助卡（快捷键列表） |
| Tab | 隐藏 / 显示所有界面元素，画面继续播放，便于截图 |
| F11 | 切换全屏 / 窗口 |
| F12 | 截图，保存为当前工作目录下的 `helixplay-screenshot.png` |
| Esc | 关闭已打开的讲义、帮助卡或案例列表；如果都没有打开，则退出程序 |

上表的顺序与程序内的帮助卡一致。另外请注意以下两点：

- **有 7 个案例是静态的。**「遗传密码」「六种读框」「打分矩阵」「k-mer 种子」「细菌的频谱」「k-mer 频谱」「比对显著性」这 7 个案例各自只有一张图，没有后续画面。因此空格、←、→、↑、↓ 和 R 在这些案例中不起作用（按下也不会出错），底部控制栏不显示进度，帮助卡中也不会列出这几个键。一个案例是否需要逐步播放，取决于后一步是否要用到前一步的结果（逐个案例的说明见 `docs/ARCHITECTURE.md` §3.7）。
- **有两处支持鼠标操作。** 在「遗传密码」案例中，点击轮盘内侧三圈中的某一圈，可以修改对应位置的碱基，另外两位保持不变；点击最外圈的氨基酸，会跳到该氨基酸的第一个密码子（这个案例讲义的最后一段会引导你这样操作）。在案例列表中点击某一行，会直接打开对应的案例（列表底部也有「Enter 或点击 打开」的提示）。

### 案例设置

部分案例可以调整参数。这些设置不占用快捷键，而是以小按钮的形式显示在底部控制栏进度条的右侧：灰色文字是设置名称，亮色文字是当前值。每点一次切换到下一档，画面会从头重新播放。

| 案例 | 可调整的设置 |
| --- | --- |
| 序列比对 | `模式`：全局比对 / 前缀比对 / 局部比对<br>`空位价目`（空位罚分）：每个空位罚 1 分 / 开启罚 3 分、延伸罚 1 分 / 开启罚 2 分、延伸罚 1 分 |
| k-mer 种子、点阵与种子、k 均值聚类 | `k`：k-mer 种子有四档（包括允许一个错配的一档）；点阵的种子长度为 1–3 个字母；k 均值聚类分为 3 / 2 / 4 组 |
| 打分矩阵 | `价目表`（打分表）：PAM250 / 统一打分 |
| 邻接法 | `距离`：p 距离 / JC 校正距离 |
| 系统发生树 | `规则`：在三种合并规则（平均、单链、全链）和两种距离模型（p、JC）之间轮换 |
| RNA 二级结构 | `目标`：只计 A-U 和 G-C 配对数 / 加上 G-U 配对 / 按能量计算 |
| 反转排序 | `翻法`：贪心 / 最优 |
| 最短超串 | `走法`：换一条欧拉路径（只有一条路径时按钮变灰）<br>`顶点`：以前后缀为顶点 / 以读段为顶点，用两种不同的图表示同一批读段<br>`画法`：完整图 / 骨架图，骨架图把没有分支的部分压缩成一条主线，只在分叉处保留方框 |
| 遗传密码 | `结构图`：平面结构式 / 三维模型 |
| 细菌的频谱 | 三个滑块：`深度` 25–45×（再低的话，谷底会被峰淹没）、`错误率` 0–2%、`重复` 0–50% |
| k-mer 频谱 | 三个滑块：`深度` 10–45×、`错误率` 0–2%（Q30 相当于 0.10%）、`重复` 0–50% |

两个频谱案例不播放动画，拖动滑块后画面会立即更新。其余案例没有设置按钮：需要播放的案例只显示阶段、进度和速度；静态案例连进度也不显示，「六种读框」甚至没有任何控件，底部控制栏会完全隐藏。

### 播放速度

每个案例都有自己的初始速度，基准速度为每秒一步，可以用 ↑ / ↓ 在此基础上调整。切换案例后，速度会恢复为新案例的初始速度；按 R 重新播放时，会保留你调整后的速度。

| 速度 | 案例 | 原因 |
| :-: | --- | --- |
| 1× | 找零问题、曼哈顿游客、分类树、多序列比对、共线性链、波前，以及其他未列出的案例 | 每一步配一句解说，一秒正好读完 |
| 2× | 动态规划、点阵与种子 | 每一步只是在表格里多填一格，播放太慢反而看不出填表的过程 |
| 4× | 编辑距离、序列比对、共同 motif | 同上 |
| 8× | 部分顺序比对 | 同上 |
| 0.5× | 密码的由来、系统发生树、邻接法 | 每一步都会重新排列整张图，需要留出时间找到变化的位置 |

<details>
<summary><b>命令行参数</b></summary>

**选择案例**

| 参数 | 说明 |
| --- | --- |
| `--scene <名称>` | 打开指定案例。名称为 [`docs/SCENES.md`](docs/SCENES.md) 各节标题中的英文名，例如 `dp`、`align`、`tree` |
| `--example <id>` | 使用指定的内置示例数据（id 见 [`docs/SCENES.md`](docs/SCENES.md#examples)）。在「遗传密码」案例中，也可以直接写一个密码子，例如 `--example AUG` |
| `--gallery` | 启动时直接打开案例列表（用于截图） |

**指定状态**（用于截图，或在脚本中复现某种设置）

| 参数 | 说明 |
| --- | --- |
| `--mode global\|prefix\|local` | 序列比对的方式：全局 / 前缀 / 局部（建树类案例会忽略此参数） |
| `--k <K>` | k-mer 案例的窗口长度（2–8），是否允许错配仍沿用示例数据中的设置；如果在控制栏上点过 k 按钮，则以按钮为准 |
| `--distance p\|jc` | 建树使用的距离模型：p 距离或 Jukes–Cantor 校正距离（邻接法同样适用） |
| `--linkage average\|single\|complete` | 建树时的合并规则：平均（UPGMA）/ 单链 / 全链 |
| `--figure 2d\|3d` | 「遗传密码」案例中氨基酸卡片的结构图：平面结构式（默认）或三维模型 |
| `--view edges\|vertices\|skeleton` | 「最短超串」的画法：读段作为边（欧拉路径，默认）、读段作为顶点（哈密尔顿路径），或压缩成骨架图；效果与点击「顶点」「画法」按钮相同 |
| `--turn <位置>` | 启动时点击一次控制栏上的某个按钮。位置从 0 开始计数，最多 3 个；可以重复使用，例如 `--turn 1 --turn 1` 表示点击两次 |
| `--param <名称>=<值>` | 将某个滑块直接设为指定值，可以重复使用，按顺序生效，例如 `--param depth=45 --param error=0.001`。滑块无法用「点击几次」来表示，所以用这个参数来复现 |
| `--tick N` | 停在第 N 步（超过最后一步时，停在最后一步） |

`--mode`、`--distance`、`--linkage`、`--k`、`--view`、`--figure` 这几个参数直接说明「处于哪种状态」，比「点击了几次按钮」更直观，因此保留了下来。其他「点一下切换一档」的设置不再单独提供参数，统一使用 `--turn`：仿射空位罚分对应 `--turn 1`，RNA 的能量模式对应 `--turn 0`，k 均值聚类分 2 组、4 组分别对应 `--turn 0` 和 `--turn 0 --turn 0`。

**窗口与界面**

| 参数 | 说明 |
| --- | --- |
| `--windowed` | 以窗口模式启动 |
| `--width / --height` | 窗口尺寸（逻辑像素），截图时常用 |
| `--lang zh\|en` | 界面语言 |
| `--no-hud` | 隐藏所有界面元素，只显示画面（等同于按 Tab） |
| `--help-card` | 启动时打开帮助卡 |
| `--handout` | 启动时打开讲义（等同于启动后按 `T`，用于截图） |
| `--screenshot <path>` | 截取一帧 PNG 后退出。截图时窗口不可见，不会遮挡桌面，也不会抢占输入焦点 |

</details>

## 网页版

网页版需要浏览器支持 WebGPU：Chrome / Edge 113 及以上、Safari 26 及以上、Firefox 141 及以上。如果浏览器不支持，页面会直接给出提示，不会下载程序文件。

```bash
cargo install trunk                     # 首次使用时安装一次即可
powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1 -Release
```

构建完成后，文件位于 `dist-web/` 目录。进入该目录，双击 `serve.cmd` 启动本地服务器即可访问（直接以 `file://` 方式打开无法加载 wasm 文件）。开发时可以使用 `trunk serve`，修改代码后页面会自动刷新。

补充说明：

- **文件体积**：目前 wasm 文件约 42 MB，压缩（gzip）后约 14 MB。这个体积没有经过 wasm-opt 优化，原因是 `[profile.release]` 中的 `strip = "symbols"` 会使 wasm-bindgen 删除 `target_features` 段，导致 Trunk 跳过 wasm-opt。去掉 `strip` 设置后，wasm-opt 可以正常运行，体积还能进一步缩小，但桌面版 release 程序会变大（详见 `docs/HANDOFF.md` §3）。
- **图形后端**：`web` 特性包含 `bevy/web` 和 `bevy/webgpu`，与 starwhirl 项目的做法一致。Bevy 只能编译一种网页图形后端，因此不要再添加 `bevy/webgl2`：它不会在运行时充当备用方案，只会多编译一份用不到的代码（详见 `docs/ARCHITECTURE.md` §9）。

## 开发

### 运行测试

```bash
cargo test --workspace        # 测试算法、布局、文案和着色器，无需 GPU
```

### 在终端中查看算法步骤

`trace` 工具可以把算法的每一步以文本形式打印出来，便于检查算法修改是否正确。它是 `helixplay-core` 的一个示例程序（example），只依赖 `clap`，不依赖 Bevy，几秒钟即可编译完成。

```bash
cargo run -p helixplay-core --example trace -- examples       # 列出所有示例数据
cargo run -p helixplay-core --example trace -- codon AUG      # 查看一个密码子的读法
cargo run -p helixplay-core --example trace -- align --example dna-local --mode local --steps
cargo run -p helixplay-core --example trace -- pair GATTACA GCATGCA        # 临时比对两条序列
cargo run -p helixplay-core --example trace -- tree --example apes          # 距离矩阵和合并顺序
```

单独的 `--` 之前是传给 cargo 的参数，之后才是 `trace` 自己的参数。加上 `--steps` 后，会按填表顺序列出每一格的坐标、得分、来源格和三个候选值，这些数据与画面中的箭头完全一致。对于 `change` 和 `tour`，`--steps` 列出的分别是每个金额的候选硬币，以及每个路口的两个来源方向。

<details>
<summary><b>所有案例的 trace 命令</b></summary>

```bash
cargo run -p helixplay-core --example trace -- codon --all    # 64 个，按轮盘顺序
cargo run -p helixplay-core --example trace -- frames --example frames-gene   # 六种读框与最长开放读框
cargo run -p helixplay-core --example trace -- magic          # 20 组移位 + 一组逗号自由码
cargo run -p helixplay-core --example trace -- change --example change-coins --steps
cargo run -p helixplay-core --example trace -- tour --example tour-lecture --steps
cargo run -p helixplay-core --example trace -- align --example dna-global
cargo run -p helixplay-core --example trace -- align --example dna-indel --affine  # 开 3：两段空位并成一段
cargo run -p helixplay-core --example trace -- edit --example edit-words   # 代价表 + 操作计数
cargo run -p helixplay-core --example trace -- tree --example apes --linkage single
cargo run -p helixplay-core --example trace -- nj --example nj-rates        # Q 表 + 每次合并的两枝
cargo run -p helixplay-core --example trace -- kmer --example kmer-read     # 索引 + 每个窗口的命中
cargo run -p helixplay-core --example trace -- kmer --example kmer-sloppy   # 多一列差一位的命中
cargo run -p helixplay-core --example trace -- kmer --k 5                   # 换窗口长度，看种子变少
cargo run -p helixplay-core --example trace -- bwt --steps                    # 方阵、末列与逐字母缩窄
cargo run -p helixplay-core --example trace -- dotplot --example seed-hsp    # 点阵 + 最好的那一段
cargo run -p helixplay-core --example trace -- dotplot --k 2 --pairs         # 换种子长度，列出全部段
cargo run -p helixplay-core --example trace -- chain --example chain-repeat --steps  # 两遍 + 每块的候选前驱
cargo run -p helixplay-core --example trace -- net --steps                     # 队列、每次尝试与缩进树
cargo run -p helixplay-core --example trace -- wave --steps                # 每一波的全部 head + 最优路径
cargo run -p helixplay-core --example trace -- msa --example msa-reads      # 每次合并后的行
cargo run -p helixplay-core --example trace -- motif --steps                # 64 种窗口搭配逐个打分
cargo run -p helixplay-core --example trace -- matrix --example matrix-swaps --steps  # 每列查了哪一格
cargo run -p helixplay-core --example trace -- cluster --example cluster-trap          # 每一步的分组与误差
cargo run -p helixplay-core --example trace -- taxonomy --example tax-genus --steps  # 每一步画面上的节点与深度
cargo run -p helixplay-core --example trace -- rna --example rna-stem       # 点括号行 + 配对
cargo run -p helixplay-core --example trace -- rna --example rna-wobble --wobble --steps
cargo run -p helixplay-core --example trace -- rna --example rna-wobble --energy  # 按价折法会少一对
cargo run -p helixplay-core --example trace -- digest --example digest-twin     # 每一次放置 / 砍枝 / 撤销
cargo run -p helixplay-core --example trace -- sbh --example sbh-two --path 1   # 图 + 每条边的拼串
cargo run -p helixplay-core --example trace -- reversal --example reversal-lecture --optimal
cargo run -p helixplay-core --example trace -- poa --example poa-runs --steps   # 填表 / 回溯 / 写回 / 共识
cargo run -p helixplay-core --example trace -- spectrum --example bacterium      # 单倍体：两段，谷在 9
cargo run -p helixplay-core --example trace -- spectrum --example reads          # 直方图 + 三个分母各自的估计
cargo run -p helixplay-core --example trace -- spectrum --example single-copy    # 没有双深峰时剩什么
cargo run -p helixplay-core --example trace -- spectrum --coverage 45 --steps    # 拨到 45 倍：错误堆长高、峰右移
cargo run -p helixplay-core --example trace -- fitch --example fitch-apes --steps # 每列的集合、挑定的字母、成本
cargo run -p helixplay-core --example trace -- hmm --example hmm-casino --steps    # 每列两行的分数与来源
cargo run -p helixplay-core --example trace -- evalue --example patch-60 --steps   # 二十根柱子的期望命中数
cargo run -p helixplay-core --example trace -- evalue --database 1e12            # 同样的 24 分，换一个库
cargo run -p helixplay-core --example trace -- fdr --example fdr-panel --steps      # 二十个名次逐步与阈值线比较
```

</details>

### 导出 SVG 与截图

```bash
cargo run -p helixplay-stills -- --out shots/stills            # 导出全部 51 个案例的每一步 → SVG
cargo run -p helixplay-stills -- --scene fst --lang en --out shots/fst   # 只导出一个案例的英文版
cargo run -p helixplay-app -- --screenshot shots/a.png --tick 45 --scene align   # 截取一帧 PNG
```

`helixplay-stills` 可以把一个案例（或全部 51 个案例）的每一步导出为 SVG 文件，文件名依次为 `<案例名>-00.svg`、`<案例名>-01.svg` 等。它不依赖 Bevy，因此在没有显卡的机器上也能使用。画布尺寸默认为 `1600×900`，与桌面程序一致，可以通过 `--width` / `--height` 修改。导出的 SVG 中，文字以 `<text>` 元素保存，仅供查看，程序无法再读回。

修改界面或讲义文字后，如果需要重新截图，请用脚本一次完成，不要逐个案例手动运行：

```powershell
powershell -ExecutionPolicy Bypass -File tools/shoot.ps1            # 所有案例 + 讲义 + 案例列表 → shots/review/
powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Set docs  # 更新文档配图 → docs/img/
py -3 tools/readme_shots.py                                         # 从 docs/img/ 裁剪出本页使用的截图 → docs/readme/shots/
py -3 tools/readme_hero.py                                          # 重新生成本页的动画封面 docs/readme/hero.svg
py -3 tools/shot_stats.py bands shots/review/msa.png                # 用数字检查画面构图，无需打开图片
```

### 字体子集

程序内嵌的中文字体只包含实际用到的字。只要新增了汉字或符号（无论出现在界面文字、案例文字还是图中），都需要重新生成字体子集，否则会出现缺字：

```bash
python tools/make_font_subset.py
```

脚本会扫描项目源码和 `assets/scenes/**/*.{txt,hxs}`，生成 `assets/fonts/NotoSansSC-subset.ttf`。图形语言 helixlang 自带的英文字体在 `helixlang` 仓库中生成。字体的尺寸数据在运行时直接从字体文件中读取（`helixlang::Font` 读取 `head`、`hhea`、`hmtx` 表），测量结果与实际绘制完全一致，无需另外维护尺寸表。

### 目录结构

| 路径 | 内容 |
| --- | --- |
| `crates/helixplay-core/` | 算法本身：序列、打分、比对、距离、聚类、分类树、sketch，以及内置示例数据。`examples/trace.rs` 就是上文的 trace 工具 |
| `crates/helixplay-scenes/` | 51 个案例的内容：文字、版面布局、案例信息（`META`）与统一接口（`Screen`）。不依赖 Bevy 和 clap |
| `crates/helixplay-bevy/` | Bevy 绘图后端：把通用的图形描述转换成网格（mesh）和文字，并负责逐帧播放（reel） |
| `crates/helixplay-stills/` | 无窗口批量导出：每一步一张 SVG，不依赖 Bevy，无需 GPU |
| `crates/helixplay-app/` | 桌面程序主体：窗口、界面、案例列表、输入、播放控制、截图 |
| `../helixlang/` | 独立仓库，图形描述语言（已发布 0.2.0 版）：DSL → IR → SVG / HTML / PDF，支持公式排版、树的布局，以及命令行工具 `hxs` |
| `web/` | 网页版外壳（基于 Trunk）：画布、启动加载、本地静态服务器 |
| `assets/fonts/` | 内嵌的 Noto Sans SC 字体子集（等宽字体 Fira Mono 由 Bevy 自带，没有单独的文件） |
| `assets/amino-acids/` | 20 种氨基酸的平面结构式和三维模型图片，编译时嵌入程序 |
| `assets/scenes/` | 每个案例一个目录：`copy.zh.txt` / `copy.en.txt` 存放界面文字、讲义和面板内容的顺序；大多数案例还有 `figure.hxs`，用来描述画面和版面（尺寸直接写在图形描述里，没有单独的布局文件） |
| `docs/` | 架构、进度、教学文档和配图 |
| `docs/readme/` | 本页使用的封面图、结构图和截图。封面动画由 `tools/readme_hero.py` 生成，不要手改 `hero.svg` |
| `tools/` | 字体子集、网页打包、截图等脚本 |

### 文档索引

| 文件 | 内容 |
| --- | --- |
| [`docs/SCENES.md`](docs/SCENES.md) | 51 个案例的详细讲解和配图、讲义的写作规范、全部内置示例数据 |
| [`docs/BASICS.md`](docs/BASICS.md) | 基础知识正文：密码子与六种读框、找零问题、曼哈顿游客、编辑距离、动态规划、打分比对、替换矩阵、k-mer 种子、系统发生树、邻接法与最大简约、多序列比对、聚类、分类树、sketch 距离、最短超串、密码史、共同 motif、单倍体频谱、k-mer 频谱 |
| [`docs/REFERENCE.md`](docs/REFERENCE.md) | 参考文献：课程讲义网站、章节与案例的对应关系、引用标识 |
| [`docs/AMINO-ACIDS.md`](docs/AMINO-ACIDS.md) | 从 Flash 课件中整理出的 20 种氨基酸数据和 17 套密码子表 |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | 架构设计决策、时间轴的含义、扩展清单 |
| [`docs/LAYOUT.md`](docs/LAYOUT.md) | 版面设计：`Template` 的四种组合、各区域坐标和五级字号 |
| [`docs/HELIXLANG.md`](docs/HELIXLANG.md) | 图形语言 `helixlang` 的说明。正文已移至 `helixlang` 仓库，此页仅作跳转 |
| [`docs/HANDOFF.md`](docs/HANDOFF.md) | 当前进度、尚未完成的工作和下一阶段的优先事项。接手项目时请先阅读 |
| [`docs/STATUS.md`](docs/STATUS.md) | 第一阶段交付时的状态记录：完成了哪些功能、验证到什么程度、哪些内容有意不做 |
| [`docs/LESSONS.md`](docs/LESSONS.md) | 开发经验：遇到过的问题、验收标准、应避免的做法 |
| [`AGENTS.md`](AGENTS.md) | 仓库开发规范 |

## 许可

本项目采用 MIT 许可。字体使用 Noto Sans SC 子集和 Bevy 自带的 Fira Mono 子集，均采用 SIL OFL 1.1 许可。
