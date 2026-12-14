# 拆分次序：语言、后端、内容、宿主

这一页只放**次序与验收**：先做什么、做完怎么证明、以及明确不做什么。为什么该拆、现在
住在哪里，是 [`ARCHITECTURE.md`](ARCHITECTURE.md) §2 的事；当前状态在
[`HANDOFF.md`](HANDOFF.md)；踩过的坑在 [`LESSONS.md`](LESSONS.md)。**一段做完就把它压成一行
"已完成"，别让这一页变成第二份状态表**（同 [`DEBT.md`](DEBT.md) 的读法）。

> 2026-12-13：0.2.0 之后为"要不要出 PDF"改过一次，结论是**不出货口**——PDF 只当测试里的第二个
> 消费者（§4 第三条），S4 只剩"比几何"与 D2–D5、D7 的清算。
>
> 2026-12-13 再审一遍这三页：`Still` / `Label` **不是过缝的数据**——内容层交 `helixlang::Figure`，
> `Still` 是后端内部形态；但 `Label` 的三个字段（`color` / `at` / `face`）现在不是中立类型，S0
> 换掉它们只为让 `--stills` 与测试读得干净，不构成 crate 边界。`theme.rs` 里还住着
> `group_name` / `group_step` 两个内容函数，S1 的 `theme::` 零命中靠搬它们而不是删调用；场景里
> 残留的 `Vec2` 归 S2。

## 0. 一句话

`helixlang` 已经把**语言与写出端**分出去了——0.2.0 起 SVG / HTML / PDF 三个写出端都在那边，
**只认 IR、不认识任何场景**；剩下的是同一刀没切到底的那一半——**内容**（五十一屏的样子与说法）
和**后端**（把它画上屏幕的那一层）还住在同一个 crate 里，于是内容换一个后端就得整仓重来，
后端也一直在读它不该认识的场景类型。

目标：**一份内容，Bevy 画得对**，且内容层一行 Bevy、一个宿主的名字都不认识（`Options` 是
`clap` 的类型，也算宿主的——见 §5 S2）。**第二个消费者已经有了，但不做
出货口**：上游 0.2.0 的 `pdf::to_pdf(&Figure)` 只吃 `Figure`，本仓只在测试里拿它钉"这份产出是
中立的"（§4 第三条）；要文件的人拿 `--stills` 的 SVG；真非 PDF 不可就调上游 `to_pdf`（可选、可搜），
**别走 SVG→PDF 转换器**（§4 第一条）。

## 1. 现在住在哪里（S2 之后，2026-12-14 量）

| 层 | 现在住哪 | 该不该在这 |
| --- | --- | --- |
| 语言、IR、SVG / HTML / PDF 写出 | `../helixlang`（仓外，`cli` 特性在本仓关闭） | 已经对了 |
| 算法 | `crates/helixplay-core` | 已经对了 |
| **内容** | `crates/helixplay-scenes`（五十一屏、`copy`、`layout`、`META` / `Screen` / `Catalog`） | 已零 Bevy、零 `clap` |
| **Bevy 后端** | `crates/helixplay-bevy`（`ink`、`textgfx`、`ui_font`、`reel`） | 已只认 `helixlang::Figure` |
| **宿主** | `crates/helixplay-app`（窗口、HUD、画廊、输入、`scene_dump`） | 只剩"怎么显示" |

§2、§3 保留的是**动刀时的量与理由**（2026-12-13 的状态），不再逐条更新；现在住哪看这张表，
次序与验收看 §5。

## 2. 缝为什么还没切干净

不是"两个 crate 挨着放"，是**同一条缝上有东西来回穿**：

- **上游的 PDF 端就是这条缝该长的样子**：`pdf::to_pdf(&Figure)` 只认 IR，不认识 Bevy、不认识
  场景、不认识 `Model`。要拆的那一半就是"让 Bevy 那一端也长成这样"——PDF 不是本仓的出货口，
  Bevy 才是唯一还读场景类型的后端。
