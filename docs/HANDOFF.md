## 0. 一句话状态

五十一屏、十类、每屏一张讲义卡；`fmt` / `clippy --locked -D warnings` / `cargo test --workspace` 全绿。
三条轴各在各的位置：**讲义走完**（`REFERENCE.md` §2.15）；**版式走完**（五十一屏各在 `META` 里
声明一种 `Template`，场景只拿槽位，`LAYOUT.md` §2）；**场景资产 51 / 51**。

**依赖的是已发布的 `helixlang` 0.2.0**（crates.io，2026-12-13；工作区写
`helixlang = { version = "0.2.0", default-features = false }`，**不带 `path`**）。它的 `cli`
特性只给上游的 `hxs`，这里关掉，内容层才不会跟着进 `clap`。0.2.0 加的是 PDF 写出端
（`pdf::to_pdf`）、按 cut 的字体（`Font::with_bold` / `with_italic`）与顺时针弧的修正，**IR 的
公开面只多一个 `pdf` 模块**；SVG 的字节变了（族名与字重换了写法），基线已按这一版重出，
`--stills` 与它逐字节相同。

**四层已经各归其位**（S2，2026-12-14）：`helixplay-core`（算法，无依赖）、`helixplay-scenes`
（内容：五十一屏 + `META` / `Screen` / `Catalog`，零 Bevy、零 `clap`）、`helixplay-bevy`
（`ink` / `textgfx` / `ui_font` / `reel`，只认 `helixlang::Figure`）、`helixplay-app`（窗口、
HUD、画廊、输入、截图）。屏 id 就是 `assets/scenes/` 的目录名，`Scene` 枚举已退，
`Model::FIGURE` 只写目录，宿主的 `ViewMarker` 是一个单元 `Component`。**S3 已完**（2026-12-14）：
`helixplay-stills` 用 `scenes` + `helixlang` 出整条时间轴（1607 张与旧 `--stills` 逐字节相同），
宿主那条开隐藏窗口的 `--stills` 已删。**S4 已完**（2026-12-14）：`figure_check::audit`
把每屏同三拍的 `Figure` 过 SVG 与 PDF 两个写出端，比页数、外框、字体数与字串；同时全拍检查
`mono_is_ascii`，修好 `net` 与 `dispersion` 两处把中文 / `→` 画进 mono 面的地方（`LESSONS.md`
§50）。同段把 mesh / text 管线上的三条替身还了：非单色填充逐顶点采样（`Pattern` 除外）、
矩形 `clip` 真裁剪（字按窗口截断）、`double` / `fading` / `evenodd` / `cap=rect` / 三种 `join`
都按 SVG 的算式画。**只剩衬线与粗斜体两个字体替身**：两条都要新字体文件，来源与许可证是
用户的决定，等点头再开（`ARCHITECTURE.md` §8.1）。

**已进资产的五十一屏**：`align` `automaton` `blosum` `bwt` `chain` `change` `cluster`
`coalescent` `codon` `cover` `digest` `dispersion` `dnds` `dotplot` `dp` `edit` `evalue` `fdr`
`fitch` `frames` `fst` `hmm` `hwe` `kmer` `lambda` `ld` `likelihood` `linkage` `magic` `matrix`
`microbe` `motif` `msa` `net` `nj` `permutation` `phase` `phred` `poa` `profile` `quant`
`reversal` `rna` `sbh` `sketch` `spectrum` `splice` `taxonomy` `tour` `tree` `wave`。它们各有
`assets/scenes/<名>/`（`figure.hxs` + `copy.{zh,en}.txt`；`microbe` 借
`spectrum` 的图与文案，`spectrum` 与 `microbe` 共用一个引擎、各一个 `impl Model`；`dp` 与
`align` 借 `edit` 的图，各写自己的文案与袋子——三个屏一台表，见 `scene_grid.rs`）。
五十一屏全是 `Model` + 胶片，`paint` 一行不写，屏自己的状态就是它的那一跑（`Params` +
`trace`，旋钮一动重建）。`--scene` 的拼法在 `assets/scenes/aliases.txt`，五十一屏的 `.rs`
里没有散文。

