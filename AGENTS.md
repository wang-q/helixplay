# AGENTS.md

本文件是本仓库的工作准则。规则是硬性的，除非用户明确覆盖。

## 语言

- 与用户交流：中文
- 本文件与文档正文（`README.md`、`docs/*.md`）：中文
- 代码注释（`///`、`//`、`//!`）：英文
- 提交信息：英文

## 核心原则

**先想再写。** 不要假设；不确定就问；有多种理解时列出来。有更简单的做法就说。

**简洁优先。** 用最少的代码解决问题，不做推测性设计：不加没要求的功能、配置项和"灵活性"。

**精准修改。** 只改必须改的；不顺手重构相邻代码；自己的改动产生的死代码要清掉。

**目标驱动。** 多步任务先列"步骤 → 验证方式"；加功能先写测试。

## 硬性要求

- 每个改动完成前跑通：`cargo fmt`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、
  `cargo test --workspace`。三者 clean 才算完成。`cargo test` 会用 naga 解析并校验
  `src/**/*.wgsl`（dev-dependency，与 wgpu 同版本），改着色器不必起窗口就能知道写错没有。
- 公共 API（`pub fn` / `pub struct` / `pub enum` / 字段）写一行英文 doc comment，除非名字自解释。
- 不引入新依赖。现有：`bevy`（渲染、输入、UI）、`clap`（CLI）。
  要加先说明为什么 `std` 或现有依赖做不到，得到用户同意后再加。
- 不用 `unsafe`。同一模式出现三次再抽象。
- 不写半成品：stub / TODO 必须带明确后续。
- 默认不主动 `git commit` / `git push`。提交前 `git status` 自查，确认没有 `target/`、`/shots/`、临时截图。

## 项目结构

四个 crate 加一个独立仓，边界是硬的：

- `crates/helixplay-core`：**纯算法，不依赖 Bevy**。序列、打分、比对、距离、聚类、内置样例。
  能在这个 crate 里测的东西不要放到 UI 里测。离线轨迹工具是这一包的 `examples/trace.rs`，
  它只用 `clap` 这条 dev-dependency，`[dependencies]` 仍然是空的。
- `helixlang`（独立 git 仓，检出在本仓旁边 `../helixlang`；已发布 0.2.0 在 crates.io，
  工作区写 `helixlang = { version = "0.2.0", default-features = false }`，**不带 `path`**）：
  **图形语言，不依赖 Bevy，也不依赖
  本仓**。DSL 解析、IR、SVG / HTML / PDF 写出端、`math` 那一条到排版引擎的桥（`ratex`），外加
  命令行 `hxs`（`.hxs` → `.svg` / `.html` / `.pdf`）。规格在它自己仓的 `docs/HELIXLANG.md`，
  改语法先改它；本仓 `docs/HELIXLANG.md` 只是一页跳转说明。**本仓按发布包编**（`Cargo.lock`
  带 source 与 checksum）：要拿旁边检出里还没发版的改动，临时用
  `cargo test --config 'patch.crates-io.helixlang.path="../helixlang"'`（`build` / `run` 同理），
  **用完不带 `--config` 再跑一次 `cargo check`** 让它把 `Cargo.lock` 改回 registry 条目——带路径
  条目的 lock 不许提交。写回 `path` 等于把"这仓自己能编"换成"这台机器能编"。
  名字里没有 `helixplay` 是故意的：这套东西是通用的，本项目的 51 屏只是第一个用户，别往里加
  "场景""crate 内约定"这类只对这里有意义的规则。
  依赖只有排版引擎、`ttf-parser`、`pdf-writer`、`subsetter`（PDF 端嵌字与子集）与 `clap`
  （后者只在 `cli` 特性下、只给 `hxs` 用，**本仓把这条特性关掉**：默认开会让内容层依赖 `clap`）；
  **PDF 那两件不是可选的**，本仓不用 PDF 也得编它们，
  `Cargo.lock` 里那两条也不许手删——删了 `--locked` 直接报 lock 待更新，不带就整段长回来。
  改语法或改 `svg.rs` 之后在那一仓先跑 `cargo test`：`tests/golden/` 里是逐字节基准
  （一张管布局 `tree.hxs`、一张管写出端 `primer.hxs`），变了会指到第一个不同的行。确认是有意
  的改动才用 `hxs` 重出那一份，别手改；新样例没配基准会被集合相等那条测试拦下。
  **发版之后改 IR 是破坏性改动**：一侧换了口径（`Paint`、`Dash`、`tips`、`anchor=`），另一侧
  当天就会红；先定版本再动。
- `crates/helixplay-scenes`：**五十一屏的内容，零 Bevy、零 `clap`**。样例、轨迹到 `Vars`、
  文案、版式槽位、`META` 与 object-safe 的 `Screen`；对外只交 `helixlang::Figure`。
  `cargo tree -p helixplay-scenes` 里出现 `bevy` 或 `clap` 就是走错了层。
- `crates/helixplay-bevy`：**Bevy 后端，只认 `helixlang::Figure`**。`ink` / `textgfx` /
  `ui_font` / `reel`（`Still` / `mount` / `play`）。它不认识 `Model`、`META`、文案与 `core`；
  `cargo tree -p helixplay-bevy` 里出现 `helixplay-core` 或 `helixplay-scenes` 就是走错了层。
- `crates/helixplay-stills`：**无窗口的批量出口**。内容 → 每拍一张 `Figure` → `svg::to_svg`；
  不链接 Bevy，没有显卡的机器也能跑。它不产生应用逻辑，不要在里加场景判断。
- `crates/helixplay-app`：Bevy 2D 视图、HUD、输入、时间段回放、截图。只做"怎么显示"。

**边界判据**：能不能在没有窗口、没有 GPU 的情况下断言它对不对。能，就属于 core、helixlang
或 scenes。

不要为了放一个命令行工具再开 crate。工具当同一包里的 `bin` 或 example 就够，同一包的依赖全量
参与链接，所以 core 的 example 天然是"没有 Bevy"的，这正是它需要的位置；`helixlang` 的 `hxs`
同理，它只链接排版引擎，不链接 Bevy。

**一个场景，一个文件。** 场景的所有内容就近放，不许再摊进共享大表：

- `helixplay-core/src/<scene>.rs`：算法轨迹 + 该场景的样例（`EXAMPLES`）与预设（`trace()`）。
  `dp` / `edit` 各自成文件，虽然共用 `align` 的递推，但数据与预设属于场景。
