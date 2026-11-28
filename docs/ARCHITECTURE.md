# 架构：可回放的算法演示

一句话：**core 产出轨迹，app 只做"按 tick 回放"。**

## 1. 为什么是轨迹，不是状态机

教学演示要能暂停、单步、后退、跳转、在任意一帧截图。增量状态机做不到后退；
每帧重算又会让"暂停在中途"变得昂贵且不可重复。

所以每个算法跑一次就产出完整轨迹：有序的分步数据 + 少量终态快照。数据规模小
（最长的内置样例是 21×20 的表格，六物种的树），内存可以忽略；换来的是：

- **视图零算法知识**：`app` 不知道 DP 递推式，只知道"第 k 步长什么样"。
- **可离线验证**：`helixplay-utils` 能把同一条轨迹打成文本，和画面逐格对得上。
- **可测试**：不依赖窗口和 GPU，CI 上就能跑完整逻辑。

代价是轨迹必须**语义完整**——如果某一格的状态需要视图自己推算，那就是 core 漏了东西。
补一个纯函数，不要补一段渲染逻辑。

## 2. crate 边界

| crate | 依赖 | 职责 | 进发布包 |
| --- | --- | --- | --- |
| `helixplay-core` | 无 | 序列、打分、比对、距离、聚类、内置样例 | 是（编译进去） |
| `helixplay-app` | `bevy`、`clap`、core | 2D 视图、HUD、输入、回放时钟、截图 | 是 |
| `helixplay-utils` | `clap`、core | 轨迹转文本、样例清单、数值核对 | 否 |

`core` 不依赖 Bevy 是硬约束：物理/算法的正确性不能靠"跑起来看看"。

## 3. 数据模型

### 3.1 比对：`AlignTrace`

| 字段 | 含义 |
| --- | --- |
| `a` / `b` | 两条序列（行 / 列） |
| `rows` / `cols` | 表尺寸，`a.len()+1` / `b.len()+1` |
| `steps` | 按填充顺序排列的每一格：坐标、得分、来源、三个候选值 |
| `table` / `order` | 终态得分矩阵；每格的填充序号（渲染时判"是否已填"） |
| `best_cell` / `best_score` | 回溯起点；全局比对固定在右下角，局部比对是最大格 |
| `path` | 回溯链，从比对起点到 `best_cell` |
| `columns` | 比对结果的列（`Option<u8>` 表示空位） |
| `stats` | 匹配 / 错配 / 空位 / 列数，以及一致度 |

`StepFrom` 决定这一格从哪来：`Diag`（残基对残基）、`Up`（第二条序列空位）、
`Left`（第一条序列空位）、`Zero`（局部比对归零）、`Border`（首行首列，累积空位罚分）。

**列是从每一格自己的 `from` 推出来的**，不是从相邻格坐标差推的。后者在局部比对上
会漏掉第一对残基（因为回溯链停在零值格，而第一对残基就在零值格之后那一格）。

### 3.2 单位代价：编辑距离复用比对轨迹

编辑距离不需要第二套算法：`Scoring::edit()` 给出 `匹配 0 / 错配 -1 / 空位 -1`，
表里存的是**代价的相反数**，取最大就等于取代价的最小（`AlignTrace::cost` 取反显示）。
好处是回溯、时间轴、渲染全复用；代价是"编辑距离"和"打分比对"只差一个 `Scoring`，
这一点在 `docs/BASICS.md` §3 里讲透。`AlignTrace::is_edit()` 标记这份轨迹该按代价显示。

### 3.3 聚类：`TreeTrace`

节点放在一个 arena 里，叶子在前、合并节点按出生顺序追加：

| 字段 | 含义 |
| --- | --- |
| `nodes` | `left` / `right` / `leaf` / `height` / `size` / `born`（第几步产生） |
| `steps` | 每次合并：合并的两个节点、距离、高度，以及**合并前的整张距离矩阵快照** |
| `initial` | 初始 p 距离矩阵，用于热力图归一化 |

快照让"上一步的矩阵"不需要重算，也让视图能直接画出"矩阵在缩小"。`n ≤ 6` 时这点
内存根本不是问题；真要支持上百个物种，再改成按需重算。

### 3.4 时间轴（最容易出错的地方）

`tick` 是**状态的编号**，从 0 开始。比对场景：

```
tick:   0 ........... fill-1 | fill .......... fill+path_len-1
相位:        填表（逐格）      |      回溯（逐格揭示）
最后一格: 表格填满，尚无回溯      |  回溯链全部揭示，结果行完整
```