**已封的五条口**（要改先读括号里的节）：

- **颜色不从 Rust 出门**：`ink::hex` 已删；场景交"这一拍是哪种状态"（0/1 的数）与色相的名字，
  色、浓淡、档位都由画它的那一句 `pick` / `mix` 挑（§209–§212）。
- **几何不在 Rust 重算**：放不放得下问 `width()`，页的槽位由 `page()` 交，`frame.left()+常数`
  与图里的 `$page_left+常数` 不许两份（§215）。
- **句子不在 Rust 拼**：无洞的句子图自己读（`$copy:` / `$lines[键]:text` / `$says[$stage]`），
  带洞的由场景 `copy::sentence` 填好进袋——判断（这一拍哪个阶段、选哪一句）仍归场景（§217、§221）。
- **断言不抄文案**：断数、断阶段名、断文件自己的取法；外壳的检查只写在 `figure_check::audit`
  （§200、§202、§205）。
- **一数一名**；"还没有这个数"是一张少一行的表，不是空串（§159、§210）。

**没动的**：没有。五十一屏都已迁完，`Driver` 已退成内容层的 `Screen`（`Screen` 只交
`Figure`，宿主负责挂上屏幕）。

**离屏运行一律静默**：`--screenshot` 隐藏窗口、不抢焦点，判据收在
`Options::writes_files()`；SVG 不走这条路——`helixplay-stills` 没有窗口（§155）。

**文档**：`SPLIT.md` 与 `DEBT.md` 已删（分家与替身清算都做完了），还在生效的只有三处——
后端画不出什么与护栏拦什么在 `ARCHITECTURE.md` §8.1，下一轮候选在本文 §1，规则在
`AGENTS.md`。

## 1. 下一轮从这里开始

接手先读四份：`AGENTS.md`（硬规则与文档维护）→ 本文 → `LESSONS.md` §160、§190–§203、
§209–§230（最近三批立的判据）→ `ARCHITECTURE.md` §3.7（时间轴的形状）与 §8.1（后端还剩
哪三个替身）。

**内容 / 后端已经分完**（S0–S5，2026-12-14）：`helixplay-bevy`、`helixplay-scenes` 与
`helixplay-stills` 都已独立，`helixplay-app` 只剩宿主；五十一屏都走 `Model` + 胶片；类别是
`META` 的数据（两处手抄的类别表已删）；跨写出端一致性由 `figure_check::audit` 逐屏对账。
**只剩衬线与粗斜体两个字体替身**：要新字体文件，等用户定来源与许可证。

**护栏已就位**（`figure_check::audit` 的 `reject_stand_ins`）：`Pattern`、`Serif`、非 `Plain`
的 `cut`、非矩形 `clip`、多子路径非零绕数填充，一旦出现在任何一屏的任一拍，`audit` 当场报错
并指出是哪一件（清单在 `ARCHITECTURE.md` §8.1）。

**四条候选，按值得做的顺序**（前两条等用户点头）：

1. **新内容：`docs/necom.md` 的五屏**（`hier` / `cut` / `eval` / `cmp`，外加 MCL / DBSCAN /
   k-medoids 三选一）。先定一件事：**要不要引入 `necom`**——`core` 现在零依赖，这是唯一的硬
   障碍；它只给终态、不给拍子（`linkage` 的并列顺序不保证），中间状态本来就得自己算，所以
   "只当终态校验"是可行口径。做 `hier` 之前先读 `necom.md` §3 末段：**必须换镜头**（七种链接法
   长出的七棵树，或质心法的非单调高度），否则就是把 `tree` 重拍一遍。
2. **两个字体替身**：衬线（`face=serif` 现在落 UI 面）与粗斜体（`cut=` 收而不画）。要新字体
   文件，来源与许可证由用户定；`helixlang` 的 `Font` 已有 `with_bold` / `with_italic`，缺的
   是本仓量宽与画字拿同一份（`ARCHITECTURE.md` §8.1）。
3. **编一次网页包交出去**：`tools/build_wasm.ps1 -Release`，只在用户说"编网页"或这一批要
   交付时跑；`dist-web/` 落后几屏是常态。"编得过"不等于"画得对"，浏览器验收排在场景之后。