- **`Still` 是后端的内部形态，不是跨 crate 的数据**：`Still.items` 是 `Vec<helixlang::Item>`，
  `Still::of` 把 `Text` 拆成 `Label`（字不进 mesh），`Still::figure()` 再拼回去。内容层要交的是
  `helixlang::Figure`，S2 之后 `--stills` 也直接写 `Figure`；`Still` / `Label` 只活在
  `helixplay-bevy` 里，`helixplay-scenes` 不依赖它。**`Label` 的三个字段现在不是中立类型**——
  `color: Color`、`at: Vec2`、`face: textgfx::Face`（前两个是 Bevy 的，第三个是后端 crate 的）；
  S0 把它们换成 IR 类型，只是让这份数据不带 Bevy 类型（`--stills` 与测试可以读），不是 crate
  边界的前提。规模：3 个字段、23 处 `Label { .. }` 构造、13 处读。**另一处过缝的是
  `layout::Frame` 里的 `Rect`**（S0 一并换掉；`Frame` 是内容要读的槽位，见 §3），所以缝上不止
  一个字段。
- **平移量**（2026-12-05 的量；如今已迁 29 屏）：已迁屏 14 007 行、`Vec2` 54 处、`Color`
  **0** 处；未迁屏 27 527 行、`Vec2` 750 处、`Color` 110 处（整词；`ColorMaterial` 不算。
  `table.rs` 的 18 处已随 `splice` 迁移整份删除）。
  **颜色已经不在迁移的路上**（§209–§212 封的口），所以这 110 处不是"要搬到内容层"，而是
  "迁这一屏时删掉"。
- **已迁的屏也还在穿缝**：`dnds` / `evalue` / `ld` / `linkage` / `phred` 五屏直接调
  `textgfx::width` 量一句话再算坐标——这正是 §207 不许的事。它们能跑，是因为量宽和后端
  在同一个 crate 里。另有八屏（`cluster` / `dispersion` / `hmm` / `likelihood` / `nj` /
  `permutation` / `taxonomy` / `tree`）也调它，迁的时候自然消失。
- **`theme.rs` 是 `palette` 的一份抄本**：`palette::NAMES` 那 27 个名字它都有同名同值的常数
  （漂移测试对账），独有的是 `GLASS` / `GLASS_ALPHA` 与 `CLUSTER_COLORS` 里的两个色相（另两个
  就是 `accent` 与 `match`；`GLASS_BORDER` 也不是独有，它是 `border`）。抄本活着，是因为 Driver
  那 27 屏按名字要一个 `Color`。**它还住着产色的算术**：`mix`（八屏）、`score_color`（三屏）、
  `heat_color`（`tree`）——图里 `mix` / `pick` 已经会算，随屏退掉；`linear_alpha` 只有 `gallery`
  用，跟宿主走。**另外两个不是颜色的东西**：`group_name`（生物分组 → 调色板名字）与
  `group_step`（家族坐在第几档），`codon` / `magic` 已经在调——这两个归内容，留在这儿就等于
  把内容判断钉在后端（S1 的 `theme::` 零命中要靠搬它们，不是靠删调用）。
- **"我是谁"那张表也在宿主里**：场景文件都从 `crate::scene` 取 `Category` / `Meta` /
  `ViewMarker`（有的还取 `Scene`）——分类、画廊名、`template`、`--scene` 的拼法都是内容的事，
  却定义在宿主的 `scene/mod.rs` 里，还牵着 `Scene` 枚举。`ViewMarker` 是唯一该留在宿主的
  （它是 Bevy 的 `Component`，见 S2），但内容也不该为了它去引后端；这条不解决，"场景里零
  Bevy"就只是零调用、不是零依赖。
- **两屏直接调 `ink::mesh` / `repaint`**（`nj`、`taxonomy`），绕过了 `Still`。迁移时这两处不是
  "换个函数名"，是"补一条图"。
- **内容还在叫宿主的名字**：42 屏提到 `Options`（`use crate::cli::Options` 落在 40 个文件、45 行，
  五屏主模块与测试各一行；`microbe` / `msa` 只在测试里写全路径；`scene/mod.rs` 另 1 处），
  `Model::open` 就是拿它开的场；`playback::Playback` 25 处、`hud::STAT_LINES` 7 处、
  `ui_font::face` 1 处同理。已迁的 24 屏里仍有 15 屏叫 `Options`、`digest` / `frames` 叫 `hud`、
  `codon` 叫 `ui_font`——所以"零 Bevy"
  不等于"零宿主"：**`Options` 是 `clap` 的类型，它不走，`helixplay-scenes` 就得依赖 `clap`**。