- `helixplay-app/src/scene/<scene>.rs`：这一屏的状态、样例切换、统计行、旁白、讲义文案、
  参数开关和绘制（布局 + `render` + `sync`）。中英文案作为 `Phrase` 常量写在用它的函数旁边。
  **例外是已经搬出来的场景**：文案与讲义在两份 `copy.*.txt` 里，
  场景只用 `Phrase::asset(dir, key)` 点名字（样例：`codon`、`dnds`、`edit`、`evalue`、`fdr`、
  `fst`、`lambda`、`ld`、`linkage`、`net`、`phred`、`spectrum`，都在 `assets/scenes/<scene>/`）；**句子也在这两份文件里**——文本带
  `{name}` / `{name:2}` / `{name:0}` 洞，场景每拍交**一袋数**（`Var::Num`，`f64`，不预先格式
  化成串），**句子以模板进 `Vars`、由图在编译这一拍填洞**（样例：`fst` 的条带算式、图注、
  收尾句）；说出来的行（旁白、统计面板）走 `copy::say(dir, key, lang, &vars)`，与图共用同一个
  填洞函数与同一种数字写法；
  画在 `figure.hxs` 里，场景只在 `build` 里给一份 `Vars`、调 `scene_figure::draw`；一屏若没有
  逐拍状态（`spectrum`、`evalue`：滑块一拨 `revision` 加一、外壳整个重建），连 `sync` 都不必
  有；还留着 `sync` 的屏在数字变了时调 `scene_figure::rebind`（同一份新图，样例：`codon`）；
  **走胶片的屏没有 `sync`**，每拍整张 `Still` 重画（样例：`change`、`fst`、`phred`、`fdr`）；字都不进
  mesh，走 `scene_reel` 的 `Still` 或场景的 `Text2d`；
  **形状进图**：一格多宽、列距、行距、图内字号、整块的宽高比与居中，都写成 `figure.hxs` 的
  `let`，场景只交行数、列数、每行每列的数据与**对数轴的两端**，不交一个坐标（样例：
  `fst`、`phred`、`evalue`、`edit` 的网格与光标、`codon` 的半径与每格两角）。字体的数也不交：`$ui_ascent` / `$mono_half` / `$mono_advance`
  由 `helixlang` 从图的字体字节里量好（`Font` 读 `hhea`/`hmtx`，HELIXLANG §2.12），`let` 不许重新定义；
  一行字接在另一句话后面画时，起点写 `$( $left + width( $copy:word, $small ) + 18 )`，不要回
  Rust 量一段文字再交一个坐标上来（`LESSONS.md` §207）；
  搬不搬是一个场景一次的决定，不是"顺手"：搬了就有五条要守——两份文案的键必须一一对应，改完必须重跑字体子集，
  **图里只留算数之外的东西**（数字走 `Vars`/序列，深度走 `layer`，判据见 `LESSONS.md` §137–§140），
  **（`draw` 路径）一条 `text` 语句的条数不能随拍变**（按"第 n 条"找实体；会长的列表
  留在场景），
  **字符串不带引号转义**（句子里有 `"` 就留在场景，中文引号统一用 `「」`），
  **图自己会算的形状不进 Rust**（边距与字号阶梯仍是版的一份 `layout.rs`；行数列数是数据，
  一屏的形状是图的一摞 `let`；**`layout.txt` 与 `scene_layout.rs` 已撤**，2026-12-06，最后一次
  是 `phred` 的 `Board`），
  **句子的模板只替换不计算**（洞是 `{name}` / `{name:digits}`，只有数或一句话，没有条件、
  没有循环；条件措辞写两条 key 由代码挑；**同名必须同义，同义不许两名**——`fst` 曾经一个
  `gap` 既是 Ht−Hs 又是 p1−p2，第一次搬句子就印反了一次，现在叫 `between` 与 `freq_gap`；
  数字只由 `helixlang::spell` 写一次，判据见 `LESSONS.md` §143、§149、§151），
  **色由画它的那一句挑，混也由它算**（2026-12-08）：场景交**这一次是哪种状态**，不交颜色——
  `fill=pick( $cells:walked > 0, warm, pick( $cells:diff > 0, miss, gap@0.55 ) )`；一个 0/1 的
  数就是"真"，写法是 `scene_figure::flag`。**"亮多少"也归图**：`mix` 的档位写进画它的那一句
  （`fill=pick( $chunks:lit > 0, mix( $chunks:own, #ffffff, 0.14 ), mix( $chunks:own, bg, 0.70 ) )`），
  场景只交每块**自己的色相**与**哪一档**；**"第几档"也交数**：一族三档明度是
  `mix( mix( $own3, lift, $( $step3 * 0.12 ) ), bg, 0.70 )`——色相是名字、档数是数、近白
  （`lift`）与档距是画法。**已进资产的屏没有一个色从 Rust 出门**：`ink::hex` 已删
  （2026-12-08），`palette` 27 个颜色名 + `none` 就是全部——族色交 `group_name` + `group_step`，
  面板行交文案里写的那三个名字，空格子交 `unfilled`（常数色的唯一主人是 `theme::UNFILLED`）。
  一个色要交八位只有一个理由：**调色板叫不出它的名字**；那就在调色板里加名字，不要在 Rust 里
  折成八位（`LESSONS.md` §209–§212）。一个按自身分数归一化的格底（`neutral` 朝 `positive` /
  `negative` 按 `score / span` 混）也是图能算的（`blosum`、`edit`，§211）。
  **几何也只有图知道全貌**（2026-12-08，§215）：一句名字放不放得下，要问字体表
  （`size=$( $bar_size * ( width( $label, $bar_size ) + 8 <= $unit * ( $lt1 - $lt0 ) ) )`），
  不能在 Rust 里拿 `frame.left() + 76` 把图里的 `$page_left + 76` 再算一遍——颜色双写会留下
  八位十六进制、grep 得到，几何双写留下的是两个文件里同一个数，改一处另一处不报错（`net`）。
  **数由印它的那一句写成字**（`fst`）：`text` 槽收 `Var::Num`，几位小数、补几位、前面加
  什么写在语句上（`decimals=` / `pad=` / `prefix=`），场景不再 `format!` / `spell` 出标签；
  为此替换把数写成**它自己**（最短往返），不是六位小数——否则 `0.045` 会在两位舍入上翻面
  （`LESSONS.md` §158）。**槽名用文案的名字**（`$says[$stage]:strip`，不是另起一个 `strip`），
  一个数只许有一个名字（`$count`，不是 `$count` + `$rows`，§159），**"还没有这个数"是一张
  少一行的表，不是一个空串**（`linkage`，2026-12-08）：`Var::Text("")` 仍会写成一条字体元素，
  而一列没有这一行的表让整条语句不展开——`steps` / `stretches` / `counts` 都是这么写的
  （§210）。
  **版面进图的写法**（`fst`）：列、行距、卡片每一行写成文件开头的 `let`，`$( … )` 里只有
  数与 `min/max/clamp`，一列用 `let … for $rows` 加 `$i` 展开；一条 `let` 独占一行、写在
  用它的语句之前，`$i` 是保留名。页的槽位由 `scene_figure::page(frame, &mut vars)` 交进来，
  场景不再算任何一个坐标（`LESSONS.md` §147）。
  **一行几个值交成记录，不交平行列**（`fst`）：一个数据点的两个频率、名字、差、几种色是
  `Var::Records` 的一行，语句写 `$loci:p1`、`$card:value`；冒号属于引用、不属于变量名，
  记录不能整条进槽，字段可以进算式。**两个以上列表要按同一下标对齐时，就该是一张表**
  （`LESSONS.md` §150、`HELIXLANG.md` §2.10.1）。
  **静态的字由图自己读文案表**（`fst`）：场景交一条 `Var::Record(copy::table(dir, lang))`，
  图写 `$copy:heading`、`$copy:head_gap`、`$copy:stat_counted_line`（键里的 `.` 写成 `_`，
  洞由同一袋数填），图题、列头、账下那行加一句不必动 Rust。
  **每拍说哪几句是文案文件的一张阶段表**（`fst`，2026-12-06）：`say.<阶段>: card=<键> |
  strip=<键> | note=<键> | nar=<键> | stat=<清单>`，`|` 分列、每条 `部分=键`，`copy::fields`
  按**名字**读。场景不再有"阶段→句子"的 `match`，也不再有 `card_key` 这类挑键函数；表里没写
  的部分就是这一拍不说的（收尾句只在末拍出现）。**能搬的是"哪个阶段说哪句"，搬不走的是
  "这一拍是哪个阶段"**——那一个判断留在 Rust。**"算了就有、算了就一直有"的东西也进这张表，
  表因此是累积的**（`ld`，2026-12-08）：格子、两条边缘、减法、D、r²、上限各是一个槽位，
  后面每一行把它们再列一遍就是"这一拍还印"，一份表就是这一拍的完整画面（`LESSONS.md` §210）。阶段名也不必是计数：一屏每拍同一个
  相位时，阶段可以就是"数据落在哪一类"（`phred`：`ask` / `miss` / `turn` / `call` /
  `close.none|single|vote|agree`，八行 `stage.phase` 都写 `weigh`，`say.<阶段>` 照常成立）。
  **结果那几行另起一张状态表**（`phred`，2026-12-06）：`answer.<读法>: verdict=… | quality=… |
  votes=… | note=… | belief=… | result=…`，一行写全，**没写的槽位就是这一拍不印**；颜色在
  `ink.answer.<读法>`。阶段与读法不是一回事（同一阶段里票可以一致也可以分歧），所以是两张表。
  **整张图都在文件里的屏，不写 `paint`**（`fst`，2026-12-06）：`const FIGURE:
  Option<(&'static str, ViewMarker)> = Some((目录, 标记))` 一声明，默认 `paint` 就逐拍编译、
  整条挂上胶片，场景里没有一行绘制代码；`fn vars` 交这一拍的袋子即可。**外壳的检查
  写在模板里，不抄进场景测试**（2026-12-07 夜）：
  - `figure_check::audit::<X>()` —— 样例 id 与名字、三句标题是文案文件的键（`is_asset` 且两语
    都解析得出）、每一拍有阶段名、`say.<阶段>` 的每一段都念得出字、旁白非空、面板声明与行数
    不打架、整条时间轴编译得出来、文字池按 `Model::POOL` 的声明查；
  - `figure_check::marks_on_the_page(&stills, &frame, slack)`（记号不出页；`slack` 只给
    故意越界的游标带）。**`audit` 已逐 specimen 跑它**（2026-12-08，§205）：越界量是
    `Model::SLACK` 的一条声明（只有 `fst` 26——游标带出血；其余屏都是零），屏不再各写一条测试；
    全透明的图元不算记号，所以"把出框的段用 `opacity` 收掉"的屏（`lambda`）不必声明松弛；
  - **文字池是屏的一条声明，不是一条测试**（`Model::POOL`，2026-12-07 夜）：`Grows`（列表随走
    出来，§190，什么都不断言）/ `Same`（同一 specimen 的每一拍同一张清单）/ `Pinned(n)`
    （还钉住条数）。`audit` 按声明跑 `same_pool` / `pinned_pool`，屏不再各写一条测试。
  探针也在那里：`vars_at` / `rows_of` / `number_of` / `word_of` / `text_of` / `first_text` /
  `stills_of` / `rects_of` / `labels_of`。场景自己的测试只留它自己的算数（面板几行、末拍说
  哪句、柱子长度、卡片跟光标）。
  **测试不抄文案文件里的句子**（2026-12-08）：断言读的是**数**（`number_of`）、**阶段名**
  （`X::stage` / `plot_case` 这类数据选出来的键）与**文件自己的取法**（`copy::case(DIR, 族, 个案, lang)`
  或 `lookup(DIR, 键, lang)`），不是整句字面量。改一句文案要动 Rust，就说明资产还不是权威
  （`LESSONS.md` §202）。例外是 `copy.rs` 那类解析测试：那里的中文字面量是夹具，不是资产。
  **画面自带那三句的屏，用无页脚带的版式**（`fst`，2026-12-06）：页脚带先从 `main` 里切掉
  三行，画面只能落在上半屏；`Template::FigureSidebar` 把整页给画面，三句写进 `figure.hxs`
  跟着画面走。**整摞（列头、各行、三句）在标题下面居中，空白上下均分**，行距仍走
  `clamp(16, 30)`。`scene_figure::page` 只发这套版式真有的槽位——无页脚带就不发 `$foot_*`，
  图读不到不存在的带子（`LESSONS.md` §153）。另外：**玻璃面板会把它身后的东西糊上来**，
  右栏的第一行数值要落在面板下沿以下，否则那一块会跟着拍变（这一屏因此把右栏从列头那一
  行起算）。
  **声明与画面必须对得上**（2026-12-08，`LESSONS.md` §213）：声明 `Figure` 就不该去量
  `foot.*` 给底部留一句字。三条路——那句已在面板或旁白里印过，**删掉**（`evalue`、`spectrum`）；
  它真是收尾，**换 `FigureCaption`** 把画面停在带上（`cover`）；画面要整页高，**判不迁**并把
  理由写进测试（`matrix` 的二十三行格子）。