4. **继续补 DSL**：下一个对象是"袋子自建"的屏。`evalue` 与 `wave` 都已并成
   `Model::vars` / `Model::facts` 一条；剩下的屏里若出现新的自建袋子，改它时一起并掉。

**上游的进度记在那边**：路径层、`arrow` 的图元限制、弧的三条规则（跨度不足一圈、箭头尺寸与
半宽由 `geom` 给、`arc` 按弦闭）都在 `helixlang` 的 `HANDOFF.md` 与 `HELIXLANG.md` §3.1 /
§10；这里只记"本仓用到了哪一条"，要动先读那两边。

**明确的空白**：`docs/necom.md` 列的五屏（`hier` / `cut` / `eval` / `cmp` 与三选一）都还没做；
五十一屏本身的文案、图、拼法都在 `assets/scenes/` 里，没有缺口。网页包与 `docs/img` 都不每轮
更新。

**明确不做**（每条只留一句理由，经过在 `git log`；重开前先读这一句）：

- **自动化视觉回归**：Bevy 首帧可能黑屏、`--screenshot` 要重试，做基线全是假阳性；视觉验收
  仍靠人读图。句子是另一回事——它是文本，`--stills` 逐字节比（§2 第 3 条）。
- **`Gizmos` 留在胶片里**：及时模式每帧重画，正是"一拍一张"的反面；箭头用 `Item::Line` 加
  `style.arrow = Arrow::End`（`change` 的回溯梯子就是这么搬的）。
- **场景切成"每屏一个目录"**：用户 2026-12-05 明确"没有太多意义"；测试跟着场景文件走，
  "读不进去"靠减法（资源出去、骨架共享）解决，不靠多开文件。
- **移动端与竖屏**：只按桌面横屏做，不为更小的窗口退让。
- **三维模型做成可旋转**：原课件里那是预渲染的空间填充位图（`354×235` 固定框），没有几何
  数据；要做等于自己建模再接过 3D 管线。
- **卡片图的放大态**：平面结构式与三维模型两态够看；`min(240/宽, 160/高, 1.0)` 与
  `figure::Style` 不再加档。
- **`STATUS.md` 改成滚动进度表**：它是一次性交付快照，滚动状态只在本文件。
- **再自创键位**：加键先读 `AGENTS.md` 的键盘约束，对照 starwhirl 的语义表（播放 / 方向 /
  开关 / 系统键 / Esc）。
- **结构式的 mipmap**：本机 DPI 1.75 时线稿走的是 1.18 倍**放大**，到不了缩小那条路；Bevy
  0.20 也不给运行时解码的 PNG 建 mip 链。重开的前提只有一条——要支持 DPI 1.0 的屏、且必须
  把线稿缩到一半以下。
- **内嵌图的体积压缩**：`include_bytes!` 的四十张实测 535 KB，能省的最大一块在 3D（转 JPEG
  约 300 KB），相对近 40 MB 的 wasm 只有 1% 量级，不值得为它单独重编资源。
- **质谱肽段屏**：用户 2026-12-01 明确不要；也没有出处（`pgr` 里那个 `ms` 是溯祖模拟，不是
  质谱），b/y 离子的化学解释又是一道墙。
- **再开一个 LCS 场景**：它和 `align` 是同一张表（相同 +1、不同 −1），多一屏只会让人不知道
  该看哪个（`BASICS.md` §2.6）。
- **MSA 迭代精修**：两个内置样例接受 0 步；一万四千组随机同源家族里"宽度不变、无端部空位、
  保守列 +2"的干净案例一个都没有——profile 对齐只能加列，精修提分几乎全靠加空位列。
- **`poa` 的多共识**：样例只有一条 T 支路、一条 A 支路，加权差别要看第三、第四条 read 才显
  出来，而这一屏的教学点是"图能把两条路都留着"。
- **`poa` 的力导向布局**：节点横坐标必须等于表格的列——"图上这一列 = 表上这一列"是这一屏
  唯一的定位装置，换成弹簧布局前三幕立刻读不懂。
