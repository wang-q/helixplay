# 《The Genetic Code》Flash 数据提取

用户收藏的 `Genetic_Code[0].swf`（2006 年，Flash 7）在 Windows 11 上打不开。本文是把它
**拆开、按帧还原、把数据抄出来**的结果。机器可读版本见 `docs/data/genetic-code.json`。

## 0 先说结论

1. **打不开不是文件坏了。** Flash Player 已于 2020-12-31 停止支持，微软在 2021 年 2 月
   通过 `KB4577586` 把它从系统里删掉；这个 exe 是 2006 年的 Flash 投影器（内嵌 SWF v7），
   在 Win11 上没有任何东西能解释它。
2. **两个文件是同一部片子。** `Genetic_Code.exe` 在偏移 `987136` 处嵌着一段 `FWS`，
   版本 7、长度 `553656`，与 `Genetic_Code[0].swf` 完全一致；exe 只是投影器外壳 + 同一个
   SWF。所以只解 swf 就够。
3. **数据已经全拿到了。** 343 条 `DefineText` 逐条解码，再按 44 帧时间轴还原成 9 段界面
   （见 §1）：20 张氨基酸详情卡、64 格密码子表、17 套 NCBI 遗传密码变体、碱基配对与核苷酸。
4. **图也拿到了。** 每张详情卡右侧有两张画：**平面结构式**（骨架式，CH₃/OH/NH₂ 逐个标注）
   与**三维空间填充模型**（CPK 配色：白 H、灰 C、红 O、蓝 N、黄 S）。20 套都在，见 §7。
