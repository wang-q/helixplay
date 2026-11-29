# 工程教训

本文件只记**踩过的坑、量出来的判据、改了就会坏**的约定。分工：算法正文在
[`BASICS.md`](BASICS.md)，出处与章节映射在 [`REFERENCE.md`](REFERENCE.md)，结构与目录归属在
[`ARCHITECTURE.md`](ARCHITECTURE.md)，本文件回答"为什么这里长这样、别再这么改"。

条目末尾的两个标记：`[本项目]` 是在这个仓库里真实发生过的；`[借自 starwhirl]` 是参考项目
`../starwhirl/docs/LESSONS.md` 已经踩过、我们照抄了结论的（那边有更长的推导，值得连带读）。

## 1. 轨迹是唯一真相

- **视图和旁白都不许自己算算法**`[本项目]`：表里的数字、旁白说的"上 2 · 左 2 · 对角 0"、
  回溯线画到哪，全部来自 `AlignTrace` / `TreeTrace`。视图里只要出现一处"顺手推一下 DP 方向"，
  它就会和 core 的判定悄悄分叉。缺什么就在 core 里加一个纯函数，不要在场景的绘制代码里补。
- **时间轴差一格**`[本项目]`：`revealed_path` 曾经少一列，末态永远差最后一对残基。根因是
  路径长度与 tick 的换算写成 `tick - steps.len()`，末帧才凑满；现在用
  `(tick + 1).saturating_sub(steps.len())`。改时间轴语义必须同时看：表格格子、结果行、进度条、
  旁白——四处都从这一个数派生。
- **局部比对回溯的第一对残基会漏**`[本项目]`：从"上一个格子"倒推列号时，`ACGT → CGT` 这类
  共享前缀的样例会把第一列吞掉。正确做法是从**每格自己的 `from`** 推列号，不要跨格推。
- **结果行不能按表格列数排版**`[本项目]`：早期结果行写死"几列就几个格子"，比对结束后只有
  对齐段有内容、两侧是空的。现在是 `result_cell(index, total, line, window)` 把行居中在**数据列**
  上（不含左侧序列名列）。改表格宽度或加表头时先看这个函数。
- **树视图必须门控**`[本项目]`：`tree::sync` 漏了 `run_if`，比对场景上长出过一整棵树的枝条。
  三个表格场景（dp / edit / align）共用一个渲染器，门控是"当前场景有表"，不要一个场景
  写一份 `if`。
- **编辑距离不新写算法**`[本项目]`：`Scoring::edit()` 是匹配 0 / 错配 −1 / 空位 −1，表里存的是
  **代价的相反数**，所以"取最大"就是"取代价最小"，回溯、时间轴、渲染全复用。
  代价是这份约定牵动三处：`AlignTrace::is_edit()` 决定表格显示 `cost` 还是 `value`、颜色仍按
  `value` 归一化、旁白措辞在"代价"和"得分"之间切换。改其中任何一处都要三处一起看。
- **时间轴语义固定**`[本项目]`：`0..fill-1` 是逐格填表，`fill..` 是回溯；树场景的 tick 就是
  已完成的合并数。新增场景照这个切，不要另发明一套相位。

## 2. 渲染与 UI

- **合并的色块：画的时候合并，点的时候不合并**`[本项目]`：密码子轮最外带按"相邻同义
  密码子"合并成 25 段（原图就是这样，`Leu`/`Ser`/`Arg`/`Stop` 各出现两次），但**命中
  测试仍按 64 格逐格算**。二者必须分开：几何用 `Wheel::wedge_range(ring, start, len)`
  画整段，`Wheel::hit` 继续返回单个 slot——否则点一块 4 格的 `Leu` 只能落到块首，
  "点哪个密码子就是哪个"就丢了。`codon::spans()` 只负责"哪些格子是一伙的"，不参与命中。
  顺带一个假红：想验"整段是一块没有缝"，第一版断言"4 格的顶点数 > 1 格的 3 倍"——分段数
  按**弧长**算（`ARC_STEP`），不按格数，4 格只比 1 格多几个点。改成断言**角度跨度**
  = 3 个整格 + 1 个带缺口的格，才和实现对上。
- **径向文字过 9 点要翻半圈**`[本项目]`：`rotation = π/2 - bearing` 在左半边会让字倒立
  （`Val`、`Ala`、`Glu` 全反了）。判据是**字形的 up 向量 y ≥ 0**：`angle < -π/2` 时
  `angle += π`，左半圈改成"从外向内读"，和印刷版一致。单看截图容易漏，因为右半边永远
  是对的；`labels_never_stand_on_their_head` 把这件事钉住。
- **同一个输入系统只能注册一次**`[本项目]`：加密码子场景时 `gallery_input` 既在
  `GalleryPlugin::build` 里、又被 `main` 的 `(gallery_input, handle_keys).chain()` 加了一遍。
  Bevy 不报错，两个实例在同帧各看到一次 `just_pressed(G)`，`open` 被翻转两次又回到原值——
  **现象是"按 G 完全没反应"，而不是 panic 或双开**。截图验收也发现不了，因为 `--gallery`
  是一启动就开抽屉。现在注册只留在 `GalleryPlugin`，`main` 只写 `.after(gallery_input)`
  表达顺序（`.after(未注册系统)` 是静默无效的，别拿它当"已注册"的保证）。
  回归测试 `gallery::tests::one_g_press_opens_the_drawer` 用 `MinimalPlugins` + 真插件
  无头跑两次按键；把 bug 放回去这条测试立刻失败。