- **英文全量巡检**：段长与中英齐全已由测试卡住，`mono` 只有 ASCII 是常量表说了算；为图中
  字宽的边角重拍几十张不划算，真遇上折行再按那一屏改。
- **找零问题的多行样例**：折行路径有布局单测；换个 `target` 更大的样例会把重点从"贪心不是
  最优"挪到排版。
- **拆 `scene/codon.rs`**：一屏一文件是上一轮刚换来的结构，拆开等于把"改一屏要开几个文件"
  请回来；再加东西守住"这一屏独有的留下、通用的下沉"就够。

## 2. 开工步骤

1. `git status --short` 应为空。不为空先 `git diff --stat`，把该提交的与实验性的分开。
2. 三条闸门：`cargo fmt --all --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、
   `cargo test --workspace`。
3. **全量静帧比基线**（搬展示类改动时这是最快的判据）：
   ```bash
   cargo run -p helixplay-app -- --scene <名> --stills shots/after     # 已进资产的屏逐个跑一遍
   git archive HEAD | tar -x -C /tmp/base                              # 上一版另起一棵树
   ```
   两个坑：① 两棵树共用一个 `CARGO_TARGET_DIR` 时 cargo 按 mtime 复用产物（"1 秒编完"），
   基线要逐个 `touch` 源文件再编；② 比完 `touch` 回当前树的 `.rs`，否则当前树拿到旧二进制。
   `diff -rq` 两边目录；看差异先分类：少一条空 `<text>`（`size=0` 不写）是干净的账，坐标或
   字数变了才要查。`diff | grep -c '^>'` 只数新增行，删掉的看不见。
   `--stills` 只对挂了胶片的屏有效，其余屏报 `mounts no reel` 后非零退出（§191）。
4. 动过任何中文文案或图里的字 → `py -3 tools/make_font_subset.py`，再 `git status` 看
   `assets/fonts/` 有没有 diff（缺字在 Bevy 里是静默跳过，不是豆腐块，见 §136）。
5. 网页包：不说"编网页"就不跑；真要跑的那次，"编得过"不等于"画得对"，浏览器验收排在场景之后。
6. **搬一屏**：先量 `画 / 内容 / 版面 / 脚手架` 各多少行 → 文案进 `copy.{zh,en}.txt` +
   `copy.rs` 的 `SOURCES` 加一行 → 图进 `figure.hxs`（版面是它自己的 `let`）→ 台词与面板行序进
   文案（`say.<阶段>` / `card.rows`）→ 重跑字体子集 → `--stills` 与改前逐字节比（改前没胶片就按
   §208 挑 6–8 个关键拍看形状，别拍全）→ 三闸。
   一屏一提交。**新接的屏先问"它的袋子走 `Model::vars` 吗"**——测试不该有自己的一套袋子（§221）；
   新屏一进 `audit` 就被 `reject_stand_ins` 扫一遍，替身当场报错，不等眼睛。
7. 收尾：三闸重跑 → 改本文（**先删已完成项、再写新空白**；不记过程、不记会涨的计数）→
   `git add -An .` 预览再 `git add -A`；提交信息英文。真有新判据才动 `LESSONS.md`：一条
   ≤3 句，挂到同义条目下，不新开节。

## 3. 已知问题

每屏自己的不变式写在 `scene/<名>.rs` 的注释与测试名里（时间轴的形状在 `ARCHITECTURE.md` §3.7，
算法口在 `BASICS.md`）。这里只留**跨屏、下一轮会踩**的。0.2.0 之后**只剩 Bevy 端的三个替身**
（`Serif`、粗斜体、`Pattern`；PDF 那边都画得出），清单与护栏在 `ARCHITECTURE.md` §8.1：

- **`anchor=` 是十五个词，旧的三字母缩写与 `valign=` 都没了**：`w` = `base_west`（基线左端），
  `west` = 左边中点，两者差半个行盒；`c` + `valign=middle` 才是 `center`。写旧词时编译器报错并
  给出该写的那个词，照着改。
- **箭头由 `tips::seats` 定位，不是画在路径末端**：编译器已把每条带头的路径按"头遮住的墨"缩短
  （填充头只缩一笔宽那么长，不是整个头的长度），`ink` 调公开的 `tips::shortening` 把同一笔还给
  末端；`style.heads` 的叠放、`tips=` 与头形也都走这一条。手搭的 `Item` 没有缩短过，加头会多出
  一笔 `cut`。
- **静默替身**：`Serif` 落到 UI 面、`cut=` 收到不画、`Pattern` 压成它的墨色——前两条要新字体
  文件，第三条要纹理；清单在 `ARCHITECTURE.md` §8.1，护栏是 `figure_check::reject_stand_ins`。

- **颜色槽要 `Var::Word`，不要 `Var::Text`。** `fill=` 只认调色板名字或 `#rrggbbaa`，
  `Var::Text` 替换后带引号，报"键 `fill` 要一个颜色"。
