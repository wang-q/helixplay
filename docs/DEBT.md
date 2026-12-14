# 语言已经会画、Bevy 端还是替身的地方

这一页只记**跑得动、但有一块是替身**的地方：压平、降级。它们不是 bug——现在
五十一屏一张都不触发——而是"换一份图就会画得不对，而且不报错"。当前状态与验收在
[`HANDOFF.md`](HANDOFF.md)，判据在 [`LESSONS.md`](LESSONS.md)；这里只放"什么时候还、
怎么验"。**还完一条就删一条**，别让它变成第二份状态表。

> 2026-12-12：原 D1（`ink::cut_of` 抄了 `tips::shortening`）已还——上游 `2622f69` 把
> 那个和公开成契约，`ink` 改成直接调用。**编号不重排**（上游提交信息与本仓文档都按 D1
> 指过它），所以下表从 D2 起。本仓现声明 `helixlang = "0.2.0"`（crates.io，2026-12-13，
> 不带 `path`）。
>
> 2026-12-13：**0.2.0 给了 PDF 写出端（`pdf::to_pdf`），这张表只关于 Bevy 后端了**。它要的
> 东西 PDF 全都有：六种 `Paint`（含半透明端点的软遮罩）、`clip`、`Face::Serif`、`Cut` 三种都
> 直接写。所以 D2–D5、D7 不是语言的洞，是**这套 mesh / text 管线的洞**——要还，验收现在有对照
> 物：同一份 `figure.hxs` 的 PDF 与 mesh 截图应当一致（PDF 只当参考渲染，本仓不做出货口，
> 见 `SPLIT.md` §4 第三条）。

一条能进这张表，要同时满足：

1. 上游给的能力里，本渲染器画不出来，或只能近似（PDF 端没有这一条，见上）；
2. 现在没有任何一屏用到它，所以三闸是绿的；
3. 用到了不崩，只静默画错。

## 0. 一览

| 编号 | 一句话 | 谁触发 | 成本 |
| --- | --- | --- | --- |
| D2 | 非单色填充压成中点色 | 无 | 四种便宜、`Pattern` 贵 |
| D3 | `Clip` 丢掉窗口，整块画出来 | 无 | 中 |
| D4 | `Face::Serif` 落到 UI 面 | 无 | 一份衬线子集（`Serif` 类型 S0 顺带做） |
| D5 | `Cut::Bold/Italic` 收到但不画 | 无 | 两份子集（上游已能按 cut 收），或合成 |
| D6 | D2–D5、D7 没有护栏，只靠人记 | — | 已做（`figure_check::audit`） |
| D7 | 笔画装饰与填充规则收到不画 | 无 | 中（`double` 要第二遍描边，`fading` 要遮罩） |

**0.2.0 顺手拆掉一半的**：D4 / D5 的成本栏原写"要一份字体"。现在一份 `Font` 能用
`with_bold` / `with_italic` 收住第二、第三个文件——**骨架有了，缺的只剩本仓这一侧怎么用**（量
宽的 `Font` 与画字的 `Text2d` 得拿同一份），不再是要先造字体那件事。

## 1. 渲染器的替身

### D2 非单色填充压成中点色

**现状**：`ink::flat(paint)` = `paint.at(0.5)`。`Paint` 的六种里，`Shade` / `Radial` /
`Ball` / `Pattern` / `Fade` 都取中点色，只有 `Solid` 原样。只有 `fill` 是 `Paint`——`stroke`
仍是 `Rgba`，不受这条影响。

**代价不一样，别一刀切**：

- `Shade` / `Radial` / `Ball` / `Fade` 都能在现有 `Verts` 里画到看不出来——它已经有逐顶点色：
  渐变按顶点位置算，`Fade` 再乘一个沿路径参数的 alpha。几何本来就采得很密（`sample`），
  `Ball` 的角落受光靠顶点色近似也够。
- `Pattern` 最贵：mesh 没有 UV，要加第二套顶点属性或一张纹理。

**验收**：拿一张最小图（一个 `Rect` + `shading=`）对 SVG 与 mesh 的截图，中点色换成渐变后
两者观感一致；`--stills` 的既有屏不变（没有屏用它）。

### D3 `Clip` 丢掉窗口

**现状**：`Item::Clip { items, .. }` 只把 `items` 逐个画出来，窗口本身扔掉；注释里写的理由是
"画多了比画出一个洞更接近图"。**字更糟**：`Still::of` 只把顶层的 `Text` 提成 `Label`，而 `clip`
会把写在它之后的一切折进 `items`（上游 `close_clips`，`text` 也在内），嵌套的 `Text` 既不进
`labels`、`ink::draw` 的分支又不画它——**夹在窗口里的字整块消失**，SVG 里还在。

**要做的（择一）**：

- CPU 裁剪：矩形窗口好办（每个子项按矩形切）；任意路径窗口要布尔/扫描线，别为它写一套。
- GPU 遮罩：stencil 或第二遍带 alpha 的 pass，得自己拿 pipeline，不能走 Bevy 的 2D sprite。