## 3. 归位表

| 去处 | 依赖 | 认识什么 | 不认识什么 | 判据 |
| --- | --- | --- | --- | --- |
| `helixlang`（已在仓外） | `ratex`、`ttf-parser`、`pdf-writer`、`subsetter`、`clap`（仅 `cli`） | DSL、IR、布局结果、字体字节、SVG / HTML / PDF | 场景、Bevy、`helixplay` 三个字 | 已有 |
| `helixplay-core`（已在） | 无 | 序列、打分、比对、距离、聚类、样例 | 渲染 | 已有 |
| **`helixplay-scenes`**（新） | `core`、`helixlang` | 五十一屏：样例、轨迹到图的 `Vars`、文案、版式槽位 | `bevy`、`Color`、`Vec2`、GPU、`clap` | `cargo tree` 无 `bevy`、无 `clap` |
| **`helixplay-bevy`**（新） | `helixlang`、`bevy` | `Item` → mesh、`Label` → 文本、`Still` → 胶片 | `Model`、`Meta`、文案、`core`、`scenes` | `cargo tree` 无 `helixplay-core` / `-scenes` |
| **`helixplay-stills`**（新） | `scenes`、`helixlang` | 无窗口批量出 SVG | GPU、窗口 | 无 GPU 机器出 429 张同字节 |
| `helixplay-app`（留下） | 上面全部 | 窗口、HUD、画廊、输入、wasm | 算法细节 | 只做"怎么显示" |

**为什么 `helixplay-scenes` 必须是一个 crate，不是三个**：数学、统计、生物信息后面各自要长
成一大类，三族共用的东西（坐标系、公式排版、刻度与单位、表的排法）是"内容层的公共件"。
拆成三个 crate 就要把公共件再单独开一个，等于四份边界；一个 crate 里分目录，边界只有一条，
而那条边界正好是"零 Bevy"。

**名字用 `helixplay-` 前缀**：`helixlang` 的边界是"不依赖 Bevy"（`AGENTS.md` 与上游规格同一条），
所以 Bevy 端不可能属于上游——它必然是本仓的这一半。叫 `helixlang-bevy` 有两个错：错标了归属
（它不住在姊妹仓），以及替上游占了一个它永远不会发的名字。现在是 `helixplay-bevy`；五个 crate
一个前缀，`cargo tree -p` 一眼看得出是谁的东西。

## 4. 明确不做

- **PDF 不走 SVG→PDF**。姊妹项目的现路把字变成路径：不可选、不可搜、`textLength` 与斜排都丢。
  `helixlang` 手里有布局结果与字体字节（`hhea` / `hmtx`，HELIXLANG §2.12），写 native PDF 反而
  更直接——**这条路 2026-12-13 已经走出来了**：0.2.0 的 `pdf.rs` 就是 CIDFontType2 /
  CIDFontType0 + `/Identity-H` + 逐页子集 + `/ToUnicode`。所以这条从"判断"变成了"既成事实"：
  真要出 PDF 就走 native，别接转换器——但本仓不出货口，见下一条。
- **不做 PostScript**。Type1 / Type42 是另一套字体模型，DSC 分页是另一套语义，等于再维护一个
  后端。真要，从 PDF 派生（`gs -sDEVICE=ps2write`）。
- **不做本仓的 PDF 出货口**（2026-12-13 定）。没有消费者：交稿 / 打印那条链在姊妹项目（它已有
  SVG→PDF），讲义册是内容层另一个产物（排版、分页、目录），"论文里贴图"现在的 `--stills` SVG
  已经能给。PDF 只当**测试里的第二个消费者**，钉"这份产出中立"这一句；哪天真有人要文件，把那次
  调用挪成一个开关是当天的事，不是架构债。
- **不现在新建 crate**（改依赖行不算）。装配线（`tools/`、wasm、`--stills`）在 crate 边界一立就
  要跟着改一遍；这个收益要等 S3 / S4 才兑现，先把 S0 / S1 的账还清。