- **不搬位置，搬内容**（样例 `fst`，2026-12-05）：用户三条判据——"关于一个场景的东西都应该在
  一个地方"、"资产就应该待在资产目录里"、"把场景的 Rust 尽量简化"——落地的办法不是把 `.rs`
  挪进 `assets/`（Rust 模块树与 `cargo package` 都要求 `.rs` 在 `src/` 里），也不是把资产挪到
  `src/` 旁边（那 `assets/` 就不再是资产），而是**两边各归其位，把代码里的场景细节写进资产**。
  `fst` 的读数卡与账本连行序、强调都在 `copy.zh.txt`：
  `card.rows: p1 | p2 | freq_gap = text | hs | ht | between = accent`（`|` 分列，`= ink` 上色，
  名字既是值也是标签键，**也是从这一拍的 `Vars` 里取值的名字**）——`copy::rows(dir, key)`
  读它，Rust 不知道有几行，也没有"名字→值"的 `match`（缺名字 = 空行）；统计面板四行同理
  （`stat.rows` / `stat.rows.after`，`copy::items`，由阶段表的 `stat=` 点名）。**面板本身由页面搭**
  （`scene_figure::panel(&mut vars, dir, "card", lang)`）：取行、取名、取数、上色、报行数
  一次做完，场景只留一句"卡片在这里"；值以 `Var::Num` 进去，**几位小数由印它的那一句说**
  （`text … $card:value decimals=2`）——那是读数的精度，不是版面的形状，也不是调用处的常数。版面在 `figure.hxs` 的 `let`，代码里一个坐标都没有。
  **读数卡与它印的那一行共用一张表**（`fst`，2026-12-06 夜）：卡片印的是"光标停住那一行的
  记录"——名字取 `card.rows` 自己那一串、值取记录的同名字段，于是同一批数只在位点行里算一次，
  卡片里一个硬编码的名字都没有（`LESSONS.md` §164）。**颜色表写名字，不写顺序**：
  `ink.<状态>` 每条是 `字段 = 颜色`（`bar1 = accent | …`），字段名就是图里的 `$loci:bar1`，
  所以哪一笔配哪个颜色是数据，不是散文；加一笔 = 三条线各加一条（`copy::fields` 读它）。
  **散文不进 `helixplay-core`**：样例的问句是文案文件的 `question.<样例 id>`，键与 `--example`
  同一个，`copy::case(dir, 族, 个案, lang)` 一查——"一族 + 点 + 个案"这条命名规则只写一次，
  屏幕不再 `match lang` 也不 `format!` 拼键。**样例的名字也一样**（`example.<样例 id>`，同一套
  键）：`fst::Example` 只剩 `id` 与位点，`Specimen::zh` / `en` 的 impl 自己决定是从 core 字段
  读还是从文案文件读（`LESSONS.md` §165）。**两条入口别混**：图里的槽用 `copy::case`（模板，
  图编译时填洞），嘴上说的行（旁白、统计、右栏）用 `copy::say_case`（填好的串）；一句话要嵌
  一段话，那一段也是文件的一行、由场景挑 case 再作为洞交进去——**句子引用句子，不嵌套**
  （`phred` 的 `belief.*` / `result.*`，§166）。**一句话里的一串东西**（`1 / 3 / 5`、
  `3: 1+1 · 5: 0+1`、`AA、AC`）用 `copy::chain` / `chain_of` 走 `<stem>.first` /
  `<stem>.next` 两副模板，分隔符在 `next` 的行首——`join("、")` 会让英文句子也印顿号
  （§199）。**样例的问句**由外壳读（`question.<样例 id>` → `$question`），屏里不再各写三行。
