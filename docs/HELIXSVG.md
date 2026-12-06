# helixsvg：图形语言、IR 与两层契约

> **状态：第一版已落地（原型）。** `crates/helixsvg` 里已经有解析器、IR、SVG 写出端和
> `math` 的第一版，并带一个命令行 `hxs`：`figures/tree.hxs` 编成一张带公式的树，浏览器
> 直接打开就是验收。
>
> 这个 crate **不依赖 Bevy，也不依赖本仓库**（只依赖排版引擎）。它要解决的问题——"把图
> 画成矢量、把公式排出来"——是通用的，本项目的 51 屏只是它的第一个用户。所以下文凡说
> "渲染端"，指的是任意一个吃 IR 的渲染器，不是特指 `helixplay-app`。
>
> 这份文档仍是白名单的正式文本：解析器照它实现，测试照它查，超出范围的写法必须报错。
> 与实现不一致的地方以本文档为准，改实现而不是改规则——除非规则本身错了。
>
> 相关：`ARCHITECTURE.md` §2（crate 边界）、§5（渲染）、`LESSONS.md` §39（Gizmos 的层次）。

## 0. 为什么需要一层图形语言

现在 51 屏的图是这样来的：每个场景自己算坐标，然后调 `Sprite` / `Gizmos` /
`Text2d` 一条条铺。这套做法有三个已经发生过的后果：

- **重复**。曲线在 `poa` / `sbh` / `rna` 各写一遍，签名还不一样；箭头有两处手搓
  `target - barb`。
- **不可读**。一张树、一张点阵图，形状只存在于几百行命令式代码里，改一个角度要读代码。
- **不可验**。只有"起窗口拍一张图"一条验证路径，改错一个坐标只能用眼睛找。

图形语言要解决的就是这三条：**图变成文本，文本可以 diff、可以单测、可以脱开 GPU 生成**。

## 1. 不叫 TikZ，也不兼容 TikZ

TikZ 的表达力毋庸置疑，但它的语法是 TeX 的副产品，不是为"被解析"设计的。四个具体的
毛病，每一个都会真的咬人：

| TikZ 的写法 | 问题 | 我们的做法 |
| --- | --- | --- |
| `\draw (0,0) -- (1,1) node[midway,above] {x};` | 一条语句里混了路径、位置、文字三件事，报错只能指着整段 | 画与标注分开：`line …;` / `text … anchor=…;` |
| `[thick,->,dashed]` | 三个逗号三种含义（样式键、箭头方向、线型），省略写法还有隐式默认 | 一律 `键=值`，一个不省 |
| `(0,0) circle (1cm)` | 单位与 DPI 纠缠，1.75 缩放下细线宽度会漂 | 无单位，1 单位 = 1 逻辑像素 |
| `\foreach \i in {1,...,10}` | 靠 TeX 宏展开，`...` 是宏包的语法糖 | 有的只是一列数据：一条语句按序列复制，第几份就是 `$i`（§2.10） |
| 报错 | PGF 内部栈，经常只有"Undefined control sequence" | 行号、列号、最近的键名建议 |

**保留的是语义分层，不是皮。** 坐标、路径、样式、作用域这四层是 TikZ 真正的价值，任何
一个绘图语言都躲不开；反斜杠、分号位置、方括号这些是 TeX 的历史包袱，抄过来只会让解析器
和报错都变难。

先例给的位置很清楚：

| 语言 | 体例 | 我们学什么 |
| --- | --- | --- |
| Pikchr | 一行一条语句，单遍扫描，自包含 | **体格**：短语句、可嵌进源码、错误局部化 |
| CeTZ（Typst） | 函数调用 + 锚点 + 坐标系 | 锚点模型；调用式比命令式好解析（但我们不用宿主语言） |
| TikZ | 四层语义 | 坐标 / 路径 / 样式 / 作用域的分层 |
| DOT、D2 | 声明式、自动布局 | 只学可读性；自动布局不要，坐标必须精确 |
| Asymptote | C 风格，带控制流 | 不要：我们要的是数据，不是程序 |

一句话：**这门语言是数据，不是程序**。没有运行期——没有变量、没有条件、没有宏，也没有
到屏幕上才发生的求值。参数从 Rust 里来；算术与重复在**解析前**折掉（`let`、`$( … )`、
`$i`，§2.9.1、§2.10），所以解析器看到的仍然只有字面量。这条限制换来的是：解析器单遍、
无状态、可以在任意线程跑、可以在测试里跑一百万次，字体子集能静态扫出屏幕上的每个字。

## 2. 语法

### 2.1 总体形状

- 文件后缀 **`.hxs`**，与工具同名：`tree.hxs → tree.svg` 读作"这份被 `hxs` 吃掉了"。2026-12-05
  之前是 `.fig`——与 XFig 撞名，而且 `.fig` 不指向任何东西。改后缀要同时改五处（含
  `tools/make_font_subset.py` 的 glob，漏了不报错），见 `LESSONS.md` §133。
- 一行一条语句；**语句以 `;` 结尾**，可以一行写多条。
- `//` 到行尾是注释。**不是 `#`**：`#rrggbb` 要用 `#`，两者共用一个字符迟早出人命
  （`stroke=#ff0000` 会被读成"一个颜色加一段注释"）。
- 标识符：`[A-Za-z_][A-Za-z0-9_]*`。
- 数字：`-?[0-9]+(\.[0-9]+)?`。没有单位，没有表达式。
- 坐标：`(12, 40)` 或 `(名字)`。**y 向上**，与 Bevy 世界空间一致。
- 变量：`$名字`，由调用方在编译前填成字面量（§2.9）。字符串里和注释里的 `$` 不是变量。

### 2.2 语句

| 语句 | 形状 | 说明 |
| --- | --- | --- |
| `line` | `line <坐标> <坐标> [<坐标>…] [close] 键…;` | 折线；`close` 收口 |
| `curve` | `curve <p0> <c1> <c2> <p1> 键…;` | 三次贝塞尔，四个点都要写 |
| `bend` | `bend <起点> <终点> lift=<数> 键…;` | 二次弧：**弧顶**离弦 `lift`（控制点因此抬 2×`lift`） |
| `arc` | `arc center=<坐标> r=<数> from=<度> to=<度> 键…;` | 圆弧，角度逆时针 |
| `wedge` | `wedge center=<坐标> inner=<数> outer=<数> from=<度> to=<度> 键…;` | 环形扇区（轮盘、进度环那一格）；两条半径夹一圈带子，`fill` 填带子、`stroke` 描轮廓 |
| `rect` | `rect <角> <角> [radius=<数>] 键…;` | 两角给出矩形；`radius` 圆角 |
| `circle` | `circle <圆心> r=<数> 键…;` | |
| `text` | `text <位置> "文本" 键…;` | 正文；横向锚点由 `anchor=` 给，纵向恒为基线；`rotate=` 把它在原地转过来 |
| `math` | `math <位置> "LaTeX" [inline] 键…;` | 公式；引号内原样交给 LaTeX 排版，不做转义 |
| `point` | `point <位置> name=<标识> [dot] 键…;` | 不可见坐标；`dot` 额外画一个点 |
| `tree` | `tree <位置> "Newick" depth=<数> 键…;` | 一棵树；`<位置>` 是根，y 上是叶子的中点 |
| `group` | `group [at=<坐标>] [rotate=<度>] [scale=<数>] { … }` | 作用域 + 变换 |
| `style` | `style <标识> = 键…;` | 命名样式 |
| `layer` | `layer <整数>;` | 换一层：此后的图元压在别的东西上面或下面（§2.11） |

`line` 至少两个坐标，多于两个就是折线。`curve` 恰好四个坐标。`bend` 恰好两个。

**`wedge` 为什么是一条语句，而不是 `line … close fill=`。** 环形扇区**不是凸的**：从任一
顶点扇开都会把中间那个洞填掉，而洞正是这个形状的意义。写死 `inner >= outer`、`to − from`
必须是 `(0°, 360°)` 里的真区间（整圈用两块拼，一条弧画不出环）都在编译期拦下。两个出口
各按自己的办法填：SVG 是一条 `<path>` 里两条 `A` 加两条半径，`ink` 把内外两条弧拉成
一串四边形——这形状本来就是一条带子，不需要通用三角化（`LESSONS.md` §135）。

**`rect` 遇上 `group rotate` 会变成一条闭合折线。** 写下的两个角是**对角**，`min`/`max`
只描述轴对齐的盒子：28×28 的方块转 30° 该是 38.25 见方，按对角取盒会得到 10.25×38.25——
一个没人画过的形状，SVG 与屏幕两边都会错（`LESSONS.md` §132）。所以转过之后按四个角出
折线；`radius` 这时没有意义（折线没有圆角），写了就报错，不静默丢。两个角写成命名点的
同理——命名点在定义时已经落成世界坐标，转不回去，也报错。

### 2.3 键

