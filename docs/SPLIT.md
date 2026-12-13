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

## 1. 现在住在哪里（2026-12-13 量）

`crates/helixplay-app` 这一个 crate 装了四样东西：

| 层 | 现在住哪 | 行数（`wc -l`） | 该不该在这 |
| --- | --- | --- | --- |
| 语言、IR、SVG / HTML / PDF 写出 | `../helixlang` | —（已在仓外） | 已经对了 |
| **Bevy 后端** | `ink.rs` 1025、`mathgfx.rs` 350、`textgfx.rs` 340、`scene_reel.rs` 402 | ≈ 2.1k | 该独立，该被两个宿主共用 |
| **内容** | `scene/` 43 706，`scene_story.rs` 797、`figure_check.rs` 467、`scene_figure.rs` 342、`scene_grid.rs`、`scene_specimen.rs`、`scene_spectrum.rs`、`copy.rs`、`layout.rs` | ≈ 48k | 该零 Bevy |
| **宿主** | 窗口、`hud.rs`、`gallery.rs`、`playback.rs`、`keymap.rs`、`knobs.rs`、`cli.rs`、wasm | ≈ 6k | 该只管窗口 |

`helixplay-core`（28 469 行）已经是对的：`[dependencies]` 为空，窗口不该知道它怎么算。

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
- **平移量**：已迁 24 屏 14 007 行、`Vec2` 54 处、`Color` **0** 处；未迁 27 屏 27 527 行、
  `Vec2` 750 处、`Color` 110 处（整词；`ColorMaterial` 不算。`table.rs` 的 18 处已除外，它是
  `splice` 的几何，不是屏）。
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

六段，每段都有能跑的命令当验收。**S0 与 S1 现在就能做（S1 前先做 `DEBT.md` 的 D6），S2 起等
S1 完**。

### S0 中立化 `Still` / `Label`

**改什么**：`Label.color: Color → helixlang::Rgba`、`Label.at: Vec2 → helixlang::P`（`P` 也是
`{x, y} f32`，y 朝上，与版式同向，换类型不改数字）、`Label.face: textgfx::Face →
helixlang::Face`（目标三个变体，`textgfx` 只有两个：`Serif` 能说了但画不出，那是 D4）。两头
`ink::face` / `ir_face` 的转换随之变成恒等，`textgfx` 自己把 `Serif` 落到 UI 面。顺带把
`figure_check` 的 `bevy::math::Vec2` 与 `layout::Frame` 的 `Rect` 一并收口——`Frame` 是内容要
读的东西，不该由 Bevy 定义：换成 `helixlang::Bounds`（`{min, max}` 两个 `P`，与 `Rect` 同形，
`Rect` 的 `width()` / `height()` 逐处改）。**`Frame` 不是 `Resource`**（`layout.rs` 里 derive 它
的是 `Outline(bool)`），所以这一步只换字段类型，不动 ECS。

**别顺手**：这几个字段只许换成"一对数 / 一个 sRGB / 上游的 `Face`"，不许在这一步引入新的包装
类型。

**验收**：`--scene <名> --stills shots/<批次>/<名>` 二十四屏 **429 张 SVG 与基线逐字节相同**；
三闸（`fmt` / `clippy --locked -D warnings` / `cargo test --workspace`）绿。跑不下去说明换错了语义。

### S1 迁完剩下的 27 屏

**改什么**：一屏一屏从 `Driver` 迁到 `Model` + 胶片，顺序按**同族里已有样板**（不是按文件行数，
`HANDOFF.md` §1 与 `LESSONS.md` §146 同一条判据）。**S0 之后、第一屏之前先做 D6 护栏**：迁进来的屏一旦
碰到 D2–D5、D7 的替身，`audit` 当场报错。顺手清掉四件穿缝的：
- 五屏的 `textgfx::width` → 图里 `width( … )`（§207；另外八屏随迁移消失）；
- `nj` / `taxonomy` 的 `ink::mesh` → 一条 `figure.hxs`；
- `theme.rs` 的抄本逐屏退掉（名字交给图，值只留 `helixlang` 那一份）。**它不会因此消失**：
  `hud` / `gallery` / `knobs` / `main` 还在用它十一个常数，那份是宿主自己的调色板，跟宿主走
  （S2）；S1 只管到场景里零命中。
  那份"每个调色板名字都等于这个文件的常数"的对账测试**跟着抄本一起删**；删之前先确认 app 只剩
  一个入口（`palette::get` → `Color`），否则只是把对账对象换成了一个没人查的。
- `theme::group_name` / `group_step` 搬进内容层（`codon` / `magic` 在用）：它们产出的是名字与
  档数，不是颜色——不搬，验收里 `theme::` 零命中就永远达不到。