- **新做的屏，或要重做的屏，优先写成一条胶片**（`app/src/scene_reel.rs`，样例 `change`、
  `fst`）：场景写 `fn still(trace, plan, tick, lang) -> Still`，`paint` 里把整条时间轴算完交给
  `scene_reel::mount`，`sync` 与 `Part` / `Shape` 命名表都不要了。判据一句话：**每拍都要
  重新决定的东西就整张重画**；`Gizmos` 不进胶片（线变 `Item::Line`，箭头用
  `style.arrow = Arrow::End`）。**图已经在 `figure.hxs` 里的屏只要一行**
  `Still::of(scene_figure::compile(dir, &vars(tick)))`，连条与斜线都该写进文件（序列端点 +
  算好的 `#rrggbbaa`）——`Still` 因此只剩这一个入口，`rect` / `ring` / `line` / `arrow` /
  `text` 那五个手画方法 2026-12-07 已删（§199）：十九屏的图都在文件里，留着手画等于留一条
  "同一张图两种写法"的路。建 `ColorMaterial` 一律带
  `alpha_mode: AlphaMode2d::Blend`（默认不透明，会把 alpha 抹成 1）。老的屏照旧，迁一屏算一屏，
  判据与账见 `LESSONS.md` §144、§145。`cargo run -p helixplay-stills -- --out DIR` 把整条时间轴
  写成 SVG（无窗口、无 GPU；见下面的常用命令）。
- 内容层的 `crates/helixplay-scenes/src/scene/mod.rs` 只有注册表与共享件：`META`、`Screen` 契约、
  `Opening`、`Knob`、`Catalog`（五十一屏的 `Box<dyn Screen>`）；宿主那半边在
  `crates/helixplay-app/src/scene/mod.rs`（`Demo(Catalog)` 资源、`ViewMarker`、重建系统）。"走一遍"那份在 `crates/helixplay-scenes/src/scene_story.rs`（`Model` +
  `Story<M>`，同构的屏不必再手写 `State` 的五个字段与十二个 `Driver` 答案，样例 `fst`、
  `hwe`、`blosum`、`lambda`、`phred`）；相位那一个词在 `src/scene_phase.rs`（枚举、HUD 的标签、
  文案里 `stage.phase` 的拼写，一张表 `PHASES` 说了算）；样例"叫什么"在 `src/scene_specimen.rs`
  的 `Specimen`（`all` / `id` / 两种语言的名字，名字可以来自 core 字段，也可以来自文案文件）——
  `Model` 的 `examples` / `id` / `name` 因此
  都有默认实现，只有"顺序不同"才重写。**"一屏的展示全在文件里"这一档也由它们收**：声明
  `Model::ASSETS`（`Some("fst")`）之后，分页槽位、`panels: card | ledger` 那几块面板、整张文案表
  （`$copy:…`）、这一拍的台词（`$say:…`）、四句统计与 `stage.phase` 都由外壳读
  （`src/scene_script.rs`），场景只剩下 `plan` / `stage` 各一行（`runs!` 那两个也各一行）、
  与 `fn facts`（每拍的数、由数据挑的句子、行记录）。`ASSETS` 自己也有默认实现，从 `FIGURE`
  的目录读——一屏的文案住在图的旁边，**目录只在 `FIGURE` 里写一次**（`microbe` 借 `spectrum`
  的文案，是唯一的例外，它仍自己写一行）。**旁白与统计行读的是同一袋数**
  （`Model::vars`，不只 `facts`），所以一句话引用另一句（`nar.ask` 里的 `{question}`）不会缺洞；
  缺键一律报在文件名上（`copy::sentence`），不写 `unwrap_or("—")` 那样的兜底（§199）。**它们和 `scene_figure`
  一样是共享件，不是一屏，所以不进 `scene/`**。新增场景 = 两个新文件 +
  三处注册（`Scene` 变体、
  `META` 数组、`Demo::new` 的列表）+ 样例类型的一条 `impl Specimen`，再加 `ViewMarker` 变体与
  `run_if` 门控。绘制系统多到
  一个元组放不下时另起一句 `add_systems`（`poa` 就是这样，见 `ARCHITECTURE.md` §7）。

场景的顺序与分类在 `scene::META` / `Scene::ALL`，画廊自动跟随，不要在画廊里再写一份列表，
也不要在测试里再抄一份类别表（场景侧只断言同类连续，画廊侧从 `META` 自算标题）。
画廊在类别变化处插一条标题，所以**同一类别必须连续排**：被别的类别切开就会出两个同名小节。
现有十类（遗传密码子 / 基础 / 双序列比对 / 图谱与重排 / 距离、树与聚类 / 多序列与结构 / 基因组调查 / 概率模型 / 变异与个体 / 进化与群体）都已有场景；
开新类别只动数据：`Category` 一支 + `META` 的几行 + `assets/scenes/aliases.txt` 一行 +
宿主 `loc.rs` 的 `category_label` 一行（`match` 穷尽，漏了编译不过）与那对中英文案。
子类别与目录分层现在不做：五十一屏按名字排就够，分层要把资产路径、`aliases.txt`、`--scene`
全动一遍。

