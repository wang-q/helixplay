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
> 东西 PDF 全都有：六种 `Paint`、`clip`、`Face::Serif`、`Cut` 三种都直接写。所以 D2–D5、D7
> 不是语言的洞，是**这套 mesh / text 管线的洞**。
>
> 2026-12-14：**D2、D3、D7 已还**。填充按顶点采样（线性渐变精确，径向的在 `TRI_EDGE`
> 以上再切）；矩形 `clip` 是真的裁剪，窗口里的字按字符截断；`double`、`fading`、
> `fillrule=evenodd`、`cap=rect`、三种 `join` 与 `miterlimit` 都按 SVG 的算式画。
> 只剩 D4、D5——两条都要**新字体文件**，那是来源与许可证的决定，另开一轮。

一条能进这张表，要同时满足：

1. 上游给的能力里，本渲染器画不出来，或只能近似；
2. 现在没有任何一屏用到它，所以三闸是绿的；
3. 用到了不崩，只静默画错。

## 0. 一览

| 编号 | 一句话 | 谁触发 | 成本 |
| --- | --- | --- | --- |
| D4 | `Face::Serif` 落到 UI 面 | 无 | 一份衬线子集 |
| D5 | `Cut::Bold/Italic` 收到但不画 | 无 | 两份子集（上游已能按 cut 收），或合成 |
| D6 | D4、D5 没有护栏，只靠人记 | — | 已做（`figure_check::audit`） |

**0.2.0 顺手拆掉一半的**：D4 / D5 的成本栏原写"要一份字体"。现在一份 `Font` 能用
`with_bold` / `with_italic` 收住第二、第三个文件——**骨架有了，缺的只剩本仓这一侧怎么用**（量
宽的 `Font` 与画字的 `Text2d` 得拿同一份），不再是要先造字体那件事。

## 1. 渲染器的替身

### D4 `Face::Serif` 落到 UI

**现状**：`textgfx::Face::of` 把 `Serif` 映射成 `Face::Ui`。位置不受影响——布局量出的
`text_length` 照旧生效——只是字形不是衬线。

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

D4、D5（与 D2 里剩下的 `Pattern`）都是"用到了也不报错"。`figure_check::audit` 在生成每一拍
`Still` 的地方扫一遍（`reject_stand_ins`，2026-12-13；2026-12-14 随 D2/D3/D7 的偿还收窄）：
出现

- `Style.fill` 是 `Paint::Pattern`（纹理，mesh 没有 UV；六种填充里只有它还是替身），
- `Still` 里 `Label.face == Serif` 或 `Label.cut != Cut::Plain`（D4、D5），
- `Item::Clip` 的窗口不是半径为零的矩形（任意路径窗口要布尔运算，D3 只还了矩形），
- 多于一条子路径的 `Path` 在非零绕数规则下带填充（逐条填会在共享边上叠两次墨），

就 panic，消息指到这一页的编号。`evenodd` 由扫描线逐行判定，所以多子路径 + `evenodd` 是放行的。

**S4 之后它还多做两件事**（2026-12-14）：每屏三拍把同一份 `Figure` 过 `svg::to_svg` 与
`pdf::to_pdf`，比页数、外框、字体数与字串——两边不一致就是"窗口与文件画法不同"的另一种写法
（`SPLIT.md` §5 S4）；全拍检查 `mono_is_ascii`，因为 Courier 与 Fira Mono 都没有汉字，而浏览器
会回退到中文字体。

**验收**：`audit` 全绿；临时在一张 `figure.hxs` 里加 `shading=pattern`，`cargo test` 变红并
指出 D2。

## 3. 这一轮没做、要另跑一次的（不是债）

- 网页包：`tools/build_wasm.ps1 -Release`（`dist-web/` 仍是 12-07 那份）。
- `docs/img` 整批重拍（`tools/shoot.ps1 -Set docs`）。

## 4. 不在这页

- 每屏自己的不变式在 `scene/<名>.rs` 的注释与测试名里。