| 键 | 取值 | 默认 |
| --- | --- | --- |
| `stroke` | 颜色或 `none` | `none` |
| `fill` | 颜色或 `none` | `none` |
| `width` | 数（逻辑像素） | `1.0` |
| `dash` | `a,b`（段长,间隔）或 `solid` | `solid` |
| `arrow` | `start` / `end` / `both` / `none` | `none` |
| `cap` | `butt` / `round` | `butt` |
| `opacity` | `0..1` | `1` |
| `anchor` | `w` / `c` / `e`（仅 `text` `math`，只管横向） | `w` |
| `size` | 数（仅 `text` `math`，字号） | `12` |
| `color` | 颜色（仅 `text` `math`） | `text` |
| `mono` | 裸标志（仅 `text`）：用等宽脸排这一行 | 不写即正文脸 |
| `format` | 印法：`p` / `sci` / `si` / `bases` / `plain`（仅 `text`，与 `decimals` 互斥） | 无 |
| `name` | 标识（仅 `point`） | 无 |
| `style` | 命名样式的标识 | 无 |
| `gap` | 数（仅 `tree`，相邻两叶的纵向距离） | `40` |
| `depth` | 数（仅 `tree`，根到最深叶的横向距离） | 必写 |
| `mode` | `phylogram` / `cladogram`（仅 `tree`） | `phylogram` |
| `support` | 数（仅 `tree`，内部节点标注的字号；`0` 不画） | `0` |
| `inline` / `display` | 裸标志，互斥（仅 `math`） | 不写即 `display` |

颜色只有三种写法：调色板名字，`名字@不透明度`，或 `#rrggbb` / `#rrggbbaa`。调色板共 18 个：
**17 个颜色**逐个对应 `theme.rs` 里的常量——`bg` `accent` `warm` `text` `text_secondary`
`text_dim` `paper` `match` `miss` `gap` `neutral` `positive` `negative` `cold` `hot`
`track` `border`——第 18 个是 `none`（= 不画，`palette::get` 对它返回 `None`）。

`名字@不透明度` 是"同一个墨，淡一点"：`gap@0.55` 是 `gap` 那支墨压在 55%。
不透明度要在 0 到 1 之间，写错报在那一句上。这不是混色——两个墨相加还是要在
`theme.rs` 里定新常量——而是**同一个墨的不同浓淡**，以前只能由场景混成 `#rrggbbaa` 再交
上来，现在图自己就能说（`fst` 的三种行各六支墨因此写成一张常量表，见 `LESSONS.md` §157）。

**没有** `red!70!black` 这种混合语法——要混色就在 `theme.rs` 里定义一个新常量，再把名字
搬进 `palette.rs`。**加一个颜色名要动三处**：`theme.rs` 的常量、`palette.rs` 的 `get` 与
`NAMES`、这里这张名单。

两份数字确实会漂，所以两边各有一条测试：`palette.rs` 自己的那条查"名单与查表是否一致"，
`theme.rs` 的 `every_colour_a_figure_can_name_is_this_file_s_constant` 逐个名字比 sRGBA——
改一边不改另一边就红。**调色板不搬进 `helixsvg`**：真要 `theme.rs` 反过来引用，是等出现第三个
取色路径再说，现在只有两份、且有测试盯着。

### 2.4 作用域与命名

- `point` 定义的名字**全局可见**，写在哪里都一样；坐标在定义时立刻解析，所以
  `group` 的变换已经算进去了。
- `group` 只做两件事：给内部的语句叠加一个变换，让内部的 `style` 定义不外泄。
- `style` 定义在 `group` 外可见，在 `group` 内局部。
- **键的合并顺序**：语句上的键 > 引用的 `style` > 默认值。样式可以引用样式
  （`style leaf = size=12 color=text_dim anchor=w;`），深度不限，循环引用报错。
- **`style` 先定义、后使用**：编译是单遍的，样式表按作用域顺序累积。这不是缺陷——
  先定义后用的图，从上往下读就是它的求值顺序。

### 2.5 文本与数学

两种东西，两条语句，**没有第三种**。

- `text <位置> "…"` 是正文，允许中文。渲染端用 `Text2d` 画，**不转轮廓**；`rotate=` 是把它
  整个连盒子一起转过来（不用轮廓的旋转，字形仍由文本管线出）。
- `math <位置> "…"` 是公式，引号里是 LaTeX。**数学只能出现在这条语句里**，`text` 里没有
  `$…$`。

#### 值：一句话，或一个数

`text` 的第二项是**这句话**，也可以是**这个数**。图上大半的标签是量出来的，不是写出来
的——一行的频率、一位点归给分化的那一份、`L01` 这样的行号——所以数不必先进 Rust 变成一个
字符串：

```text
text ($gap_x, $row_y) $loci:gap decimals=2 size=$small mono anchor=e;
text ($page_left, $row_y) $loci:name decimals=0 pad=2 prefix="L" size=$small mono;
```

三个键都在说"这个数怎么写"，它们属于这条语句，不属于送数的场景：

| 键 | 意思 |
| --- | --- |
| `decimals=` | 小数点后几位，默认 2 —— 和句子里 `{name}` 的默认一致，标签与旁边的正文因此不打架 |
| `pad=` | 整数部分补到几位：`pad=2` 把 `1` 写成 `01`（符号与小数部分不算位数） |
| `prefix=` | 数前面那一截：`"+"`、行号的 `"L"` |
| `format=` | **这个数属于哪一类量**：`p`（p 值）、`sci`（期望次数）、`si`（计数）、`bases`（碱基数）、`plain`（卡片上的测量值）。它自己定小数位，所以与 `decimals=` 同写是错 |

`format=` 与前三者不同：它不收"几位"，收"什么量"。五种印法原来各写在场景里一遍
（`fdr::show_p`、`evalue::scientific`、`spectrum::compact`、`evalue::size`、`codon::trimmed`），
同一条规则在图与文案里各有一个出口就会漂，所以归语言（`LESSONS.md` §179、§181）：

| 印法 | 写法 | 例子 |
| --- | --- | --- |
| `p` | 四位去尾零；小于 `0.0001` 走指数 | `0.0025`、`0.05`、`2e-5` |
| `sci` | `1e-3..1e2` 平写、位数随指数；范围外一位指数 | `0.806`、`0.00336`、`1.1e-6` |
| `si` | 千、百万写短 | `12k`、`1.2M` |
| `bases` | Mb / Gb / Tb，整数不带 `.0` | `800 Mb`、`3 Gb`、`1.5 Tb` |
| `plain` | 两位去尾零，整数不带点 | `6`、`32.5`、`0.2` |

**这三个键在值是字的时候也照样消费掉**，只是不起作用：同一行在这个样例里是数、在下个样例
里是空串（那个位点还没数到），写这一句的人不该为两种情形写两条语句。字与数都写是错；
两个都没有也是错。

数从 `Var::Num` 来（§2.9），所以六位的窄化不会发生在这里：进解析器的就是原来那个 `f64`。

#### 为什么不让 LaTeX 当宿主

既然公式只能靠 LaTeX，那是不是该让 LaTeX 当语言本身、我们只加几个绘图命令？不行，三条
都是硬约束：

| 让 LaTeX 当宿主 | 后果 |
| --- | --- |
| 坐标要随窗口和样例重算 | TeX 的循环与宏在排版期展开，一张图改尺寸就得跑一遍 TeX——分钟级，不能当 rebuild |
| 仓库要能 clone 下来直接编 | TeX Live 装不起来、版本漂移、字体不同，出的图会变 |
| 报错要能指到行列 | TeX 报的是宏展开栈，`\draw` 少个分号指向 PGF 内部的未定义控制序列 |

所以主从关系定死：

> **DSL 决定盒子放在哪、多宽、什么颜色、什么线型；LaTeX 只决定盒子里面怎么排。
> 盒子外的事，LaTeX 一个字都不许说。**

#### 这条边界靠三件事执行

1. **引号内不做任何转义**，读到下一个 `"` 即止。公式里不会有引号，规则一句话说完。
   这也正是不用 `$…$` 的理由：`"$\bar p$"` 里那个 `\b` 属于谁的语法，没人记得住，而
   `\b` 恰好是常见转义符。
2. **颜色与字号只能由 DSL 给**。`\color`、`\Huge`、`\small` 一律报错；只给一个 `size`，
   四档 script 比例由排版引擎内部算。主题色因此只在一处管。
3. **位置默认是基线，`text` 可以换成行的中间**。`anchor` 只管横向（`w` `c` `e`）；`text`
   另有 `valign=base|middle|top|bottom`，说这个点指的是行的哪一条边。`middle` 是"这一行
   的中心"——表格的一行、卡片的一行都是这么想的，换算用的 ascent/descent 与 §5.4 同出一
   份表，所以图里按行心排的字和渲染端画出来的行盒不会差半个像素。`math` 只有基线：公式的
   descent 比文字深（`\frac` 的分母会往下探），按包围盒对齐会让同一行的公式与文字错开半
   个行高，这是排版上最刺眼的错。宽度、ascent、descent 取字体表，不许自己估。
4. **正文的宽度取自字体表，也不是估的**。`assets/fonts/metrics.tsv` 由
   `tools/make_font_subset.py` 从同一份子集里写出（hhea 的 ascent/descent，加一张字宽表），
   所以 `anchor=e` 正好结束在给的点上，包围盒是**行盒**——比字形墨迹高一点，上边留给
   大写字母、下边留给 descender。字宽表只列例外，其余字符共用一条 `default`：这个字面里
   汉字与全角标点都是 1 em，表里没有记一遍的必要。表里查不到的字也按 `default` 算。
   **字有没有字形是另一回事**：缺字形 `tools/make_font_subset.py` 直接非零退出，因为那在
   屏幕上是方块，而下游没有一处会报。**字偶距不建模**：两端都会 kern，实际一行比"字宽之和"
   窄千分之几，`anchor=e` 时那点差落在左侧。