**新屏先归入最接近的已有类，凑够两屏再拆新类。** 单屏自成一类只会在画廊里留下一个孤立
小节，读者看不出它与谁同组。这件事已经做过三轮：`dnds` 与 `fst` 分别开过「分子进化」与
「群体遗传」，并成 `进化与群体`；`taxonomy`（分类树）并进 `距离、树与聚类`；`rna`（RNA 二级
结构）并进 `多序列与结构`。并进去时**类名要跟着扩**——「距离与聚类」里放一棵要走的树、或
「多序列比对」里放一条自己配自己的序列，名字就成了假话。类别名按**问题**取（双序列比对、
距离与树），不按学科取（分子进化、群体遗传）；名字里带不下的那个问题，就换名字，别开新类。

## 核心契约：一切算法都产出可回放的轨迹

演示不是"跑完给结果"，而是"逐状态回放"。因此：

- 算法函数返回 `AlignTrace` / `TreeTrace` / `CoinTrace` / `TourTrace`，内含**有序的分步
  数据**，不要返回增量状态机。
- 视图只能通过 `Playback::tick()` 读整数状态，不自己累加进度。
- 时间轴语义（`tick`）一旦改动，必须同时改 `AlignTrace::timeline_len`、`revealed_path`、
  `revealed_columns`、`Demo::phase` 与对应测试。这是最容易出差一错误的地方：填表最后一步
  与回溯第一格不能共用同一个 tick。
- 密码子场景没有轨迹：64 个密码子是静态表（`codon::TABLE`），四圈同时点亮。别为它编一条假
  trace，也别把读码步骤塞进 `AlignTrace`。
- **七屏没有时间轴**（`spectrum` / `microbe` / `evalue` / `codon` / `frames` / `kmer` / `matrix`）：它们的
  `timeline_len` 是 1，`Driver::replayable` 因此为假，控制条自动只剩场景自己的滑块 / 按钮。
  判据只有一句——**下一帧要不要读上一帧留下的东西**；不要，就不要编时间轴
  （`docs/LESSONS.md` §25、§27，逐屏对照表在 `docs/ARCHITECTURE.md` §3.7）。其余场景一律
  给轨迹。
- 不许让视图反推算法细节（例如自己算 DP 回溯方向）；缺什么就在 core 里暴露一个纯函数。
- 旁白（各场景文件里的 `Driver::narration`）同理：每个字都要能从轨迹推出来，不许写死
  "第 7 步时说这句话"的手写字幕表；没有旁白的场景就返回空串。

## 渲染约定

- 场景（表格、树、密码子轮）画在世界空间：`Sprite` 画矩形，`Mesh2d` +
  `MeshMaterial2d<ColorMaterial>` 画带弧边的填充（轮盘扇区），`Gizmos` 画线/箭头，
  `Text2d` 写字。HUD 画在 `bevy_ui`：标题块、统计、进度条、帮助卡。不要用 UI 画场景内容。
- 布局是纯函数，放在用它的场景文件里（`ChangeLayout` 在 `scene/change.rs`，轮盘的极坐标
  与命中测试在 `scene/codon.rs`）；窗口尺寸变化时重算；不写死像素坐标到系统里。
- 每个视图的 `sync` 由 `run_if` 门控到自己的场景：没门控的系统会拿默认几何去画别人的场景
  （曾经在比对场景上画出整棵树的枝条）。
- 单元格数值的颜色按正负**分别**归一化，否则全局比对的表格会糊成一片红。
- 仿射空位的格子只画**胜出的那一条**箭头（`AlignStep::candidates` 是 `None`）：上、左两个
  邻居不是可见表的候选，画出来会把"X 只能接 X 或 M"讲错。三张表的数在 `step.affine` 里。
- `Gizmos::arrow_2d` 的箭头长度默认是**整条线长 / 10**：跨十格的长箭头会盖住数字，给
  `.with_tip_length(8.0)`，或者改画不跨格子的形状。线只有 1 px，靠调低 alpha 区分两条线
  在缩小后等于看不见——换线型（虚线段）比换 alpha 可靠。
- 找零问题场景"线下方"只有一种含义：这个金额由哪个更小的金额凑出来。填表画候选、回溯画走过
  的，共用一处代码；不要改成在格子上方画箭头（会横穿一整排数字）。
- 剪接屏那一步"跳"要画在那一行的下沿（`splice::jump_points`），不能画在格子中心的连线上：
  一条跨十几列的线会压掉整排数字。一次跳在结果行里也只占一列（`..`），因为它省掉的字母
  不进分数。
- BWT 屏左栏**两列数字都要留**：左边是这一行从原文第几个字母开始，右边是行号。末拍说
  "位置 0、7"时高亮的是第 7、8 行，只画行号读者对不上账——行号是方阵坐标，位置是原文坐标
  （`LESSONS.md` §41）。区间只染行底色，不要画 LF 箭头：一屏放不下两张图。
- **net 屏的候选必须画出来**：设问说"六条链"，屏上就得有六条（底部那行 chip），否则入场帧是
  一片空轴，读者不知道在排什么队（`LESSONS.md` §42）。层用**行**表示（每层一行、左侧 `L1..L3`），
  不要用缩进树——横轴是位置，缩进会破坏位置对应；树形由 `trace net --steps` 打印。
- 条上的标签挂在**最宽那块**上方，不挂在整段 `fill` 的中心：中心正好是它自己留出的 gap，
  字落在那里会被读成 gap 的名字（`LESSONS.md` §42 末段）。
- 中途覆盖层（帮助卡）必须有半透明遮罩，否则背后表格的亮字会透上来。
- **颜色对照要画在屏上，别只写在讲义里。** 密码子轮把五种侧链色摆成左边的色标
  （一行一族的 `key` 表：色名 + 两条文案键，位置与行距在 `assets/scenes/codon/figure.hxs`，
  族名与字母由页从 `$lines` 里读），讲义因此不再逐个报颜色。色块往 `bg` 混 0.35、楔形往 `bg`
  混 0.70：酸性 `(0.92,0.48,0.42)` 与终止 `(1.0,0.55,0.45)` 只差亮度，压到楔形那么暗就并成
  同一种红了。
- **用颜色编码类别时，必须另有一个不靠颜色的通道。** 上面那对红在红绿色盲下是同一种橄榄色：
  色块里因此印了 ASCII 字母（`N / P / A / B / X`）。字母只能走 `UiFont::mono`（ASCII），
  别往里塞中文。楔形本身没有第二通道，色盲读者走右上卡片那行「性质」——这是已知取舍，
  别再靠调色去补（`LESSONS.md` §35）。
- 截图不是每轮改动的必修课：只有改动真的动了画面（布局、着色、文案上屏、新场景）且需要
  核对时才拍，一张能说明问题就够；纯逻辑、文档、测试改动不必截图。用户没要求时不要
  "顺手重拍全部"，也不做多尺寸、多时点的对照——默认窗口就是唯一的验收尺寸。
