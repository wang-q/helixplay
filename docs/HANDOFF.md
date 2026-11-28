# 交接文档：当前状态与下一轮

> 写给下一轮接手的自己/协作者。只写**会变的东西**：当前状态、剩余问题、下一轮怎么开工。
> 定了的东西各有专篇——交付清单与验收记录 [STATUS](STATUS.md)、架构与目录
> [ARCHITECTURE](ARCHITECTURE.md)、教学正文 [BASICS](BASICS.md)、Flash 解析与氨基酸数据
> [AMINO-ACIDS](AMINO-ACIDS.md)、文献与引用键 [REFERENCE](REFERENCE.md)、坑与判据
> [LESSONS](LESSONS.md)。哪一轮做了什么查 `git log`（按提交）与 STATUS §1–§7（按两次收口），
> 本文不记过程，也不记会随目录增长的计数。

## 0. 一句话状态

七个场景（密码子轮、换零钱、曼哈顿游客、动态编程、编辑距离、序列比对、系统发生树）、
氨基酸卡（12 行数值 + 结构图）、**每屏一张讲义卡（`T`）**、画廊、离线工具与网页版都已
落地，桌面下逐场景截图核过，`fmt` / `clippy -D warnings` / 全量测试全绿。**代码已按场景
切开**：一屏一个文件（core 的算法+样例、app 的状态+文案+绘制），`scene/mod.rs` 只剩注册表；
crate 收到两个（只为躲 Bevy 而存在的 `helixplay-utils` 变成 `core/examples/trace.rs`）。重构前后 15 张截图逐像素一致。讲义是这一轮为
"初学者第一眼看不懂画面"补的：按 `T` 打开（默认不弹），按场景复杂度分 2–4 段，不立小节——
简单的屏两段讲完，比对与建树才铺到四段。换零钱与游客是从 Lopresti 的 Lecture 10 搬进来的两个入门场景。网页版停在 dev 包，
浏览器里只到"打得开、键盘能用"的程度；`F11` / `F12` 两个系统键只有代码路径验过，没人真正按过。

## 1. 下一轮从这里开始

### 1.1 明确的空白

1. **浏览器里把七个场景走一遍**。`dist-web/` 是 dev 包（`tools/build_wasm.ps1` 刚重建过，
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
   默认值），`app` 的表格着色与 `core/examples/trace.rs` 的文本输出跟着走；`ARCHITECTURE` 的"加一个场景"
   清单不适用，这是**改现有场景**（`core/align.rs` + `scene/table.rs` + 三个表格场景）。
5. **轮盘与网格并列**。同一屏放密码子轮 + 64 格表格，点一处两处同时高亮，讲清"环上的块"
   与"表里的格"是一回事。这是这一波之后最大的一次结构改动：`scene/codon.rs` 的轮盘布局与
   `scene/table.rs` 的网格布局都要重排，`1000×600` 大概率放不下两份，得先定小窗策略
   （缩轮盘？切页签？）。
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
- **讲义没被真实初学者读过**。六条写法（`REFERENCE.md` §5）来自展签规范、图注规范、
  Mayer 的原则和"先猜后看"的研究，但我们只做了"自己读一遍觉得清楚"。最便宜的验证：找一个人
  读完卡按 `Esc` 去操作，卡在哪一步就说明哪一段没交代清；把这一句记下来改，不要凭感觉润色。
- **换零钱的多行布局没有样例**。`scene/change.rs` 的 `ChangeLayout` 会按 `per_row` 折行
  （金额太多时），但内置样例的目标金额都 ≤ 10，一行放得下；折行那条路径只有布局单测覆盖，
  没在画面上看过。要验就临时把 `change-coins` 的 target 调到 30 以上。
- **场景文件已经偏长**。`scene/codon.rs` 约 1200 行（轮盘几何 + 绘制 + 卡片 + 文案）。
  再往里加东西之前先问：这是这一屏独有的吗？是就留，不是就下沉到 `table.rs` 或 `core`。
  不要为了"文件短一点"把场景的东西拆回共享模块——那正是这一轮拆掉的结构。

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
- **再开一个 LCS 场景**。它用的表和 `align`（相同 +1、不同 -1）几乎是同一张，多一个场景
  只会让人不知道该看哪个；理由写在 `BASICS.md` §2.6 与 `REFERENCE.md` §2.3。

## 2. 开工步骤