#### 盒子内允许什么

| 认 | 不认 |
| --- | --- |
| `\frac` `\sqrt` `^` `_`、`\sum` `\prod` 与上下限、`\left( \right)`、希腊字母、`\mathrm` `\mathit`、`\max` `\log`、`\bar` `\hat` | `\color`、字号命令、`\text{中文}`（数学字体没有汉字，认了就是方块）、`\\`、`aligned`、矩阵以外的环境、`\mathbb` `\mathcal`（字体子集里没有这个面就报错，不静默退成正体） |

判据比清单可靠：**凡是会改变盒子外东西的命令，都在白名单外。**

一条 `text` 或 `math` 只有一段，不支持混排（"半径 r 的圆"这类拆成两条，坐标各自给）。
另一条判据：**一行里只要有一个数学符号，整行改用 `math`**——`r² = 0.87` 整条是数学，
不是在正文里塞一个 `²`。

同一条判据也管上下标：**`text` 没有 `sub` / `sup` 键，也不会加。** `V_{max}` 写
`math "V_{max}"`。理由不是省事，而是上下标的位置与缩比只有排版引擎算得准——自己给一个
"上标抬 0.42 em、缩到 0.7"的常数，同一个式子里的 `\frac` 一深就会露出两套比例。文字层
只负责"这行字用哪个字体、多大、什么颜色、从哪儿开始排"。

#### 两种公式形式

TeX 有两种公式：`$…$` 行内、`$$…$$` 独立。差别不在符号大小（起始都是一 em），而在盒子
里面——行内的分式把分子分母降一级、`\sum` 的上下限挂到右边；独立的给足空间，上下限叠在
正上正下。同一个式子两种排法，宽高都不同。

`math` 默认用**独立**形式。这与 TeX 的默认相反，理由是图的语境不同：图里没有"一行文字"
包着公式，一个放在坐标上的式子本身就是独立的。要和旁边文字同高时（账本里一行名字对一个
数值那种），写 `inline`。

- 两个标志互斥，都写报错；写成 `inline=true` 也报错，标志不带值。
- 位置仍由坐标给：独立形式**不会**自动居中，也没有"独占一行"这回事——那两件事属于文档
  排版，不属于一张图。借来的只是"盒子里怎么排"，不是"盒子放在哪"。
- 名字用 `inline` 而不是 `text`，因为 `text` 已经是语句名。

#### 失败怎么办

编译期失败就是**错误**（带行列号与公式内的字节偏移），测试会拦住它进主干。运行期
（`rebuild`）失败时这张图不画、控制台报一条，不许 `panic` 把窗口带崩；也**不降级成打印
原文**——降级会让一个排版错误以"看起来还行"的样子活到截图里。

### 2.6 树

一棵树是**布局**，不是一堆枝。所以它是一条语句，吃一个 Newick 字符串：

```text
tree (40, 150) "(('Homo sapiens':0.06,'Pan troglodytes':0.07)98:0.05,
                 ('Mus musculus':0.09,'Danio rerio':0.13)72:0.04);"
     style=branch depth=170 gap=60 size=13 support=10;
```

契约只有六条，其余都是这六条推出来的：

1. **位置是根**。叶子在 `y` 上一字排开、整体以这个点的 `y` 居中，相邻两叶相距 `gap`。
   叶序就是文件里的书写顺序——截图能跟源串逐行对读，这是排查布局问题时唯一好用的锚。
2. **`x` 由 `mode` 决定**。`phylogram` 按枝长从根累计，最深的那条正好落在 `depth`；
   `cladogram` 不看枝长，按层级把 `depth` 均分。
3. **没有枝长的枝按 1 算**（`newick::DEFAULT_LENGTH`）。全为 0 时退回 cladogram：
   一棵一个长度都没有的树是"就这几组"，不是"它们同时分化"，塌成一根竖线是错的。
4. **内部节点的 `y` 是首尾两个子节点的中点**，不是子节点的均值。三叉以上时均值会把
   节点拉向子孙多的那一侧，画出来像斜的。
5. **叶名基线落在叶上**，向右 0.6 em；`size=0` 不画叶名。
6. **支持度只画在非根的内部节点上**：父节点竖线右侧 4 px、枝上方 0.45 em。
   根的名字不画——根没有入枝，把 `84` 挂在半空里比不画更误导。

字体颜色两件事：`size` `color` 管叶名与支持度，`stroke` `width` `dash` `cap` 管枝。
两种标注共用一个颜色，所以支持度靠字号区分轻重，不靠颜色。

只产出 `line` 与 `text` 两种图元，缩放到 `group` 里跟着走。**不做**：斜枝、圆角枝、
节点圈、色带、无根树摆平、按支持度剪枝。要这些自己用 `line` 画——这条语句省的是
"算坐标"，不是"画得花"。

### 2.7 明确不做

下面这些**遇到就报错**，不做静默忽略：

- 控制流：`foreach`、`if`、宏、条件。
- 单位：`cm` `pt` `em` `%`。
- 表达式：`(2*\n, 0)`、`($(a)!0.5!(b)$)`。源文件里只有数的写法，坐标要么是字面量，
  要么是 `$( … )` 折出来的数（§2.9.1）。
- **变量只有 `$名字` 一种**（§2.9），算术只在 `let` 的右边与 `$( … )` 里（§2.9.1）：
  `text (0, $x + 12)` 仍然报错，要写 `text (0, $( $x + 12 ))`。没有拼接、没有类型推断、
  没有条件、没有运行期求值。
- clip、渐变、图案、透明度组、滤镜、`<use>`。
- 装饰：snake、brace、箭头库的自定义 tip（只保留内置的两种 tip）。
- 图形库：positioning、calc、fit、matrix、shapes、3D。
- 相对坐标链 `++`、极坐标 `(30:2)`（需要再加，一次加一种，并且要有屏在用）。

### 2.8 例子

```text
// 一棵三叶树，坐标自己算：枝、叶名、内部节点的支持度
style branch = stroke=accent width=1.4 cap=round;
style leaf   = size=12 color=text_dim;
style num    = size=10 color=text_dim anchor=c;

point (0, 0)    name=root;
point (-60, 80) name=a;
point (60, 80)  name=b;
point (0, 120)  name=tip;

line root (0, 80) (60, 80) style=branch;
line (0, 80) (-60, 80) style=branch;
line (0, 80) tip style=branch;

text a "Homo sapiens" style=leaf anchor=e;   // 基线落在尖端，字往左排
text b "Pan" style=leaf anchor=w;            // 右边的叶名往右排
text (4, 84) "72" style=num;                 // 支持度挂在枝上方 4px
```

```text
// 同一棵树，交给布局：枝、叶名、支持度的位置全由 Newick 推出来
tree (0, 0) "(('Homo sapiens':0.06,'Pan troglodytes':0.07)98:0.05,
              ('Mus musculus':0.09,'Danio rerio':0.13)72:0.04);"
     depth=170 gap=60 size=13 support=10 stroke=accent width=1.4 cap=round;
```

```text
// RNA 的一对碱基：bend 画弧，字挂在弧顶上方
bend (120, 300) (200, 300) lift=26 stroke=warm width=1.2;
text (160, 332) "A–U" size=11 color=text_dim anchor=c;
```

```text
// 坐标轴刻度：Rust 里算好坐标，DSL 只负责画
line (-40, 0) (40, 0) stroke=text_dim width=1;
line (0, -20) (0, 20) stroke=text_dim width=1;
```

```text
// 公式：位置就是基线，横向由 anchor 定
math (120, 40) "F_{ST} = \frac{Var(p)}{\bar p\,\bar q}" size=22 color=text anchor=w;
math (120, 10) "d_N/d_S = 1.42" size=14 color=text_dim anchor=w;
```

### 2.9 变量：一张图，多份数据

`$名字` 是**给字面量起的名字**，由调用方在编译前（解析之前）替换掉：

```text
// assets/scenes/evalue/figure.hxs 里的一行
text ($gutter_x, $dy_m3) "1e-3" mono anchor=e size=$text color=text_dim;
```

```rust
let mut vars = Vars::new();
vars.insert("gutter_x".into(), Var::Num(-688.0));
vars.insert("dy_m3".into(), Var::Num(268.0));
vars.insert("text".into(), Var::Num(26.0));
let figure = helixsvg::compile_with(source, &vars)?;
```

九种值：三种标量、四种序列，外加一行（`Record`）与一列行（`Records`）。