- **`pick` 的两臂是名字，不是数**，只能在值位置（`fill=` / `color=`）；要在算式里按条件取数就
  写比较：`$( 0.07 * ( $kept > 0 ) )`。比较产出 0/1，且不连写。
- **`text` 上没有 `opacity=`**：收下就丢（现在报错）。要淡写把 alpha 放颜色上
  （`color=text_dim@0.4`）；要不出现就 `size=0`——写出端不写零号字。
- **印法按身份选**：量出来的小数 `format=num`（去尾零）、表盘读数 `fixed=` / `{x:.2}`
  （留尾零、末位对齐）、带符号的份额 `format=signed`（正号常在）。别混用（§186、§188、§189）。
- **图里写 `$foot_note` / `$foot_closing`，版式必须有页脚带**；`page()` 只给 `has_foot()`
  的版式发这两个槽（§189）。声明 `Figure` 就不许去量 `foot.*`（§213）。
- **数进袋子要写成"它自己"**（最短往返），六位小数那一套只给坐标；混用会让 `0.045` 在两位
  舍入上翻面（§158）。
- **一条 `text` 语句的条数不能随拍变**（`draw` 路径按"第 n 条"找实体）；走胶片就没有这条，
  每拍整张重画。列表会长的那几屏留在场景（§141、§190）。
- **建 `ColorMaterial` 一律带 `alpha_mode: AlphaMode2d::Blend`**：`from_color(WHITE)` 是不透明
  的，会把顶点 alpha 抹成 1（§139、§145）。
- **系统元组上限 20**（Bevy 给元组实现的 trait 到二十为止）：第 21 个系统另起一句
  `add_systems`，不是删系统。
- **`UiFont::mono` 只有 ASCII**：Fira Mono 子集没有 `·` / `→` / 中文标点，画出来是方框而测试
  查不出；中文与混排一律走 `UiFont::text`（§17）。
- **借别人的图要显式写两样**：`FIGURE` 指向别人的目录时，`ASSETS` **不会**跟着推（默认从
  `FIGURE` 推，于是去读那张图的文案），`name()` 也要自己覆写（标本名由 `scene_specimen` 按
  `edit` 的目录取）。`dp`、`align` 各中过一次，都是"跑第一张静帧就 panic"。
- **拼法全局唯一**：`--scene` 的每个词只属于一行（`aliases.txt`），撞了两个屏就有两个答案。
- **有上限的量，屏幕上必须同时印上限**：`fst` 的 `Gst` 要连同 `(1−Hs)/(1+Hs)` 一起给，`ld` 的
  `r²` 要连同那个上限——只印一个数，读者会拿 1 当满格。
- **网页版**：`F12` 被浏览器占用（页脚提示在网页不出现）；WebGPU 只在硬件适配器上验，软件
  适配器报 `Invalid ShaderModule` 是已知的（`LESSONS.md` §6）。
- **wasm 没过 wasm-opt**：`[profile.release]` 的 `strip = "symbols"` 让 wasm-bindgen 丢掉
  `target_features` 段，Trunk 于是跳过 wasm-opt（构建日志里那条 warning 就是它），所以体积是
  "bindgen 之后"的数。要去掉这一层就去 `strip` 再 `-Release`，但桌面 release 的符号会跟着留下
  ——先量桌面体积再决定；`~/.cache/trunk` 空着就说明 wasm-opt 没跑过。