- **不为数学 / 统计 / 生信各开 crate**（见 §3 末）。
- **不动"一屏一文件"**。那是文件粒度，与依赖方向无关：五十一屏仍各一个 `.rs`，S5 之后最多是
  `scenes/math/` 这样一层目录，不按屏建目录（`HANDOFF.md` §1"明确不做"里那条仍然有效）。

## 5. 次序

六段，每段都有能跑的命令当验收。**S0–S5 已完（2026-12-14）；S4 只剩 D4/D5 两条要新字体文件
的，S5 的子类别与目录明确不做**。

### S0 中立化 `Still` / `Label`（已完，2026-12-13）

**已做**（`993f32e`）：`Still` / `Label` 的颜色、点、面已是 `helixlang::Rgba` / `P` / `Face`；
`Frame` 的三个槽位已是 `helixlang::Bounds`。验收已过：各屏 `--stills` 与基线逐字节相同，三闸绿。

### S1 迁移屏幕（已完，2026-12-14）

**已做**：五十一屏从 `Driver` 迁到 `Model` + 胶片，`paint` 一行不写。顺手清掉四件穿缝的：

- 五屏测试里的 `textgfx::width` → `figure_check::text_width`（中立字体度量，测试不再借后端
  量字）；`nj` / `taxonomy` 的 `ink::mesh` → 一条 `figure.hxs`（随迁移消失）；
- `theme.rs` 的抄本逐屏退掉（名字交给图，值只留 `helixlang` 那一份），但"每个调色板名字都
  等于这个文件的常数"的对账测试保留——图仍按名字取色，漂移只有它能发现。`theme` 自己继续
  服务 `hud` / `gallery` / `knobs` / `main` 的那十一个常数，跟宿主走（S2）；
- `group_name` / `group_step` 搬进 `scene_figure`（`cluster` / `codon` / `magic` 在用）：
  它们产出的是名字与档数，不是颜色；`cluster` 的族数不再借 `theme::CLUSTER_COLORS.len()`
  （那个宿主常量已删）。

**验收**：`grep -rn "ink::\|textgfx::\|theme::\|Color\b" crates/helixplay-app/src/scene --exclude=mod.rs`
零命中（2026-12-14 核过；`mod.rs` 的 `Color` 是宿主的版式覆盖层，不算某一屏的账）；
`Vec2` 还剩三类（`click(point)` 的入参、`codon` 的轮盘中心与 `hit`、`evalue` 的 `window`，外加
各屏测试里搭 `Frame` 的几行）——要等 S2 才拔得掉，S1 不追；旧屏的 429 张 `--stills` 逐字节
不变，新屏没有字节基线，按 `LESSONS.md` §208 挑 6–8 个关键拍与迁移前的截图比形状。**这一步
不追"零 `use bevy`"**——`crate::scene::{…}` 那几行要等 S2 把表搬走才算拔掉，别在半路改两次。

### S2 提 `helixplay-bevy` 与 `helixplay-scenes`（已完，2026-12-14）

**已做**：后端一半先把 `ink`、`textgfx`、`ui_font` 与胶片搬进 `crates/helixplay-bevy`
（`reel` / `Ctx`，依赖只有 `bevy` + `helixlang`；`--stills` 写文件留在宿主 `scene_dump`）。
内容一半随后立 `crates/helixplay-scenes`（依赖 `core` + `helixlang`）：五十一屏与
`copy` / `layout` / `scene_figure` / `scene_grid` / `scene_spectrum` / `scene_story` /
`scene_script` / `scene_specimen` / `scene_phase` / `figure_check` 全部搬入，`Lang` / `Phrase`
随内容（`loc::Key` 留宿主），量字用的字体字节进 `font.rs`。

同一刀里把归属理顺：`Meta` / `Category` / `Template` 随内容，`Meta.scene` 换成 `id`（目录名），
`Model::SCENE` → `Model::ID`，`Model::FIGURE` 只写目录；`Scene` 枚举退掉，屏 id 就是
`META` 的目录名（`ENTRY = "change"`，`scene_index` 收 `--scene` 拼法）；`Category::label` /
`Phase::label` 换成宿主 `loc::category_label` / `phase_label`。`ViewMarker` 收成宿主的一个
单元 `Component`（没有任何系统按屏分支），`Demo` 变成 `Demo(Catalog)` 并 `Deref`。
`Options` 换成中立的 `Opening`（`Options::opening` 复制九项），`clap` 留在宿主。
`Screen` 是 object-safe 的那一层（数据方法 + `prepare(window)` + `figure(tick, lang) -> Figure`），
`Story<M>` 是唯一实现，`Catalog` 存五十一 个 `Box<dyn Screen>`；`click` / `Frame` / `Slot`
全部改 `helixlang::P`。工作区把 `helixlang` 的 `default-features` 关掉（`cli` 只给上游 `hxs`），
否则内容层`cargo tree` 里仍会挂着 `clap`。