1. `git status --short` 应为空；不为空先 `git diff --stat`，把"该提交的"和"实验性的"分开。
2. `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、
   `cargo test --workspace` 三条全绿再动手。
3. 画面靠 `--screenshot` 人读图。改 HUD / 文案后**先全量重拍一次**，别一屏一条命令手跑：
   ```powershell
   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1            # 七屏终态 + 每屏讲义卡 + 画廊 → shots/review/
   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Set docs  # 刷新 docs/img/ 里 README 的配图
   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Scene align,tree -En -NoBuild
   ```
   一次性的非标准状态（UAA、`--no-hud`、帮助卡）才直接调 exe：
   ```bash
   helixplay.exe --scene codon --example UAA --no-hud --screenshot shots/d.png --width 1000 --height 600
   helixplay.exe --scene codon --example AUG --help-card --screenshot shots/c.png --width 1000 --height 600
   ```
   `--screenshot` 会等 `--capture-at` 秒（默认 3.0）再抓一帧然后退出；要定格某一格就加
   `--tick`（脚本统一写 9999，超过末尾会夹到末态）。`--help-card` 与 `--no-hud` 别同时用，
   后者会把帮助卡一起藏掉。`docs/img/codon-wheel.png` 由脚本从 codon 场景原样复制 PNG，
   `handout.jpg` 是带 `--handout` 拍的——改讲义文案后记得跑 `-Set docs`。
4. 动过任何中文文案（`loc.rs` 或 `scene/*.rs`）→ `py -3 tools/make_font_subset.py`，否则
   画面出豆腐块。用 `py -3`，`python` 那个解释器没有 fontTools。
5. 网页包：`powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1`（发布才加
   `-Release`）。
6. 收尾：三条闸门重跑 → 同步本文与受影响的专题（行为变了才改 STATUS 的历史节，别改写
   历史）→ `git add -An .` 预览一遍再 `git add -A`。提交信息用英文。

## 3. 已知问题

- **`Esc` 有顺序约束**：`handle_escape` 必须排在 `gallery::gallery_input` 之前。顺序反过来，
  抽屉自己关掉的那一帧 `Esc` 会读到"没面板"直接退出程序。`main.rs` 有测试盯着，别把
  `.before()` 顺手删掉。
- **新文案 = 重跑字体子集**。字体是内嵌的 Noto Sans SC 子集（四百字上下），不是系统字体；
  少一个汉字就是一个方框，测试查不出来，只能看截图。
- **帮助卡靠固定行高**：每行 18 px、`row_gap: 3`，十七行在 `1000×600` 下刚好不压旁白。再加
  行要重算；`row_gap` 调大会直接顶穿（上一版 `9` 就是这样翻车的）。
- **帮助卡第一行"点击"是密码子场景专属**：其它六个场景没有指针交互，那行在其他场景里属于
  多余。两种改法——按场景隐藏该行，或文案加"（密码子）"；下一轮顺手挑一个。
- **结构图是位图**：2D 线稿黑墨透明底，垫 `theme::PAPER` 浅色纸才看得见；3D 是浅球黑底，
  底板置 `Color::NONE` 融进玻璃面板。换图别把这两个底色规则搞混，否则要么看不见要么一块黑。
- **`1000×600` 是布局下限**：再小统计面板会压到轮盘，没有响应式退让。
- **标题块的副标题只有一行余地**：`TitlePanel` 宽 380（与画廊抽屉同宽）、内边距 22，副标题
  在 12.5 px 下大约放得下 27 个汉字。样例名一长就会折成两行、整块面板跟着长高。加新样例时
  中英两套都要按 `--lang en` 看一眼，别只看中文（`tour-lecture` 的英文名第一版就是这样折的）。
- **换零钱：线下那条带子只有一种含义**。填表画候选、回溯画走过的，共用同一段代码与同一组
  y 坐标；把候选画到格子上方会横穿一整排数字（试过，退回）。改这块之前先看
  `change_view.rs` 末尾的注释。
- **`F12` 只在桌面生效**：浏览器占用该键，页脚提示那 2.5 秒在网页版不会出现（也不会存盘）。
- **讲义里的数字是手写的**（改样例要一起改）：`HandoutChange2` 那句"贪心先拿 4，剩下只能用
  两个 1"、`HandoutTour2` 的"起点拿走 8"都对得上当前样例，但没有任何测试把它们绑到 `core`
  的轨迹上。改样例（面值、网格权重）时要么改文案，要么把这几句改成从 `greedy_count()` /
  `greedy_score` 拼——目前选了"手写 + 交接提醒"，因为段落里混进运行时数字会让散文读起来像旁白。
- **讲义卡在 `1000×600` 占掉大半个屏**：宽 680、中英都放得下（英文最长的比对卡约 320 px
  高），但卡片盖住了场景。这是有意的——它是阅读态，关掉才看画面；要"边看边读"就得改成侧栏，
  那时 `TourLayout` / `ChangeLayout` 的可视区域要重新算。
