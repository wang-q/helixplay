# HelixPlay

把生物信息学的经典算法**一格一格地放给你看**：先看表怎么被填满，再看结果怎么被回走。

按 `G` 打开画廊选场景，教学顺序是先基础、再算法：

- **遗传密码**：NHGRI 那张密码子轮。四层同心环依次读第一、第二、第三个碱基，最外圈落到
  氨基酸——同一个氨基酸的相邻密码子合成一块，所以 `Leu`、`Ser`、`Arg`、`Stop` 各出现两次；
  播放键就是读码顺序，一圈一圈点亮。点任意扇区可以直接换密码子，右上角摊开整张氨基酸卡片：
  三字母与中文名、化学性质、侧链类别、分子式、分子量、等电点、极性、体积、组成、必需性。
- **动态编程**：在 4×3 的最小表上把"子问题 / 转移 / 顺序"三条讲一遍。每一步的旁白直接由
  轨迹算出（三个候选值、选了谁、为什么），不是手写的字幕。
- **编辑距离**：单位代价（插入、删除、替换各记 1）。表格显示代价而不是得分，右下角就是距离，
  结束时给出替换 / 删除 / 插入的计数。
- **序列比对**：Needleman–Wunsch（全局）与 Smith–Waterman（局部）。每一格显示得分，
  当前格的三个候选来源（对角 / 上 / 左）用箭头标出，右上角实时显示当前最高分、一致度、
  匹配/错配/空位。回溯阶段逐格揭示路径与最终对齐结果。
- **系统发生树**：UPGMA 聚类。左边是距离矩阵热力图，每次合并后矩阵缩小一格；右边是
  树在长高；当前合并的一对被高亮，右侧显示合并距离与节点高度。

基础场景就是讲义里逐格填的那张表（`ABBA → ACA`）：右下角的 `2` 是距离，
回溯出来的编辑序列是 `A - C A`：

![动态编程：填完并回溯](docs/img/dp.jpg)

密码子轮取自 NHGRI 的遗传密码图（`docs/REFERENCE.md` 有出处）。这里读的是 `AUG`：
内圈 `A`、中圈 `U`、外圈 `G`，最外圈落到 `Met`——它同时是起始密码子：

![遗传密码：AUG 读作甲硫氨酸](docs/img/codon-wheel.png)

按 `G` 打开左侧画廊抽屉：分类、场景一行一条，选中行左侧有青色竖条，底部预览
"正在播放 / 名称 / 一句说明"。↑↓ 选择、Enter 打开，鼠标悬停即选中、点击直接进：

![画廊](docs/img/gallery.jpg)

![序列比对：填表阶段](docs/img/align.jpg)

填满之后逐格回溯，把路径重新走一遍，并在表格下方拼出对齐结果：

![序列比对：回溯阶段](docs/img/align-done.jpg)

![系统发生树](docs/img/tree.jpg)

## 运行

```bash
cargo run -p helixplay-app                              # 全屏
cargo run -p helixplay-app -- --windowed                 # 窗口
cargo run -p helixplay-app -- --scene tree --windowed    # 直接打开树场景
```

命令行参数：

| 参数 | 说明 |
| --- | --- |
| `--scene codon\|dp\|edit\|align\|tree` | 打开哪个场景 |
| `--gallery` | 启动就打开画廊（截图用） |
| `--example <id>` | 内置样例 id（见下）；`--example AUG` 或任何三联体直接读那个密码子 |
| `--mode global\|local` | 比对递推式（树场景忽略） |
| `--distance p\|jc` | 树的距离模型：p 距离或 Jukes–Cantor 修正 |
| `--lang zh\|en` | 界面语言 |
| `--tick N` | 冻结在第 N 个状态（用于截图；超过末尾会被夹到末态） |
| `--windowed` | 窗口模式 |
| `--width / --height` | 窗口尺寸（逻辑像素），截图时有用 |
| `--screenshot <path>` | 截一帧 PNG 后退出 |
| `--help-card` | 启动就打开帮助卡 |
| `--no-hud` | 启动就隐藏 HUD，只留画面（等于按了 Tab） |
| `--figure 2d\|3d` | 密码子卡片的图：平面结构式（默认）或三维模型 |

## 键盘

顺序与帮助卡一致：指针手势、播放、开关、系统键、Esc。

| 键 | 作用 |
| --- | --- |
| 鼠标左键 | 密码子场景：点哪一圈就改哪一位碱基，直接得到新密码子 |
| 空格 | 播放 / 暂停 |
| ← / → | 后退 / 前进一步 |
| Shift + ← / → | 跳 10 步 |
| ↑ / ↓ | 调慢 / 调快 |
| R | 从头重播 |
| G | 打开 / 关闭画廊（↑↓ 选择，Enter 打开） |
| E | 换下一个样例；密码子场景里是下一个三联体 |
| M | 切换比对模式（全局 / 局部）或距离模型（p / JC） |
| I | 密码子卡片：平面结构式 ⇄ 三维模型 |
| L | 中英切换 |
| H | 打开 / 关闭帮助 |
| Tab | 隐藏 / 显示整个 HUD（画面继续跑，方便干净截图） |
| F11 | 全屏 / 窗口 |
| F12 | 截图，存成工作目录下的 `helixplay-screenshot.png` |
| Esc | 先关面板（帮助卡、画廊）；都没开时退出程序 |