**验收**：一张 `clip` 里放一个越界的 `Rect` 与一行越界的字，截图里两者都被切掉（不是消失）；
SVG 与 mesh 一致。两条路都得管字：`Still::of` 先把嵌套 `Text` 提进 `labels`，`Text2d` 没有
遮罩，CPU 裁剪要按矩形把 `Label` 藏掉或截断。

### D4 `Face::Serif` 落到 UI

**现状**：`ink::face` 把 `Serif` 映射成 `Face::Ui`。位置不受影响——布局量出的 `text_length`
照旧生效——只是字形不是衬线。

**要做的**：`assets/fonts` 加一份衬线子集，`textgfx` 认第三个面，`tools/make_font_subset.py`
把它一起取字（现在只处理 Noto Sans SC 一份；`Mono` 用的是 Bevy 内嵌的 Fira Mono）。`SPLIT.md`
S0 之后 `Serif` 在类型上已经走得通，这一条只剩一份字体与一条映射。

**验收**：`figure.hxs` 里 `face=serif` 的一行，截图字形有衬线；字体子集字节变化要一起提。

### D5 `Cut::Bold/Italic` 收到但不画

**现状**：`reel::Label` 带 `cut` 并原样回写给 SVG（`Still` 往返不丢），文本管线**不读**
它——一个 `cut=bold` 的字仍是正体。

**要做的（择一）**：

- 合成：粗体用描边加厚（`Text2d` 没有描边，得自己画第二遍偏移），斜体用 shear——都不完美，
  小字号看着糊。
- 真字体：内嵌 bold / italic 两份子集，代价同 D4，乘二。

**验收**：`cut=italic` 的一行截图确实倾斜；`text_length` 仍按布局的数字，不改位置。

## 2. 护栏（D6，已做）

D2–D5、D7 全都是"用到了也不报错"。`figure_check::audit` 现在在生成每一拍 `Still` 的地方扫一遍
（`reject_stand_ins`，2026-12-13）：出现

- `Style.fill` 是 `Paint` 非 `Solid`，
- `Item::Clip`，
- `Still` 里 `Label.face == Serif` 或 `Label.cut != Cut::Plain`，
- `Item::Path { subpaths, .. }` 多于一条子路径（洞会被填实），
- `Style.double` / `Style.fading` 非 `None`，`fillrule == EvenOdd`，`cap == Cap::Rect`，
  `join != Join::Miter` 或 `miterlimit` 非默认值（D7）。

就 panic，消息指到这一页的编号。

**S4 之后它还多做两件事**（2026-12-14）：每屏三拍把同一份 `Figure` 过 `svg::to_svg` 与
`pdf::to_pdf`，比页数、外框、字体数与字串——两边不一致就是"窗口与文件画法不同"的另一种写法
（`SPLIT.md` §5 S4）；全拍检查 `mono_is_ascii`，因为 Courier 与 Fira Mono 都没有汉字，而浏览器
会回退到中文字体。

**先定一件事：硬禁还是声明制。** 项目里的先例是"屏的一条声明"（`Model::POOL`、
`Model::SLACK`）：默认禁，真要用的一屏写一行豁免。现在零使用，硬禁没有成本；等真要用了，
再决定是"补实现"还是"加豁免"。建议硬禁。

**验收**：`audit` 全绿；临时在一张 `figure.hxs` 里加 `shading=radial`，`cargo test` 变红并
指出 D2。

## 3. 笔画装饰也静默降级（D7）

**现状**：`Style` 里这几项 `ink` 收到不读——`double`（两遍描边，中间留一条底色的线）、
`fading`（按形状外框的淡出）、`fillrule=evenodd`、`join=` / `miterlimit=`、`cap=rect`。`shadow` 与
`zigzag` 不在此列：上游 `compile/decorate.rs` 已把它们摊成图元。多条子路径的 `Item::Path` 也
按每条子路径分别填，even-odd 的洞会被填实。默认 `Miter` 也没有真正的斜接：每段各画一个矩形，
拐角外侧留一个缺口、内侧叠一点，角度越尖越明显——非默认的 `join` 或 `miterlimit` 才进 D6。
现在没有屏用到其中任何一项。

**代价**：`double` 要在同一条路径上画第二遍（边框 + 芯），`fading` 要遮罩或逐段 alpha，
`fillrule` 要按全部子路径做奇偶 / 非零绕数判定，`join` 的斜接 / 圆角 / 平切是描边三角化的一小段。
都不大，但都不是"改一个常数"。

**验收**：一张最小图分别写 `double`、`fading=…`、`fillrule=evenodd`、`join=bevel`、`cap=rect`，
mesh 截图与 SVG 对得上；`--stills` 既有屏不变。

**顺带**：这些项与 D2–D5 一起进 D6 的扫描——否则护栏只挡一半。

## 4. 这一轮没做、要另跑一次的（不是债）

- 网页包：`tools/build_wasm.ps1 -Release`（`dist-web/` 仍是 12-07 那份）。
- `docs/img` 整批重拍（`tools/shoot.ps1 -Set docs`）。

## 5. 不在这页

- 二十七屏仍走 `Driver`，迁屏排序在 [`HANDOFF.md`](HANDOFF.md) §1 第 1 条；用户暂不开新屏。
- 每屏自己的不变式在 `scene/<名>.rs` 的注释与测试名里。