| 变量类型 | 写成什么 | 用在哪 |
| --- | --- | --- |
| `Var::Num(f64)` | `12` / `-4.5`（写成它自己，最短的能读回同一个 `f64` 的小数，不用指数） | 数字位：`size=`、`r=`、坐标的某一半；也可整个占一个文字位，见 §2.5 |
| `Var::Point(f32, f32)` | `(12, -4)` | 整个坐标位：`circle $at r=3;` |
| `Var::Text(String)` | `"…"`（连引号一起） | 字符串位：`text (0,0) $name anchor=w;` |
| `Var::Word(String)` | 裸词：`accent`、`#6675942e` | 标识符位：`fill=$tint`、`stroke=$tone` |
| `Var::Nums` / `Points` / `Texts` / `Words` | 同上的第 i 项 | 见 §2.10 |
| `Var::Records` | 一列 `Record`，按字段取：`$loci:p1` | 一行几个值属于同一个数据点 |

**`Num` 是 `f64`，点仍是 `f32`。** 坐标、半径、字号到头来都是 `f32`（那是渲染端的数），
但**读数**是场景算出来的 `f64`，句子按它印两位小数。窄成 `f32` 会在 `0.495` 这种值上翻面：
`f64` 的 0.495 略小于 0.495，印 `0.49`；`f32` 的略大，印 `0.5`。一条屏上两个数字不该因为
路过哪个类型而差一位，所以数字**原样**进来，只有坐标才在折算式时落成 `f32`（§2.9.1）。

**"原样"是字面意思：数写成它自己。** 替换进源码的是一个 `f64` 的最短往返写法——
`0.8 - 0.1 - 0.6` 写成 `0.10000000000000003`，不是 `0.1`。理由同上一条，只是又深一层：
图上的标签要把这个数印成两位小数，而 `0.045` 落在那个舍入平局的哪一边，取决于第六位以后
的比特——六位小数会把它们抹掉，印出来的就是另一个数。坐标多几个字符不要紧，解析回来窄成
`f32` 仍然是原来那个点；标签印错一位却看得见。（`$( … )` 折出来的算式结果仍是六位小数：
那是这门语言自己算的 `f32` 长度，不是调用方给的值。）

**`Word` 与 `Text` 是两种文本，因为槽位是两种。** `text (0,0) $name` 要一个带引号的
字符串，`fill=$tint` 要一个裸标识符——把颜色名写成 `"accent"` 是语法错，把一句话写成
裸词是漏引号。哪个槽收哪种值，由语法决定，不由场景猜。

**为什么是替换而不是求值。** 这是这个语言能给的、最小的绑定：一张图的"数据"就是若干个
数字和几句话，把它们写成名字，图就活了；而 `2*\n` 这类表达式会把语言变成程序，那是
§2.7 明确不做的东西。代价是"每一级的 y 都要算两次"——由调用方算，一次给图用，一次给
自己的命中判定用。

**替换发生在解析之前**，所以：字符串里的 `$` 是钱（`"$10"`），注释里的 `$` 是注释，
行号原样保留（诊断仍指在作者看的那一行），同一行后半段的列号会往后挪。

**名的唯一性只在一张图里**：未绑定的名字报错并给最近的名字，多绑的值不报错（多给的
是调用方的账，不是图的错）。

### 2.9.1 算术：解析前折成数

算术曾经写成"不做"，理由是图的作者是 Rust——`Vars` 就在旁边，`(right - left - 62 - 74) / 2`
写成一行 Rust 比写成文件里一条式子更好测。这条理由在 2026-12-05 被推翻了：版面要留在
`assets/scenes/<场景>/figure.hxs` 里，图要由人来改，而窗口给的槽位只有编译时才知道。让人
心算 `(1600 - 30 - 62 - 74 - 92 - 26) / 2`，等于把算术从一门会报错的语言搬进草稿纸。

所以现在有两种写法，都在**解析前**折掉：

```text
let bar_w = max( ( $gap_x - $bar1_x - 26 ) / 2, 80 );   // 一个数
let row_y = $top_y - ( $i - 1 ) * $row_gap for $rows;   // 一列数

rect ($bar1_x, $row_y) ($( $bar1_x + $bar_w ), $row_y) fill=track;
```

- `let 名字 = 算式;` 定一个数，之后每个 `$名字` 都是它。一条 `let` 自己占一行、不上屏，
  但它占过的行留住：写在 `let` 下面的诊断仍指在作者看的那一行。
- `let 名字 = 算式 for 个数;` 定**一列**数：算式按 `$i = 1..个数` 各算一遍，`$名字` 于是
  是一个序列（§2.10）。个数可以是一个变量（`for $rows`）——这就是"十二行"写进文件的
  方式，也是这门语言唯一的重复。个数还可以直接写成一摞值（`for $span_start`）：那时份数
  就是那列有几项。文件里已经有这一列时，另交一个"几项"是同一个数说两遍；`for` 收一列就是
  在说"一列一列地来"，与语句那边的规则是同一句。
- `$( 算式 )` 把一段算式放进语句的任意位置：坐标的一半、`size=`、`r=`。
- 算式里能写：数、`$名字`（单个数；复制时是这个的第 i 项）、`+ - * /`、括号、负号，以及
  `min(a,b)` `max(a,b)` `clamp(x,lo,hi)` `abs` `round` `floor` `ceil`、`sin(x)` `cos(x)`
  `atan2(y,x)` `sqrt(x)`、`ln(x)` `log10(x)` `exp(x)`。除以 0、开负数、对 0 或负数取对数、
  `exp` 溢出、`atan2(0,0)` 与不是有限的数都报错，不返回 `inf` 或 `nan`。

**对数轴是图的事。** `ln`/`log10` 是为了"按十进位等距"的那几屏：`fdr` 的 p 值轴、
`evalue` 的期望次数轴、`spectrum` 的深度轴。位置等于 `log10` 之后的比例，图里写得下
`$( log10($p) / 4 + 1 )`，就不必让场景先算成 0..1 的分数再交上来——交上来的是原始数。

**角度是度。** `wedge from=` 与 `rotate=` 都按度收，`sin`/`cos` 所以也收度、`atan2` 还
度：一个圆的切分写成 `360 / 64`，不是 `6.283 / 64`，作者不必在弧度与度之间记一个换算。
三角按 `f64` 求、折回 `f32`，整角于是落在该有的数上（`sin(30)` = 0.5，不是 0.49999997），
`from=` 里印出来的仍是短数。见 `docs/LESSONS.md` §175。

函数只有这一张表。没有 `tan`、没有 `asin`/`acos`、没有 `hypot`：图里还没有一句话需要
它们，多一个名字就是一份没人读的名单；真要用时先找到那句要说的话，再加。

**只有数，没有别的。** 没有条件，没有"画不画"，没有运行期：一个式子在解析前折成一个
字面量，IR 里只有这个数，SVG 里也只有它。三条代价因此都不付——字体子集扫到的仍是字面量
（注释与 `let` 的算式都不上屏），诊断仍是 `:行:列`，`svg(ir)` 与读入端仍一一对应。

**为什么不是 TikZ 的 `\foreach`。** 把语言变成程序的是控制流，不是算术：`\foreach` 嵌套
加 `\ifthenelse` 让编译器再也无法静态知道一张图画了什么、会印哪些字，所以 TikZ 用整套
字体、不挑子集，而 `tools/make_font_subset.py` 必须扫出屏幕上的每一个字。这里的重复只有
一种形态——**一条语句按一列数据复制**（§2.10），份数在解析前就是常数，展开之后仍是一条条
字面量语句。

**页从哪儿来。** 图自己算版面，就得知道窗口把页切在哪儿：`scene_figure::page` 把槽位交
进来——`$page_left` `$page_right` `$page_top` `$page_bottom`、`$rail_left` `$rail_right`
`$rail_top` `$rail_bottom`、`$head`、`$foot_strip` `$foot_note` `$foot_closing`，十二个数，
每屏一样。版式（边距、分栏比、字号阶梯、页脚三行）仍是一份 `layout.rs`；图只负责把这些
槽位化成列与行。第一屏是 `fst`：它的 `figure.hxs` 里没有一个来自场景的坐标。

### 2.9.2 句子：洞与位数，句子在图里拼

一句话里也有数字，而且每拍都不一样："第 3 位点：Ht 0.49 − Hs 0.45 = 0.04"。句子本身
是资产（`copy.*.txt`，两种语言两份），数字是这一拍的事实——**拼的地方是图**，不是调用方。

```text
// assets/scenes/fst/copy.zh.txt
strip.walk: 第 {index:0} 位点：Ht {ht:2} − Hs {hs:2} = {gap:2}，累到 {running:2}
```

```text
// assets/scenes/fst/figure.hxs
text ($( $page_left - 4 ), $foot_strip) $strip size=$strip_size color=text_secondary;
```

场景交上来的是 `$strip` 这个 **模板**（`Var::Text`，洞里什么都没有填）和同一袋数字；替换
的时候，文本值自己的 `{名字}` 由**同一个 `vars`** 填上（`vars::interpolate`）。所以：

| 写法 | 印出来的是 |
| --- | --- |
| `{name}` | 这个数的两位小数，去尾零：`0.04`、`0.4`、`0.0` |
| `{name:0}` | 整数：`3`、`12`、`34` |
| `{name:3}` | 三位（最多六位） |
| `{name:p}` | 一种印法（`p` / `sci` / `si` / `bases` / `plain`，§2.5）：句子和它旁边的标签读同一套 |
| `{name}` 而值是文本 | 原样插入——句子可以点名另一句（`{verdict}`） |