- **无头跑 Bevy 输入要备齐三样资源**`[本项目]`：`ButtonInput<KeyCode>`、
  `ButtonInput<MouseButton>`、`AccumulatedMouseScroll`，少一样就是
  "Resource does not exist" 的 system panic。另外 `ButtonInput::clear()` 只清 `just_*`，
  按键仍留在 `pressed` 里，模拟"再按一次"必须用 `reset_all()`，否则第二次按下不会产生
  `just_pressed`，测试会误报"第二次没关掉"。`add_input_systems` 现在还会带 `Tab` / `F12`
  那两个系统，测试 app 得额外插 `HudHidden` 与 `ShotToast`，少一个就是同一种 panic。
- **玻璃的填充 alpha 不要二次线性化**`[本项目]`：`render/glass.rs` 用 `alpha / GLASS_ALPHA`
  反推模糊强度，填充色如果走 `linear_alpha(0.22)`，实际只剩 0.04，模糊权重掉到 18%——现象是
  "抽屉是半透明的，背后的矩阵文字清清楚楚透上来"，看起来像模糊没生效。填充直接用
  `theme::GLASS.with_alpha(GLASS_ALPHA)`；只有**叠加色**（hover、选中底色、淡出）才走
  `linear_alpha`。
- **玻璃 pass 的位置**`[借自 starwhirl]`：必须在 `Core2dSystems::PostProcess` 内、
  `.after(tonemapping)`，UI 之前；`post_process_write()` 会交换 view target，UI 画在交换后的
  目标上。本项目是 `Camera2d`，参考项目是 `Core3d`——抄过来只改这一处。
- **采样要写 `textureSampleLevel(..., 0.0)`**`[借自 starwhirl]`：WebGPU 的 Tint 要求采样在
  uniform control flow 里，`textureSample` 放在非 uniform 分支后桌面能过、WebGPU 直接拒绝整个
  模块，而 Bevy 在 wasm 上拿不到异步错误，只剩一行 `Invalid ShaderModule`。
- **`[hidden]` 会被作者样式盖掉**`[借自 starwhirl]`：`#unsupported { display: flex }` 的优先级
  高于浏览器默认的 `[hidden]`，必须补 `#unsupported[hidden] { display: none }`。本项目已沿用。
- **覆盖层与 z 序**`[本项目]`：画廊根节点带 `GlobalZIndex(20)`，否则被后建的 HUD 节点压住；
  抽屉打开时标题面板按 `1 - anim` 淡出并左滑 60px（它俩占同一块位置），帮助卡的显示条件要写成
  `help.0 && !gallery.open`，否则两层叠在一起。
- **抽屉的尺寸集中在一处**`[本项目]`：380 宽、52 头部、34 行、34 分组头、`Drawer::fit` 底部给
  传输条留 108px。改行高不改 `fit`，最后一行就会被传输条压住；行必须 `flex_shrink: 0`，否则
  列表一长就被挤扁。点击要求 `anim > 0.8`（滑入完成）且 `just_released`，与参考一致。
- **单元格尺寸上下限**`[本项目]`：`clamp(20.0, 110.0)`。上限原来 76，4×3 的小表在 1600×900 下
  数字小得看不清；下限保证格子再多也不溢出。
- **字体子集**`[本项目]`：改任何中文（含场景文件）后重跑 `python tools/make_font_subset.py`，
  否则画面出现豆腐块（内嵌的是 Noto Sans SC 子集，不是系统字体）。
  `complex_script_segmentation` 特性不能删，删了日志刷 segmentation 错误。
- **位图也 `include_bytes!`，但翻译器要开特性**`[本项目]`：`assets/amino-acids/` 下那 40 张
  PNG 和字体一样编进二进制，网页端不需要资源服务器；解码走 `Image::from_buffer`，得在
  workspace 的 bevy 特性里加 `png`，否则它返回 `Err`、界面只是安静地空着。
  判据写成测试（`figure::tests::every_residue_decodes_both_drawings`），关掉特性立刻红。
- **黑线稿不能直接贴深色面板**`[本项目]`：结构式是黑墨 + 透明底，放在玻璃面板上等于隐形；
  三维模型反过来（浅球 + 黑底）本来就配深色。同一个容器只能二选一：给线稿垫浅色圆角纸，
  给模型把底板置空；`BackgroundColor` 按当前 `Style` 切。
- **再要一个改 `Node` 的系统，就别塞进 `hud::update`**`[本项目]`：那里已经有统计行、进度条、
  帮助卡、标题块四个查询都在写 `Node`，再加一个就是 `B0001`；`paint_figure` 单开一个系统，
  两个查询之间只靠 `Without<FigurePlate>` 分家。
- **帮助卡的行高要固定，别靠 `row_gap` 撑**`[本项目]`：行数从 10 涨到 16 后，`row_gap: 9` +
  13 px 行把卡片顶穿了旁白行。照 starwhirl 的做法：行节点 `height: 18`、
  `align_items: center`、`row_gap: 3`，16 行也才 ~410 高。改行数后要重拍一次确认不顶穿。
- **`Esc` 的系统顺序是个语义问题**`[本项目]`：抽屉自己在 `gallery_input` 里关，如果
  `handle_escape` 排在它后面，读到的 `gallery.open` 已经是 `false`，"关抽屉"那次按键会直接
  退掉程序。所以 `handle_escape` 用 `.before(gallery::gallery_input)`，并且测试里单独盯这条
  （`escape_leaves_the_open_drawer_to_the_gallery`）。