## 内置样例

| id | 场景 | 内容 |
| --- | --- | --- |
| 任意三联体 | 遗传密码 | `--example AUG`、`--example uaa` 都行；DNA 拼法 `ATG` 同样接受 |
| `dp-lecture` | 动态编程 | `ABBA` vs `ACA`，讲义里逐格填的那张表（距离 2） |
| `dp-tiny` | 动态编程 | `AC` vs `GC`，3×3，最小可读表 |
| `edit-dna` | 编辑距离 | `GATTACA` vs `GCATGCA`，三次替换，距离 3 |
| `edit-words` | 编辑距离 | `kitten` vs `sitting`，两次替换 + 一次插入，距离 3 |
| `dna-global` | 比对 | `GATTACA` vs `GCATGCA`，经典短例 |
| `dna-local` | 比对 | 两条 read 共享一段 `ACGT` 核心 |
| `protein` | 比对 | `HEAGAWGHEE` vs `PAWHEAE`（Durbin 书里的例子） |
| `dna-long` | 比对 | 21×20，用来看密集表格下的可读性 |
| `apes` | 树 | 四种人科序列，12 个位点 |
| `strains` | 树 | 六个菌株，16 个位点 |

## 离线工具

不需要窗口也能看到同一条轨迹，用来核对算法改动：

```bash
cargo run -p helixplay-utils -- examples                      # 列出样例
cargo run -p helixplay-utils -- codon AUG                     # 一个密码子的读法
cargo run -p helixplay-utils -- codon --all                   # 64 个，按轮盘顺序
cargo run -p helixplay-utils -- align --example dna-global     # 得分表 + 对齐结果
cargo run -p helixplay-utils -- align --example dna-local --mode local --steps
cargo run -p helixplay-utils -- edit --example edit-words       # 代价表 + 操作计数
cargo run -p helixplay-utils -- pair GATTACA GCATGCA           # 临时比对两条序列
cargo run -p helixplay-utils -- tree --example apes             # 距离矩阵 + 合并顺序
```

`--steps` 会按填充顺序列出每一格：坐标、得分、来自哪一格、三个候选值。它和画面里的
箭头是同一份数据。

## 网页版

浏览器需要支持 WebGPU（Chrome / Edge 113+、Safari 26+、Firefox 141+）。没有
`navigator.gpu` 的页面会直接提示，不会去下载 wasm。

```bash
cargo install trunk                     # 只需一次
powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1 -Release
```

产物在 `dist-web/`（wasm 36 MB，gzip 后 11 MB），进入该目录双击 `serve.cmd` 即可
（`file://` 不能加载 wasm）。开发时直接 `trunk serve` 有热重载。

`web` 特性 = `bevy/web` + `bevy/webgpu`，和 starwhirl 同一套走法。Bevy **只能编译
一个 web 后端**，所以不要再叠加 `bevy/webgl2`——那等于白编译一份用不上的代码，
而且没有运行时回退。详见 `docs/ARCHITECTURE.md` §9。

## 测试

```bash
cargo test --workspace        # 算法 + 布局 + 文案 + 着色器校验，全部不需要 GPU
cargo run -p helixplay-app -- --screenshot shots/a.png --tick 45 --scene align
```

改了界面文案（新增汉字或符号）后要重跑字体子集：

```bash
python tools/make_font_subset.py
```

## 目录

```text
crates/helixplay-core/   纯算法：序列、打分、比对、距离、聚类、内置样例
crates/helixplay-app/    Bevy 2D 视图、HUD、输入、回放
crates/helixplay-utils/  离线工具：轨迹转文本
web/                     Trunk 的网页壳（canvas、引导、静态服务器）
assets/fonts/            内嵌的 Noto Sans SC 子集
assets/amino-acids/      20 种氨基酸的平面结构式与三维模型（编译时内嵌）
docs/                    架构、状态、教学正文与文档图
tools/                   字体子集、网页打包脚本
```

文档分工：

| 文件 | 内容 |
| --- | --- |
| [`docs/BASICS.md`](docs/BASICS.md) | 基础正文：编辑距离、动态编程、怎么过渡到打分比对 |
| [`docs/REFERENCE.md`](docs/REFERENCE.md) | 参考文献清单：讲义站点、章节到场景的映射、引用键 |
| [`docs/AMINO-ACIDS.md`](docs/AMINO-ACIDS.md) | 从 Flash 课件里解出来的 20 种氨基酸数值与 17 套密码表 |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | 架构决策、时间轴语义、扩展清单 |
| [`docs/HANDOFF.md`](docs/HANDOFF.md) | 当前状态、剩余空白与下一轮优先级（接手先读这篇） |
| [`docs/STATUS.md`](docs/STATUS.md) | 第一波交付快照：有什么、验到什么程度、故意没做的 |
| [`docs/LESSONS.md`](docs/LESSONS.md) | 工程教训：踩过的坑、验收判据、别再这么改 |
| [`AGENTS.md`](AGENTS.md) | 仓库工作准则 |

## 许可

MIT。字体为 Noto Sans SC 子集（SIL OFL 1.1）。