洞的冒号后面收**位数或印法名**，两者都会先试：`{gap:2}` 是位数，`{p:p}` 是印法。一个
p 值句里的数与旁边那一列印出来的字必须一样，否则"0.0002"与"0.0"会在同一屏上打架——所以
印法名并不是第二套写法，是同一个 `format=` 的句子版。

**为什么不是 `+`。** 字符串拼接要求作者记住"先写哪半、再写哪半"，而句子是资产里的一整句：
把数字留在句子里当洞，句子就还能整句替换、整句翻译。洞在**解析之前**填掉，所以解析器
看到的仍是一个字符串，IR、SVG、字体子集都不用知道有这回事——只有诊断的列号会往后挪。

**洞只收一个数或一句话**：拿一列值（§2.10）去填 `{gap}` 会报"是一串值"，缺值会报哪一句
要它，都指在 `$名字` 上。这条不引入任何运行期：`text` 语句里最后还是那一句字面量。

**代价（2026-12-05 量的）。** 数字走 `f64` 进语言，两位小数的写法只有一处（`vars::spell`），
与 `copy::say` 共用；`fst` 的 30 张静帧与改造前逐字节相同。这条路上翻过两次车，见
`LESSONS.md` §149。

### 2.10 序列：一条语句，一列数据

一张柱状图是**一个数据一根柱**。把这件事写成循环，图就成了程序；写成 N 条语句，
图就不是一张图了。所以变量可以装**一列**：

```text
// assets/scenes/evalue/figure.hxs
rect $bar_a $bar_b fill=$bar_fill;
```

```rust
vars.insert("bar_a".into(), Var::Points(feet));       // 28 个点
vars.insert("bar_b".into(), Var::Points(heads));      // 28 个点
vars.insert("bar_fill".into(), Var::Words(fills));    // 28 个颜色名
```

规则只有一条：**一条语句里出现序列，就复制成 N 条**，第 i 条取每列的**第 i 项**，标量
每份都用同一个值（标量扩展，与 APL / numpy / Vega-Lite 的 mark+data 同源）。

- 一条语句里的多条序列必须**等长**，否则报错——不补、不循环。
- 序列与槽位无关：`circle (0,0) r=$n` 给一串半径就是一圈同心圆。这是机制，不是漏洞。
- 展开后的多份留在**同一行**，用 `;` 隔开，所以诊断的行号仍指向作者写的那一行。
- 一列里只有一项，也是序列（不是标量）；写成 `Var::Nums(vec![x])` 与 `Var::Num(x)`
  是两件事。空的序列让整条语句消失——"这份数据没有这种标记"就是零项，不是一条空语句。

**第几份就是 `$i`。** 复制成 N 条时，第 i 条里 `$i` 是 i（从 1 起）；不走复制的语句里
`$i` 是 1。它让"第 i 行在哪儿"能写进文件：

```text
let row_y = $top_y - ( $i - 1 ) * $row_gap for $rows;
```

`$i` 是保留名：场景不能给它定值，`let i = …` 报错。

#### 一行几个值：记录

一行里的几个值属于同一个数据点：一个位点有两条频率、一个名字、一个差、三种颜色。
交成十二列平行序列，等于让场景维护十二个必须对齐的列表，而文件看不出它们属于同一行
——错开一项就是"这一行的颜色画在下一行"，图照样画得出来，只是错了。

所以序列也可以是**记录列**，语句按字段取：

```text
// assets/scenes/fst/figure.hxs
rect ($bar1_x, $row_y) ($( $bar1_x + max( $bar_w * $loci:p1, 1 ) ), $row_y + 10) fill=$loci:bar1;
text ($page_left, $row_y) $loci:name size=15 mono anchor=w color=$loci:name_ink;
```

```rust
let mut row = Record::new();
row.insert("p1".to_string(), Var::Num(locus.p1()));
row.insert("name".to_string(), Var::Text(format!("L{row:02}")));
row.insert("bar1".to_string(), Var::Word(ink::hex(theme::ACCENT)));
vars.insert("loci".to_string(), Var::Records(rows));
```

- `$loci:p1` 是第 i 份语句取第 i 条记录的 `p1`，与一列数时的 `$p1` 同位。冒号属于
  引用，不属于变量名：场景只绑 `loci` 一次。
- 记录**不能整个写进槽**：`$loci` 单独出现报「是一条记录，要写 `$名字:字段`」。
- 字段拼错报在 `$` 上，并列出这一行有哪些字段。十二列的时候，这类错误只会表现为
  "印了邻列的值"，而图仍然画得出来。
- 字段同样能进算式：`$( $bar_w * $loci:p1 )`，与标量一样折成数。
- 字段值仍是 `Var`：数、文字、词、点；一句话的洞照旧由同一个袋子填。
- 字段名与变量名一样只收字母、数字、下划线；`sample.one` 这种带点的键要由场景
  换成无点的名字再进记录。

**整张文案表也是一条记录。** 一条记录不必是多行；把 `copy.*.txt` 整张表当成一条记录
交进去，图就能自己读它要写的字：

```rust
vars.insert("copy".to_string(), Var::Record(copy::table("fst", lang)));
```

```text
text ($( $page_left - 4 ), $head) $copy:heading size=$heading_size ...;
text ($gap_x, $axis_y) $copy:head_gap size=$small anchor=e ...;
```

字段名是键名把 `.` 写成 `_`（`head.gap` → `head_gap`），这是从"键"到"标识符"的唯一
一步转换。这样**静态的字跟着图走**：图题、样本名、列头加一句，只动文案文件。会随拍变的
那几句仍以模板进槽（`$strip`、`$card_head`），但**挑哪一句也不必在 Rust 里**：文案文件的
`say.<阶段>` 一行点名这一拍的五句话（`copy::fields`），场景按名字取、只负责判断这一拍是
哪个阶段。

### 2.11 图层：一份文件，几摞东西

`layer n;` 把此后的图元归到第 n 层，n 从 0 起、一个一个加：

```text
layer 0;   // 轴、网格、标签
layer 1;   // 柱
layer 2;   // 压在柱上的两条规则
```

`Figure::layers()` 按层切出若干 `&[Item]`，调用方**每层出一张 mesh、各给一个深度**。
图只说"哪些笔画是一伙的"，深度是调用方的事——因为谁压在谁上面，取决于这一屏还有
什么别的东西（`evalue` 的三层是 0.2 / 0.4 / 0.6，由场景给）。

约束三条，都是为了不让"层号"和"深度表"对不上：

- 层号必须**连续**：跳过 1 直接写 2 报错。
- 每层**不能是空的**：空层是一个没人画的深度。
- `layer` 只能在**顶层**用，不能写在 `group { … }` 里：一个 group 只有一个变换。

没写 `layer` 的文件只有一层，`layers()` 返回一个切片——语言加这个词之前写的图不受
影响。

### 2.12 字体的数：五个总是绑好的名字

一张图要把一行字"坐在"一条线上，得知道这个 face 的行心离基线多远；要算一格够不够宽，
得知道等宽字一个字符多宽。这些是**字体的数**，不是版面的数——而 `helixsvg` 正是带那张
表的 crate（`font.rs` 读 `assets/fonts/metrics.tsv`，渲染端读的也是它），所以它们**
在每份图里都绑好了**，不用场景往袋里搬：

| 名字 | 是什么 | em |
| --- | --- | --- |
| `$ui_ascent` | UI 字体的 ascent | 1.0 |
| `$ui_half` | UI 字体行心到基线 | 0.4 |
| `$mono_ascent` | 等宽字体的 ascent | 0.935 |
| `$mono_half` | 等宽字体行心到基线 | 0.335 |
| `$mono_advance` | 等宽字一个字符的宽 | 0.6 |

都是 em，乘上这一句的 `size=` 就是像素：

```text
let gutter = $( 5 * $mono_advance * $text + 2 * $gap );
let row_line = $( $top_y - ( $i - 1 ) * $row_gap - $mono_half * $text ) for $count;
```

`let` 不能用这五个名字（第二次定义报错），这是故意的：**一个度量一处定义**，就在渲染端
也读的那张表里。别把 `0.335` 抄进文件——换了字体，抄进去的数不会跟着走，`$mono_half` 会。

`face` 与 `size=` 在同一句上时，`valign=middle` 已经是这个位移，不必自己乘；要让两个
**不同字号**共用一条基线时，才把 `$mono_half * $size` 显式减出来（`fdr` 的二十行、
`phred` 的右栏就是这样）。

## 3. IR

编译产物是一棵扁平的图元列表，坐标是**绝对坐标、y 向上**。渲染端与 SVG 写出端都只认它。
`splits` 是 `layer` 留下的刀口，`Figure::layers()` 据此切出若干切片；SVG 写出端不关心它
（SVG 的叠放顺序就是元素顺序，层只是把同一份顺序切段）。