- 写文件的运行是后台活动，不能抢用户的焦点：`--screenshot` 启动的窗口用
  `focused: false` 创建（winit `with_active(false)`），窗口会渲染但不激活。别把这条改回默认，
  也别用"先激活再截"的办法——那会在用户打字时把键盘夺走。**判断只准问
  `Options::writes_files()`**：新增一种"写完就退出"的模式时先把它加进去，别再抄一遍
  `screenshot.is_none()`。**SVG 不走这条路**：整条时间轴由 `helixplay-stills` 出，它没有窗口。

## 输入与交互

- 键盘沿 starwhirl 的套路，**别自创**：单键助记、方向键表"方向"、系统键管系统。
  空格播放/暂停、←/→ 单步（Shift 跳 10）、↑/↓ 调速、R 重播、G 画廊、E 换样例、
  L 中英、T 讲义、H 键位帮助、Tab 隐藏 HUD、F11 全屏、F12 截图、Esc 先关面板再退出。
  画廊内：↑↓ 选择（标题也是行）、Enter 打开场景或在标题上展开/收起、G/Esc 关闭。
- **起始速度是每屏的属性**（`Driver::speed`，默认 `playback::DEFAULT_SPEED` = 1 格/秒）：
  一拍要读一句话的屏用它，一拍只是表格多一格的屏覆写成 2–4 倍，一拍重排整张图的屏
  覆写成 0.5。值必须取自 `playback::SPEEDS` 这五档，否则 `cycle_speed` 查不到当前档、
  第一次按 ↑ 会跳档；换屏时 `Playback::enter_scene` 复位成新那屏的速度，`R` 重播保留
  读者调过的。别把某一屏的节奏写进共享的 `Playback::default()`。
- **场景自己的设置不进键盘表**，做成控制条右端的按钮（`knobs.rs`，数据来自
  `Driver::knobs` / `Driver::turn`）：比对是模式与空位价目，k-mer / 点阵 / k 均值是 k，
  打分矩阵是价目表，树与邻接法是距离模型（树还带合并规则），RNA 是计分表，反转是翻法，
  拼接是走法，密码子是结构图。别给某一屏加专属键——那种键在其余屏是假的，`A` / `I` 就是
  因为这件事被删掉的。
- 卡片是模态的：`T` / `H` 各自开一张，开一张就关另一张；卡片开着时 `handle_keys` 在
  处理完 `T`/`H`/`L` 之后直接返回，空格与方向键不推进时间轴（画面被遮住了，动了像按键坏了）。
- 讲义卡（`T`）是分段散文，**不设固定小节**：段数按场景复杂度来（2–4 段），文案是场景
  文件里的 `HANDOUT_n` 常量（搬到 assets 的场景是 `copy.*.txt` 里按编号排的 `handout.N`，
  段数随文件走，代码里不写常数），由 `Scene::handout` 排。别再加回"看什么 / 规则 / 画面怎么读 /
  动手试"四个标题——那会把简单的屏撑成和难的一样重，难的那屏每节又只剩一句。它只读、
  不含 tick 算出来的字（逐拍讲解是 `Driver::narration` 的事）；新增场景补 2–4 段，测试会
  查空段、重复段、单段长度，以及"五十一屏不能都是同一个段数"。
  写法照 `docs/REFERENCE.md` §5 的六条：一段一事、画面上的每个记号都定义、末段先让人猜。
- 讲义卡默认不弹：启动直接进场景，底部提示行常驻 `T 讲义`，`--handout` 只给截图与文档用。
  别再给启动路径加"看情况弹卡"的默认值——曾经有过（裸跑自动弹），代价是每次 `cargo run`
  都要多按一次 `Esc`，而卡片是模态的，不看内容的人会以为空格坏了。
- **开场停住，先给问题**：`Playback::default()` 的 `playing` 是 `false`，裸跑停在 tick 0；
  默认场景是找零问题（`Scene::ENTRY`，`Demo::new` 的 `unwrap_or`），不是最难的比对屏。tick 0 的旁白先说这一屏
  在解决什么（各场景的 `OPENING`，dp 是 `IDEA_STATE`），再进入逐格解释。别把启动路径改回
  "自动播放"——照相机一开就动，新人还没看清是什么，结果已经出来了。
- 底部提示行是**一行字、一种颜色**：`T 讲义 · E 样例 · G 画廊 · H 帮助`，`hud::Slot::Hint`
  一个节点、`TEXT_DIM`、11.5 px。别再给某一项单独上色——图例的第一项比其余响亮就成了标题，
  用户 2026-12-05 明确要求"和其他右下文字保持一致"。这一行只列**按下去会有反应的键**，且
  不列播放与单步——**投影上不常驻任何键位说明**，空格与箭头只在帮助卡（`H`）里；面板的
  传输行也只剩`填表 · 6/25`与`2×`，不写`步`也不写`播放`——状态最多用一个记号，且只标"在动"
  （播放时`▶ 2×`，停着就是`2×`）。控件属于哪一类由
  `Driver::knobs` 里每个 `Knob` 的 `fill` 推出来（`hud::Dials`），帮助卡首行跟着它走，
  没有控件的屏把首行和 `Row::plays()` 的四行一起藏掉。
- 快捷键只有两处事实来源：`keymap::ROWS`（`KeyCode` → `Action` + 文案，帮助卡也从它生成）
  与 `README.md` 的键盘表；场景旋钮的第三处是 `Driver::knobs` 的返回值，别再让它在别处出现。`handle_*` 里不许再出现 `KeyCode`；`Shift` 是修饰键（步长 ×10），
  不是第二条绑定。
- 密码子场景：`E` 是下一个三联体，鼠标左键点哪一圈就改哪一位碱基（`scene::codon::pick`，
  纯函数、有单测）。点最外带跳到光标所在的那一格——那一带是按 `codon::spans()`
  合并过的，一块含 1～4 个密码子，不能拿块首当结果。
- 右上角统计面板固定摆 `hud::STAT_LINES`（12）行，`stat_lines` 返回 `Vec<String>`：
  表格与树场景 4 行，密码子场景 12 行（整张氨基酸卡片）。**空行必须在系统里
  `Display::None`**，否则切场景会留一排空洞。数值来自 `core/amino.rs`，出处是
  Flash 课件（`docs/AMINO-ACIDS.md`）；小数用密码子场景里的 `trimmed` 去尾零，别改回 `{:.2}`。
- 统计槽的查询带 `&mut Node`，必须与 `BarFill` / `HelpPanel` / `TitlePanel` 三条
  `Node` 查询用 `Without` 分开，否则 Bevy 报 B0001 直接 panic。
- 密码子卡片的图（`figure.rs`）：40 张 PNG 在 `assets/amino-acids/{2d,3d}/`，用
  `include_bytes!` 编进二进制（同字体），解码要 bevy 的 `png` 特性。**别把它塞进
  `hud::update`**——那里已经四条查询写 `Node`，再挤一条就是 B0001；`paint_figure` 单开一个
  系统、靠 `Without<FigurePlate>` 分家。平面结构式是黑线透明底，必须垫 `theme::PAPER`；
  三维模型是浅球黑底，底板要置空（`Color::NONE`）。尺寸按
  `min(240/宽, 160/高, 1.0)`，只缩不放。
