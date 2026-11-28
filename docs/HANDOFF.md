# 交接文档：当前状态与下一轮

> 写给下一轮接手的自己/协作者。只写**会变的东西**：当前状态、剩余问题、下一轮怎么开工。
> 定了的东西各有专篇——交付清单与验收记录 [STATUS](STATUS.md)、架构与目录
> [ARCHITECTURE](ARCHITECTURE.md)、教学正文 [BASICS](BASICS.md)、Flash 解析与氨基酸数据
> [AMINO-ACIDS](AMINO-ACIDS.md)、文献与引用键 [REFERENCE](REFERENCE.md)、坑与判据
> [LESSONS](LESSONS.md)。哪一轮做了什么查 `git log`（按提交）与 STATUS §1–§7（按两次收口），
> 本文不记过程，也不记会随目录增长的计数。

## 0. 一句话状态

五个场景（密码子轮、动态编程、编辑距离、序列比对、系统发生树）、氨基酸卡（12 行数值 + 结构图）、
画廊、离线工具与网页版都已落地，桌面下逐场景截图核过，`fmt` / `clippy -D warnings` / 全量测试
全绿。网页版停在 dev 包，浏览器里只到"打得开、键盘能用"的程度；`F11` / `F12` 两个系统键只有
代码路径验过，没人真正按过。

## 1. 下一轮从这里开始

### 1.1 明确的空白

1. **浏览器里把五个场景走一遍**。`dist-web/` 是 dev 包（`tools/build_wasm.ps1` 刚重建过，
   116 MB），双击 `serve.cmd` 起服务。要看的是：密码子卡片的结构图在 WebGPU 下能否解码
   （`Image::from_buffer` 与桌面同一条路径，但没在浏览器里看过）、`Tab` 隐藏是否漏掉某块、
   帮助卡汉字是否齐全（字体子集是同一份，桌面核过）、滚轮/键盘在 canvas 焦点下是否都收得到。
   `F12` 在浏览器里被自己占用，别测。没有音频、没有 WebGL2 回退（没有 `navigator.gpu` 就停在
   提示页）都是设计，不算缺陷。
2. **release 包尺寸复测**。`README.md` 的"36 MB / 11 MB(gzip)"是加结构图之前量的，现在 dev
   wasm 115 MiB。跑一次 `build_wasm.ps1 -Release`，量 wasm 与 gzip 实数，把 README 与
   STATUS §4 一起改准——两处都写着旧数，改一处就会漂。
3. **`F11` / `F12` 人工按一次**。无头环境按不了键，这两条至今只有编译保证。要确认的：全屏
   切回窗口后布局不丢（`Window.mode` 改完 `UiScale` 是否重算）；`F12` 存出的
   `helixplay-screenshot.png` 落在**工作目录**、页脚 toast 恰好 2.5 秒、连按两次是覆盖同名
   文件（预期如此，若想带时间戳再说）。
4. **比对场景的仿射空位**（gap open + extend）。现在单位代价把"空位延伸"整个略过了，而它
   正是讲义从基础表走到打分比对的下一格。要动 `core` 的轨迹（新增代价模型的枚举而不是改
   默认值），`app` 的表格着色与 `utils` 的文本输出跟着走；`ARCHITECTURE` 的"加一个场景"
   七步不适用，这是**改现有场景**。
5. **轮盘与网格并列**。同一屏放密码子轮 + 64 格表格，点一处两处同时高亮，讲清"环上的块"
   与"表里的格"是一回事。这是这一波之后最大的一次结构改动：`view/layout.rs` 与 `hud.rs`
   的空间分配都要重排，`1000×600` 大概率放不下两份，得先定小窗策略（缩轮盘？切页签？）。
6. **卡片图的放大态**。`I` 已能在平面结构式与三维模型间切，再加一个"占满面板"的第三态
   只要动 `paint_figure` 的尺寸上限与 `figure::Style`，不碰布局。放大后线稿的糊会更明显，
   所以最好和第 7 条（mipmap）一起做。
7. **网页版 URL 参数**。`Options::from_env` 在 wasm 下直接返回 `default()`，接上
   `location.search` 就能分享 `?scene=codon&example=AUG`。桌面侧已有同名参数，解析逻辑
   可以共用一份。

### 1.2 可选，优先级低

- **键位可配置**。现在硬编码在 `main.rs` 的四个 `handle_*` 系统里。要做就先抽一张
  "动作 → 键"的表，再让 `HELP_ROWS` 从同一张表生成；散着改一定会让帮助卡和实现脱节。
- **结构式的 mipmap**。线稿按 `min(240/宽, 160/高, 1.0)` 缩，采样器是默认线性、没有
  mipmap，缩到 0.7 倍左右边缘略毛。三条路：给这几张图开 mipmap、改整数倍缩放、或换更高
  分辨率的重拍。