因此：

- `timeline_len() = fill_steps + path.len()`
- `revealed_path(tick) = clamp(tick + 1 - fill_steps, 0, path.len())`
  —— 填表最后一步（`fill_steps-1`）必须看到 0 个回溯格，否则它会和回溯第一格
  共用同一个 tick，末态永远差一格。
- `revealed_columns(tick)` 由 `marks` 给出：全局比对的起点格不产生列，所以列数可能
  比揭示的格数少 1。

树场景简单些：`tick = 已完成合并数`，取值 `0..=merge_count`。`tick` 时的画面是
"第 `tick` 次合并之前"的矩阵，加 `tick` 条已有枝条。

密码子场景更简单：`tick` 就是读码的第几步，取值 `0..=3`（`READ_STEPS = 4`）——
点第 1 碱基、第 2 碱基、第 3 碱基、氨基酸。它没有回溯阶段，`timeline_len` 恒为 4，
换密码子只改 `Demo::codon`，不动时间轴。

## 4. 目录与模块

```text
crates/helixplay-core/src/
  lib.rs        模块入口
  seq.rs        Alphabet / Sequence / FASTA 解析
  score.rs      Scoring（match / mismatch / gap）
  align.rs      AlignTrace、全局与局部递推、回溯、统计
  amino.rs      氨基酸卡片：分子式、分子量、等电点、极性、体积、组成、
                侧链类别与必需性（`AminoAcid::details`，止密码子为 `None`）
  codon.rs      遗传密码：Base / AminoAcid / Codon、64 格查找表、
                相邻同义密码子的合并段（`spans`，最外带按它画块）
  tree.rs       Matrix、p 距离与 JC 修正、UPGMA、TreeTrace
  library.rs    内置样例（中英名 + 序列）

crates/helixplay-app/src/
  main.rs       CLI 装配、窗口、相机、键盘、时钟、截图
  cli.rs        Options
  demo.rs       Scene / Category 枚举、Demo 资源、相位判定、重建
  playback.rs   Playback（tick / 步进 / 调速 / 进度）
  theme.rs      调色板、玻璃常量、颜色插值
  loc.rs        中英文案表
  narration.rs  旁白：由轨迹算出的逐格解说（三个候选、选了谁、为什么）
  gallery.rs    G 键画廊：左侧玻璃抽屉、分类、键盘选择 + 鼠标悬停/点选
  hud.rs        标题块、统计、旁白行、进度条、帮助卡、密码子卡片的图
  figure.rs     20 种氨基酸的平面结构式与三维模型（PNG 内嵌、按 Style 取图）
  render/
    mod.rs      幕布特效模块入口
    glass.rs    毛玻璃合成：面板背后的模糊幕布（Core2d 全屏 pass）
    *.wgsl      下采样与合成着色器
  view/
    mod.rs      字体、几何资源、场景重建、门控
    layout.rs   布局纯函数（单元格中心、结果行、树坐标）
    wheel.rs    密码子轮的极坐标几何：环半径、任意槽跨度的扇区顶点、鼠标命中
    align_view.rs  表格、表头、光标、回溯线、结果行（dp / edit / align 共用）
    tree_view.rs   距离矩阵热力图、树枝、叶标签
    codon_view.rs  轮盘扇区网格（最外带按氨基酸合并）、径向标签、逐圈点亮

crates/helixplay-utils/src/main.rs   examples / align / edit / pair / tree 五个子命令
docs/BASICS.md      基础正文：密码子、编辑距离与动态编程（教学顺序的第一站）
docs/REFERENCE.md   参考文献清单与章节映射
docs/HANDOFF.md      当前状态、剩余空白与下一轮优先级（唯一会滚动的状态文档）
docs/STATUS.md      第一波交付快照：有什么、欠什么、故意没做的
```

## 5. 渲染

**世界空间画场景，`bevy_ui` 画 HUD。** 两者不混：世界坐标（原点在窗口中心，`+y` 向上）
只出现在 `view/`，UI 坐标只出现在 `hud.rs`。

- 矩形（单元格、节点）用 `Sprite`；带弧边的填充（密码子轮的扇区）用 `Mesh2d` +
  `MeshMaterial2d<ColorMaterial>`；线、箭头用 `Gizmos`；文字用 `Text2d`。
- 布局全是纯函数（`AlignLayout` / `TreeLayout` / `Wheel`），窗口尺寸变化时重算，
  不把像素写死。