- **运行期截图和 `--screenshot` 是两条路**`[本项目]`：`F12` 走 `Screenshot::primary_window()`
  + `save_to_disk`（立刻写工作目录，可重复按）；`--screenshot` 走 `Capture` + 延迟一帧 + 空白帧
  重试，还会自己退出。两者共用 `png` 特性，但别把 `Capture` 那套状态机搬到 `F12` 上。
- **`Gizmos::arrow_2d` 的箭头长度是"整条线长 / 10"**`[本项目]`：横跨十个格子的长箭头会长出
  25 px 的箭头，比格子还宽，看起来像一堆斜叉叠在数字上（换零钱第一版就是这样）。要么给
  `.with_tip_length(8.0)`，要么干脆别跨格子画——改用"线下阶梯"（金额→更小金额的横线）。
- **线宽只有 1 px，缩小后靠 alpha 分辨颜色会失效**`[本项目]`：游客场景的贪心路线原本用
  `srgba(1.0, 0.55, 0.45, 0.30)`，1600×900 的截图缩到 1092 px 宽后几乎看不见。改法不是把
  alpha 调高（会和最优路线抢注意力），而是换**线型**：三段短划线，缩放后仍然是虚线。
- **副标题的宽度预算是 380 - 2×22 px**`[本项目]`：标题面板与画廊抽屉同宽，副标题 12.5 px，
  一行大约 27 个汉字。样例名写长一点就折行，面板跟着长高，还会把下面那块往下推。判据：
  `--lang zh` 与 `--lang en` 各拍一张，两行就是超了。
- **玻璃面板的 alpha 不能拿来当阅读背景**`[本项目]`：`GLASS_ALPHA` 只有 0.22，是给"贴着画面
  的侧栏"用的——玻璃 pass 先把面板底下的像素换成 `blurred * 0.82`，UI 再把填充盖上去，所以
  底下的亮格子会像水印一样浮在正文里。讲义卡第一版用 0.22，`5` 那个亮格子和两枚硬币直接
  压在字上；改 0.90 仍有可见残影（残影 ≈ `(1-alpha) × 遮罩剩余 × 0.82`），0.96 才干净。
  判据：截一张卡片压在亮格子上的图，放大到 1:1 看字后面的方块还在不在。
- **弹窗型面板不要做成"默认打开"**`[本项目]`：讲义卡第一版在"裸跑"时自动弹出，理由是新用户
  第一眼需要解释；实际代价是每次 `cargo run` 都多按一次 `Esc`，而且卡片是模态的（空格与
  方向键不推进），不看内容的人会以为按键坏了。现在只有 `T` 与 `--handout` 能打开它。
  附带好处：任何 `--screenshot` 都不会拍进一张遮住画面的卡，`docs/img/` 不用再和启动默认值
  赛跑。判据：凡是"开机就挡在画面前面"的东西，都要有显式开关，而不是靠参数组合猜意图。

## 3. 数据与入口

- **场景只有一个家**`[本项目]`：一个场景 = core 里一个文件（算法 + `EXAMPLES`）+ app 里
  一个文件（状态、文案、绘制）。教学顺序与分类在 `scene::META`，画廊自动跟随。不要在
  `gallery.rs` 再写一份列表——两处一起改才是常态。
- **离线工具与 GUI 共用 core**`[本项目]`：`helixplay-core/examples/trace.rs` 的
  `examples / align / edit / pair / tree / change / tour` 跑的就是同一份轨迹，所以终端数字和
  画面必须一致；不一致就是 core 有分支没覆盖到，不要用"工具另算一遍"掩盖。
- **新场景顺手改的四个老测试会红**`[本项目]`：加两个场景之后，画廊的"抽屉贴合内容"（原来写死
  `height < 500`）、旁白的文案断言、`Scene::ALL` 的顺序断言都会失败。前者该改成不依赖场景数的
  判据（`height < 可用高度 && content_height() <= list`），后两者该按新数据改——**别为了让测试
  过而把新场景排到末尾**，顺序是教学顺序。
- **样例名里不要写正在被切换的参数**`[本项目]`：`align` 的样例原名是 `DNA · 全局比对`，可 `M`
  能把它切到前缀或局部，切完副标题就在说假话。样例名只描述**内容**（"短对"、"含共用片段"），
  模式交给统计面板第一行——同一件事只有一个出口。
- **"前缀比对"不等于"可以跳过开头"**`[本项目]`：它保留边界的空位罚分，只允许尾巴不同时用完
  （回溯从全表最高格起、走回边界）。`GGACGT` 对 `ACGT` 前缀只能得 2，局部得 4，差别就在首行
  首列那几个 0。加这一档时先问：`border_value` 改不改？改了就是局部，不是前缀。

## 4. 验收与截图

- **`--screenshot` 只接受 `.png`**`[本项目]` + `[借自 starwhirl]`：Bevy 遇到 `.jpg` 只打一行
  `The image format Jpeg is not supported` 并留下 **0 字节文件**，很容易被当成"截图成功"。
  现在 `cli::png_path` 在 clap 层就拒绝非 `.png`，错误信息里带路径。
  **验收这条要认 exe 时间戳**：本轮拿旧 exe 试 `--screenshot x.jpg`，看到的是 Bevy 那条日志，
  差点判定"校验没生效"——其实是 exe 还停在改动之前。校验生效的样子是**一行 clap 报错、立刻退出**，
  根本不会打出 `SystemInfo` / `AdapterInfo`。