- **内嵌图体积**。40 张共 548 KB，PNG 没优化过；换调色板 PNG 大概能省一半，但要逐张确认
  线稿边缘不发脏（3D 图是连续色调，别动）。

### 1.3 不要做

- 把 17 套 NCBI 备选密码表接进界面。用户明确否掉（"可变的密码子没什么意义"），数据在
  `docs/data/genetic-code.json` 里留着够用。轮盘只讲标准码。
- WebGL2 回退。Bevy 一次只编一个 web 后端，加了等于白编一份，还没有运行时切换。
- 自动化视觉回归。Bevy 首帧可能黑屏、`--screenshot` 要重试，做基线会引入大量假阳性；
  视觉验收继续"人读图"。
- 移动端与竖屏布局。`1000×600` 是小窗下限，往下没测过。
- 把三维模型做成可旋转。原课件里它不是真 3D，是预渲染的空间填充位图（`354×235` 固定框），
  没有几何数据；要做等于自己建模 + 接 3D 管线，是另一个项目。
- 把 `docs/STATUS.md` 改成滚动进度表。它是一次性交付快照（第一波 + 快捷键对齐那一节），
  当前状态与下一轮只写这里。
- 再自创键位。加键之前先读 `AGENTS.md` 的键盘约束，对照 starwhirl 的语义表
  （播放 / 方向 / 开关 / 系统键 / Esc）放。

## 2. 开工步骤

1. `git status --short` 应为空；不为空先 `git diff --stat`，把"该提交的"和"实验性的"分开。
2. `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、
   `cargo test --workspace` 三条全绿再动手。
3. 画面靠 `--screenshot` 人读图，常用四种：
   ```bash
   helixplay.exe --scene codon --example AUG --screenshot shots/a.png --width 1600 --height 900
   helixplay.exe --scene codon --example AUG --figure 3d --screenshot shots/b.png
   helixplay.exe --scene codon --example AUG --help-card --screenshot shots/c.png --width 1000 --height 600
   helixplay.exe --scene codon --example UAA --no-hud --screenshot shots/d.png --width 1000 --height 600
   helixplay.exe --scene align --lang en --screenshot shots/e.png --width 1000 --height 600
   ```
   `--screenshot` 会等 `--capture-at` 秒（默认 3.0）再抓一帧然后退出；要定格某一格就加
   `--tick`。`--help-card` 与 `--no-hud` 别同时用，后者会把帮助卡一起藏掉。
   改 HUD 之后 `docs/img/` 里的文档图要跟着重拍（`codon-wheel.png` 最容易忘）。
4. 动过任何中文文案（`loc.rs`）→ `py -3 tools/make_font_subset.py`，否则画面出豆腐块。
   用 `py -3`，`python` 那个解释器没有 fontTools。
5. 网页包：`powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1`（发布才加
   `-Release`）。
6. 收尾：三条闸门重跑 → 同步本文与受影响的专题（行为变了才改 STATUS 的历史节，别改写
   历史）→ `git add -An .` 预览一遍再 `git add -A`。提交信息用英文。

## 3. 已知问题

- **`Esc` 有顺序约束**：`handle_escape` 必须排在 `gallery::gallery_input` 之前。顺序反过来，
  抽屉自己关掉的那一帧 `Esc` 会读到"没面板"直接退出程序。`main.rs` 有测试盯着，别把
  `.before()` 顺手删掉。
- **新文案 = 重跑字体子集**。字体是内嵌的 Noto Sans SC 子集（约 370 字符），不是系统字体；
  少一个汉字就是一个方框，测试查不出来，只能看截图。
- **帮助卡靠固定行高**：每行 18 px、`row_gap: 3`，16 行在 `1000×600` 下刚好不压旁白。再加
  行要重算；`row_gap` 调大会直接顶穿（上一版 `9` 就是这样翻车的）。
- **帮助卡第一行"点击"是密码子场景专属**：其它四个场景没有指针交互，那行在其他场景里属于
  多余。两种改法——按场景隐藏该行，或文案加"（密码子）"；下一轮顺手挑一个。
- **结构图是位图**：2D 线稿黑墨透明底，垫 `theme::PAPER` 浅色纸才看得见；3D 是浅球黑底，
  底板置 `Color::NONE` 融进玻璃面板。换图别把这两个底色规则搞混，否则要么看不见要么一块黑。
- **`1000×600` 是布局下限**：再小统计面板会压到轮盘，没有响应式退让。
- **`F12` 只在桌面生效**：浏览器占用该键，页脚提示那 2.5 秒在网页版不会出现（也不会存盘）。