- 每个 `sync` 用 `run_if` 绑定到自己的场景。没有门控的系统会拿默认几何去画别人的场景
  ——开发中真的发生过：比对场景上出现了一整棵树的枝条。三个表格场景（dp / edit / align）
  共用一个渲染器，门控用 `Scene::is_table()`，不要为它们各写一份。
- 单元格数值颜色按**正负分别归一化**，否则全局比对（大量负分）会糊成一片红。
- 覆盖层（帮助卡、画廊）必须带半透明遮罩，否则背后的亮字会透上来；画廊还要
  `GlobalZIndex`，否则会被后建的 HUD 节点压住。
- 面板的毛玻璃不是 `bevy_ui` 能做的：`render/glass.rs` 在 `Core2d` 的 tonemapping
  之后插一个全屏 pass，把面板矩形内的像素换成 1/8 分辨率的下采样模糊（圆角 SDF 遮罩），
  再由 UI 画填充和文字。**挂 `GlassSurface` 才有模糊**，只给背景色等于一块半透明色板。
- 面板填充的 alpha 直接用 `GLASS_ALPHA`（0.22），不要再走 `linear_alpha`：合成 pass 用
  `alpha / GLASS_ALPHA` 反推模糊强度，过一道线性化只剩 18%，玻璃就变成了"透明确实透"。
  这一条踩过：抽屉的模糊看着没生效，实际是填充 alpha 被压到了 0.04。
- 表格里的数字：代价场景显示 `cost`（非负），得分场景显示 `value`；颜色始终按
  `value` 归一化，所以"越贵越红"和"越负越红"是同一套配色。

z 序：单元格 0，文字 1，光标框 2，回溯线用 gizmo（始终在精灵之上）。

## 6. HUD 与本地化

- 文案全部走 `loc.rs` 的 `Key`，中英两套齐全，`both_languages_are_complete` 遍历检查。
- 字体内嵌 Noto Sans SC 子集，字符集来自 Rust 源码本身：
  `python tools/make_font_subset.py`。加文案后忘记重跑就会缺字。
- 统计行由 `hud::stat_lines` 生成——纯函数，有单测，不依赖窗口。它返回 `Vec<String>`：
  表格与树场景 4 行，密码子场景 12 行（整张氨基酸卡片）。右上角固定摆 `STAT_LINES` 行，
  空行 `Display::None`，所以切场景时面板会缩回去而不是留一排空洞。
- 卡片数值来自 `core/amino.rs`，出处是 Flash 课件（`docs/AMINO-ACIDS.md`、`FLASH-CODE`）；
  数字用 `trimmed` 去掉多余的零（`6.00` 写成 `6`），与原卡片一致。
- 卡片下面那张图来自 `figure.rs`：`assets/amino-acids/{2d,3d}/*.png` 用 `include_bytes!`
  编进二进制，`Image::from_buffer` 解码（要 bevy 的 `png` 特性）。`I` 在平面结构式与三维
  模型之间切；`Style::Skeletal` 垫一张 `theme::PAPER` 的浅色圆角纸，`Style::Model` 底板置空。
  尺寸 `min(240/宽, 160/高, 1.0)`，只缩不放。终止密码子没有图，整块跟着 8 行 `—` 一起消失。
- 面板语言抄自参考项目 starwhirl：标题 / 统计 / 传输条 / 帮助卡 / 画廊抽屉都是玻璃面板，
  圆角 18～20，边框 `GLASS_BORDER`（1px，8%～16% 白），正文三级色
  `TEXT` / `TEXT_SECONDARY` / `TEXT_DIM`，强调色 `ACCENT`，分类与回溯用 `WARM`。
- 画廊是左侧抽屉而不是居中弹窗：`Drawer::fit` 负责宽高（380 上限、贴内容高度、底部
  给传输条留 108px），`ROW_HEIGHT` 34、`HEADING_HEIGHT` 34，行内 14px、选中行
  左侧 3×14 的 `ACCENT` 竖条 + 13% 底色，footer 显示"正在播放 / 分类 + 名称 + 一句说明"。
- 抽屉打开时标题面板跟着淡出并向左滑（`1 - gallery.anim`），因为它俩占同一块位置。
- 帮助卡是一张表：`hud::HELP_ROWS`，`(Label, Key)` 十六行，顺序照 starwhirl——指针 →
  播放 → 开关 → 系统键 → `Esc`。`Label::Key` 是键帽（`Space`、`F11`，两语同形），
  `Label::Gesture` 是手势（`点击` / `Click`，跟着语言走）。行高固定 18 px。