```text
Figure {
    size: Vec2,               // 包围盒，编译时算出来
    items: Vec<Item>,         // 绘制顺序 = 叠放顺序（画家算法）
    names: BTreeMap<String, Vec2>,
    splits: Vec<usize>,       // `layer` 切出的层边界；空 = 只有一层
}

Item =
    Polyline { pts: Vec<Vec2>, closed: bool, style }
  | Curve    { p0, c1, c2, p1: Vec2, style }
  | Arc      { center: Vec2, r: f32, from: f32, to: f32, style }
  | Rect     { min: Vec2, max: Vec2, radius: f32, style }
  | Circle   { center: Vec2, r: f32, style }
  | Text     { pos: Vec2, anchor: Anchor, text: String, size: f32, color: Color,
               face: Face, rotate: f32 }        // Ui / Mono（`mono` 键）；rotate 是度
  | Math     { pos: Vec2, anchor: Anchor, latex: String, size: f32, color: Color,
               metrics: MathBox, parts: Vec<MathPart> }               // 见下
  | Point    { pos: Vec2, name: String, dot: bool }                        // 不画，除非 dot

MathPart =
  | Glyph  { at, size, face: String, ch: char, color }   // 按自己的基线原点摆
  | Rule   { at, width, thickness, color }               // 分式线、\bar，at 在中心线上
  | Rect   { at, size, color }                           // at 是左下角
  | Path   { cmds, fill, width, color }                  // Move/Line/Quad/Cubic/Close

Style {
    stroke: Option<Color>,
    fill: Option<Color>,
    width: f32,
    dash: Option<(f32, f32)>,
    arrow: Arrow,        // None / Start / End / Both
    cap: Cap,            // Butt / Round
    opacity: f32,
}
```

三条不变量，测试会盯：

1. `size` 是**所有可见图元**的包围盒，`point` 不算。
2. `items` 的顺序就是叠放顺序，没有 z 字段；要压在上面就写在后面。
3. `Text` 与 `Math` 的 `pos` 是**基线上的锚点**，不是包围盒中心；`anchor` 只影响横向。
   `Text` 的 `rotate` 是**绕自己那个盒子的中心**转的度数（逆时针为正），所以转过来的那段
   字仍落在给它那一点上——`anchor=c valign=middle` 时，那一点就是盒子的中心。

`Math` 是**复合项**，不是一堆 `Glyph`。`metrics` 在编译期就算好（宽度、基线到顶、基线到底），
所以下游任何一步都不用再排版就能摆位——包围盒、锚点对齐、`Figure.size` 全都吃它。

`parts` 是同一次排版的第二份输出：**逐项**的坐标与字号，坐标系是公式自己的（原点在基线上的
锚点，y 向上，逻辑像素）。四条规矩：

- **顺序稳定**。同一条 `math` 编译两次，索引一致，教学高亮才敢说"点亮分母"。
- **字形带 `face` 与 `ch`**，不是轮廓。屏上的字形应当走文本管线（着色、抗锯齿、DPI 都归它），
  轮廓是 SVG 写出端的事。`face` 是引擎给的名字（`Main-Regular`、`Math-Italic`、`Size3-Regular`），
  `ch` 已经过数学字母数字的私有码映射——直接拿去喂字体就能拿到同一个字形。
- **规则不是字形**。分式线、`\bar` 的上线是 `Rule`；`\sqrt` 的根号和伸缩括号却是字形
  （`Size*` 字面），只有 `\overbrace` 这种才真的落成 `Path`。
- **`Path` 是唯一需要填充器的形状**。没有它就画不了花括号；渲染端遇到它要么画，要么明说
  画不了，不许留白。

SVG 写出端仍走引擎自己的文档（字形转轮廓，预览文件不含任何外部字体），屏幕上的字形走
`Text2d`。两条路的坐标都来自同一次排版，所以预览和屏幕上位置一致，只有字形的成像方式不同。

## 4. SVG：只做写出端，第一版

SVG 在这套体系里不是渲染通道，是**两种用途的序列化**：给人看（浏览器打开）、给回归测试
比对（文本 diff）。运行期不经过它。

### 4.1 白名单

写出端只产出下面这些，读入端（后续才做）只接受这些：

```text
<svg viewBox="0 -H W H">
<g transform="matrix(a b c d e f)">        <!-- 只在 group 用 -->
<path d="M … L … C … Z" fill stroke stroke-width stroke-dasharray stroke-linecap opacity>
<rect x y width height rx>
<circle cx cy r>
<text x y [transform="rotate(a cx cy)"] font-size text-anchor fill>…</text>
```

### 4.2 y 轴

IR 是 y 向上，SVG 是 y 向下。**翻转只在写出端发生一次**：坐标写成 `(x, -y)`，
`viewBox` 写成 `0 -H W H`，不用 `transform`。读入端取负还原。round-trip 测试专门盯这一条。

**唯一的例外是一段转过来的字**：`rotate=` 写出端写成 `transform="rotate(a cx cy)"`，
角度取反（y 翻过来，转向也跟着反），中轴仍取那个盒子的中心、`y` 取负。这不是第二处翻转，
是同一处翻转的另一个出口：一条 `<text>` 没有"绕哪个点"的语法，只能用 `transform` 说，而
`transform` 里的角度活在 SVG 的坐标系里。

**这是第一处翻转，不是唯一一处。** 公式排版引擎自己还有一套：ratex 的 `DisplayList` 用
em 作单位、**y 向下、基线在布局空间 `y = height` 处**。那套换算必须在 `math` 适配器里
就地做完（换成逻辑像素、y 翻上来、原点挪到基线左端），和 SVG 写出端这次翻转互不相干。
两处分别测，别为了"只翻一次"把它们合并——合并的结果是改一处、另一处悄悄错。

### 4.3 未知即报错

读入端遇到白名单外的标签或属性，**必须报错并指出行号**，不许静默跳过。静默跳过的下一步
就是有人塞进 `<filter>`，然后图上少一块，没人知道为什么。

## 5. 与 Bevy 的接口

### 5.1 谁在什么时候编译

| 场合 | 做法 |
| --- | --- |
| 静态图（图例、示意图、坐标轴） | 编译一次，`Figure` 缓存，随场景重建复用 |
| 参数化图（树随物种数变、格子随样例变） | 每次 `rebuild` 重新编译；坐标来自布局纯函数 |
| 逐拍变化（指针、进度、生长中的树） | **不走文字入口**：在 Rust 里直接构造 `Figure`，交给同一个渲染端 repaint |

判据一句话：**下一拍要改的，不写进字符串**——但可以进 `Figure`。区别在于字符串每拍要
重新词法、语法、查名字，而 `Figure` 只是往 `Vec<Item>` 里推几条。

### 5.2 渲染端

落在 `helixplay-app/src/ink.rs`，一条路径、一个实体：

- 全部几何进**一个顶点色 mesh**：`Mesh2d` + 一个 `MeshMaterial2d<ColorMaterial>`（材质底色
  白，颜色在顶点里）。一张图一次 draw call，没有"每条线一个实体"。
- 三角化自己写，不引 lyon。图形里的形状全是**凸**的（矩形、圆角矩形、圆、环、楔形），
  从一点扇形剖分就是精确解；描边是每段一个四边形，圆头再补两个小圆；曲线按 12 段折线、
  弧按 4° 一段采样。判据：真需要凹多边形那天，再谈三角化器。
- `Text` / `Math` 的**形状**不进 mesh：`Text` 归文本管线（`helixplay-app/src/textgfx.rs`），
  `Math` 只有 `Rule`/`Rect`/`Path` 三种部件进 mesh，字形各自一个 `Text2d`
  （`helixplay-app/src/mathgfx.rs`）。这批实体按公式一次成型，不逐帧重搭——公式是按拍不变
  的东西，变的场景自己重建。
- 更新只换资产：`ink::repaint` 就地覆盖已有 mesh，不为每一拍新建 handle，实体也不增不减。
  谁在什么时候重画由场景自己记（`taxonomy::Drawn` 存着上次画过的 tick）。

### 5.3 与过程式绘制的关系

- `helixsvg`（文字入口）：声明式，写字符串，编译成 `Figure`。适合"形状一次定型"的东西。
- `ink`（过程式入口）：在 Rust 里推 `Item`，同一个渲染端。适合逐拍变化的几何——`taxonomy`
  的树就是每拍重算一遍再 repaint。

两者产出同一套 `Item`，所以渲染端只有一条路径。**现在还缺第三件**：`paint` 那套笔
（`line()` / `arc()` / `arrow()` 直接调用）是 `ink` 的糖，等有第二屏真的嫌 `Item` 啰嗦再写。

### 5.3.1 场景的图：`assets/scenes/<场景>/figure.hxs`

一个场景的**整张画**，现在是 `helixplay-app/src/scene_figure.rs` 里的**一行登记 + 一个文件**：

```text
assets/scenes/evalue/figure.hxs     // 整屏：版面（3:2、居中、沟槽）、轴、十的每一级、分数行、
                                    //   两个轴名、柱、两条规则、骑在观测竖线上的标签
assets/scenes/spectrum/figure.hxs   // 轴、网格、十倍列编号、轴名、柱、六条标记
assets/scenes/phred/figure.hxs      // 两行标签、每一格、格底的短横、四条轨道、四条概率条
assets/scenes/fst/figure.hxs        // 整屏：图题、频率尺、十二行的条与斜线、游标带、卡、账、页脚
assets/scenes/fdr/figure.hxs        // 整屏：二十行、对数轴、两条竖门槛、升线、收下的块、下方三行
assets/scenes/codon/figure.hxs      // 整屏：四圈的半径与每一格的两个角、八十四块、每块的字与转向、左侧色标
assets/scenes/edit/figure.hxs       // 整屏：格的边长与起笔、光标框、回溯圈、候选线与路径、两行结果
```