**验收已过**：`cargo tree -p helixplay-scenes` 无 `bevy`、无 `clap`；`cargo tree -p helixplay-bevy`
无 `helixplay-core` / `helixplay-scenes`；`grep -rn "use bevy" crates/helixplay-scenes/src` 零命中；
三闸绿，`--stills` 的字节基线不变。

**风险（已处理）**：`scene_reel::dump` 里"写文件"那几行留在宿主，写出端没有跟着 Bevy 进口。

### S3 `helixplay-stills`（已完，2026-12-14）

**已做**：新 crate `crates/helixplay-stills`（依赖 `scenes` + `helixlang`，不链接 Bevy）：读
`--scene`（可重复，认拼法）/ `--lang` / `--width` / `--height` / `--out`，逐屏 `prepare`、
逐拍 `figure`，写成 `<屏名>-00.svg`…。宿主那条 `--stills`（开隐藏窗口等胶片）**整条退掉**：
`Options::stills`、`scene_dump` 系统与 `Cel::stills()` 都删了，`Options::writes_files()` 现在
只表示 `--screenshot`——出 SVG 不再需要窗口。

**验收已过**：对 51 屏各跑一遍旧 `--stills` 作基线（1607 张），再用新工具跑一遍，**1607 张
逐字节相同**（含 `change`、`align`、`fst`、`spectrum` 等六屏单独核过）。文字仍写在记号之后
（查看器把字画在 mesh 之上），`Figure` 由 `figure_of_with` 重建，所以与旧输出同字节。
在一台没有显卡的机器上，这条链只剩 `scenes` + `helixlang`。

渲染测试仍留在 `helixplay-scenes`（`figure_check::audit` 属于内容层），没跟着出图工具搬。

### S4 跨后端一致性与替身清算（已完，2026-12-14；D4/D5 另开）

**已做（替身清算，2026-12-14）**：mesh / text 管线还掉三条，依据是 PDF 端的算式：

- **D2**：`ink::Wash` 按顶点取色——线性渐变逐顶点就精确，径向 / 球 / 淡出按 `TRI_EDGE`
  再切小三角形；`Pattern` 仍压成它的墨色（要 UV 或纹理）；
- **D3**：矩形 `clip` 是真的裁剪（Sutherland–Hodgman 逐三角形切），`Still::of` 递归把窗口里
  的 `Text` 提进文字池并带上窗口，`textgfx::clipped` 按字符截断；非矩形窗口仍由护栏拦；
- **D7**：`double` 两遍描边、`fading` 逐顶点 alpha、`fillrule=evenodd` 扫描线、`cap=rect`、
  `Miter/Bevel/Round` 三种拐角与 `miterlimit`。

`reject_stand_ins` 随之收窄到只剩 `Pattern`、`Serif`、非 `Plain` 的 `cut`、非矩形窗口与多子路径
非零绕数填充。**D4（衬线）与 D5（粗斜体）故意没做**：它们要来源与许可证都定下来的新字体文件，
不是渲染管线的事。

**已做（一致性对账，2026-12-14）**：`figure_check::audit` 每屏抽三拍（首、中、末）× 两语，把同一份
`Figure` 过 `svg::to_svg` 与 `pdf::to_pdf`（内存里，结果丢掉），比页数、外框（SVG `viewBox` 对
`Figure.bounds`，PDF `MediaBox` 对 `bounds × PT`）、字体（Type 0 一个 `(face, cut)`、Courier 一个
等宽 cut，数学字体按名字另算）与字串（SVG 的 `<text>` 逐条解实体，PDF 的 `Tj` 按 `/ToUnicode`
反查 CID）。PDF 缺字与 Bevy 画不出的分开：前者是**报错**，后者是 D4/D5 的静默替身；逐记号
对照等上游 `pdf::ops`。