- 系统键各管一件事，拆在 `main.rs` 的四个系统里：`Tab` 用 `HudRoot` + `HudHidden` 把整个
  HUD 的根节点设成 `Display::None`；`F11` 改 `Window.mode`（窗口 ⇄ 无边框全屏）；
  `F12` 用 Bevy 的 `Screenshot::primary_window` + `save_to_disk` 写
  `helixplay-screenshot.png`，页脚靠 `ShotToast` 提示 2.5 秒。`Esc` 先关面板、都没开才退出，
  它必须排在 `gallery::gallery_input` 之前（原因见 `docs/LESSONS.md`）。

## 7. 新增一个演示（清单）

以"k-mer 谱"为例，按顺序做：

1. `core`：新建 `kmer.rs`，定义 `KmerTrace`（有序状态 + 终态快照）与构造函数，写边界测试。
2. `core/library.rs`：加样例（中英名 + 序列）。
3. `app/demo.rs`：`Scene` 加变体、`Scene::ALL` 与分类，`Demo` 加字段与 `rebuild_*`，
   `timeline_len` / `phase` 分支；画廊会自动列出新场景。
4. `app/view/layout.rs`：加该场景的布局纯函数（配测试）。
5. `app/view/<name>_view.rs`：`build` + `sync`，实体带 `ViewMarker::<Name>`。
6. `app/view/mod.rs`：注册 `run_if(in_<name>)` 与重建分支。
7. `app/hud.rs`：`stat_lines` 加分支、`narration` 决定是否有旁白；新文案在 `loc.rs` 加
   `Key` 并补中英两套。
8. `helixplay-utils`：加子命令，能在终端打出同一条轨迹。
9. `python tools/make_font_subset.py`，然后 `--screenshot` 核对两个尺寸。

## 8. 已知限制

- 打分只有线性空位罚分，没有替换矩阵（BLOSUM/PAM）。蛋白样例用的是同一套 +1/-1/-1。
- 只有 UPGMA，没有邻接法（NJ）；距离只支持 p 距离与 JC 修正。
- 没有鼠标交互（不拖时间轴、不点格子），全部走键盘。
- 浏览器版不解析 URL 参数（`?scene=tree` 之类），默认从比对场景开始。
- 画廊没有搜索框和滚动条；列表超长时只靠滚轮和打开时自动居中。
- 样例都是内置短序列，还不支持导入 FASTA（`parse_fasta` 已实现且测过，但没接到 UI）。
- 网页版只有键盘，没有触摸或鼠标；手机上能打开但没法推进时间轴。

## 9. 网页构建与验收

**只用 WebGPU。** `web` 特性就是 `bevy/web` + `bevy/webgpu`，和 starwhirl 一致。
Bevy 0.20 里 `webgl` 的代码被 `not(feature = "webgpu")` 挡着，两者同时开启时编译
出来的只有 WebGPU，**没有运行时回退**，所以这里不再挂 `webgl2`：要么有
`navigator.gpu`，要么页面直接给出提示。目标浏览器是 Chrome / Edge 113+、
Safari 26+、Firefox 141+，不照顾老浏览器。

`Trunk.toml` 里 `inject_scripts = false`，`web/index.html` 自己 `import` 生成的
JS：这样浏览器不支持 WebGPU 时会先显示提示，不必先下载整个 wasm。探测放在
`load` 之后做——模块脚本执行前 `navigator.gpu` 可能还没挂上。

### 构建与打开

```bash
trunk serve                                                    # 开发：热重载
powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1 -Release
```

构建产物自带 `serve.cmd` / `serve.ps1`：进 `dist-web/` 双击 `serve.cmd` 就能打开。
浏览器拒绝 ES module 和 wasm 从 `file://` 加载，所以必须有 HTTP 源；脚本用
`TcpListener` 起一个回环静态服务器，不依赖 Python、不用管理员权限、不弹防火墙。

桌面端靠 `--screenshot` + `--tick` 做可重复验收；网页端没有对应的 CLI 参数，验收标准
降到「编得过、打得开、键盘能用」，不额外维护无头浏览器脚本。

### wasm-opt 的特性开关

`wasm-bindgen` 的产物用了 bulk memory 等指令，wasm-opt 默认不认，会直接
`[wasm-validator error] ... require bulk memory operations`。`web/index.html` 的 rust
link 上因此带了一行：

```html
data-wasm-opt-params="--enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext"
```

去掉这行，release 构建一定失败；debug 构建不走 wasm-opt，所以不会暴露问题。