- 画廊打开时键盘归它：`handle_keys` 直接返回，别让空格同时驱动时间轴。
- **输入系统只能注册一次**：`gallery_input` 归 `GalleryPlugin`，`main` 只用
  `.after(gallery::gallery_input)` 表达顺序。重复注册不会报错，只会让 `G` 一帧内翻转两次、
  看起来完全没反应（`--gallery` 截图也验不出来，因为抽屉本来就是开的）。
- 画廊是参考项目 starwhirl 的左侧抽屉（380 宽、52 头部、34 行、footer 预览），尺寸在
  `gallery::Drawer::fit`，样式常量在文件头；不要改回居中弹窗，也不要自己另算一套行高。
- **画廊一次只展开一类（手风琴）**：开抽屉时展开的是当前场景那一类。标记用 ASCII 的
  `+ / -`，别换 `▸` 之类——字体子集里没有就是方块。标题必须也是可选行，否则收起的类别
  键盘永远打不开。收起的场景行用 `Display::None` 隐藏，节点仍是启动时一次 spawn 出来的，
  位置由 `offset_of(row, expanded)` 算；别再维护第二份"可见列表"。
- 面板挂 `render::GlassSurface` 才有毛玻璃；填充 alpha 用 `theme::GLASS_ALPHA` 原值，
  别再走 `linear_alpha`，否则合成 pass 拿到的模糊强度会被压到 18%。
- **阅读面例外**：讲义卡与帮助卡正文多、又盖住画面，用 `hud::reading_panel`（填充 0.96）。
  玻璃 pass 会把面板底下的像素换成 `blurred * 0.82`，0.22 的填充等于让底下的亮格子当水印，
  正文读不下去；0.90 仍有残影。别为了"统一"把这两张卡改回 `panel`。
- 新增快捷键只需两处：`keymap::ROWS` 加一行（键、`Action`、`loc::Key`），再补 `loc.rs` 的
  中英文案与 `README.md` 的键盘表。新键还要在 `cap()` 里给个键帽名，否则卡上印 `?`——两条
  测试（`every_bound_key_prints_a_name`、`no_key_is_bound_twice`）会先红。别把键与文案拆成
  两个平行数组，也别在 `handle_*` 里另写 `KeyCode`。
- `Esc` 的顺序是硬约束：`handle_escape` 必须排在 `gallery_input` **之前**。那只抽屉
  自己在同一帧关掉，若顺序反过来，`Esc` 看到的是"已经关了"，会直接把程序退掉。
- 覆盖层和面板要注意 z 序：画廊根节点带 `GlobalZIndex(20)`，标题面板在抽屉打开时
  按 `1 - GalleryState::anim` 淡出并向左滑。
- 交互逻辑（播放推进、clamp、换场景后的重置）写成纯函数并配单测。

## 本地化与字体

- 界面外壳文案（帮助、画廊、提示行）走 `loc.rs` 的 `Key`；场景文案是场景文件里的
  `Phrase`，`Phrase::new` 在编译期就拒绝空的一半。已经搬到 `assets/scenes/<scene>/` 的场景
  改 `copy.zh.txt` / `copy.en.txt`（`key: text` 一行一条），代码那边只用 `Phrase::asset`。
  三种都有测试兜底（含两份文件键集合相等的 `copy::problems`）。
- **搬过的屏连 `--scene` 的拼法也不在 Rust 里**：`assets/scenes/aliases.txt` 一行一屏
  （`<目录>: 词 | 词`，目录名不必写进行里），`Meta::of` 只收目录、屏、类别、版式；查法是
  `Meta::matches` → `copy::answers_to`。"这个词是谁的"只有一处答案，所以一个拼法只能出现在
  一行里（`copy` 的 `every_screen_of_files_names_itself_in_the_alias_table` 查这个，也查大小写）；
  文件名与告警用的那个词写 `Meta::slug()`，不要拿"首个别名"索引空切片（`LESSONS.md` §214）。
- **剧本整张进图，读哪一行由图说**：`Model::vars` 交 `says`（`say.<阶段>` 一行一条，行里带
  `key` = 阶段名）与 `stage`（这一拍的阶段名），图里写 `$says[$stage]:strip`。场景只判断
  "这一拍是哪个阶段"；行有几条、每条说什么、图读哪一行，都在资产里。**不要**再给图交
  "挑好的那一行"——那是把同一个选择交两遍（`HELIXLANG.md` §2.10，`LESSONS.md` §217）。
- **整份文案进袋子，按整条键读**：`Model::vars` 交 `lines`（一行一条 `key: text`，`key` 是完整
  键，如 `verdict.partly`），图里写 `$lines[$key_var]:text`；配一个 0/1 决定印不印
  （`size=$( $size * $flag )`，`size=0` 不写）。**按行复制的表还能在方括号里取字段**
  （`$lines[$key:name]`）：每一份读它自己那一行，所以"Yes/No、名字、字母"这类一表一项的字
  不必再由场景查好交过来（`LESSONS.md` §219）。
- 字体内嵌 Noto Sans SC 子集，由 `python tools/make_font_subset.py` 从**本仓源码 +
  `assets/scenes/**/*.{txt,hxs}`** 的字符集生成 `assets/fonts/NotoSansSC-subset.ttf`。
  图语言自己内置的 ASCII 面在 `helixlang` 仓里由它自己的 `tools/make_font_subset.py` 生成。
  **度量没有旁表**：`helixlang::Font` 运行时读字体字节（`head`/`hhea`/`hmtx`），量的就是画的。
  **改了文案或图里的字（新增汉字/符号）后要重新生成**，否则缺字；子集缺字时生成器非零退出。
- 两套字体，按内容分：纯 ASCII 的残基、分数、距离走 `UiFont::mono`（Bevy 自带 Fira Mono
  子集，靠 `bevy/default_font` 特性注册在 `Handle::default()`，没有自带字体文件）；中文与
  混排文案走 `UiFont::text`。**mono 没有汉字**，给中文用它等于画空。等宽的意义只在"一个字
  一个格"的地方：`kmer.rs` 的碱基与索引行、`msa.rs` 的块与标记行、
  `tour.rs`/`change.rs`/`nj.rs`/`tree.rs` 的数字、`codon.rs` 的轮盘标签。名字、旁白、
  HUD、讲义一律不动。
- 不新增图标字体；HUD 只用文字。

## 测试

- 算法测试放 `helixplay-core` 的模块内 `#[cfg(test)]`：覆盖边界（空序列、单物种、全错配）、
  守恒性质（每格只填一次、得分等于各列之和、高度单调）。
- 布局与格式化的纯函数在 app 侧单测；不写依赖窗口/GPU 的自动测试。
- 画面核对按需做，不做成每轮固定步骤。确需重拍时用 `tools/shoot.ps1` 一次拍全
  （十一个场景 + 每屏讲义卡 + 画廊，约两分钟），不要一屏一条命令地手跑。