同一轮加了一条**全拍**检查（`mono_is_ascii`）：`mono` 面只收 ASCII——PDF 的 Courier 与 Bevy 的
Fira Mono 都没有汉字，浏览器却会回退到中文字体，三方各画一种（`LESSONS.md` §50 的判据，此前只是
劝告）。它抓到并修好两处：`net` 的空位行（中文句子画在 mono 里，中文文案改成 `--`）、`dispersion`
右栏（`→` 改成 `->`）。第一次全跑 12 屏红，其中十屏只是 PDF 字串扫得不对（literal 字符串的括号与
八进制转义），不是图错。

**验收已过**：三闸绿；`--stills` 的 SVG 逐字节不变（ink 只影响窗口，不影响写出端）。

**发版纪律**：IR 一动就是破坏性改动，一侧换口径另一侧当天就红。先定版本再动（HELIXLANG
`docs/HELIXLANG.md` 的规矩）。

### S5 类别是数据，目录到 ~120 屏再分层（已完，2026-12-14；子类别与分层不做）

**已做**：这一段的判据是"新开一类只动数据"。它本来就基本成立——`Category` 一支、`META` 里的
几行、`aliases.txt` 一行、`loc::category_label` 一处（宿主不知道内容，标签只能在这边；`match`
穷尽，漏了编译不过）、`both_languages_are_complete` 保证两种语言都有字。**真正的第二份表在两处
测试里**：场景侧把 51 个类别手抄了一遍，画廊侧把 10 条标题手抄了一遍——搬一屏或开一类都要改
测试，等于要改代码。两处都改成从 `META` 走：场景侧只断言**同类必须连续**（断开会让画廊印出
两个同名小节），画廊侧按同一趟走法自算标题表与段落总高。

**明确不做**：**子类别**（数学下分若干支、统计、生信同）与**一层目录**。五十一屏按名字排就够
用；目录一分层，样例与文案的路径、`aliases.txt`、`--scene` 全要跟着动，收益要等到屏多得排不下
才出现。真到那一步，先加子类别这一列（`META` 加一格、目录仍平），再谈目录。

**判据**：加一类 = `Category` 一支 + `META` 的几行 + `aliases.txt` + `category_label` 一行，
`grep` 不到第二份类别表；把一屏从一个类搬到另一个类也只动它自己那一行。

## 6. 拆完的判据

下面每一条都干净，才算拆完（最后一条是"两个写出端对得上"，在测试里，不是命令）：

```text
cargo tree -p helixplay-scenes   # 无 bevy、无 clap
cargo tree -p helixplay-bevy     # 无 helixplay-core、无 helixplay-scenes
grep -rn "bevy" crates/helixplay-scenes/src   # 零命中
  # 一台没有 GPU 的机器上，已进资产的屏与基线逐字节相同；新屏与迁移前截图对照
# cargo test 里：每一屏的 svg 与 to_pdf 页数、字体、字串、外框一致（逐记号等 pdf::ops）
```

## 7. 还没定的事

- **`scene_story::Story` 里的 Bevy**：797 行里 `Vec2` 6 处、`Color` 0 处、`Resource` / `Component`
  0 处——S0 之后大概就能零 Bevy，只剩 `click(point)` 与 `window` 两个坐标。真搬时再看一眼。
- **wasm 包与 crate 边界**：`dist-web/` 现在只有一条链路。拆成五个 crate（`core` / `scenes` /
  `bevy` / `stills` / `app`）后 wasm 仍只该带 `app` + `helixplay-bevy` + `scenes`，
  `helixplay-stills` 不进网页包——这条要等 S2 实测体积。
  **已经知道的一笔**：`pdf-writer` / `subsetter` 在 `helixlang` 里不是可选依赖——`Cargo.lock` 里
  那两条是发布包清单的解析结果，手删会让 `--locked` 报“lock 待更新”，不带 `--locked` 就整段长
  回来（2026-12-13 试过），所以**删不掉**。编译也省不了；只是本仓从不调 `to_pdf`，链接时多半被
  丢（体积未测）。**收成 `feature = "pdf"` 是上游的事**：本仓没有出口，本来就不该付这笔，改不改
  在上游，本仓只记账。