- **改文案/改名后必须重拍文档图**`[本项目]`：`docs/img/*.jpg` 里有 HUD 文字，标题从"螺旋操场"
  改成 `HelixPlay` 后六张图全部过期。判据不是"图还能打开"，是"图里的字和现在跑出来的一致"。
- **截图核对六处**`[本项目]`：标题面板 / 统计面板 / 表格 / 旁白 / 传输条 / 提示行，两两不许
  重叠。旁白在底部 98px、传输条 40px，改任何一个都要同时看另一个。
- **判断"玻璃生效没有"，看背后的内容**`[本项目]`：背后是虚化色块 = 生效；能读清格子里的数字
  = 没生效。别看面板自己的透明度，那个数看不出来。
- **一张图只回答一个问题**`[借自 starwhirl]`：他们的 `tools/shot_stats.py` 用像素统计代替读整图。
  本项目现在也有 `tools/shot_stats.py`（`ink` 外框与边距、`bands`/`sides` 分带墨迹、`diff` 两图差），
  构图类的判断先看数字，读图只留给"数字说不清"的一件事，一次改动最多 1～2 张。
- **`Text2d` 默认居中**`[本项目]`：一行说明文字变长时是从中间往两边长的，靠左放的那行会直接
  溢出窗口左沿（k-mer 的图例改成"…；青色是差一位的"之后，`shot_stats.py ink` 报左边距 0.2%
  才发现，肉眼看是"第一个字被切掉"）。从左边起头的说明要用 `Anchor::CENTER_LEFT`。
- **截图窗口必须隐藏，不只是"不抢焦点"**`[本项目]`：只设 `focused: false` 时窗口照样出现在屏幕上，
  一屏一屏地糊住用户正在看的东西——用户的原话是"还是在抢焦点"。`visible: false` 后出图与可见时
  **逐像素相同**（`shot_stats.py diff` 验证 `changed 0%`），所以隐藏没有代价。

## 5. 工具链与环境

- **`target/debug/incremental` 坏了会让每次编译变成全量**`[本项目]`：症状是日志里反复出现
  `error deleting lock file for incremental compilation session directory ... 拒绝访问 (os error 5)`，
  然后 `Compiling helixplay-app` 卡十几分钟。cargo 认为缓存不可用，于是从头编 bevy 泛型那一坨。
  修法：`rm -rf target/debug/incremental`（420MB），下一次重建后恢复正常（实测 app crate
  全量 3 分钟 → 增量 2.8 秒）。
- **同一行 warning 也可能是无害的，别只看文字要配耗时**`[本项目]`：增量缓存健康时，
  `cargo build -p helixplay-app` 每次仍会打出**一条**上面那种 warning，但构建是 **0.93 秒**。
  探了两次：它点名的 `.lock` 在磁盘上根本不存在（`ls` 报 No such file），42 个残留 0 字节锁
  全删掉之后再编，warning 照旧出现一条、锁也没留下——说明是 rustc 收尾时 unlink 一个已消失的
  session 锁，Windows 那边返回 ACCESS_DENIED 而不是 NOT_FOUND（多半是杀软/文件句柄），纯噪音。
  判据：**warning + 1 秒 = 忽略；warning + 卡住/CPU 不涨 = 真坏了要去清**。别被这条吓到去删缓存，
  删一次就是 71 秒全量。
- **同一个锁还会让 `cargo run` 直接失败**`[本项目]`：`cargo run` 报
  `failed to open: target\debug\.cargo-build-lock ... 拒绝访问 (os error 5)` 并退出，同一时刻
  `cargo build` / `cargo check` 都正常。不是代码问题：隔一会儿重跑就过，`cargo build` 之后
  `target/debug/examples/<name>.exe` 也能直接跑。别去删 `target/` 排查。
- **incremental 会自己长胖**`[本项目]`：正常用一段时间就到 616MB（十几个 session 目录，
  每个 crate 几份），不影响正确性。真要收就 `cargo clean -p helixplay-app`，别整目录删——
  那会把 core 的缓存一起带走。
- **这个执行环境会 SIGTERM 长时间前台命令**`[本项目]`：`cargo build/test/run` 在前台跑到一定
  时长就被杀，退出码 1、**零输出**，看起来像命令没执行。对策：编译放后台（`run_in_background`），
  截图**直接跑 `target/debug/helixplay.exe`**（一张 9 秒），不要反复 `cargo run` 起窗口。
- **"卡住"和"慢"要用 CPU 时间区分，别看墙钟**`[本项目]`：本轮 `cargo build` 后台跑了 3 分 40 秒
  一行输出没有，看进程列表 `rustc.exe` 在、以为是慢。实测 `Get-Process rustc | Select CPU` 两次
  相隔 20 秒，**CPU 一直是 0.09**——进程活着但完全阻塞，不是在编译。判据就这一条：
  **CPU 不涨 = 等锁，涨 = 真在编**。等锁的那次根因是杀掉上一个 cargo 后 `rustc` 还攥着
  `target/debug/incremental/*.lock`，新进程排在后面。
- **卡住后的清理顺序**`[本项目]`：① `TaskStop` 停后台任务；②
  `Get-Process cargo,rustc | Stop-Process -Force`（Windows 上父进程死了子进程不一定跟着死）；
  ③ 删 `target/debug/incremental`；④ 用 `CARGO_INCREMENTAL=0` 编一次。
  不做 ②，只删缓存，下一个 build 照样卡在同一个锁上。