**验收**：`grep -rn "ink::\|textgfx::\|theme::\|Color\b" crates/helixplay-app/src/scene --exclude=table.rs --exclude=mod.rs`
零命中（`table.rs` 的 18 处是 `splice` 与三张表共用的网格，随它一起走；`mod.rs` 的
`Color` 是宿主的版式覆盖层，两者都不算某一屏的账）；
`Vec2` 还剩三类（`click(point)` 的入参、`codon` 的轮盘中心与 `hit`、`evalue` 的 `window`，外加
各屏测试里搭 `Frame` 的几行）——要等 S2 才拔得掉，S1 不追；旧的 429 张逐字节不变，新屏没有
字节基线，按 `LESSONS.md` §208 挑 6–8 个关键拍与迁移前的截图比形状。**这一步不追"零
`use bevy`"**——`crate::scene::{…}` 那几行要等 S2 把表搬走
才算拔掉，别在半路改两次。

**已知的坑**：`sketch` / `dispersion` / `taxonomy` 三屏行数最大且**没有可抄的样板**，一动手要
现造一套；`splice` 借 `AlignLayout` 的几何，但跳步与 cDNA 条各有画法，等于再开一张图。

### S2 提 `helixplay-bevy`

**改什么**：`ink` + `mathgfx` + `textgfx` + `scene_reel` 搬成 crate，依赖表只留 `helixlang` 与
`bevy`。**`scene_reel` 要拆成两半**：`Still` / `Label` / `mount` / `play` 跟后端走（`dump`
里写文件的那几行归 `helixplay-stills`），`BuildCtx` 也跟 `mount` 一起进后端（它全是 Bevy
句柄；`Frame` / `Lang` 这类内容数据由宿主在调用前算好，不塞进 ctx）。内容层只交
`helixlang::Figure`；`Model::still` 改成
`fn still(...) -> Figure`（二十四屏的
`Still::of(scene_figure::compile(...))` 因此去掉一层），后端 `mount` 再拆 `Text`。不这样拆，
`Still` 留在共享位置，内容层就得依赖 `helixplay-bevy`——它对外是"给我 `Figure`，我画"。
`figure_check` 的探针（文字池、记号）也改读 `Figure` 的 `Item` / `Text`，不再经过 `Still`。

同一段里把表的归属理顺：`Meta` / `Category` / `Template` 跟着内容走，但 `Meta` 里的
`scene: Scene` 要换成不牵枚举的 id / 目录，`Model::SCENE` 同样换成 id / 目录。`ViewMarker`
**不跟**：它是 Bevy 的 `Component`，后端按标记门控系统；内容层只留"这一屏用哪种版式"这样的数。
**`Model::FIGURE` 里的 `ViewMarker` 也要拿掉**（内容只写目录，标记由宿主按屏 id 映射），否则
内容层仍拴着后端类型。

退掉 `Scene` 之后，屏 id 就是 `Meta` 的目录名（`&'static str`）：`Scene::ENTRY` 换成 `META`
里 `change` 的那一项（`Demo::new` 的 `unwrap_or` 按目录名找），`Scene::ALL` 的顺序就是
`META` 的顺序，`Scene::handout` 的“资产还是内联”判断随 `Meta` 进内容。**类别标签另算**：
`Category::label()` 现在返回宿主 `loc::Key`，不能跟着枚举进内容；改成宿主侧的
`category_label(Category) -> loc::Key`，并删掉那个固有方法。内容只留类别，`loc` 留在宿主；
不这样切，`helixplay-scenes` 仍会被 `loc` 拉回宿主。

`Demo` 那张表**不能写成 `Box<dyn Model>`**：`Model: Sized` 且带关联类型，不是 object-safe 的。
保留一层 object-safe 的 `Screen`（现在的 `Driver` 收窄成它：数据方法 + `still -> Figure`；
`click` 的坐标换成 `helixlang::P`），`Story<M>` 是它唯一的实现；`Demo` 仍存 51 个
`Box<dyn Screen>`。**`build` 不再进 `Screen`**：宿主按 `still` 统一挂，没有逐屏的 `build`
分支。`--scene` 的拼法：已搬的 24 屏在 `assets/scenes/aliases.txt`，未搬的在 `Meta.aliases`；
两者都随内容走，`Scene` 枚举只是这些表的第二次抄写，可以退掉；但退掉的是枚举，不是这层擦除。

**`Options` 是这一刀的第二个堵点**：42 屏提到它（40 个文件 `use crate::cli::Options`），
`Model::open` 拿它开场。两条路选一条——把屏真正读的那几项（`figure` / `mode` / `param` /
`join` / `turn` …）收成一个中立的
`Opening`，宿主把命令行解析成它；或者让 `Options` 整个跟着内容走（那 `clap` 也进内容层）。判据
只有一条：`cargo tree -p helixplay-scenes` 里没有 `clap`。