七行都在各自的 `assets/scenes/<场景>/` 里；场景的代码在 `src/scene/<场景>.rs`，
不搬位置（见 `ARCHITECTURE.md` §4 末"一屏的东西放哪儿"）。

- 场景在 `build` 里调 `scene_figure::draw(ctx, "evalue", &vars, marker, &depths)`，拿回编译
  好的 `Figure`：`figure.names` 里是文件用 `point name=` 定下的地标。
- **一层一张 mesh**，`depths` 一层给一个：`evalue` 是 `[0.2, 0.4, 0.6]`（框在柱下、规则在
  柱上），`spectrum` 是 `[0.2, 0.4]`，`phred` 是 `[0.2, 0.4]`（轨道与细线在格与条之下）。文件说"哪些笔画是一伙的"（§2.11），深度是场景的，
  因为谁压在谁上面取决于这一屏还有什么。
- **数据走序列**（§2.10）：柱是 `rect … fill=$bars:fill;` 一条语句，场景给一列记录（每根
  柱的原始数与颜色；到多高是图里的 `log10`）。柱子跟着旋钮变，不是"因为会变所以写进 Rust"：
  有逐拍状态的屏在 `sync` 里按指纹 `scene_figure::rebind`（`ink::repaint_of`），**没有逐拍
  状态的屏连这一步都不需要**——`revision` 一变外壳就整个重建、`build` 把文件重编一遍
  （`evalue`、`spectrum`）。
- **整张图每拍重编也行**：`fst` 把 `0..timeline_len` 每拍编译一次交给 `scene_reel`（`Still::of`），
  播放只是取第 t 张。没有实体要挪、没有槽位要记，第 t 拍因此不会继承第 t − 1 拍的任何东西。
  代价是每拍的图元要一样多（`Still` 按顺序摆），所以会长的列表仍要换成"零项 = 这条语句
  不存在"的写法（§2.10）。
- **版面也可以在图里**：`scene_figure::page` 把页的十二个数交给文件（§2.9.1），文件用
  `let` 把它们化成列与行。`fst` / `phred` / `fdr` / `evalue` / `edit` 走的都是这条路——它们的
  `figure.hxs` 里没有一个来自场景的坐标，场景只交这一拍的事实。其余屏仍是"场景算坐标、
  文件说画在哪"（§2.9），两种都可以，区别是谁承担那几行算术。
- **图算不了的不多了。** 算术里有 `ln` / `log10` / `exp`（§2.9.1），所以"这根柱到多高"、
  "这个 p 落在轴的哪儿"都是文件自己的 `log10`；场景只交原始数与轴的两端 `$log_min` /
  `$log_span`（`LESSONS.md` §180）。**排序**仍留在场景：语言没有比较，而一屏的行序是数据
  的事。**字体不在这张单子上**：`helixsvg` 就是带 `metrics.tsv` 的 crate，`$ui_ascent` /
  `$ui_half` / `$mono_half` / `$mono_advance` 在每份图里都绑好（§2.12），场景一个字体数
  都不用交。
- 变量由场景从布局算（§2.9）。文件里读到的不是魔法常数，而是 `$base`、`$gy`、`$bar_a`
  这样的名字——一张图因此既能跟窗口大小走，也能跟语言走（`$axis_name` 是那句话本身）。
- `scene_figure::compile` **出错就 panic**，消息带 `assets/scenes/evalue/figure.hxs:12:7`：
  文件在二进制里，任何错都是作者跑之前就能看到的错，没有"屏上少一块"这种状态。
- 一层可以**只有字**（`fst` 就是）：`draw` 见这一层建不出顶点就不给实体，`rebind` 反过来
  按层号查实体而不是按序 zip——空 mesh 会让渲染器每次加载都警告一遍。
- 材质必须 `AlphaMode2d::Blend`。`ColorMaterial::from_color(WHITE)` 是不透明的，会把每个
  颜色的 alpha 抹成 1——18% 的网格线会变成实线（`LESSONS.md` §137）。

**什么还留在场景里，以及为什么。** 只有两样：**这一拍的事实**（哪几行走到了、数据是几、
哪句话）和**不该进图的那几个字**——面板上的读数、会被别的东西压住的地标。颜色也在场景：
语言没有条件，"数过的用 accent"这种选择只能由会判断的那一边做（§2.9.1）。前提是"这句话得能写成
DSL 的字符串"，而 DSL 的字符串**不带引号转义**：一句中文里要是有一个 `"`，它就得留在场景
（`fst` 的旁白因此把 `"分成两群"` 改成了 `「分成两群」`，全仓其它文案本来就是这个写法）。

**算出来的颜色以 `#rrggbbaa` 进文件。** 语言的调色板名是给"这个颜色叫什么"用的；`phred`
的每一格是**碱基色按比例混进底色**（未读到 0.10、已读入 0.30），那是颜色上的算术，DSL 不
做，于是场景把 `mix` 的结果写成 8 位十六进制交给文件，文件只管画在哪儿、多大。代价是这道
量化：混出来的 f32 落到 8 位，整帧有 1% 左右的像素动 1–2 级（验收时量过，见 `LESSONS.md`
§139），肉眼不可见，但"逐字节相同"这条验收从此只对**调色板名**画出来的图成立。

### 5.4 文字怎么落在它的基线上

`Text` 的 `pos` 是**基线上的锚点**，而两家渲染端都知道自己的基线在盒子的哪里：

- **SVG**：浏览器默认 `dominant-baseline: alphabetic`，写 `<text y=-pos.y>` 就对了，
  什么都不用补。
- **Bevy**：`Text2d` 只有九宫格锚，没有基线锚。行盒高是 `1.2 em`，字面的
  ascent/descent 被居中放进去，所以基线在盒顶往下

  ```text
  baseline = ascent + (1.2 − ascent − descent) / 2      // em，ascent/descent 取 hhea
  ```

  拿这个数当 `Transform.y` 的补量（`Anchor::TOP_LEFT`，`y = 基线 + baseline × 字号`）。

实测（50 px，`F`，物理像素 ÷ 1.75 ÷ 50，最后一位是取整）：正文 0.994、等宽 0.937、
`Main-Regular` 0.914、`Math-Italic` 0.846；规则给出的对应值是 1.000 / 0.935 / 0.916 / 0.850。
**按字面各算各的**——0.916 与 0.850 差 0.066 em，
一行里混了斜体变量与正体数字就看得出来。`math` 因此按 `MathPart::Glyph` 的 `face` 查
`helixsvg::math::vertical`，不再有一个家族的常数。正文的 `hhea` 就在
`assets/fonts/metrics.tsv`（`ascent` / `descent` 两行，`font::ascent()/descent()` 读它）；
等宽那套是 Bevy 自带的 Fira Mono 子集，表里没有，用到时补一行或按上表的 0.935。
推导与量法见 `LESSONS.md` §62。

规则和字宽一起落在 `app/src/textgfx.rs`，那是上屏文字唯一的入口：

| 要什么 | 用法 |
| --- | --- |
| 一段文字落在某条基线上 | `Run::new(text, Face, size, color).draw(ctx, at, Anchor, extra)` |
| 每拍改字/改位置 | `textgfx::place(&mut transform, text, Face, at, Anchor, size)` |
| 一行里两种字号共用基线 | 先 `baseline_of_middle(row_centre, face, size)`，两者都按它摆 |
| 右端对齐、算宽度 | `textgfx::width(text, Face, size)` |
| 字号要"装进格子里" | 同上：`(cell − pad) / width(样例串, Mono, 1.0)` |

`Face` 只有 `Ui` 与 `Mono` 两种，各自带自己的 `hhea` 与步进（等宽是 0.6 em 一格），
所以"这个串多宽""基线在盒顶下多少"永远由字面回答，不是由格子比例猜。

**先建成空串、`sync` 里再填字的实体，填完必须再 `place` 一次。** 这类实体占多数（表格
里的数值、账本右侧的数字都这么来），而 `origin` 量的是**当下的字符串**：空串是 0 宽，
右对齐的数值会从列上整整掉出去一个串宽，居中则只落对一半。`dispersion` 因此给每个
`Part` 一个 `seat()`，`draw` 与 `sync` 问同一处要坐标，两拍落在同一个点上。

已迁两屏：`nj` 的距离矩阵（五字符的 `0.125` 按 `cell × 0.42` 定字号时横跨 58 px，而格子
只有 54 px，两个相邻数字直接叠印；现在字号由 `width` 反推，行标题与数值共用
`row_baseline`）与 `dispersion`（表格一行一个基线；账本三行是**公式**，与右侧数值同在
一条基线上——`mathgfx` 原先按包围盒中心摆，与 `Item::Math` 的"`pos` 是基线"不合，同一条
公式在 `hxs` 预览与屏幕上差半个盒子，现已改成基线）。2026-12-05 核过：51 个场景文件里 46 个
已走 `textgfx`，直接 `Text2d::new` 只剩 13 处（`splice` 6、`codon` 4、`cluster` 1，加两眼
入口），且都不与别的字排在同一行。新写的东西一律走 `textgfx`。