- **`CARGO_INCREMENTAL=0` 是这套环境里的保险**`[本项目]`：关掉增量后不再产生 session 锁，
  `cargo build -p helixplay-app` 全量 ≈ 71 秒（其中大半是链接 92 MB 的 exe），
  `cargo test --workspace` ≈ 86 秒。等缓存重建稳定后再让它自己开增量，别一上手就赌。
- **小改动的正常耗时**`[本项目]`：incremental 完好时实测三档——**什么都没改 1.0 秒**
  （连跑三次 1.06 / 0.98 / 0.95）；**改一行重编 10～12 秒**（编 app crate + 链接 92 MB 的 exe，
  链接是大头）；**客户端刚启动后第一次 16 秒**（`target/` 没进系统文件缓存，第一次遍历 stat 慢，
  第二次就回到 1 秒）。对照：全量（incremental 缺失 / `CARGO_INCREMENTAL=0`）是 71 秒。
  判据据此分档：超过 30 秒才是缓存或锁坏了，10 秒是改代码的正常成本。
  **删过一次 incremental 之后就不能再拿 3 秒当基准**——下一次是全量，71 秒属于正常。
- **PowerShell 会吃掉反引号**`[借自 starwhirl]`：`python -c` 里 `` ` `` 后面跟 `r`/`b` 会变成控制
  字符，把路径写坏。改文档用编辑工具逐处替换，不要内联 heredoc；改完扫一遍控制字符。
- **wasm-opt 的 enable 参数**`[本项目]`：`web/index.html` 的
  `data-wasm-opt-params="--enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext"`
  不能省，否则 wasm-opt 校验 bulk memory 失败、Trunk 构建中断。
- **Trunk 找 binaryen 只看一个路径**`[借自 starwhirl]`：0.22.2 期望
  `cache\wasm-opt-version_131\bin\wasm-opt.exe`，漏掉 `bin\` 就当成缺失、转去下载然后超时。

- **批量改 Rust 文案别用"第一次出现"当锚点**`[本项目]`：`loc.rs` 里中英两个函数各有一份
  `HandoutCodonWhat`，脚本按 `str.index` 取第一处、再按"下一个结束标记"截断，两段会互相
  吃掉——中英讲义块被互换，`en()` 整个消失。正确做法：先数锚点出现次数（必须等于 2），
  用最近的 `pub fn en(self)` 边界切分，改完立刻 `cargo check`。"

## 6. 浏览器与 WebGPU

- **只走 WebGPU**`[本项目]`：`web = ["bevy/web", "bevy/webgpu"]`。Bevy 编译期只留一个 web 后端，
  同时开 `webgl2` 只会多编一份用不上的代码，没有运行时回退——所以是"只用 WebGPU、不照顾老浏览器"，
  不要再把 `bevy/webgl2` 加回来。
- **能力探测放在 `load` 之后**`[本项目]`：模块脚本开始前 `navigator.gpu` 可能还没挂上，早探测会
  误判成"不支持"。`Trunk.toml` 里 `inject_scripts = false`，由 `web/index.html` 自己 `import`。
- **浏览器滚轮是像素单位**`[借自 starwhirl]`：桌面 `LineDelta`（一格 1），浏览器 `PixelDelta`
  （一格约 100）。画廊的滚动先把 delta 过一遍
  `AccumulatedMouseScroll::to_lines(&MouseScrollPixelsPerLine::default())`，否则网页版拨一格
  就飞到列表底。本轮补的就是这条。
- **软件 WebGPU 不能当验收**`[借自 starwhirl]`：SwiftShader 上 Bevy 管线会报
  `Invalid ShaderModule`，同一份 wasm 在硬件适配器上正常。
- **不解析 URL 参数**`[本项目]`：浏览器版用默认场景起步，`?scene=tree` 之类还没做。

## 7. 读 starwhirl 的 LESSONS 时记下的问题

这些是**文档层面**的观察，不是代码缺陷；记在这里是因为下次再读那份文件时会同样卡住。

- **同一条结论出现两次**：`|det − 1| ≤ 1e-2` 的 60/154 在 §1 末尾和 §2 各写了一遍（措辞几乎
  相同，数字一致）；"GPU 有负载时 65k 从 10 ms 涨到 18–27 ms"在 §1 的 bench 条与 §2 的
  "bench 的绝对值只能在同一会话里比"各写一遍。读的时候容易以为是两次独立测量。
- **§1 混了"改代码会踩的"和"科研结论"**：洛希瓣投影、L1 流喷嘴宽度、周期精修、CAN/TSM 这些
  属于物理与搜索专题，篇幅超过全文件一半，而 §1 的标题是"实现约定与坑"。建议按主题下沉到
  `BLACKHOLE.md` / `SEARCH.md`，LESSONS 只留"改了就会坏、坏了怎么看出来"。
- **玻璃那条只写了半句**：原文是"`GLASS_ALPHA` 只是面板底色，不是模糊强度"，没有写反过来的
  坑——填充色若再走一次 `linear_alpha`，模糊权重会掉到 18%。我们正是在这里踩了一次，建议把
  这半句补进去（合成 pass 用 `alpha / GLASS_ALPHA` 反推，所以填充必须用原值）。
- **`--capture-at` 的语义讲了两遍**：§2 说"墙钟秒，同一参数不是同一个模拟时刻"，§3 结尾又说
  "是墙钟且 sim 以 0.5× 推进"。可以合并成一条，附一个"想要可比 A/B 就让两次运行走同一帧序列"。

## 8. 从 starwhirl 借来的测试

两个 crate 里 `cargo test` 是唯一能在无 GPU 环境里发现图形问题的闸门。下面这些是从
starwhirl 那边直接搬过来的，改的是路径和数字，思路没动；每条都验证过"把 bug 放回去会红"。

- **着色器解析与校验**`[借自 starwhirl]`：`render::shader_checks::every_shader_parses_and_validates`
  遍历 `src/` 下所有 `.wgsl`，用 naga（wgpu 建管线前跑的就是它）parse + validate。这是
  dev-dependency（`naga = { version = "30", features = ["wgsl-in"] }`），版本与 wgpu 已经拉进来
  的一致，只是补一条声明的依赖边，不新增下载。人肉验证过：往 `glass.wgsl` 末尾粘一行
  `this is not wgsl`，测试立刻报 `expected global item ... found "this"` 并指出文件。
  测试里带 `shaders.len() >= 2` 兜底，免得哪天目录改名、walk 空转还显示绿的。
- **空白帧判定要无视 HUD 角标**`[借自 starwhirl]`：`blank_capture_ignores_the_hud_corners`。
  我们只在画面中央 60% 采样，HUD 角上亮着不算内容；测试同时钉住"采样网格上的一个亮点
  必须让这一帧保留"。写这条时踩了一下：随手挑的像素不在 `step_by(4)` 的网格上，断言假红。
- **滚轮单位归一化**`[借自 starwhirl]`：`browser_pixel_scroll_matches_one_notch`，100 px 与
  一个 notch 必须折算成同样的行数。网页端是像素、桌面端是行，不归一化就是"网页滚一屏、
  桌面不动"。
- **截图参数与窗口模式**`[借自 starwhirl]`：`screenshots_imply_a_windowed_run`，`--screenshot`
  必须走窗口而不是全屏，否则截出来是显示器分辨率而不是 `--width/--height`。
- 已经对齐、这次只是核对的：`the_uniform_block_matches_the_shader_array`（`GlassParams`
  400 字节 = 16 字节头 + 16 个 `rects` + 两个 vec4 数组）、`Drawer::fit` 的短窗、
  `every_scene_gets_exactly_one_row`、`help_rows_match_the_localized_table`。
- **每个绘制单元都得有色有字**`[借自 starwhirl]`：`every_wedge_is_drawable_and_labelled` 走完
  轮盘全部 148 个楔形，断言标签非空、`fill` 在亮/暗两种状态下 alpha 都大于 0，并核对第二圈
  的字母确实是该槽位密码子的第三个碱基。写的时候连吃了两次假红：外圈终止密码子显示的是
  `"Stop"`（4 个字符）而不是三联体，所以"长度必须是 3"这条断言本身错了。这类测试的价值在
  第二半——只查"有没有字"会让"字写错位置"照样绿。

没搬的：`projection_follows_the_scene_scale`、`stand_on_surface` 那一串是 3D 相机与天体
几何，本项目是 2D；`transport_drops_buttons_until_it_fits` 依赖 starwhirl 的 `Layout` 与
15 个按钮的传输条，我们的传输条只有 4 个元素、没有自适应收放逻辑，搬过来只是抄数字。

## 9. 讲义卡的写法

- **不设固定小节**`[本项目]`：第一版给每屏套了"看什么 / 规则 / 画面怎么读 / 动手试"四个
  标题，结果简单的屏被撑成和难的一样重，难的那屏又被四个框压得每节只剩一句。现在只分段、
  不立标题：密码子两段，多数屏三段，换零钱、编辑距离、比对与建树四段；首段给结论，末段
  给"先猜"。测试里有一条"十六屏不能是同一个段数"，防止下一轮又抹平。
- **讲义是展签，不是摘要**`[MUSEUM-LABEL]`：观众站在展品前只读得进一百来字，读不懂就走。
  第一段先说这一屏在算什么；不写"本节介绍……"这类铺垫，也不复述画面上已经看得见的东西。
  规则与出处见 `REFERENCE.md` §5。
- **画面上的记号都要有交代**`[图注规范]`：颜色、线型、数字位置、描边、托盘——图注必须自足，
  读者不该为了看懂一个方块去翻别的段落。落到散文里就是"任何一个记号都得在某一段出现过"，
  不要求单开"画面怎么读"一节；判据是"遮住所有文字，只看画面，还有哪个记号猜不出来"。
- **末段要先给一个能猜的答案**`[POE]`：写成"按 E 看贪心输在哪"不如"先猜 1/3/4 凑 6 要
  几枚，再按 E"。预测—观察—解释的顺序才产生自我解释；直接报答案只是让读者点头。
- **单段长度上限写进测试**`[本项目]`：`handouts_vary_in_length_with_the_scene` 现在卡 80
  汉字 / 240 字符，超了直接红。没有这条，文案会在几轮"再补一句"之后长成小作文，而卡片一
  长就开始在小窗口里顶到边。
- **文案里的数字要能对上轨迹**`[本项目]`：`HandoutChange2` 的"贪心先拿 4，剩下只能用两个
  1"、`HandoutTour2` 的"起点拿走 8"都是样例的真实输出。改样例（面值、网格权重）时必须回来
  改这两句，否则手写的数字会和右上角算出来的打架。

## 10. 截图

- **一次改动只跑一条重拍命令**`[本项目]`：手工逐张 `--screenshot` 慢且容易漏——讲义卡、
  英文卡各是一份，十六屏就是三十来张。`tools/shoot.ps1` 默认把十六屏终态、每屏讲义卡
  和画廊一次拍进 `shots/review/`，`-Set docs` 另管 README 的配图。新加场景时把它加进
  脚本的 `$scenes`，否则下次重拍会静默漏掉。
- **`shots/` 只是草稿，`docs/img/` 才是交付图**：前者已 gitignore，后者只放 README 引用的
  那几张。别把中间态截图丢进 `docs/img/`，否则仓库里会堆一批没人看的图。
- **终态用 9999，中间态才写数字**：`--tick` 超过末尾会夹到末态，脚本因此不必算每屏长度；
  只有"填表阶段"这类图写具体 tick（比对是 48，改样例后要重核）。


## 11. 场景拆分：一个场景一个文件

- **共享表迟早会变成第二个事实来源**`[本项目]`：七个场景曾经把"名字 / 副标题 / tagline"放在
  `loc.rs` 的两个 `match` 里、样例放在 `library.rs`、统计在 `hud.rs`、旁白在 `narration.rs`、
  绘制在 `view/`。改一屏要开五个文件，且每个文件里都有七段并列的分支，读的人先要做减法。
  现在一屏一文件，注册表只留一行。
- **拆之前先存基线**`[本项目]`：重构前跑一次 `tools/shoot.ps1 -Out shots/baseline`，拆完再拍
  一份，用像素差比对。15 张图全等才算"只搬家"；这次比对立刻抓到副标题被换成了短名
  （`SubtitleChange` 与 `SceneChange` 不是同一条文案），否则只能靠眼睛发现。
- **重建键要在 build 之后取**`[本项目]`：`revision` 既被数据变化（换样例、点轮盘）抬高，
  也被 `build` 自己抬高（轮盘几何与 sync 缓存）。`BuiltKey` 若用 build 前的 revision 存储，
  下一帧看到"又变了"，会每帧重建、永不停止。存 build 后的值。
- **`Demo` 只做转发**`[本项目]`：`scene/mod.rs` 里任何 `match scene` 都是漏抽象的信号。
  除 `from_option`（读命令行的别名表）之外，所有行为都走 `Driver`；若手痒加分支，说明那段
  逻辑该回场景文件。
- **文案离开 `loc.rs` 不是丢掉本地化**`[本项目]`：`Phrase` 是 `const fn`，中英缺一编译不过；
  界面外壳仍在 `loc.rs`。代价是同一个词（如"贪心"）在几个场景各写一遍——这是有意的：
  一屏的文案应该能在这一屏里读完并改完。

## 12. 两个 crate 而不是三个

- **工具的边界不该用 crate 表达**`[本项目]`：`helixplay-utils` 分家的唯一理由是"别链 Bevy"，
  可同一个包里的 example 只链接该包的依赖，把工具搬到 `helixplay-core/examples/trace.rs`
  之后"不碰 Bevy"照样成立——`clap` 走 `[dev-dependencies]`，`core` 的 `[dependencies]` 仍是
  空的。多一份 manifest 换来的是"改算法要记得另一个包也得能编"，并不换来别的。
- **反过来，别把工具塞进 `app` 当第二个 bin**`[本项目]`：同包依赖是全量链接的，CLI 会连带
  Bevy 一起编（`cargo tree -e normal` 的节点数 26 → 468），"核对一条轨迹"就从几秒变成一次
  完整的 Bevy 构建。
- **从别的项目抄来的注释要当场核对**`[本项目]`：那个文件的头注释写着 "the basis for the
  golden-output tests"，而全仓 0 个 golden 测试、0 个测试读它的 stdout——这句话在 starwhirl
  是真的，搬过来就成了空话。注释里的"用途"必须和代码里的事实对得上，否则它是在替一个
  不存在的功能作证。`AGENTS.md` 里那句"不进发布包"同理：release 只 `cargo build -p
  helixplay`，本来就不可能打进去。

## 13. 把星形换成渐进式时踩的两条

- **"插了几列空位"在渐进式里几乎恒为 0**`[本项目]`：`MergeStep` 一开始带了 `inserted`
  （合并后列数减较宽那块），四个内置样例念出来全是 0，旁白会变成"插 0 列空位，表宽 11 列"。
  根因是它量的东西和名字不是一回事：渐进式里两块宽度经常正好差出一个空位的量，最优对齐
  填平这个差，于是"比更宽那块宽多少"就是 0——而读者以为它量的是"这一轮新开了几列"。
  修法是删掉字段，旁白改念并后的 sum-of-pairs 得分与表宽。**报数字之前先问清它量的是什么**，
  量错的东西比没有更糟：它会一路进到讲义和截图里。
- **引导树不许出现并列**`[本项目]`：挑"平均相似度最高的两块"时如果条件写成 `>=`，最后
  取到的是列表里最后一对，合并顺序会随块在 `Vec` 里的位置漂移，同一份输入能画出两张块。
  和邻接法里"Q 相同取距离更近、再相同取索引靠前"是同一条纪律：**平手规则是算法的一部分**，
  写成严格 `>` 加上"先遇到的先赢"，再用 `step.left[0] < step.right[0]` 把左右块的命名固定
  下来。

## 14. 一个建了却没被查过的索引

- **屏幕上报的代价，必须是代码里真花掉的那一份**`[本项目]`：`kmer` 的模块注释写着"容错不是
  重扫目标，只是每窗多查 `3k` 次表"，讲义与统计面板也跟着说"查表 13 次/窗"，可 `trace_with`
  从来没查过那张 `index`：命中靠 `positions_of`，而它是 `(0..=len-k).filter(...)`——从目标
  第一个字母扫到最后；容错变体还要先线性扫一遍 `index` 确认存在，再扫一遍目标取位置。于是
  这个"索引"只用于上屏，真实复杂度仍是 Θ(窗口 × 目标)，注释在替一个不存在的算法作证。
  修法：索引做成 `HashMap<k-mer, Vec<位置>>`，建一次查多次，变体直接 `extend_from_slice`，
  顺手删掉"先判断在不在"那一步。**测量胜过声明**：改完补了 `lookups_until()` 与 `cells()`，
  面板并排报"查表 7 次 / 逐格 210"，测试断言它们等于"窗口数 × 每窗查表"与"目标长 × 查询长"。
  下次写"不是重扫"这类断言之前，先问一句：代码里那个循环到底在扫什么？

## 15. 声称"已经在 .gitignore 里"的那个目录

- **文档里写"需要时放 `ref/`，`.gitignore` 里已有该目录"，而 `.gitignore` 里从来没有这一条**
  `[本项目]`：这句话在 `REFERENCE.md` 出现两次（开头说明与 §7 收尾），照着做的人会先被
  `git status` 里冒出来的一排 PDF 提醒一次，然后开始怀疑是自己记错。它和 §13 那类"注释替
  不存在的功能作证"是同一个毛病，只是对象从函数换成了目录。
- **判据**：凡是"某处已经配置好"的陈述，写的时候顺手跑一遍验证——`git check-ignore -v <path>`
  一行就够，`grep -x '/ref' .gitignore` 也行。写"以后放这里"可以，别写成"已经在那里"。
- 顺带一条正面的做法：**副本可以丢，地址不能丢**。`ref/` 存原始文件（被忽略），
  `REFERENCE.md` 记目录地址、文件名规则与重抓命令。这样清掉 `ref/` 只是少了省事的缓存，
  不会把"这份材料哪来的"一起丢掉。

## 16. 断点的"相邻"是不分正反的

- **把断点写成"下一个不等于上一个加一"，单个反转就能一次消掉三个断点** `[本项目]`：
  `reversal` 场景第一版用的是 `pair[1] != pair[0] + 1`，于是 `[2, 1, 3, 4, 5, 6]` 有 3 个
  断点，翻一次 `ρ(1,2)` 就全没了——看起来像算法特别好，其实是定义错了。讲义说"每个反转最多
  消两个断点，所以距离 ≥ b/2"，而 `[2,1,4,3,6,5]` 的最优是 3 步、按这套定义却有 7 个断点，
  `3 ≥ 3.5` 当场不成立。
- **为什么**：递减的一段（`x+1, x`）整个翻过来就是递增的，它内部那条边本来就该算"相邻"。
  改成 `abs_diff != 1`（`x` 与 `x±1` 都算相邻）之后，同一条排列是 4 个断点，`3 ≥ 2` 成立，
  而且单个反转最多消两个这一条在所有样例、所有步骤上都对得上。
- **判据**：凡是"某个量给出了下界"的定理，先把下界当测试跑一遍——`assert!(optimal * 2 >=
  breaks)` 一行就能把定义错误逼出来，比读三遍讲义快。这条断言现在是 `reversal` 的常驻测试，
  它当场抓住了两个错：断点定义，以及"贪心前四步一个断点也不消"这句我自己编的旁白（其实第四步
  消了一个）。
- **旁白也要被同一套数字管住**：那句旁白是按第一版口径写死的，改了定义之后测试对不上——
  这不是测试太严，而是旁白本来就不该手写。现在它从 `breaks_before == breaks_after` 推出来。

## 17. 等宽字体里的那个间隔点

- **`format!("{} · {}", a, b)` 交给等宽字体，画出的是两个方框** `[本项目]`：`matrix` 场景
  顶上那行大字是 `ctx.mono`（Bevy 自带的 Fira Mono 子集），它只有 ASCII，`·`（U+00B7）
  不在里面。同一句中文走 `ctx.font` 就是好的，所以换字体时完全看不出来会缺。
- **为什么难发现**：测试查的是字符串，`"R · K"` 在两种字体下都是同一个 `String`；只有读图
  才看得见方框。这与"新增汉字要重跑字体子集"是同一个坑的两种形态，只是这条连子集工具都
  救不了——等宽字体不是我们生成的。
- **判据**：给 `ctx.mono` 的字符串当成"只能有可打印 ASCII"来审，标点也算。要在等宽里做
  分隔就用 `/`、`|` 或空格；中文标点与 `·`、`→`、`−` 一律留在 `ctx.font` 那一侧。
  多语言混排的那几行（判词、累计、图注）本来就该是 `ctx.font`。

## 18. 单调下降的东西被画成了上升

- **现象**：`cluster` 右侧那张"平方误差随拍数"的阶梯，第一版从左上往右上爬。测试全绿——
  它查的是 `distortion` 单调不增，数据没错；错的是 `y = base + span * (1 - value/max)`，
  把"值大"映射到了"位置低"。一张只在数据上正确的图，读起来正好相反。
- **为什么难发现**：`(1 - t)` 和 `t` 在类型上都是 `f32`，编译器和单测都不吭声；坐标映射
  的符号是"看才看得见"的那类事实。这和 §17 的方框是同一族问题：**测试管语义，图管朝向**。
- **判据**：凡是"越大越高"的图，先写一句不变量再写坐标函数——`y(max) > y(0)`，
  并且**用第一个样例的两个端点插值手算一遍**。数字给不出方向，一张图就能。