5. **想看原版动画**：装 [Ruffle](https://ruffle.rs/)（开源 Flash 模拟器，桌面版或浏览器
   扩展都行），把 swf 拖进去即可。§7 的图就是这么拍的——SWF 里没有一张位图，全靠矢量绘制。

## 1 它里面有什么

| 帧 | 界面 | 内容 |
| --- | --- | --- |
| 0 | 密码子表（按化学性质着色） | 64 格，四列分别为第 1 位碱基 U/C/A/G，十六行为第 2、3 位；右侧标出 `Hydrophobic - Aliphatic / Aromatic / Imino`、`Polar - Acid / Neutral / Basic` |
| 1 | 同一张表（按 aaRS 分类着色） | `Class I` / `Class II`，即氨酰-tRNA 合成酶的两大类在密码子表上的分布（Eriani et al. 1990） |
| 2–21 | 20 张氨基酸详情卡 | 全名、三字母、单字母、化学类别、必需性、分子式、分子量、等电点、极性、体积、组成；右侧是**平面结构式**（右上）与**三维空间填充模型**（右中，CPK 配色），见 §7 |
| 22 | Watson-Crick 碱基配对 | `A-T: Weak two hydrogen bonds (DNA)`、`A-U`、`G-C: Strong three hydrogen bonds` |
| 23 | The nucleotides | Adenine / Guanine（Purines）、Cytosine / Thymine / Uracil（Pyrimidines） |
| 24–40 | 17 套备选密码表 | 每帧一张表，改动过的格子用箭头标出（如 `UGA TER -> Trp`） |
| 41 | All codes compared | NCBI 1/2/3/4/5/6/9/10/11/12/13/14/15/16/21/22/23 的 64 字符对照表 |
| 42 | 密码子/核苷酸符号表 | 氨基酸三字母清单；`R = A or G`、`Y = C or T(U)`、`N = any` 等简并符号 |
| 43 | Credits / Disclaimer | 作者 André R.O. Cavalcanti（Princeton），致谢 Laura Landweber |

## 2 20 种氨基酸

字段口径（程序内第 2 帧脚注原文）：等电点取 Zimmerman et al. 1968；极性、体积、组成取
Grantham 1974；**组成 = 侧链末端基团或环上非碳原子与碳原子的原子量之比**（所以纯烃侧链
的 Ala/Ile/Leu/Met/Phe/Val 都是 0）。

| 1 | 3 | 名称 | 类别 | 必需 | 分子式 | 分子量 | pI | 极性 | 体积 | 组成 | 密码子数 | 密码子 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A | Ala | Alanine | Aliphatic | Not Essential | C3H7NO2 | 89.09 | 6 | 8.1 | 31 | 0 | 4 | GCA GCC GCG GCU |
| R | Arg | Arginine | Basic | Not Essential | C6H14N4O2 | 174.20 | 10.76 | 10.5 | 124 | 0.65 | 6 | AGA AGG CGA CGC CGG CGU |
| N | Asn | Asparagine | Neutral | Not Essential | C4H8N2O3 | 132.12 | 5.41 | 11.6 | 56 | 1.33 | 2 | AAC AAU |
| D | Asp | Aspartic Acid | Acidic | Not Essential | C4H7NO4 | 133.10 | 2.77 | 13 | 54 | 1.38 | 2 | GAC GAU |
| C | Cys | Cysteine | Neutral | Not Essential | C3H7NO2S | 121.16 | 5.05 | 5.5 | 55 | 2.75 | 2 | UGC UGU |
| Q | Gln | Glutamine | Neutral | Not Essential | C5H10N2O3 | 146.15 | 5.65 | 10.5 | 85 | 0.89 | 2 | CAA CAG |
| E | Glu | Glutamic Acid | Acidic | Not Essential | C5H9NO4 | 147.13 | 3.22 | 12.3 | 83 | 0.92 | 2 | GAA GAG |
| G | Gly | Glycine | Neutral | Not Essential | C2H5NO2 | 75.07 | 5.97 | 9 | 3 | 0.74 | 4 | GGA GGC GGG GGU |
| H | His | Histidine | Basic | Not Essential | C6H9N3O2 | 155.16 | 7.59 | 10.4 | 96 | 0.58 | 2 | CAC CAU |
| I | Ile | Isoleucine | Aliphatic | Essential | C6H13NO2 | 131.17 | 6.02 | 5.2 | 111 | 0 | 3 | AUA AUC AUU |
| L | Leu | Leucine | Aliphatic | Essential | C6H13NO2 | 131.17 | 5.98 | 4.9 | 111 | 0 | 6 | CUA CUC CUG CUU UUA UUG |
| K | Lys | Lysine | Basic | Essential | C6H14N2O2 | 146.19 | 9.74 | 11.3 | 119 | 0.33 | 2 | AAA AAG |
| M | Met | Methionine | Neutral | Essential | C5H11NO2S | 149.21 | 5.74 | 5.7 | 105 | 0 | 1 | AUG |
| F | Phe | Phenylalanine | Aromatic | Essential | C9H11NO2 | 165.19 | 5.48 | 5.2 | 132 | 0 | 2 | UUC UUU |
| P | Pro | Proline | Imino | Not Essential | C5H9NO2 | 115.13 | 6.3 | 8 | 32.5 | 0.39 | 4 | CCA CCC CCG CCU |
| S | Ser | Serine | Neutral | Not Essential | C3H7NO3 | 105.09 | 5.68 | 9.2 | 32 | 1.42 | 6 | AGC AGU UCA UCC UCG UCU |
| T | Thr | Threonine | Neutral | Essential | C4H9NO3 | 119.12 | 5.66 | 8.6 | 61 | 0.71 | 4 | ACA ACC ACG ACU |
| W | Trp | Tryptophan | Aromatic | Essential | C11H12N2O2 | 204.23 | 5.89 | 5.4 | 170 | 0.13 | 1 | UGG |
| Y | Tyr | Tyrosine | Aromatic | Not Essential | C9H11NO3 | 181.19 | 5.66 | 6.2 | 136 | 0.2 | 2 | UAC UAU |
| V | Val | Valine | Aliphatic | Essential | C5H11NO2 | 117.15 | 5.96 | 5.9 | 84 | 0 | 4 | GUA GUC GUG GUU |

程序只讲这 20 种，没有硒代半胱氨酸（Sec）与吡咯赖氨酸（Pyl）。

## 3 密码子表

原程序用 RNA（U）。四列是第 1 位碱基，行为第 2、3 位：

| 第2·3位 | 1=U | 1=C | 1=A | 1=G |
| --- | --- | --- | --- | --- |
| UU | UUU Phe | CUU Leu | AUU Ile | GUU Val |
| UC | UUC Phe | CUC Leu | AUC Ile | GUC Val |
| UA | UUA Leu | CUA Leu | AUA Ile | GUA Val |
| UG | UUG Leu | CUG Leu | AUG Met | GUG Val |
| CU | UCU Ser | CCU Pro | ACU Thr | GCU Ala |
| CC | UCC Ser | CCC Pro | ACC Thr | GCC Ala |
| CA | UCA Ser | CCA Pro | ACA Thr | GCA Ala |
| CG | UCG Ser | CCG Pro | ACG Thr | GCG Ala |
| AU | UAU Tyr | CAU His | AAU Asn | GAU Asp |
| AC | UAC Tyr | CAC His | AAC Asn | GAC Asp |
| AA | UAA TER | CAA Gln | AAA Lys | GAA Glu |
| AG | UAG TER | CAG Gln | AAG Lys | GAG Glu |
| GU | UGU Cys | CGU Arg | AGU Ser | GGU Gly |
| GC | UGC Cys | CGC Arg | AGC Ser | GGC Gly |
| GA | UGA TER | CGA Arg | AGA Arg | GGA Gly |
| GG | UGG Trp | CGG Arg | AGG Arg | GGG Gly |

## 4 17 套遗传密码变体

NCBI 编号 + 与标准码的差异（比较页用 DNA 的 T，这里换成 RNA 的 U 书写）：

| NCBI | 名称 | 差异 |
| --- | --- | --- |
| 1 | The Standard Code | — |
| 2 | Vertebrate Mitochondrial | UGA Trp、AUA Met、AGA/AGG Stop |
| 3 | Yeast Mitochondrial | UGA Trp、CUN Thr、AUA Met |
| 4 | Mold/Protozoan/Coelenterate Mitochondrial & Mycoplasma | UGA Trp |
| 5 | Invertebrate Mitochondrial | UGA Trp、AUA Met、AGA/AGG Ser |
| 6 | Ciliate/Dasycladacean/Hexamita Nuclear | UAA/UAG Gln |
| 9 | Echinoderm and Flatworm Mitochondrial | UGA Trp、AAA Asn、AGA/AGG Ser |
| 10 | Euplotid Nuclear | UGA Cys |
| 11 | Bacterial and Plant Plastid | — |
| 12 | Alternative Yeast Nuclear | CUG Ser |
| 13 | Ascidian Mitochondrial | UGA Trp、AUA Met、AGA/AGG Gly |
| 14 | Alternative Flatworm Mitochondrial | UAA Tyr、UGA Trp、AAA Asn、AGA/AGG Ser |
| 15 | Blepharisma Nuclear | UAG Gln |
| 16 | Chlorophycean Mitochondrial | UAG Leu |
| 21 | Trematode Mitochondrial | UGA Trp、AUA Met、AAA Asn、AGA/AGG Ser |
| 22 | Scenedesmus Obliquus Mitochondrial | UCA Stop、UAG Leu |
| 23 | Thraustochytrium Mitochondrial | UUA Stop |

NCBI 的 7、8 号表不存在，所以是 17 张而不是 19 张。

## 5 原程序的错字与口径

抄数据时别一起抄错：

- 第 7 帧标题写成 `Glutanime`（应为 Glutamine）；第 42 帧总表还写成 `Hystidine - Hys - H`。
- 第 2 帧脚注原文 `atonic weight ratio`（应为 atomic）。
- Ala 的等电点显示为 `6` 而不是 `6.00`，是原程序没补零，数值没错。
- 第 4 套的名字在第 41 帧里被折行成 `...Mitochondrial    Code and the...`（四个空格）。
- 密码子表界面统一用 U，第 41 帧的 64 字符对照表按 NCBI 惯例用 T；本文已统一成 U。
- 同一个 `DefineText` 会被多个界面复用（Leu 与 Ile 的分子式、分子量、体积、组成完全相同，
  就共用一条文本）。**只按 tag 归并会误判成"Leu 缺四项"**，必须按帧重建。

## 6 怎么解出来的

1. `FWS` 未压缩，跳过 8 字节文件头 + `RECT` + 帧率/帧数，逐 tag 读 `(code<<6)|len`，
   `len==0x3F` 时再读 4 字节长度。
2. 5 个 `DefineFont2`：`CodeTable` 在 tag 末尾，按 glyph 数从尾部倒取（本文件里
   `CodeTableOffset` 比真实位置小 13–19 字节，不可信）。
3. 343 个 `DefineText`：`TextBounds` → `TextMatrix` → `GlyphBits`/`AdvanceBits` → 逐条
   `TEXTRECORD`。**`DefineText` 的文字颜色是 RGB 三字节**，`DefineText2` 才是 RGBA 四字节；
   认错就会整体错位，把 `0x00 0x03` 读成 60 个 glyph。
4. 按 `PlaceObject2` / `RemoveObject2` / `ShowFrame` 维护 depth 舞台，逐帧快照，得到 §1 那
   张表里的各段界面。文字位置（twips/20 = px）用于排布，本次只用来确认字段归属。
5. 变体表的差异不是抄帧里的箭头标签（原图有 `Arg- > Ser` 这种排版错），而是把 64 字符表
   与标准码逐位比较算出来的。

脚本是一次性的，放在 `.workbuddy/tmp/`（`swfdump.py` / `swftext2.py` / `swfframes.py` /
`emit.py`），不进仓库。

## 7 结构式与三维模型

每张详情卡右侧是一组图，两种画法并存：

| | 形式 | 位置 | 说明 |
| --- | --- | --- | --- |
| 平面结构式 | 矢量线稿，黑色描边、浅灰底 | 卡片右上 | 骨架式：顶点是碳、`CH₃`/`OH`/`NH₂` 显式写出来；侧链大时整体缩小 |
| 三维模型 | 空间填充（space-filling），黑底 | 卡片右中 | CPK 配色：白 H、灰 C、红 O、蓝 N、黄 S；固定 `354×235` 的框，随卡片不移动 |

![20 种氨基酸的结构式与三维模型](../assets/amino-acids/overview.png)

单张图按三字母代码存放在 `assets/amino-acids/`：

- `2d/<Ala…Val>.png` —— 平面结构式，已按墨迹自动裁边，背景转透明；
- `3d/<Ala…Val>.png` —— 三维模型，按固定框裁切；
- `nucleotides.png` —— 五种碱基的结构式（A/G 嘌呤，C/T/U 嘧啶）；
- `watson-crick.png` —— A-T / A-U / G-C 的氢键配对图（两张、两张、三张虚线）。

**怎么拍的。** 这些图是矢量画的，SWF 里一张位图都没有（`DefineBits*` 系列 tag 计数为 0），
所以不是"抽图"，而是把它渲染出来再截：

1. 本地起一个静态页，用 [Ruffle](https://ruffle.rs/) 的 WASM 版播放 swf（`unpkg.com/@ruffle-rs/ruffle`）；
2. 无头 Edge（`--headless=new --enable-unsafe-swiftshader`）打开该页，用 CDP 驱动：
   按 `stage × 2 + 50` 把舞台坐标换算成视口坐标（舞台 600×400，视口 1200×900，上下各留 50px 黑边）；
3. 每个密码子格的坐标取自 SWF 里那条 `DefineText` 的放置矩阵（`PlaceObject2` 的 `MATRIX`），
   点 `文字位置 + (26, 7)` 落在按钮内；点完截图，再点右下 `Back` 回表；
4. 截图后按固定几何裁切：三维模型框在 `(810, 313)–(1163, 547)`，平面结构式按墨迹边界裁。

**口径**：截图是 2 倍舞台尺寸（舞台 600×400 → 1200×900），所以三维模型的实际分辨率就是
`354×235`；平面结构式是线稿，2 倍下边缘仍然干净。这些图不参与 `core` 的任何计算，只做
展示——现在已按下面的方式接进密码子场景（§8）。

**贴进界面要注意底色**。平面结构式是**黑线 + 透明底**，直接放到深色玻璃面板上等于隐形；
三维模型反过来，是**浅色球 + 黑底**，在黑面板上正好。所以密码子卡片里两者不是同一个容器：

- 结构式垫一张浅色"纸"（`theme::PAPER`，圆角 10px），图按 `min(240/宽, 160/高, 1.0)` 缩放，
  不放大到超过自身像素；
- 三维模型不要底板，`BackgroundColor` 置空，黑底直接融进面板；
- 两张图都编译时 `include_bytes!` 进二进制（和字体一样的做法），网页端不需要资源服务器。
  代价是加 `bevy/png` 特性——`image` 本来就在锁文件里，没有新增下载。

## 8 和 HelixPlay 的关系

已经接上：`core/amino.rs` 的 `AminoAcid::details()` 装这 20 张卡，密码子场景右上角那 12 行
统计面板就是它（`hud::stat_lines`）。面板下方再挂一张图（`figure.rs`），控制条上的「结构图」
在平面结构式与三维模型之间切换（原先是一个 `I` 键）；终止密码子没有残基，`picture()` 返回 `None`，整块图和那 8 行数字一起消失。
`codon_table` 仍可当 `codon::spans()` 与 64 格的自检数据。17 套变体明确不接：轮盘只讲标准码，
换物种会让 25 段的分块边界与配色跟着变，教学收益不如先把标准码讲清。