**不设 `anchor=baseline|box` 的过渡开关**：留着就一定会有人用，然后同一屏里两种锚混着摆。
`math` 那边也不需要开关——部件按字面各算各的，`at` 就是基线（与 IR 一致）。
剩下那 13 处 `Text2d` 是"单独按中心摆、不参与同行混排"的已定例外，别当成欠账（§8-3 有清单）。

## 6. 错误与诊断

```text
tree.hxs:3:14  未知的键 `thickk`，是不是 `thick`？
tree.hxs:7:5   未知的语句 `node`。文字请用 `text <位置> "…" anchor=…;`
tree.hxs:9:1   `line` 至少需要两个坐标，这里只有 1 个
tree.hxs:12:1  样式 `leaf` 引用了自己
tree.hxs:15:1  公式第 12 字节：`\frac` 缺第二个参数
tree.hxs:16:1  公式里不许改字号：`\Huge`。字号请用 `size=` 给
```

规则：

- 每个错误带**行列号**，指向出问题的那个 token，不是整行。
- 文件名由**调用方**加（`hxs` 加、库的 `Diag` 不加），所以库能编一段没落到磁盘上的字符串。
- 未知的键/语句给出**最近邻居**（编辑距离 ≤2 才算）。
- 解析器的目标是"一次报出所有能报的错"，不是第一个就停——写图的时候没人愿意改一处跑一次。

## 7. 测试

| 层 | 测什么 | 在哪 |
| --- | --- | --- |
| 语法 / 语义 | 文本 → IR：命名点、样式优先级、作用域、键的报错 | `crates/helixsvg/tests/dsl.rs` |
| 数学 | 公式 → 包围盒、基线、盒子外的命令被拒 | 同上 |
| 公式的部件 | 上下标降半行、分式线在中间、每个字形不出盒、变量斜体算符正体、`\sqrt` 是字形而 `\overbrace` 是轮廓、字面名能查到字体文件 | `crates/helixsvg/tests/math.rs` |
| 命令行 | `-o` 是文件还是目录（单测）；批量里一个失败不影响其余、`-s` 只配一个输入、`-o *.html` 出一页（跑真二进制） | `src/bin/hxs.rs` 的 `tests` + `tests/cli.rs` |
| 三角化 | 一条线四顶点、虚线留缺口、点全在半径内、空图零索引 | `helixplay-app/src/ink.rs` 的 `tests` |
| 序列化 | IR → SVG，与入库文件**逐字节**比对；`figures/` 与 `golden/` 两个集合必须相等 | `tests/golden.rs` + `tests/golden/*.svg` |
| 往返 | `svg(ir)` → 读入 → `ir'`，断言相等（浮点容差 1e-3） | `tests/roundtrip.rs`（读入端落地后） |
| 视觉 | 画出来像不像 | `hxs` 出 HTML，浏览器看；Bevy 里是最终权威 |

**全部不需要 GPU。** 这是分两半最大的回报：改一条语法，`cargo test` 就能判断对不对。

### 7.1 命令行 `hxs`

```text
hxs figures/tree.hxs                  # 就地写 figures/tree.svg
hxs figures/tree.hxs -o out/tree.html -H
hxs figures/*.hxs -o out              # 每个输入一个文件，目录自动建
hxs figures/tree.hxs -s > tree.svg    # 写到标准输出，只配一个输入
```

- `-o` 的路径带 `.svg` / `.html` 扩展名就当文件，否则当目录——`hxs *.hxs -o out` 因此
  不必再要一个"这是目录"的开关。
- 批量里某个文件编译失败时，其余照常编完，退出码非零，诊断带文件名前缀。这条与 `-s` 只配
  一个输入、`-o *.html` 出一页，都由 `tests/cli.rs` 跑**真二进制**盯着：`src/bin/hxs.rs`
  自己的单测只看得到 `destination()`。
- 基准文件就是它自己的输出：`hxs figures/tree.hxs -o tests/golden/tree.svg` 出基准，
  `cargo test -p helixsvg` 比对。两张样例分工写在 `tests/golden.rs` 顶上（`tree` 管布局、
  `primer` 管写出端），`figures/` 与 `golden/` 两个集合必须相等。
- `--html` 的页面底色取自调色板的 `bg`，不写死十六进制——换主题时预览跟着换。

## 8. 分阶段

1. ~~crate 骨架 + IR + 解析器 + SVG 写出端~~ **已完成**。`cargo run -p helixsvg --bin hxs
   -- crates/helixsvg/figures/tree.hxs shots/fig/tree.html -H`，浏览器打开就是验收。
   y 轴、颜色、包围盒三件事已经钉住；基线在 §5.4，两家渲染端各按字面补自己的补量。
2. ~~`math` 接排版引擎~~ **已完成**：宽度、ascent、descent 与 `parts`（逐项字形、线、框、
   轮廓）都出自同一次排版，盒子外命令（`\color` `\Huge` `\\`）在编译期报错。
3. **渲染端**：~~`Figure` → `Mesh2d`~~ **已通**（`app/src/ink.rs`，`taxonomy` 的枝条、点、环、
   括线已迁过去）。~~`Math.parts`~~ 也接了：`app/src/mathgfx.rs` 把部件铺成"一个顶点色 mesh
   ＋ 每个字形一个 `Text2d`"，`dispersion` 的账本行是第一个客户。~~`Text` 的基线锚~~
   **已通**：`app/src/textgfx.rs` 是唯一入口，`nj` 与 `dispersion` 两屏先迁（§5.4），
   2026-12-05 核过全仓：51 个场景文件里 46 个已走 `textgfx`，`Text2d::new` 只剩 13 处
   （`splice` 6 处表格格与列头、`codon` 4 处色键的字、`cluster` 1 处竖排轴名，
   另两处是 `textgfx` / `mathgfx` 自己的入口），"逐屏换过去"这条基本结清。
   2026-12-05 起**第一个纯图屏接上了图元**：`codon` 的轮盘是 109 个 `Item::Wedge` 拼成的
   一张 `Figure`，`ink` 填它；八十四块上的字 2026-12-06 也进了图（`rotate=`，§2.9）。这条路的判据与代价
   见 `LESSONS.md` §135；下一批候选是 `poa` 的 DAG 与 `digest` 的括号。
4. ~~树的布局~~ **矩形那半已通**：`src/newick.rs` 读 Newick、`src/tree.rs` 出坐标，接在
   `tree` 语句上（`figures/tree.hxs` 就是例子）。`phylogram` 与 `cladogram` 两种 `mode`
   共用一个布局。还欠：tidy-tree（不规则的叶距）、chronogram（时间轴等距刻度）——两者都等
   真有图要画再做。**`nj` / `tree` 两屏不改由它算**，这是想过之后放弃的（`nj` 中途是一片森林，
   `tree` 屏的节点 `x` 是后代叶的均值）：`tree.rs` 服务写死的图，不是动画屏，判据在
   `HANDOFF.md` §1.0，别当欠账。
5. **SVG 读入端**：等真有"外来 SVG"要吃的场合再做，在那之前只写不读。

代码位置：`crates/helixsvg/src/{parse,compile,ir,math,newick,tree,svg}.rs`，命令行在
`src/bin/hxs.rs`。规矩是 `parse` 只认 token、`compile` 只认 AST 与样式、`ir` 不含逻辑、
`svg` 是 IR 的一个出口。`math.rs` 是唯一知道排版引擎存在的地方，换引擎只改它；
`newick.rs` 只认格式、`tree.rs` 只算坐标，两者都不画。

## 9. 还没定的

每条都带触发条件：**等哪张图、哪一屏真的要用到，才谈得上做**。写不出这个条件的不属于
这一节——它要么已经作为规则写进正文（后缀 `.hxs`、调色板两份 + 对照测试、基线不设开关），
要么就是没人要的愿望，两者都不该混进来让"待定"变成愿望清单。

- **`Path` 没有填充器**：`\overbrace`、`\cases` 的大括号是轮廓，`ink` 只会画凸形状，遇到
  这种部件现在只能明说画不了。真要用到那天，才谈"描边转填充"或引入三角化。
- **`math` 能不能被引用**：`math eq1 "…";` 之后别的语句能不能取它的锚点（树与公式联动
  会用到）。要，就得先定"名字空间不分种类"这条规则。
- **正文与公式混排**：现在拆成两条语句、坐标各自给。真要"半径 r 的圆"这种，得有一条
  `row` 语句按顺序横排若干盒子，那时才有统一的行盒。
- **`arrow` 的 tip 形状**：现在只留内置一种（实心三角）。要不要再要一档"细箭头"？
- **`text` 换行**：暂不支持，一条 `text` 一行。多行拆多条。
- **`line` 的折角**：`cap=round` 只管端头，折角现在按 miter 处理。要不要 `join=`？
- **包围盒与 clip**：图超出 `size` 时现在不裁；渲染端按 `size` 摆位，超出部分自己溢出。
  是否要 `clip`，等出现第一张溢出的图再定。
