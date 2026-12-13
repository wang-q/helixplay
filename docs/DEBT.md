# 对齐 0.1.0 留下的债

这一页只记**跑得动、但有一块是替身**的地方：压平、降级。它们不是 bug——现在
二十四屏一张都不触发——而是"换一份图就会画得不对，而且不报错"。当前状态与验收在
[`HANDOFF.md`](HANDOFF.md)，判据在 [`LESSONS.md`](LESSONS.md)；这里只放"什么时候还、
怎么验"。**还完一条就删一条**，别让它变成第二份状态表。

> 2026-12-12：原 D1（`ink::cut_of` 抄了 `tips::shortening`）已还——上游 `2622f69` 把
> 那个和公开成契约，`ink` 改成直接调用。**编号不重排**（上游提交信息与本仓文档都按 D1
> 指过它），所以下表从 D2 起。0.1.1 已发布（crates.io，2026-12-12）：本仓声明
> `version = "0.1.1"`，旁边检出的 `Cargo.toml` 也对齐到 0.1.1，不再是 0.1.0。

一条能进这张表，要同时满足：

1. 0.1.0 给的能力里，本渲染器画不出来，或只能近似；
2. 现在没有任何一屏用到它，所以三闸是绿的；
3. 用到了不崩，只静默画错。

## 0. 一览

| 编号 | 一句话 | 谁触发 | 成本 |
| --- | --- | --- | --- |
| D2 | 非单色填充压成中点色 | 无 | 四种便宜、`Pattern` 贵 |
| D3 | `Clip` 丢掉窗口，整块画出来 | 无 | 中 |
| D4 | `Face::Serif` 落到 UI 面 | 无 | 要一份字体 |
| D5 | `Cut::Bold/Italic` 收到但不画 | 无 | 要一份字体，或合成 |
| D6 | 上面四条没有护栏，只靠人记 | — | 小，建议先做 |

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
"画多了比画出一个洞更接近图"。

**要做的（择一）**：

- CPU 裁剪：矩形窗口好办（每个子项按矩形切）；任意路径窗口要布尔/扫描线，别为它写一套。
- GPU 遮罩：stencil 或第二遍带 alpha 的 pass，得自己拿 pipeline，不能走 Bevy 的 2D sprite。

**验收**：一张 `clip` 里放一个越界的 `Rect`，截图里被切掉；SVG 与 mesh 一致。

### D4 `Face::Serif` 落到 UI

**现状**：`ink::face` 把 `Serif` 映射成 `Face::Ui`。位置不受影响——布局量出的 `text_length`
照旧生效——只是字形不是衬线。

**要做的**：`assets/fonts` 加一份衬线子集，`textgfx::Face` 加第三面，`tools/make_font_subset.py`
把它一起取字（现在只处理 Noto Sans SC 一份；`Mono` 用的是 Bevy 内嵌的 Fira Mono）。

**验收**：`figure.hxs` 里 `face=serif` 的一行，截图字形有衬线；字体子集字节变化要一起提。

### D5 `Cut::Bold/Italic` 收到但不画

**现状**：`scene_reel::Label` 带 `cut` 并原样回写给 SVG（`Still` 往返不丢），文本管线**不读**
它——一个 `cut=bold` 的字仍是正体。

**要做的（择一）**：

- 合成：粗体用描边加厚（`Text2d` 没有描边，得自己画第二遍偏移），斜体用 shear——都不完美，
  小字号看着糊。
- 真字体：内嵌 bold / italic 两份子集，代价同 D4，乘二。

**验收**：`cut=italic` 的一行截图确实倾斜；`text_length` 仍按布局的数字，不改位置。

## 2. 建议先做的一条：护栏（D6）

上面四条全都是"用到了也不报错"。现在靠人记，那就一定会忘。最小的护栏是在
`figure_check::audit` 已生成每一拍 `Still` 的地方加一遍扫描：出现

- `Style.fill` 是 `Paint` 非 `Solid`，
- `Item::Clip`，
- `Item::Text { face: Serif, .. }` 或 `cut != Cut::Plain`，

就 panic，消息指到这一页的编号。

**先定一件事：硬禁还是声明制。** 项目里的先例是"屏的一条声明"（`Model::POOL`、
`Model::SLACK`）：默认禁，真要用的一屏写一行豁免。现在零使用，硬禁没有成本；等真要用了，
再决定是"补实现"还是"加豁免"。建议硬禁。

**验收**：`audit` 全绿；临时在一张 `figure.hxs` 里加 `shading=radial`，`cargo test` 变红并
指出 D2。

## 3. 这一轮没做、要另跑一次的（不是债）

- 网页包：`tools/build_wasm.ps1 -Release`（`dist-web/` 仍是 12-09 那份）。
- `docs/img` 整批重拍（`tools/shoot.ps1 -Set docs`）。

## 4. 不在这页

- 二十七屏仍走 `Driver`，迁屏排序在 [`HANDOFF.md`](HANDOFF.md) §2；用户暂不开新屏。
- 每屏自己的不变式在 `scene/<名>.rs` 的注释与测试名里。