- **构图先用数字判断，再决定要不要读图**：`py -3 tools/shot_stats.py ink|bands|sides <png>`
  给内容外框、边距与横竖分带墨迹占比，`diff a.png b.png` 报两张图的差异范围。"整体飘在上方"
  "文字贴边""两块叠一起"这类问题看数字就能定；人工读图只留给数字说不清的事，一次最多 1–2 张。
- `--screenshot` 的窗口是**隐藏**的（`visible: false`，由 `Options::writes_files()` 决定）：
  渲染照常、出图逐像素不变，但不盖桌面、不抢焦点、不进任务栏。别为了"看得见"把它改回可见。
  `helixplay-stills` 连窗口都没有：内容 → `Figure` → SVG，这条链上没有任何 GPU 类型。
- `cargo test --workspace` 全绿才算完成。

## 常用命令

**静帧、截图、日常验证一律用 debug**（`cargo build` / `cargo run -p helixplay-app`）：`--release`
一次几分钟，只有编网页包（`build_wasm.ps1 -Release`）、量体积、或这一批要交出去时才值。
`helixplay-stills` 出的是 SVG，与 profile 无关；`--screenshot` 的 PNG 换一个 profile 就有亚像素抖动，
所以逐字节比的是前者（`docs/LESSONS.md` §208）。**改前没挂胶片的屏**比不了字节，
就挑 6–8 个关键拍看形状，别把整条时间轴拍一遍（§208）。

```bash
cargo run -p helixplay-app                                  # 打开查看器
cargo run -p helixplay-app -- --windowed --scene tree        # 树场景，窗口模式
cargo run -p helixplay-app -- --screenshot shots/a.png --tick 45 --scene align
cargo run -p helixplay-app -- --screenshot shots/b.png --tick 45 --scene align --turn 1 --example dna-indel
cargo run -p helixplay-stills -- --out shots/stills                     # 五十一屏整条时间轴 → SVG
cargo run -p helixplay-stills -- --scene fst --lang en --out shots/fst   # 一屏、英文
cargo run -p helixplay-app -- --scene dp --windowed             # 动态规划（最小表）
cargo run -p helixplay-app -- --scene change --windowed          # 找零问题（一维 DP）
cargo run -p helixplay-app -- --scene tour --windowed            # 曼哈顿游客（网格最长路）
cargo run -p helixplay-app -- --gallery --screenshot shots/g.png  # 画廊
cargo run -p helixplay-app -- --handout --screenshot shots/h.png  # 讲义卡
powershell -ExecutionPolicy Bypass -File tools/shoot.ps1                    # 全部场景 + 讲义卡 + 画廊 → shots/review/
powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Set docs          # README 用图 → docs/img/
powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Scene align,tree -En -NoBuild  # 只补两屏的英文卡
cargo run -p helixplay-core --example trace -- edit --example edit-words   # 代价表 + 操作计数
cargo run -p helixplay-core --example trace -- examples      # 列出内置样例
cargo run -p helixplay-core --example trace -- codon AUG     # 一个密码子的读法
cargo run -p helixplay-core --example trace -- align --example dna-global --steps
cargo run -p helixplay-core --example trace -- tree --example apes           # 距离矩阵 + 合并顺序
cargo run -p helixplay-core --example trace -- change --example change-greedy   # min + 贪心对照
cargo run -p helixplay-core --example trace -- tour --example tour-lecture --steps
python tools/make_font_subset.py                             # 重新生成本仓的字体子集（app 画字用）
powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1 -Release   # 网页包（需 trunk）
trunk serve                                                  # 网页版热重载
```

`--tick N` 会把时钟冻结在第 N 个状态（超过末尾会被夹到末态），用于可重复截图。
网页端没有 CLI 参数，构建产物进 `dist-web/` 后双击 `serve.cmd`（PowerShell 起静态服务器）
打开；开发阶段直接用 `trunk serve`。网页端的验收标准就是编得过、能打开、键盘能用，
不额外维护自动化截图脚本。

## 文档维护

- 只写一处：架构决策与目录归属在 `docs/ARCHITECTURE.md`，运行与操作在 `README.md`，
  逐屏说明、配图与内置样例表在 `docs/SCENES.md`（README 只留截图墙与分类表），教学内容（编辑距离 / 动态规划）在 `docs/BASICS.md`，参考文献与章节映射在
  `docs/REFERENCE.md`，**当前状态与下一轮优先级在 `docs/HANDOFF.md`**，`docs/STATUS.md`
  只是一次性交付快照（不再滚），踩过的坑与验收判据在 `docs/LESSONS.md`，后端画不出什么、
  护栏拦什么在 `docs/ARCHITECTURE.md` §8.1，本文件只写规则。
- 修完一个"看起来能跑但结果是错的"缺陷、或量出一条新判据之后，往 `docs/LESSONS.md` 加一条：
  **只写判据**——下次该怎么做，必要时加一句"错了会怎样"，**不超过三句**。症状与根因各一句，
  具体数字留给测试（张数、像素差、三闸门计数属 `HANDOFF.md`，迁移经过属 `git log`）。
- **一节写一件事，先查同义条目**：能挂到已有那条下面就改它、追加 §引用，不新开节；每轮最多
  加 1–3 条。判据是"件事数"不是"字数"——同一件事换一屏再说一遍不是新条目。这份文件曾经按
  时间追加到五千行，讲的其实是三十来件事。
- **一条一行，不硬折行**：markdown 渲染器会折，手工在 80 字处断行会让行数翻倍（`wc -l` 量的
  是行数，不是字数），而读者扫的是条目、不是行宽。
- `wc -l docs/LESSONS.md` **超过 500 行就回头删**，不必讨论：超过这个数就是没人会读完，涨回去
  只会让下次动手时不敢查、于是又新开一节。`§N` 编号是别处引用的外键，**删条可以，重排不行**
  （改编号要同时改全仓库的引用）。
- `docs/HANDOFF.md` 只写**会变的东西**：一句话状态、明确的空白、明确不做的、开工步骤、已知
  问题。不记过程（查 `git log`）、不记会涨的计数（测试数、场景数）。每轮收尾先删已完成项、
  再写新空白，让它保持"一页能读完"。**§0 每轮是重写、不是追加**——要描述"现在是什么样"，
  不是"这一轮又做了什么"；写完量一下行数，超过一屏就是又长回去了（`LESSONS.md` §160）。
- `docs/LESSONS.md` 里标 `[借自 starwhirl]` 的条目，改之前去读参考项目对应段落，那边有推导。
- 讲算法时先查 `REFERENCE.md` 的映射表，引用用键（`POPNOTES`、`POP-DP`…），不贴裸 URL；
  讲义正文字不复制，只写自己的理解。
- 文档必须和实际行为一致：改了界面、快捷键或时间轴语义，同步改对应文字与截图。
- 引用代码写"文件 + 符号名"，不写行号。
- 截图放 `docs/img/`（JPG）；调试截图放 `/shots/`（已忽略，不入库）。