**剩下那几处 `Vec2` 一并换掉**：`click(point)` 的入参由宿主转一次、`codon` 的轮盘中心与 `hit`、
`evalue` 的 `window`、测试里搭 `Frame` 的那几行，都换成 `helixlang::P`——不换，`helixplay-scenes`
的 `cargo tree` 里就还挂着 `bevy`，§3 那格判据过不了。

**验收**：`cargo tree -p helixplay-scenes` 里没有 `bevy`、没有 `clap`；`cargo tree -p helixplay-bevy`
里没有 `helixplay-core`、`helixplay-scenes`；`helixplay-bevy` 的 `src/` 里 `grep` 不到 `Model`、
`crate::scene`、`copy`、`layout`（`scene_reel` 搬过去时改名 `reel`，否则这条自己就红）；
反过来 `helixplay-scenes` 的 `src/` 里 `grep -n "use bevy"` 零命中（这一步才追得到，S1 追是
追不上的）。

**风险**：`scene_reel::dump` 里现在混着"写文件"那几行（`Still::figure()` → `svg::to_svg`）。它们
属于 `helixplay-stills`，搬的时候一并挪走，别让写出端跟着 Bevy 进口。

### S3 `helixplay-stills`

**改什么**：把 `--stills` 那段循环提成无窗口的 bin/example：读场景名 → 一跑 → `Vec<Figure>` →
`svg::to_svg` → 写文件。渲染测试仍留在 `helixplay-scenes`（`figure_check::audit` 属于内容层），
不跟着出图工具搬。**它要等 S2 把 `Options` 收口**（不然"一跑"要从哪儿开口命令行），
这一段自己不解决那件事。

**验收**：S2 之后，**一台没有 GPU 的机器**上产出 51 屏的全部 SVG。已进资产的 24 屏 **429 张与今天基线
逐字节相同**；S1 新迁的 27 屏没有字节基线，按迁移前的截图逐屏留一份关键拍对照，不假装字节相等。

**为什么它值得单独一段**：能出 SVG 就证明"内容 → 中立 `Figure`"这条路不依赖后端——**窗口、GPU、
Bevy 插件哪一个都不在链上**。PDF 那条在测试里跑（S4），本来也不需要窗口，但它不是出货口。

### S4 跨后端一致性与替身清算

这一段只剩"怎么证明两边都对"。**全部在测试里比，不落盘**（PDF 不做出货口，§4）：

- **一致性样例**：一屏的 `Figure` 走两条路——`svg::to_svg` 与 `pdf::to_pdf`（内存里，结果丢掉），
  先比页数、字体、字串与外框，**比几何不比像素**；逐记号的对照等 `pdf::ops`（见下）。崩溃与
  静默降级分开：PDF 端缺字是**报错**（上游已如此），Bevy 端画不出的仍是 D2–D5、D7 的静默替身。
- **对比的落点**：PDF 没有读回 API，`pdf::to_pdf` 只给字节；要逐记号称重就得解 content stream
  （0.2.0 未压缩，`q` / `cm` / `re` / `f` / `S` / `BT` / `Tj` 可扫），或请上游加一个 `pdf::ops`。
  这一步的成本不在"比"，在"从 PDF 里取出可比的东西"：先做 SVG 侧的记号表，PDF 侧只比页数、
  字体、字串与外框，逐记号等 `pdf::ops`。
- **还 D2–D5、D7**：PDF 是**先到的完整后端**（`Clip`、六种 `Paint`、`Face::Serif`、`Cut` 三种、
  `double` / `fading` / `fillrule` / `join` 都直接写），所以这些不是语言的洞，是**这套 mesh /
  text 管线的洞**，一条条按 PDF 的样子还。对照物从今天起就在手边（[`DEBT.md`](DEBT.md)）。

**发版纪律**：IR 一动就是破坏性改动，一侧换口径另一侧当天就红。先定版本再动（HELIXLANG
`docs/HELIXLANG.md` 的规矩）。

### S5 类别是数据，目录到 ~120 屏再分层

**改什么**：`Category` 现在一个枚举、`META` 里一格、画廊分组、`aliases.txt` 已有先例，**这已经
是"类别是数据"**。要加的是**子类别**（数学下分若干支、统计、生信同）与一层目录。**现在不做**：
五十一屏按名字排就够用，目录一分层，样例与文案的路径、`aliases.txt`、`--scene` 全要跟着动。

**判据**：**新开一类只动数据**——`Category` 的一支 + `META` 的几行 + `aliases.txt`，不动任何
`pub fn`。真到那一步若还要改代码，说明这一支没设计对，别急着分层。S2 把类别标签留在宿主
（`category_label`），所以这里还要加一行那个 `match`；那只是“一处数据”的价钱，不是新的结构。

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
