window.GALLERY = {
 "sections": [
  {
   "key": "GeneticCode",
   "zh": "遗传密码子",
   "en": "Genetic code"
  },
  {
   "key": "Basics",
   "zh": "基础",
   "en": "Basics"
  },
  {
   "key": "Pairwise",
   "zh": "双序列比对",
   "en": "Pairwise alignment"
  },
  {
   "key": "Mapping",
   "zh": "图谱与重排",
   "en": "Graphs & rearrangement"
  },
  {
   "key": "Phylogeny",
   "zh": "距离、树与聚类",
   "en": "Distances, trees & clustering"
  },
  {
   "key": "Multiple",
   "zh": "多序列与结构",
   "en": "Multiple sequences & structure"
  },
  {
   "key": "Survey",
   "zh": "基因组调查",
   "en": "Genome survey"
  },
  {
   "key": "Probability",
   "zh": "概率模型",
   "en": "Probability models"
  },
  {
   "key": "Variation",
   "zh": "变异与个体",
   "en": "Variation & individuals"
  },
  {
   "key": "Population",
   "zh": "进化与群体",
   "en": "Evolution & populations"
  }
 ],
 "scenes": [
  {
   "id": "codon",
   "category": "GeneticCode",
   "aliases": [
    "codon",
    "genetic-code",
    "code"
   ],
   "thumbTick": 0,
   "frames": 1,
   "marks": [
    {
     "at": 0,
     "zh": "读码",
     "en": "Read"
    }
   ],
   "zh": {
    "name": "遗传密码",
    "subtitle": "遗传密码 · 四个圈一个码",
    "tagline": "三个碱基决定一个氨基酸：从内圈读到外圈",
    "handout": [
     "本节不计算，只查表：三个碱基有 64 种组合，其中 61 个编码氨基酸、3 个为终止；两个碱基只有 16 种，不足以编码 20 种氨基酸。颜色按侧链性质划分，左侧色标即图例。",
     "暖色扇区为当前密码子。同一氨基酸常由多个密码子编码，第三位改变往往仍编码同一氨基酸：AUU 与 AUC 均为 Ile；AUG 为 Met，换成 AUA 则为 Ile。"
    ]
   },
   "en": {
    "name": "Genetic code",
    "subtitle": "Genetic code · one codon, four rings",
    "tagline": "Three bases pick one amino acid: read inwards out",
    "handout": [
     "This screen computes nothing, it looks things up: three bases give 64 triplets, 61 of them coding and 3 stop; two bases give only 16, too few for 20 amino acids. Colours follow side-chain class, and the strip on the left is the legend.",
     "The warm sector is the current codon. One amino acid is often encoded by several codons, and a change in the third base frequently keeps it: AUU and AUC are both Ile, while AUG is Met and AUA is Ile."
    ]
   }
  },
  {
   "id": "frames",
   "category": "GeneticCode",
   "aliases": [
    "frames",
    "frame",
    "orf",
    "reading"
   ],
   "thumbTick": 0,
   "frames": 1,
   "marks": [
    {
     "at": 0,
     "zh": "读码",
     "en": "Read"
    }
   ],
   "zh": {
    "name": "六种读框",
    "subtitle": "读框 · 同一段 DNA 六种读法",
    "tagline": "挪一个碱基，读出来的蛋白全变",
    "handout": [
     "上一节只说明一个三联体编码什么，未说明从哪里开始切分。DNA 没有标点：同一条链从第 1、2、3 个碱基起都可读，反向链另有三种，共六种读框。",
     "六行上下对齐，同一列是同一个碱基：变化的是切分位置，不是字母。多数读框很快遇到终止密码子，或根本没有起始密码子，读出的是一串短肽而非完整蛋白。",
     "暖色圈出的一行从起始密码子读到终止密码子；其余读框中，有的在第 4 个密码子即遇 TGA，有的连 ATG 也没有。把同一段序列改写为反向链（按 E 切换样例），圈出的行会移到另一处。"
    ]
   },
   "en": {
    "name": "Six reading frames",
    "subtitle": "Frames · six ways to read",
    "tagline": "Move one base and the protein is gone",
    "handout": [
     "The previous screen said what a triplet encodes, not where the reading starts. DNA has no punctuation: one strand can be read from base 1, 2 or 3, the reverse strand adds three more, and that is six frames.",
     "The six rows are aligned so a column is one base: what changes is the cut, not the letters. Most frames hit a stop codon quickly or have no start at all, and yield a short peptide rather than a protein.",
     "The warm row runs from a start codon to a stop; other frames hit TGA by the fourth codon, or have no ATG at all. Rewrite the same stretch as the reverse strand, the second example, and the marked row moves."
    ]
   }
  },
  {
   "id": "magic",
   "category": "GeneticCode",
   "aliases": [
    "magic",
    "twenty",
    "history"
   ],
   "thumbTick": 3,
   "frames": 7,
   "marks": [
    {
     "at": 0,
     "zh": "计数",
     "en": "Count"
    },
    {
     "at": 5,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "密码的由来",
    "subtitle": "密码史 · 三次推导一次实验",
    "tagline": "64 个三联体对应 20 个氨基酸：1953 至 1961 年的理论推导",
    "handout": [
     "1953 年只确定了两端：DNA 有 4 种碱基，蛋白质有 20 种氨基酸，中间的对应关系是空白。一个碱基 4 种、两个 16 种，都不足以编码 20 种；三个 64 种才够。",
     "DNA 上没有标点，三联体一个挨一个。要让读法唯一，任意两个码字相连时，跨界那三个不能又是码字。AAA、CCC、GGG、UUU 自连即失效；余下 60 个每三个互为移位，分 20 组各取一个。",
     "三次独立的理论构造都得到 20，看似巧合。但 poly-U 只测出苯丙氨酸，而理论恰好把 UUU 排除掉了。真实密码表几乎用满 64 格：几个码字对应同一氨基酸，错一个碱基常常还是它。"
    ]
   },
   "en": {
    "name": "Origin of the code",
    "subtitle": "Three twenties, one test",
    "tagline": "Sixty-four triplets for twenty acids: the theory of 1953 to 1961",
    "handout": [
     "In 1953 only the two ends were known: four bases in DNA, twenty amino acids in protein, nothing in between. One base gives 4 combinations and two give 16, neither enough for 20; three give 64, which is.",
     "DNA carries no punctuation; triplets sit side by side. For reading to be unique, no two codewords may be joined so that a triplet across the seam is itself a codeword. AAA, CCC, GGG and UUU fail on themselves; the remaining 60 fall into 20 shift classes, one codeword each.",
     "Three independent constructions landed on 20, which looks like no coincidence. But poly-U reads as phenylalanine, and the theory had just excluded UUU. The real table uses nearly all 64: several codons per amino acid, so one wrong base often still gives it."
    ]
   }
  },
  {
   "id": "change",
   "category": "Basics",
   "aliases": [
    "change",
    "coins",
    "coin-change"
   ],
   "thumbTick": 6,
   "frames": 13,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 11,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "找零问题",
    "subtitle": "找零问题 · 逐金额递推",
    "tagline": "每个金额只算一次：一维动态规划",
    "handout": [
     "面额 1、3、5 不限量，凑出 10 最少几枚？f(n) 是凑出 n 的最少硬币数，方框是金额 0 到 10，f(n) = min{ f(n-c) + 1 }。",
     "格内是 f(n)，右下 +c 是最后用的那枚。面额 1、3、5 时贪心也只要 2 枚；1/3/4 凑 6 的样例中，贪心取 4+1+1 共 3 枚，最优解 3+3 为 2 枚。",
     "若直接递归、不保存中间结果，同一个金额会在不同分支中被反复求解；存入表中，每个金额只算一次，时间由指数降为线性。",
     "这是动态规划最小的一维例子：状态只有一个（金额），转移只有加法。后面几节的比对表把状态换成一对前缀、代价换成得分，方法不变。"
    ]
   },
   "en": {
    "name": "Coin change",
    "subtitle": "Coin change · amount by amount",
    "tagline": "Every amount is solved once: dynamic programming on a line",
    "handout": [
     "Denominations 1, 3 and 5, unlimited supply: fewest coins for 10? f(n) is the fewest coins for n, the boxes are amounts 0 to 10, and f(n) = min{ f(n-c) + 1 }.",
     "The cell holds f(n); +c in the corner is the coin used last. With 1, 3 and 5 greedy also needs two. In the 1, 3 and 4 to 6 example, greedy takes 4+1+1 for three coins while 3+3 takes two.",
     "Plain recursion keeps no results: the same amount is solved again in every branch that reaches it. With a table each amount is solved once, and the running time drops from exponential to linear.",
     "This is the smallest one-dimensional case: one state, the amount, and one operation, add. The alignment tables on later screens take a pair of prefixes as the state and a score as the cost; the method is the same."
    ]
   }
  },
  {
   "id": "tour",
   "category": "Basics",
   "aliases": [
    "tour",
    "mtp",
    "manhattan"
   ],
   "thumbTick": 7,
   "frames": 14,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 9,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "曼哈顿游客",
    "subtitle": "曼哈顿游客 · 取最大",
    "tagline": "网格上的最长路：贪心只比较相邻一步",
    "handout": [
     "从左上走到右下，只允许向东或向南。格中的数不是最短距离，而是到达该格时最多能取得多少：S[i][j] = max(上邻 + 南向街道, 左邻 + 东向街道)。",
     "暖色实线为回溯得到的最优路径，红色虚线为贪心路径——每步只选当前较大的街道。贪心在起点取得 8 分，此后无法再取得下方的两个 5。",
     "这张网格在后续出现两次：编辑距离与序列比对把边上的数字换成 +1 或 -1，网格与走法不变。"
    ]
   },
   "en": {
    "name": "Manhattan tourist",
    "subtitle": "Manhattan tourist · max path",
    "tagline": "Longest path on a grid: greedy compares one step at a time",
    "handout": [
     "Walk from the top left to the bottom right, east or south only. The number in a cell is not a shortest distance but the most that can be collected on the way: S[i][j] = max(above + south street, left + east street).",
     "The warm line is the traceback of the optimum; the red dashed line is greedy, which takes the larger street at each step. Greedy collects 8 at the start and never reaches the two 5s below.",
     "The same grid returns twice: edit distance and alignment replace the street numbers with +1 and -1, and the grid and the walks are unchanged."
    ]
   }
  },
  {
   "id": "dp",
   "category": "Pairwise",
   "aliases": [
    "dp",
    "dynamic",
    "dynamic-programming"
   ],
   "thumbTick": 12,
   "frames": 25,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 20,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "动态规划",
    "subtitle": "动态规划 · 逐格递推",
    "tagline": "重叠子问题只解一次，每格由三个邻居决定",
    "handout": [
     "把 ABBA 改成 ACA 最少需几步？5 行 4 列，首行与首列为空串：行为 A 的前 i 个字符，列为 B 的前 j 个字符。",
     "D[i][j] = min(上 + 1, 左 + 1, 对角 + 0 或 + 1)，分别对应删除、插入、保留或替换。",
     "当前格带描边，并有指向三个候选格的连线。按 → 前进一格：先读旁白给出的三个候选值，判断本格取自哪一格；右下角为总答案，回溯线经过的格即操作序列。"
    ]
   },
   "en": {
    "name": "Dynamic programming",
    "subtitle": "Dynamic programming · cell by cell",
    "tagline": "Overlapping subproblems solved once, each cell from three neighbours",
    "handout": [
     "How many edits turn ABBA into ACA? Five rows and four columns, both starting from the empty string: rows are the first i letters of A, columns the first j of B.",
     "D[i][j] = min(above + 1, left + 1, diagonal + 0 or + 1): delete, insert, keep or substitute.",
     "The current cell is outlined and linked to its three candidates. Press → once: read the three values in the caption and see which one the cell takes. The bottom-right corner holds the answer, and the traceback is the edit script."
    ]
   }
  },
  {
   "id": "edit",
   "category": "Pairwise",
   "aliases": [
    "edit",
    "edit-distance",
    "levenshtein"
   ],
   "thumbTick": 36,
   "frames": 72,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 64,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "编辑距离",
    "subtitle": "编辑距离 · 单位代价",
    "tagline": "插入、删除、替换各记 1，右下角就是距离",
    "handout": [
     "同一个问题换一种读法：插入、删除、替换各计 1 步，两条序列最少改几步。这个数称为编辑距离（Levenshtein distance）。",
     "逐位比较是最直觉的做法，但开头少一个字母就全错：ATATATAT 与 TATATATA 逐位差 8，允许错位后只差 2。",
     "递推式与上一节相同，只是每格读作改几次：对角为保留或替换，横竖为插入或删除。填表顺序不影响结果，按行或按列皆可。",
     "回溯完成后表下多出两行：对齐后的两条序列，空位记作 −。按空格播放到底，可先判断替换与删除各有几次，再与右下角核对。"
    ]
   },
   "en": {
    "name": "Edit distance",
    "subtitle": "Edit distance · unit costs",
    "tagline": "Insert, delete and replace cost 1; the corner is the distance",
    "handout": [
     "The same problem read differently: insert, delete and substitute each cost one step, so how few edits separate two sequences? That number is the edit distance.",
     "Comparing position by position is the obvious approach, and one missing letter at the start ruins it: ATATATAT against TATATATA differs in 8 places, and in 2 once shifting is allowed.",
     "The recurrence is the one from the previous screen, read as a count of edits: a diagonal step keeps or substitutes, a horizontal or vertical step inserts or deletes. The order of filling does not matter.",
     "Traceback adds two rows under the table: the two sequences as aligned, with gaps drawn as -. Play to the end, count the substitutions and deletions, then check against the corner."
    ]
   }
  },
  {
   "id": "matrix",
   "category": "Pairwise",
   "aliases": [
    "matrix",
    "pam",
    "pam250",
    "substitution"
   ],
   "thumbTick": 0,
   "frames": 1,
   "marks": [
    {
     "at": 0,
     "zh": "扫描",
     "en": "Scan"
    }
   ],
   "zh": {
    "name": "打分矩阵",
    "subtitle": "打分矩阵 · 一格一个数",
    "tagline": "替换的代价由统计得到：R/K 得正分，C/W 得负分",
    "handout": [
     "同一条比对，也可以一律记相同 +1、不同 -1。但 R 换成 K 时两者都是碱性氨基酸，蛋白功能往往不受影响；换成 W 则多半失活。打分表把这一事实写成数字：R/K 为 +3，C/W 为 -8。",
     "只看相同与不同会出错：它把这里的比对记为 -3 分，而打分表给出 14 分。差别全在不同但同类的格子上，统一打分把这类替换一并罚了。",
     "同一张网格：最后一行与最后一列是空位，对角线恒为该行最大值。比对一节每格都查一次表，总分即这些格子之和。表中的数由统计得到，方法见下一节。"
    ]
   },
   "en": {
    "name": "Substitution matrix",
    "subtitle": "Substitution matrix · a score per cell",
    "tagline": "Substitution costs are counted: R/K scores positive, C/W negative",
    "handout": [
     "Score the same alignment with +1 for identical and -1 for different, reading the letters alone. R to K swaps one basic residue for another and the protein usually still works; R to W usually does not. A scoring matrix writes that down: R/K is +3, C/W is -8.",
     "Looking only at identical versus different goes wrong: it scores this alignment at -3, where the matrix gives 14. The difference lies in the cells for different-but-similar pairs, which a flat score punishes alike.",
     "The same grid: the last row and column are gaps, and the diagonal is always the largest entry in its row. Every cell of an alignment looks the table up once, and the score is their sum. The numbers are counted, not chosen; how, on the next screen."
    ]
   }
  },
  {
   "id": "blosum",
   "category": "Pairwise",
   "aliases": [
    "blosum",
    "log-odds",
    "logodds",
    "blosum62",
    "scoring"
   ],
   "thumbTick": 7,
   "frames": 14,
   "marks": [
    {
     "at": 0,
     "zh": "数对",
     "en": "Count"
    },
    {
     "at": 11,
     "zh": "算分",
     "en": "Score"
    }
   ],
   "zh": {
    "name": "对数几率",
    "subtitle": "对数几率 · 一格分数怎么算",
    "tagline": "分数是对数几率：观测频率与随机期望之比取对数",
    "handout": [
     "右边这张表不是规定的，是从比对数据中统计出来的。六条序列排成十列，每列六个残基配成十五对，共一百五十对，落入十六个格子；把频率与随机期望相比取对数，就是分数。",
     "把出现次数直接当作分数会出错。E-E 比 L-E 只多一对，分数却从 -2.1 变为 +0.2：差别不在计数，而在随机情况下该出现多少次。",
     "三步：数对、除以期望、取 2*log2。观测与期望相等记 0 分，两倍记 +2。实用的矩阵由几十万个保守块统计而来，块先按 62% 一致性聚类；不聚类，对角线会被近缘序列灌满（见第二个样例）。"
    ]
   },
   "en": {
    "name": "Log-odds",
    "subtitle": "how one score is computed",
    "tagline": "A score is a log-odds: the observed frequency over the random expectation",
    "handout": [
     "The matrix is not prescribed, it is counted. Six sequences aligned into ten columns give fifteen pairs per column, a hundred and fifty in all, falling into sixteen cells; the score is the log of the observed frequency over the random expectation.",
     "Using counts as scores goes wrong. E-E is only one pair more common than L-E, yet its score runs from -2.1 to +0.2: what separates them is not how often they were seen but how often they would be seen by chance.",
     "Three steps: count pairs, divide by the expectation, take 2*log2. Equal to expectation scores 0, twice as often +2. Working matrices count hundreds of thousands of conserved blocks, clustered at 62% identity first; unclustered, the diagonal floods with close relatives, as in the second example."
    ]
   }
  },
  {
   "id": "profile",
   "category": "Pairwise",
   "aliases": [
    "profile",
    "profile-hmm",
    "pssm",
    "phmm"
   ],
   "thumbTick": 19,
   "frames": 38,
   "marks": [
    {
     "at": 0,
     "zh": "数对",
     "en": "Count"
    },
    {
     "at": 19,
     "zh": "算分",
     "en": "Score"
    }
   ],
   "zh": {
    "name": "位置特异性矩阵",
    "subtitle": "同一个替换，为什么价不一样",
    "tagline": "分数依赖位置，不只是一张通用表",
    "handout": [
     "前面几节的替换分数是全局的：同一个替换落在任何位置都同价。本节把表按列拆开——四条球蛋白排成十八列，每列各自统计四个残基，各自生成一张表，即位置特异性打分矩阵（PSSM）。",
     "错误的做法是把这一块压成一条一致序列，再数相同字母。第 6、10 两列四个残基互不相同，一致序列在该列无从取值；勉强取一个，两条 query 会得到相同的分数。",
     "分数只看该字母在这一列有多常见，取 log2 后各位点可相加：四票全为该字母 +2.06，该列无此字母 -0.26。改动落在最保守的列罚 2.32，本就有此字母的列不罚。完整模型还含插入与缺失。"
    ]
   },
   "en": {
    "name": "Position-specific matrix",
    "subtitle": "why one change costs more here",
    "tagline": "a score can depend on where it lands",
    "handout": [
     "Earlier substitution scores were global: the same swap costs the same anywhere. This section splits the matrix by column. Four globins in eighteen columns, each column counting its own four residues and producing its own table: a position-specific scoring matrix.",
     "The wrong approach flattens the block into a consensus and counts matches. Columns 6 and 10 have four different residues each, so the consensus has no value there; force one and two different queries score alike.",
     "A score says how common the letter is in that column, as log2, so positions simply add up: four votes give +2.06, an absent letter -0.26. A change in the most conserved column costs 2.32, and a column already holding the letter costs nothing. The full model also has indels, not shown."
    ]
   }
  },
  {
   "id": "align",
   "category": "Pairwise",
   "aliases": [
    "align",
    "alignment",
    "nw",
    "sw"
   ],
   "thumbTick": 36,
   "frames": 73,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 64,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "序列比对",
    "subtitle": "序列比对 · 逐格回放",
    "tagline": "匹配加正分，错配与空位扣分，总分最高的排法即最优比对",
    "handout": [
     "序列比对为两条序列的每种排法打分：相同记 +1，错配与空位各记 −1，取总分最高的排法。问题由改几次变为怎么排，替换分数取自打分矩阵，空位的罚分规则见空位罚分一节。",
     "S[i][j] = max(上 −1, 左 −1, 对角 +1 或 −1)，与网格最长路是同一张表：对角步把两个字母配成一对，横竖步引入一个空位，只是求和改成了取最大。",
     "边界决定比对类型：全局两端空位都计罚；半全局只罚一端，用于短片段贴长参考；局部首行首列置零，最高分可在任意位置，只报一段保守区。回溯给出一条最优路径；格子青绿为正分，暗红为负分。",
     "空位罚分取仿射形式 G(l) = open + (l-1)*extend：开启付 open，延长付 extend。三档为线性、open 3/1、open 2/1；两处缺失在前者并成一段，后者拆成两段。"
    ]
   },
   "en": {
    "name": "Sequence alignment",
    "subtitle": "Sequence alignment · cell by cell",
    "tagline": "Matches earn and mismatches or gaps pay; the highest total is the best alignment",
    "handout": [
     "Alignment scores every arrangement of two sequences: +1 for a match, -1 for a mismatch or a gap, and the arrangement with the highest total wins. The question changes from how many edits to how to line them up; substitution scores come from the scoring matrix, gap costs from the gap model.",
     "S[i][j] = max(above - 1, left - 1, diagonal +1 or -1): the same grid as the tourist problem, with a diagonal step pairing two letters, a horizontal or vertical step introducing a gap, and maximum in place of sum.",
     "The boundaries define the variant: global charges gaps at both ends, semi-global at one end only, which places a short read on a long reference, and local zeroes the first row and column. Traceback returns one optimal path; cyan cells score positive, dark red negative.",
     "Gaps are charged affine: G(l) = open + (l-1)*extend, one payment to open a run and a smaller one per base. The dial offers a linear cost, open 3 / extend 1 and open 2 / extend 1; two deletions merge in the first and split in the last."
    ]
   }
  },
  {
   "id": "splice",
   "category": "Pairwise",
   "aliases": [
    "splice",
    "intron",
    "exon"
   ],
   "thumbTick": 285,
   "frames": 571,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 561,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "剪接联配",
    "subtitle": "剪接联配 · 逐格回放",
    "tagline": "内含子不是空位：GT 到 AG 才是路",
    "handout": [
     "基因在基因组中被内含子分隔，转录后拼接为 cDNA。把 cDNA 比对回基因组，才能确定外显子的位置——注释与剪接位点变异的判读都由此开始。",
     "普通比对按列计算空位罚分。内含子按长度计罚，实际长度可达数千碱基，因此局部比对往往只报告最长的一段外显子，其余外显子要另列；BLAST 的最高分命中通常只是一段，不是整个基因。",
     "剪接联配多一种步骤：由 GT 直接跳到 AG，只付一次固定罚分，与中间长度无关。约束来自序列本身，不来自打分表。控制条的模型在两幕之间切换。"
    ]
   },
   "en": {
    "name": "Spliced alignment",
    "subtitle": "Spliced alignment · cell by cell",
    "tagline": "An intron is a jump between GT and AG, not a gap",
    "handout": [
     "A gene is interrupted by introns and spliced into cDNA after transcription. Aligning that cDNA back to the genome is how exon boundaries are located, and where annotation and splice-site variant calling begin.",
     "Ordinary alignment charges gaps by the column, and an intron can be thousands of bases long, so local alignment usually reports the longest exon alone and leaves the rest to separate hits. BLAST's best hit is usually a segment, not a gene.",
     "Splice alignment adds one move: jump from GT to AG for a single fixed cost, whatever lies between. The constraint comes from the sequence, not from the matrix. The dial switches between the two models."
    ]
   }
  },
  {
   "id": "kmer",
   "category": "Pairwise",
   "aliases": [
    "kmer",
    "k-mer",
    "seed",
    "seeds"
   ],
   "thumbTick": 0,
   "frames": 1,
   "marks": [
    {
     "at": 0,
     "zh": "扫描",
     "en": "Scan"
    }
   ],
   "zh": {
    "name": "k-mer 种子",
    "subtitle": "k-mer 种子 · 先筛后比",
    "tagline": "先用 k 个字找候选，只在候选处细比",
    "handout": [
     "两条长序列逐格比对的格数为长度之积。绝大多数格离任何合理比对都很远，可以先用很小的代价排除。",
     "做法：把参考序列切成重叠的 k-mer，建成右侧的索引表；再用读长的每个窗口查表，命中的位置称为种子。",
     "索引只匹配完全相同的 k 个字母，错一个字母即查不到。容错不靠重扫参考序列，而是把窗口的每个单字母变体都查一遍。",
     "容错一位的代价：k=4 时每个窗口由 1 次查询变为 13 次。控制条的 k 有四档，同一段读长分别查出 5、7、3、7 个种子。"
    ]
   },
   "en": {
    "name": "k-mer seeds",
    "subtitle": "k-mer seeds · screen, then align",
    "tagline": "Find candidates with k letters, then align only there",
    "handout": [
     "Aligning two long sequences cell by cell costs the product of their lengths. Most of those cells are nowhere near a plausible alignment and can be ruled out cheaply first.",
     "The method: cut the reference into overlapping k-mers and build the index on the right; then look up every window of the read, and call each hit a seed.",
     "The index matches exactly k letters, so one wrong letter finds nothing. Tolerance does not come from rescanning the reference but from looking up every single-letter variant of the window.",
     "Tolerating one mismatch costs: at k=4 each window goes from one lookup to thirteen. The dial offers four values of k, and the same read yields 5, 7, 3 and 7 seeds."
    ]
   }
  },
  {
   "id": "bwt",
   "category": "Pairwise",
   "aliases": [
    "bwt",
    "fm",
    "fm-index",
    "burrows-wheeler"
   ],
   "thumbTick": 3,
   "frames": 7,
   "marks": [
    {
     "at": 0,
     "zh": "缩窄",
     "en": "Narrow"
    }
   ],
   "zh": {
    "name": "BWT 与区间",
    "subtitle": "Burrows–Wheeler · 一个字母一次缩窄",
    "tagline": "出现次数即区间宽度，全程不必读原文",
    "handout": [
     "把一条序列定位到基因组上，可以逐位比较，也可以先建索引。k-mer 索引按 k-mer 建表：一个 k-mer 一格，可查长度由 k 固定，索引本身又是第二份数据。",
     "BWT 换一种索引：把原文的所有轮转排序，只保留最后一列。排序后前缀相同的行相邻，于是出现几次变成区间有多宽。",
     "模式从右向左读，每读一个字母缩窄一次区间：以末列中小于该字母的字符数为起点，加上区间内该字母此前出现的次数，得到新的上下界。全程不访问原文；逆变换可由这一列还原原文。"
    ]
   },
   "en": {
    "name": "BWT band",
    "subtitle": "Burrows–Wheeler · one letter at a time",
    "tagline": "An occurrence count is an interval width, read without touching the text",
    "handout": [
     "Locating a sequence in a genome can be done by comparing base by base, or by building an index first. A k-mer index has one entry per k-mer: the searchable length is fixed by k, and the index is a second copy of the data.",
     "The BWT is another index: sort every rotation of the text and keep only the last column. Rows with a common prefix end up adjacent, so how often something occurs becomes how wide an interval is.",
     "The pattern is read right to left and each letter narrows the interval: the count of smaller letters in the last column, plus that letter's occurrences inside the old interval, gives the new bounds. The text itself is never touched, and the same column can be inverted back to it."
    ]
   }
  },
  {
   "id": "automaton",
   "category": "Pairwise",
   "aliases": [
    "automaton",
    "aho-corasick",
    "trie",
    "multi-pattern"
   ],
   "thumbTick": 24,
   "frames": 49,
   "marks": [
    {
     "at": 0,
     "zh": "建树",
     "en": "Build"
    },
    {
     "at": 15,
     "zh": "连线",
     "en": "Link"
    },
    {
     "at": 29,
     "zh": "扫描",
     "en": "Scan"
    }
   ],
   "zh": {
    "name": "多模式匹配",
    "subtitle": "六个模式 · 一趟扫完",
    "tagline": "共同前缀并成一棵树，失败指针省掉重扫",
    "handout": [
     "前面几节每次只查一个模式：k-mer 表查一个 k-mer，BWT 查一个模式。同时查 m 个模式就要扫描 m 遍。Aho-Corasick 自动机把模式集合建成一棵 trie，共同前缀只存一份。",
     "只有 trie 还不够：读到不匹配就得退回根重来。给每个节点补一条失败指针：去掉开头几个字母，剩下的若仍是某条模式的开头，就取最长的指过去——读 ATTA 落在 TA，再读 C 即报出 TAC。",
     "文本只扫一遍，跳转次数与模式个数无关：这里的六个模式朴素比较 161 次，自动机用 19 个字符加 9 次跳转。代价付在建树上，与文本长度无关。"
    ]
   },
   "en": {
    "name": "Multi-pattern search",
    "subtitle": "six patterns, one reading",
    "tagline": "share the prefixes, link the failures",
    "handout": [
     "Earlier screens look for one pattern at a time: a k-mer table for one k-mer, the BWT for one pattern. Searching m patterns takes m passes. The Aho-Corasick automaton stores the pattern set as a trie, so a shared prefix is held once.",
     "A trie alone is not enough: a mismatch sends the scan back to the root. A failure link points a node at the longest suffix of its path that still opens some pattern - after ATTA the scan sits at TA, and one more C reports TAC.",
     "The text is scanned once and the number of jumps does not grow with the pattern count: six patterns cost 161 naive comparisons here, while the automaton reads 19 characters and makes 9 jumps. That cost is paid when the trie is built, not when the text is read."
    ]
   }
  },
  {
   "id": "dotplot",
   "category": "Pairwise",
   "aliases": [
    "dotplot",
    "dot",
    "blast"
   ],
   "thumbTick": 13,
   "frames": 26,
   "marks": [
    {
     "at": 0,
     "zh": "搜索",
     "en": "Search"
    },
    {
     "at": 1,
     "zh": "扫描",
     "en": "Scan"
    },
    {
     "at": 21,
     "zh": "搜索",
     "en": "Search"
    }
   ],
   "zh": {
    "name": "点阵与种子",
    "subtitle": "种子延伸 · 对角线即相似段",
    "tagline": "两条序列当坐标轴，点连成线的地方才值得比",
    "handout": [
     "全表 320 格，而库中有数十亿碱基，不可能把每条序列都排满。把两条序列作为两个坐标轴，短串相同处打点；点连成的对角线才是相似的区域。",
     "最直接的做法只认完全一致的长串，错一个字母即中断，一条对角线因此断成数截。每截足够长才保留，再向两侧延伸并允许少量错配，数截即可接回一段。",
     "种子可以有多长？允许 k 个错配时，把长 n 的串切成 k+1 段，k 个错配最多破坏 k 段，故至少一段完全正确：l <= n/(k+1)。",
     "把种子长度由 1 增到 3，点数由八十降到十几个，结论不变。BLAST 默认 11 个字母；这里用 1 才看得见点。长种子减少查找次数，也漏掉较短的相似段。"
    ]
   },
   "en": {
    "name": "Dot matrix and seeds",
    "subtitle": "Seed and extend · diagonals first",
    "tagline": "Two sequences as axes: the dots that line up are worth aligning",
    "handout": [
     "The full table has 320 cells, a library has billions of bases, and no one aligns every pair. Put the two sequences on the axes and dot each matching short word: the diagonals that form are where the similarity is.",
     "The direct version keeps only exactly matching runs, so one wrong letter breaks a diagonal into pieces. Pieces long enough survive, are extended outwards allowing a few mismatches, and several pieces rejoin into one segment.",
     "How long can a seed be? With k mismatches allowed, cut a window of length n into k+1 pieces; k mismatches spoil at most k of them, so one is exact: l <= n/(k+1).",
     "Raising the seed from one letter to three cuts the dots from eighty to a dozen and leaves the answer alone. BLAST uses eleven by default; one is used here so that dots are visible. Long seeds search faster and miss shorter similarities."
    ]
   }
  },
  {
   "id": "chain",
   "category": "Pairwise",
   "aliases": [
    "chain",
    "chaining",
    "axtchain",
    "synteny",
    "blocks"
   ],
   "thumbTick": 8,
   "frames": 16,
   "marks": [
    {
     "at": 0,
     "zh": "逐块",
     "en": "Best"
    },
    {
     "at": 1,
     "zh": "贪心",
     "en": "Greedy"
    },
    {
     "at": 8,
     "zh": "逐块",
     "en": "Best"
    }
   ],
   "zh": {
    "name": "共线性链",
    "subtitle": "共线性链 · 接谁最优",
    "tagline": "在命中块中选出共线性的最优链",
    "handout": [
     "点阵比对最后交出的不是一串对齐的字母，而是一组命中块——两条序列上彼此相似的一段。一对基因组能有上百万块，大半来自重复序列。要挑的是其中同向、不交叉的那一串：一条共线性链。",
     "最直接的做法是按分数从高到低贪心：能接在链尾就接。分数与「接上要跨多少格」是两回事，代价要等接上之后才结算。",
     "正确做法是对每一块求「以它结尾的最优链」：它自身分数 + 某个前驱的最优链 − 两轴间空格的罚分，在全部合格前驱中取最大。合格指在两轴上都排在它前面、不交叉。",
     "图中贪心先取最高分的块，它落在重复序列上；能与之相接的只有末端块，衔接要跨 44 格。逐块求最优的链停在主对角线上，四块净得 46 分。"
    ]
   },
   "en": {
    "name": "Colinear chaining",
    "subtitle": "Blocks into chains",
    "tagline": "Choosing the best colinear chain from a set of hits",
    "handout": [
     "A dot plot does not hand back a string of aligned letters but a set of blocks, each a stretch where the two sequences look alike. A genome pair yields millions, mostly repeats. What we want is the run that keeps the same order on both axes without crossing: one colinear chain.",
     "The direct approach is greedy by score: take blocks from the top and append whatever fits the chain's end. Score and the gap a join must cross are two different things, and the bill is settled only after the join.",
     "The correct recurrence asks, for each block, the best chain ending there: its own score, plus one predecessor's best chain, minus the gap penalty between them, maximised over every legal predecessor — one that comes earlier on both axes and does not cross.",
     "Here greedy takes the highest-scoring hit, which sits on a repeat; the only hit it can reach is the last one, and the join spans 44 cells. The chained answer stays on the main diagonal and nets 46 over four hits."
    ]
   }
  },
  {
   "id": "net",
   "category": "Pairwise",
   "aliases": [
    "net",
    "chainnet",
    "ucsc",
    "hierarchy"
   ],
   "thumbTick": 4,
   "frames": 8,
   "marks": [
    {
     "at": 0,
     "zh": "嵌套",
     "en": "Nest"
    }
   ],
   "zh": {
    "name": "net 层级",
    "subtitle": "空位里再放空位 · 比对成一棵树",
    "tagline": "先铺最好的，剩下的空位分给下一个",
    "handout": [
     "共线性链只给一条答案：一组有序的命中块。但一对基因组有数千条链，互相重叠，重复序列、基因家族、假基因都在抢同一段参考。于是问题变了：这一段该由谁解释。",
     "做法是按分数从高到低逐条放置。最高分的链占住它覆盖的整段；它两侧、以及链内两块之间没盖住的地方，成了更小的空位。后来的链只能落进空位，层级因此比造出它的那条链深一层。",
     "所以覆盖不是「对上／没对上」的开关，而是层数：同一段参考可由三层不同来源解释。只读第 1 层，剩下的就是最可信的一份；装不下的链被丢掉，这是 net 的正常输出，不是算错了。"
    ]
   },
   "en": {
    "name": "Net levels",
    "subtitle": "Gaps inside gaps",
    "tagline": "Best chain first; the leftovers go to the next",
    "handout": [
     "One colinear chain answers once: an ordered set of blocks. But a genome pair holds thousands of chains that overlap, and repeats, gene families and pseudogenes all compete for the same stretch. The question becomes which chain explains this piece.",
     "Chains go in from the highest score down. The best takes the whole span it covers; its flanks, plus the stretches between its blocks that it leaves uncovered, become smaller holes. Later chains may only fall into holes, so each sits one level below the chain that made the hole.",
     "So coverage is a depth, not a yes-or-no: one stretch can be explained by three sources at once. Reading only level 1 leaves the most trusted piece; chains that do not fit are dropped, which is normal output, not a mistake."
    ]
   }
  },
  {
   "id": "wave",
   "category": "Pairwise",
   "aliases": [
    "wave",
    "wavefront",
    "wfa",
    "myers",
    "editgraph"
   ],
   "thumbTick": 3,
   "frames": 7,
   "marks": [
    {
     "at": 0,
     "zh": "波前",
     "en": "Waves"
    },
    {
     "at": 6,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "波前",
    "subtitle": "按编辑次数走 · 不比填到第几行",
    "tagline": "同一张表，只碰付得起的那几格",
    "handout": [
     "两个各含三十亿碱基的基因组，差别只占很小一部分；可比对表是长乘宽，10^18 格，逐格填内存先耗尽。真正走得通的路，只占表中很窄的一条。",
     "退一步按行填写：第 i 行只依赖第 i-1 行，内存能省到两行，可要填的格数仍是长乘宽。",
     "波前法换一条轴：不按填到第几行，而按已付几次编辑推进。差 d 个编辑，路径最多离开主对角线 d 格，第 d 波只碰 −d 到 +d 那几条对角线；每条只留走得最远的一点，匹配段直接滑过。",
     "两条序列相差 5 个编辑时，这里只访问 36 格，而表中已有 306 格；相差 100 个编辑时，访问格数与表的大小相比可以忽略。"
    ]
   },
   "en": {
    "name": "Wavefront",
    "subtitle": "By edit count, not rows",
    "tagline": "The same table, only the cells you can afford",
    "handout": [
     "Two genomes of three billion bases each differ in only a small part, yet the table is length times width, 10^18 cells; filling it cell by cell runs out of memory first. The path that works is only a narrow strip of that table.",
     "Backing off to row by row saves memory — row i needs only row i-1 — but the number of cells filled is still length times width.",
     "The wavefront changes axis: it advances by edits already paid, not by row filled. With d edits apart, an optimal path strays at most d cells from the diagonal, so wave d touches only the diagonals between −d and +d, one furthest point each; matches cost nothing and are slid along.",
     "With five edits between the sequences this screen touches 36 cells out of 306; with a hundred edits, the number touched is negligible against the size of the table."
    ]
   }
  },
  {
   "id": "digest",
   "category": "Mapping",
   "aliases": [
    "digest",
    "partial",
    "mapping",
    "restriction"
   ],
   "thumbTick": 6,
   "frames": 13,
   "marks": [
    {
     "at": 0,
     "zh": "搜索",
     "en": "Search"
    }
   ],
   "zh": {
    "name": "部分酶切图谱",
    "subtitle": "部分酶切 · 从片段长度倒推切点",
    "tagline": "由片段长度集合反推切点位置",
    "handout": [
     "部分酶切只让一部分位点被切开，电泳因此给出所有两两距离，却不同时给出对应关系。把最长片段当作相邻两点的间距是错误的：最长的那条是整条链。",
     "最长片段为整条链，两端已知。此后每步取剩余集合中的最大长度 y：该片段到左端或到右端恰为 y，只有两种可能；它所需的其余距离必须仍在集合中，缺一条则该分支不可行。",
     "按 → 逐步进行：先放 5；再试 4，其所需的 1 不在集合中，立即剪除；改放 2 后集合吻合。集合中缺失的长度以红色短标记出，表示该分支到此为止。"
    ]
   },
   "en": {
    "name": "Partial digest",
    "subtitle": "Partial digest · lengths back to sites",
    "tagline": "Recovering cut sites from a set of fragment lengths",
    "handout": [
     "Partial digestion cuts only some sites, so the gel gives every pairwise distance but not which pair is which. Reading the longest fragment as the spacing between adjacent sites is wrong: the longest fragment is the whole chain.",
     "The longest fragment is the chain, so both ends are known. Each step then takes the largest remaining length y: it lies y from the left end or y from the right, two possibilities only, and every distance it implies must still be in the set or the branch is dead.",
     "Step through with →: place 5, try 4, whose implied 1 is missing from the set and is pruned at once, then place 2 and the set agrees. A length missing from the set is marked in red: that branch ends here."
    ]
   }
  },
  {
   "id": "reversal",
   "category": "Mapping",
   "aliases": [
    "reversal",
    "reversals",
    "rearrangement",
    "sorting"
   ],
   "thumbTick": 3,
   "frames": 6,
   "marks": [
    {
     "at": 0,
     "zh": "重排",
     "en": "Reorder"
    }
   ],
   "zh": {
    "name": "反转排序",
    "subtitle": "反转排序 · 一次翻一段",
    "tagline": "把基因组翻回 1 2 3…，最少几步",
    "handout": [
     "基因组可以写成一串编号。一次反转把其中一段整体倒置。问题是至少反转几次才能得到 1 2 3 …，而最直接的做法是逐个归位。",
     "最直接的做法：把 1 翻到最前，再把 2 翻到第二位，依次归位。每步都正确，但 6 1 2 3 4 5 需要五步，而整体翻转两次只需两步。",
     "红线标出断点：相邻两块编号不相邻的位置。一次反转最多消除两个断点，故步数不少于断点数的一半。贪心的前三步一个断点也未消除，最优解每步消除两个。"
    ]
   },
   "en": {
    "name": "Sorting by reversals",
    "subtitle": "Sorting by reversals · one span at a time",
    "tagline": "Flip a genome back to 1 2 3…: how few moves will do?",
    "handout": [
     "A genome can be written as a list of numbers, and one reversal flips a stretch end for end. The question is how few reversals return it to 1 2 3 ..., and the direct approach fixes one block at a time.",
     "The direct approach brings 1 to the front, then 2 to the second place, and so on. Every step is legal, yet 6 1 2 3 4 5 takes five of them where two whole-list reversals take two.",
     "Red lines mark breakpoints, where adjacent blocks are not consecutive numbers. One reversal removes at most two, so the optimum is at least half the breakpoint count. Greedy removes none in its first three steps; the optimum removes two each time."
    ]
   }
  },
  {
   "id": "sbh",
   "category": "Mapping",
   "aliases": [
    "sbh",
    "assembly",
    "euler",
    "reads"
   ],
   "thumbTick": 3,
   "frames": 6,
   "marks": [
    {
     "at": 0,
     "zh": "拼接",
     "en": "Assemble"
    }
   ],
   "zh": {
    "name": "最短超串",
    "subtitle": "最短超串 · 读串拼回基因组",
    "tagline": "一堆短串，拼回原来那条链",
    "handout": [
     "测序把基因组打断成大量短串，芯片只报告这些短串本身，顺序全部丢失。要恢复的是包含全部短串的最短字符串，即最短超串问题（NP-hard）。",
     "最直接的图以读长为点、重叠为边：一条经过每个点一次的路即哈密尔顿路径，同样困难。控制条的顶点改为以读长为边、前后缀为点后，同一条路成为欧拉路径。",
     "按 → 每条 read 前进一步：箭头亮起，下方的串延长一个碱基。第三组有两条欧拉路径，两个答案都成立——重复序列使拼装不唯一，切换走法可查看另一条。"
    ]
   },
   "en": {
    "name": "Shortest superstring",
    "subtitle": "Assembly · reads to a genome",
    "tagline": "A pile of short reads: what was the strand?",
    "handout": [
     "Sequencing breaks a genome into short reads, and the array reports the reads themselves with their order lost. What must be recovered is the shortest string containing them all: the shortest superstring problem, which is NP-hard.",
     "The direct graph makes reads the vertices and overlaps the edges: a path through each vertex once is Hamiltonian, and just as hard. Switching the dial to reads-as-edges and prefixes as vertices turns the same path into an Eulerian one.",
     "Each → advances one read: the arrow lights and the string below grows by a base. The third example admits two Eulerian paths and both answers are correct; repeats make the assembly non-unique, and the other path is one setting away."
    ]
   }
  },
  {
   "id": "sketch",
   "category": "Phylogeny",
   "aliases": [
    "sketch",
    "mash",
    "jaccard",
    "ani",
    "fracminhash",
    "dist"
   ],
   "thumbTick": 8,
   "frames": 17,
   "marks": [
    {
     "at": 0,
     "zh": "切 k-mer",
     "en": "Cut"
    },
    {
     "at": 4,
     "zh": "抽样",
     "en": "Sample"
    },
    {
     "at": 9,
     "zh": "换算",
     "en": "Convert"
    },
    {
     "at": 13,
     "zh": "距离表",
     "en": "Distances"
    }
   ],
   "zh": {
    "name": "sketch 距离",
    "subtitle": "不用比对 · 只数 k-mer",
    "tagline": "排不完的表，就只比一小撮 k-mer",
    "handout": [
     "在两台笔记本上比较数千个基因组，能在数秒内得到距离矩阵：这里不做比对，只数两边共有多少个 k-mer。",
     "常见的误读是把重合度当作相似度：两边各留一半，便以为碱基只有一半相同。一个 k-mer 含十二个碱基，全对的机会是 s 的十二次方。",
     "整条序列切出 289 个 k-mer，全部比较并不昂贵；昂贵的是数百万条序列的两两比较。只留哈希值最小的一小部分，两边用同一阈值才可比。",
     "阈值向右移，保留的点越来越多，估计值随之收拢；最后一拍保留全部。两条读数只差半个百分点时，矩阵已经够用。"
    ]
   },
   "en": {
    "name": "Sketch distance",
    "subtitle": "No alignment · k-mers only",
    "tagline": "When the table is too big, compare a sample of k-mers",
    "handout": [
     "Comparing thousands of genomes on two laptops in seconds works because nothing here aligns at all: it counts the k-mers the two sides share.",
     "The common misreading takes the shared fraction as sequence identity: half the k-mers shared, so half the bases alike. But a k-mer holds twelve bases; if each base agrees with probability s, the whole k-mer agrees only with probability s to the twelfth.",
     "One sequence yields 289 k-mers and comparing them all is cheap; comparing millions of sequences pairwise is not. So only the smallest hashes are kept, and both sides must use the same threshold for the sets to be comparable.",
     "Move the threshold right and more points stay, so the estimate settles; the last tick keeps everything. When two readings sit half a percent apart, the matrix is already good enough."
    ]
   }
  },
  {
   "id": "tree",
   "category": "Phylogeny",
   "aliases": [
    "tree",
    "phylo",
    "phylogeny"
   ],
   "thumbTick": 2,
   "frames": 4,
   "marks": [
    {
     "at": 0,
     "zh": "聚类",
     "en": "Merge"
    }
   ],
   "zh": {
    "name": "系统发生树",
    "subtitle": "系统发生树 · 逐步聚类",
    "tagline": "两两距离，逐次合并成树",
    "handout": [
     "叶节点是当前取样的物种，内部节点为其共同祖先；枝的高度是合并时的距离，不是年代。",
     "每次合并最近的一对，直到只剩一个根；左侧矩阵随合并而缩小，上方一行记录本次合并的对象与距离。要分组可在所需高度横切一刀。",
     "新簇到其他簇的距离有三种定义：平均链对两簇的成员配对逐一取平均（每对等权，大簇因此影响更大），单链取两者中较小者，全链取较大者。节点高度均为本次距离的一半。",
     "待合并的一对以暖色标出；两个表盘分别换距离模型与合并规则。JC 修正超过 75% 便分不出远近；单链易串成一条，全链使簇更紧凑。"
    ]
   },
   "en": {
    "name": "Phylogeny",
    "subtitle": "Phylogeny · cluster by cluster",
    "tagline": "Pairwise distances, merged step by step",
    "handout": [
     "Leaves are the species sampled today and internal nodes their common ancestors; branch height is the distance at which they merged, not a date.",
     "Merge the closest pair each time until one root remains; the matrix on the left shrinks with every merge, and the top row records which pair merged and at what distance. Cut across the tree at a chosen height to get groups.",
     "Distance from a new cluster to another has three definitions: average linkage weights the two rows by cluster size, single linkage takes the smaller, complete linkage the larger. Node height is half the distance at that merge.",
     "The pair about to merge is warm; two dials change the distance model and the merge rule. JC correction loses resolution past 75% difference; single linkage chains, complete linkage tightens."
    ]
   }
  },
  {
   "id": "nj",
   "category": "Phylogeny",
   "aliases": [
    "nj",
    "neighbor",
    "neighbour",
    "neighbor-joining"
   ],
   "thumbTick": 2,
   "frames": 5,
   "marks": [
    {
     "at": 0,
     "zh": "聚类",
     "en": "Merge"
    }
   ],
   "zh": {
    "name": "邻接法",
    "subtitle": "邻接法 · 枝长各算各的",
    "tagline": "不假设速度一样，叶子就不在同一高度",
    "handout": [
     "UPGMA 假定各枝的突变速率相同，故所有叶节点等高。真实数据常不满足：有的谱系速率快、有的慢，树因此不等高。",
     "邻接法只问谁与谁应为邻居：Q = (n-2)*d(i,j) - r_i - r_j，r 为该行距离之和。只比 d 会被长枝骗过；减去两行之和，等于只问「彼此近、且都远离其余」。",
     "图中最深与最浅的叶节点相差若干代。按 → 可逐步查看每次合并分出的两根枝长；末了距离矩阵被收掉，只余这棵叶节点不等高的树。"
    ]
   },
   "en": {
    "name": "Neighbour joining",
    "subtitle": "Neighbour joining · branch by branch",
    "tagline": "No equal-rate assumption, so leaves stop lining up",
    "handout": [
     "UPGMA assumes every branch mutates at the same rate, so all leaves end up level. Real data often disagree, some lineages fast and some slow, and the tree stops being level.",
     "Neighbour joining only asks who should be neighbours: Q = (n-2)*d(i,j) - r_i - r_j, with r the row sum. Comparing d alone is fooled by long branches; subtracting both row sums asks whether the pair is close to each other and far from the rest.",
     "The deepest and shallowest leaves differ by a measurable number of generations. Step through with → to read the two branch lengths each merge creates; at the end the matrix is gone and the uneven tree remains."
    ]
   }
  },
  {
   "id": "fitch",
   "category": "Phylogeny",
   "aliases": [
    "fitch",
    "parsimony",
    "cladogram"
   ],
   "thumbTick": 19,
   "frames": 38,
   "marks": [
    {
     "at": 0,
     "zh": "上行",
     "en": "Up"
    },
    {
     "at": 4,
     "zh": "下行",
     "en": "Down"
    },
    {
     "at": 7,
     "zh": "上行",
     "en": "Up"
    },
    {
     "at": 10,
     "zh": "下行",
     "en": "Down"
    },
    {
     "at": 13,
     "zh": "上行",
     "en": "Up"
    },
    {
     "at": 16,
     "zh": "下行",
     "en": "Down"
    },
    {
     "at": 19,
     "zh": "上行",
     "en": "Up"
    },
    {
     "at": 22,
     "zh": "下行",
     "en": "Down"
    },
    {
     "at": 25,
     "zh": "上行",
     "en": "Up"
    },
    {
     "at": 28,
     "zh": "下行",
     "en": "Down"
    },
    {
     "at": 31,
     "zh": "上行",
     "en": "Up"
    },
    {
     "at": 34,
     "zh": "下行",
     "en": "Down"
    }
   ],
   "zh": {
    "name": "最大简约",
    "subtitle": "最大简约 · 逐列求最少变更",
    "tagline": "树给定，每一列各算一次最少变更",
    "handout": [
     "建树还有另一半：前两节把两条序列压缩成一个距离，本节不用距离，而是逐列判断该列支持哪个内部节点的赋值。两种方法可能给出不同的树。",
     "逐列数种类是最直接的做法：数一列中有几种字母再减一。A G G A 只有两种，据此认为需一次改变；但两个 A 分居两侧，各自都要从 G 变来，实际需两次。",
     "自下而上：两子节点有共同字母则取交集，无则取并集并计一次改变。自上而下：根从集合中任选一个字母，子节点优先取父节点的字母，取不到则该枝发生一次替换。"
    ]
   },
   "en": {
    "name": "Maximum parsimony",
    "subtitle": "Parsimony · column by column",
    "tagline": "A given tree, and every column scored on its own",
    "handout": [
     "Building a tree has another half: the previous sections compressed two sequences into one distance, while this one uses no distance and lets each column vote on the states at internal nodes. The two methods can disagree about the tree.",
     "The direct algorithm counts the distinct letters in a column and subtracts one. A G G A has two, suggesting one change; but the two As sit on opposite sides and each must change from G, so two changes are needed.",
     "Bottom-up: if the two children share a letter take the intersection, otherwise take the union and count one change. Top-down: pick a letter for the root, give each child its parent's letter where possible, and charge a substitution where it is not."
    ]
   }
  },
  {
   "id": "likelihood",
   "category": "Phylogeny",
   "aliases": [
    "likelihood",
    "ml",
    "felsenstein",
    "pruning"
   ],
   "thumbTick": 9,
   "frames": 18,
   "marks": [
    {
     "at": 0,
     "zh": "上行",
     "en": "Up"
    },
    {
     "at": 17,
     "zh": "算分",
     "en": "Score"
    }
   ],
   "zh": {
    "name": "最大似然",
    "subtitle": "最大似然 · 八个位点两种分组",
    "tagline": "数变更看不见枝长，似然看得见",
    "handout": [
     "前面几节或建树、或数改变次数，都把每次改变记为同一代价。本节为一棵给定的树打分：枝长固定，观测到这份数据的概率有多大。",
     "算法只有一句：每个内部节点保留两个数——取 0 或取 1 时其下子树的似然。每条枝按长度折成替换概率，父节点把两个数加权相加，根节点按先验取平均。",
     "数改变次数只比较个数，两边相同则无法区分；似然按枝长计代价，长枝上的改变更可能发生。样例两边都数出 12 处改变，似然相差 0.676 nat；抹平枝长后差值恰为 0。"
    ]
   },
   "en": {
    "name": "Maximum likelihood",
    "subtitle": "maximum likelihood · eight sites, two pairings",
    "tagline": "counting cannot see a branch length; likelihood can",
    "handout": [
     "Earlier sections built trees or counted changes, charging every change the same. This one scores a given tree: with branch lengths fixed, how likely is the data?",
     "One sentence: every internal node keeps two numbers, the likelihood below it given state 0 or 1. Each branch turns length into substitution probabilities, a parent weights its children by them, and the root averages over states: the site's probability.",
     "Counting keeps only totals and cannot separate two trees with the same count; likelihood charges by branch length, where changes on long branches are cheaper. Both trees need 12 changes and differ by 0.676 nats; flatten the lengths and the gap is exactly zero."
    ]
   }
  },
  {
   "id": "cluster",
   "category": "Phylogeny",
   "aliases": [
    "cluster",
    "kmeans",
    "k-means",
    "clustering"
   ],
   "thumbTick": 5,
   "frames": 10,
   "marks": [
    {
     "at": 0,
     "zh": "摆中心",
     "en": "Seed"
    },
    {
     "at": 1,
     "zh": "分配",
     "en": "Assign"
    },
    {
     "at": 2,
     "zh": "重算",
     "en": "Recentre"
    },
    {
     "at": 3,
     "zh": "分配",
     "en": "Assign"
    },
    {
     "at": 4,
     "zh": "重算",
     "en": "Recentre"
    },
    {
     "at": 5,
     "zh": "分配",
     "en": "Assign"
    },
    {
     "at": 6,
     "zh": "重算",
     "en": "Recentre"
    },
    {
     "at": 7,
     "zh": "分配",
     "en": "Assign"
    },
    {
     "at": 8,
     "zh": "重算",
     "en": "Recentre"
    },
    {
     "at": 9,
     "zh": "分配",
     "en": "Assign"
    }
   ],
   "zh": {
    "name": "k 均值聚类",
    "subtitle": "分配到不动 · 一拍半步",
    "tagline": "没有标签，只有位置：这些点该分成几组",
    "handout": [
     "一组点只有两个坐标，没有类别标签，问题是它们自然分成几组——这是聚类。同组要近、异组要远，但这两条并不能唯一决定怎么分。",
     "k 均值只有三步：选 k 个初始中心，每点归最近的中心，中心移到本族均值处，重复到无人换族。平方误差只降不升，循环必然停——但停的是附近的最低点，未必是最好的分法。",
     "颜色为族，圆圈为中心，细线为归属，暖色小环是刚换族的点。k 由使用者给定：3 能分开，2 被迫合并，4 把一团拆开。第三例上方那团没有中心——算法不会自己加组；换一组初值，也可能停在别处。"
    ]
   },
   "en": {
    "name": "k-means clustering",
    "subtitle": "assign until nothing moves",
    "tagline": "No labels, only positions: how many groups are in here?",
    "handout": [
     "A set of points with two coordinates each and no labels: the question is how many groups they fall into, which is clustering. Close within a group, far between groups: those two wishes do not by themselves fix a grouping.",
     "k-means is three steps: place k centres, assign each point to the nearest, move each centre to the mean of its group, and repeat until nothing changes sides. The squared error only falls, so the loop must stop — but where it stops is the lowest point nearby, not necessarily the best split.",
     "Colours are groups, circles are centres, thin lines are assignments, warm rings are points that just moved. k is given: three separates, two merges, four splits. In the third example the upper cluster gets no centre — the algorithm never adds a group, and another start may stop elsewhere."
    ]
   }
  },
  {
   "id": "taxonomy",
   "category": "Phylogeny",
   "aliases": [
    "taxonomy",
    "taxon",
    "lineage",
    "lca"
   ],
   "thumbTick": 17,
   "frames": 34,
   "marks": [
    {
     "at": 0,
     "zh": "上行",
     "en": "Climb"
    },
    {
     "at": 17,
     "zh": "汇合",
     "en": "Join"
    },
    {
     "at": 22,
     "zh": "看等级",
     "en": "Rank"
    },
    {
     "at": 24,
     "zh": "剪枝",
     "en": "Prune"
    }
   ],
   "zh": {
    "name": "分类树",
    "subtitle": "分类树 · 一条线到一棵树",
    "tagline": "树先在那里：往上走，再让它长出来",
    "handout": [
     "检索得到两百条同源蛋白后，第一件事是看它们分布在哪些物种上；给出该属的全部基因组，同样是在这棵树上过滤。树已经存在，难点在读取。",
     "界、门、纲、目、科、属、种并非七层等距的层级。一条世系由根到种可走十六步，其中大半是进化支或未定级；同一等级的节点深度可以相差十七层。",
     "文献中的树都经过剪裁：只保留若干条通向叶节点的路径，再合并只有一个子节点的节点。因此几个物种的树只剩几个分叉，那不是完整分类，而是一次查询的结果。",
     "按 → 逐格上行，可数出由叶到根经过的节点数，并确定六种生物的最近共同祖先所在的位置；末步横向切一刀即为一次查询。"
    ]
   },
   "en": {
    "name": "Taxonomy tree",
    "subtitle": "Taxonomy · one path, one tree",
    "tagline": "The tree comes first: climb it, then let it grow",
    "handout": [
     "After a search returns two hundred homologues, the first question is which species they come from; asking for every genome in a genus is a filter on the same tree. The tree exists already, and reading it is the hard part.",
     "Kingdom, phylum, class, order, family, genus, species is not seven evenly spaced shelves. One line of descent from root to species can take sixteen steps, most of them unranked clades, and nodes of the same rank can sit seventeen levels apart.",
     "Published trees are pruned: a few paths to leaves are kept and nodes with a single child are collapsed. A tree of a few species is therefore a few forks, which is the result of one query, not the whole classification.",
     "Step up with → to count the nodes from leaf to root and to locate the most recent common ancestor of the six organisms; the cut across the tree at the end is one query."
    ]
   }
  },
  {
   "id": "motif",
   "category": "Multiple",
   "aliases": [
    "motif",
    "pattern",
    "pwm"
   ],
   "thumbTick": 33,
   "frames": 66,
   "marks": [
    {
     "at": 0,
     "zh": "搜索",
     "en": "Search"
    }
   ],
   "zh": {
    "name": "共同 motif",
    "subtitle": "模式发现 · 模式与位置都不知道",
    "tagline": "每条序列各取一段窗口，比谁拼出来的表最整齐",
    "handout": [
     "受同一个开关控制的一组基因，启动子上藏着一小段相似的序列，即结合位点；它在每条序列上位置不同，也不完全一样。要找的就是它：长 l，每条取一个窗口，位置与图案都未知，只能枚举所有组合。",
     "每一步把窗口叠成一张表，各列最大频数之和为得分：三条完全一致得 12，差一个字母得 11。每列的频数与距离之和恒为 3，故得分最高即与所有窗口距离最小的那条串。",
     "窗口按里程表方式从左向右进位，64 种组合逐一走完。图中标出的是末步选中的三个起点；三条序列中 motif 是否落在同一位置，可直接看出。"
    ]
   },
   "en": {
    "name": "Shared motif",
    "subtitle": "Motif · neither pattern nor place",
    "tagline": "One window per sequence: which combination fits best",
    "handout": [
     "A set of genes under one switch hides a similar short stretch in each promoter, the binding site; it sits at a different place in every sequence and is not quite identical. That is what we want: length l, one window per sequence, positions and pattern both unknown, so every combination is tried.",
     "Each step stacks the windows into a table and sums the largest count in each column: three agreeing give 12, one mismatch gives 11. Count plus distance is always 3 per column, so the top score is the string closest to all windows.",
     "The windows advance like an odometer, through all 64 combinations. The three starts marked at the end are the ones selected; whether the motif sits at the same offset in all three sequences can be read off directly."
    ]
   }
  },
  {
   "id": "msa",
   "category": "Multiple",
   "aliases": [
    "msa",
    "multiple",
    "multi"
   ],
   "thumbTick": 7,
   "frames": 15,
   "marks": [
    {
     "at": 0,
     "zh": "聚类",
     "en": "Merge"
    },
    {
     "at": 4,
     "zh": "扫描",
     "en": "Scan"
    }
   ],
   "zh": {
    "name": "多序列比对",
    "subtitle": "多序列比对 · 一次并两块",
    "tagline": "已并好的一块按整体参与下一次比对",
    "handout": [
     "两条序列的比对只需一张表；四、五条要排在一起时，难点不在打分而在列：一条序列插入一个空位，其余各行都须在同一位置插入，否则其后的列全部错位。",
     "做法分两步：先由两两得分构造一棵引导树，其拓扑决定合并顺序；再按该顺序两两合并。空位一旦放下就不再改动，已合并的块作为整体参与下一次比对。",
     "末行的星号标记完全保守的列：该列所有行字母相同才标出。这些列才是各行可以直接对齐比较的位置。"
    ]
   },
   "en": {
    "name": "Multiple alignment",
    "subtitle": "Multiple alignment · two blocks at a time",
    "tagline": "A finished block is aligned as a whole, not row by row",
    "handout": [
     "Aligning two sequences needs one table; four or five together are hard not because of scoring but because of columns. Insert a gap in one sequence and every other row needs one at the same place, or everything after it shifts.",
     "Two steps: build a guide tree from pairwise scores, whose topology fixes the order of merges; then merge in that order. Once a gap is placed it is never moved, and each finished block enters the next alignment as a whole.",
     "The asterisks in the last row mark fully conserved columns, where every row holds the same letter. Those are the columns the rows can be compared at directly."
    ]
   }
  },
  {
   "id": "poa",
   "category": "Multiple",
   "aliases": [
    "poa",
    "order",
    "graph"
   ],
   "thumbTick": 95,
   "frames": 190,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 145,
     "zh": "回溯",
     "en": "Traceback"
    },
    {
     "at": 161,
     "zh": "插入",
     "en": "Insert"
    },
    {
     "at": 173,
     "zh": "共识",
     "en": "Consensus"
    }
   ],
   "zh": {
    "name": "部分顺序比对",
    "subtitle": "多序列比对 · 空位不必选",
    "tagline": "同一堆序列写成一张图，没有几十条并列的表",
    "handout": [
     "同一对序列，空位插在何处往往同分：这里的样例中有七十条并列最优。若压成行列表就必须选一条，其后的每条序列都对着这个任意选择比对。",
     "图不选：一个节点是一个碱基，一条边是一步相邻，一个节点可以有多个前驱。边上的数字为经过它的序列条数，因此两条支路同时保留在图中。",
     "填表几乎不变：行不再是序列的位置，而是节点的拓扑序；对角与左步需对每个前驱取最大，上步仍只有一个邻居——该序列多出的那个碱基。",
     "按 → 走到底，可先判断共识路径走哪条支路。每个节点的得分为最优入边所带来；得分最高的路径未必最长，只是被最多序列经过。"
    ]
   },
   "en": {
    "name": "Partial-order alignment",
    "subtitle": "Multiple alignment · no column to pick",
    "tagline": "One graph for the reads, instead of dozens of tied tables",
    "handout": [
     "For one pair of sequences, where the gaps fall often scores the same: the example here has seventy equally optimal alignments. Flattening them into rows forces a choice, and every later sequence is aligned to that arbitrary one.",
     "A graph chooses nothing: a node is a base, an edge is one step of adjacency, and a node may have several predecessors. Each edge counts the sequences that pass through it, so both branches stay in the graph.",
     "Filling the table hardly changes: rows are topological order, not sequence position; the diagonal and left moves maximise over all predecessors, and the up move still has one neighbour, the extra base of that sequence.",
     "Step to the end with → and decide which branch the consensus takes. A node's score comes from its best incoming edge; the highest-scoring path is not necessarily the longest, only the one most sequences follow."
    ]
   }
  },
  {
   "id": "rna",
   "category": "Multiple",
   "aliases": [
    "rna",
    "fold",
    "folding",
    "nussinov",
    "structure",
    "energy"
   ],
   "thumbTick": 9,
   "frames": 18,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 15,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "RNA 二级结构",
    "subtitle": "RNA 二级结构 · 弧线不许相交",
    "tagline": "一条序列自己配自己：最多几对，或者最省多少能量",
    "handout": [
     "一条 RNA 会自身折叠：配对的碱基连成弧线，弧线不得相交。从两端向中间配对的贪心做法遇到第一个不能配对的碱基就停，右端往往还没被考虑。",
     "E(i,j) 表示 i 到 j 最多能配多少对：j 不配对取 E(i,j-1)；j 与 k 配对取 E(i,k-1)+1+E(k+1,j-1)。按区间长度由小到大填表。",
     "按 → 逐步查看：虚线是考虑过的每个 k，实线是选中的 k；方框表示 j 不参与配对。环内至少留 4 个碱基，所以 GGGAAAUCCC 只能配 3 对，不是 4 对。",
     "控制条切换计分方式：数对只计配成几对；能量按 GC -3、AU -2、GU -1 求和取最小值。GGCAAAAGCCUUUU 数对得 4 对，能量只得 3 对 GC，-9 优于 -6。"
    ]
   },
   "en": {
    "name": "RNA folding",
    "subtitle": "RNA folding · no crossing arcs",
    "tagline": "The most pairs one sequence can form with itself, or the lowest energy",
    "handout": [
     "An RNA folds on itself: paired bases form arcs, and the arcs may not cross. Pairing greedily from both ends stops at the first base that will not pair, leaving a long stretch on the right unexamined.",
     "E(i,j) is the most pairs between i and j: if j is unpaired, E(i,j-1); if j pairs with some k, E(i,k-1)+1+E(k+1,j-1). Fill the table by increasing interval length.",
     "Step with → to see each k considered as a dashed arc and the chosen one solid; a box means j stays unpaired. A loop keeps at least four bases, so GGGAAAUCCC forms three pairs, not four.",
     "The dial switches the objective: maximise pairs, or minimise energy with GC -3, AU -2 and GU -1. GGCAAAAGCCUUUU gives four pairs by count, but three G-C pairs by energy, where -9 beats -6."
    ]
   }
  },
  {
   "id": "cover",
   "category": "Survey",
   "aliases": [
    "cover",
    "lander",
    "waterman",
    "sequencing",
    "shotgun"
   ],
   "thumbTick": 4,
   "frames": 8,
   "marks": [
    {
     "at": 0,
     "zh": "落位",
     "en": "Landing"
    },
    {
     "at": 7,
     "zh": "清点",
     "en": "Count"
    }
   ],
   "zh": {
    "name": "测序覆盖",
    "subtitle": "撒多少条才看得全",
    "tagline": "1 倍测序只看到三分之二",
    "handout": [
     "前面各节假定 read 已经在手上。read 来自测序：基因组被随机打断成小段，读出一端的若干碱基。六条这样的小段合计等于基因组长度，即 1x 覆盖。",
     "常见的错误是把平均覆盖度当作每个位置都读到了。起点是随机的，同一位置可能被多次覆盖，也可能一次也没有；覆盖数服从泊松分布。1x 深度下约 37% 的位置一次也未读到。",
     "需要多深？3x 缺失 5%，5x 缺失 0.7%，8 到 10x 才稳定。项目里常报的 30x 即令 e 的负 c 次方小到可以忽略的深度。"
    ]
   },
   "en": {
    "name": "Coverage",
    "subtitle": "how many reads see it all",
    "tagline": "one fold sees only two thirds",
    "handout": [
     "Earlier screens assume the reads exist. Sequencing breaks the genome at random and reads a stretch from one end; six such reads whose lengths add up to the genome give 1x coverage.",
     "The usual error takes average coverage to mean every position was read. Starts are random, so a position may be covered many times or never; the count is Poisson. At 1x, about 37% of the genome is not read at all.",
     "How deep is enough? 3x misses 5%, 5x misses 0.7%, and 8 to 10x is steady. The 30x a project reports is simply the depth at which e to the minus c is negligible."
    ]
   }
  },
  {
   "id": "microbe",
   "category": "Survey",
   "aliases": [
    "microbe",
    "bacteria",
    "bacterium",
    "haploid",
    "coli"
   ],
   "thumbTick": 0,
   "frames": 1,
   "marks": [
    {
     "at": 0,
     "zh": "扫描",
     "en": "Scan"
    }
   ],
   "zh": {
    "name": "细菌的频谱",
    "subtitle": "一份拷贝 · 两段",
    "tagline": "单倍体只有一个峰：扔掉错误堆，剩下的除以峰位",
    "handout": [
     "要给一条未拼装的细菌染色体估计大小，拼装需要数天，而数 k-mer 只需一遍：统计每个 21-mer 的出现次数，横轴为次数，纵轴为该次数的不同 k-mer 种数。",
     "用总 k-mer 数除以平均覆盖度会出错。测序错误的 k-mer 大多只出现一次，把均值由 30 拉低到 17，据此得到的基因组偏大约八成。",
     "图中只有两段：左侧错误堆，右侧钟形峰。谷底在第 9 格，左侧全部丢弃，总种数除以峰位 29，得 4.7 Mb。细菌基因组只有一份拷贝，半深处的肩峰并不存在。",
     "控制条右端的三个滑块分别为深度、错误率与重复序列比例。深度由 25 增至 45，峰右移，错误堆按 e*l*k 增高，估计值只在几个百分点内变动。"
    ]
   },
   "en": {
    "name": "bacterial spectrum",
    "subtitle": "one copy · two stretches",
    "tagline": "One copy gives one bell: drop the error pile and divide by where it sits",
    "handout": [
     "Estimating the size of an unassembled bacterial chromosome takes days by assembly and one pass by k-mer counting: count each 21-mer, plot counts on the x axis and the number of distinct k-mers with that count on the y.",
     "Dividing the total k-mer count by the mean coverage goes wrong. Error k-mers mostly occur once, dragging the mean from 30 down to 17, which inflates the genome by about 80%.",
     "The curve has two parts: an error heap on the left, a bell on the right. The trough sits at 9, everything left of it is discarded, and the total divided by the peak at 29 gives 4.7 Mb. A bacterial genome is single-copy, so no half-depth shoulder appears.",
     "The three sliders are depth, error rate and repeat fraction. Depth from 25 to 45 moves the peak right and raises the error heap with it, while the estimate moves by a few percent."
    ]
   }
  },
  {
   "id": "spectrum",
   "category": "Survey",
   "aliases": [
    "spectrum",
    "hist",
    "histogram",
    "genomescope",
    "coverage",
    "depth"
   ],
   "thumbTick": 0,
   "frames": 1,
   "marks": [
    {
     "at": 0,
     "zh": "扫描",
     "en": "Scan"
    }
   ],
   "zh": {
    "name": "k-mer 频谱",
    "subtitle": "两个拷贝 · 四段",
    "tagline": "第二份拷贝让图上多出两段，可除的仍然只有一座峰",
    "handout": [
     "上一节的细菌基因组只有一份拷贝。真核生物不同：两条同源染色体并不完全相同，约百分之一的位点存在差异，图上因此多出两段，读法也多一条。",
     "同样的做法在真核生物上仍会出错：总出现次数除以平均覆盖度。测序错误使大量 k-mer 只出现一两次，把均值拉到 18，而峰位在 29，据此得到的基因组偏大六成六。",
     "三个位置各说明一件事：次数减半处为杂合位点，该 k-mer 只覆盖一个拷贝；次数翻倍处为重复序列，同一个 k-mer 在两个拷贝中各计一次；只有全深峰对应的才是可用于估计的覆盖度。",
     "控制条右端三个滑块为深度、错误率与重复。深度由 10 增至 45，峰右移，错误堆同时增高（与 e*l*k 成正比），估计值只在几个百分点内变动。"
    ]
   },
   "en": {
    "name": "k-mer spectrum",
    "subtitle": "two copies · four stretches",
    "tagline": "A second copy adds two stretches; only one bell is still divisible",
    "handout": [
     "The bacterial genome on the previous screen was single-copy. A eukaryote differs: its two homologues are not identical, roughly one site in a hundred differs, and two more segments appear on the curve.",
     "The same method still goes wrong on a eukaryote: total counts over mean coverage. Errors leave many k-mers seen once or twice, pulling the mean to 18 while the peak sits at 29, which inflates the genome by about 66%.",
     "Three positions, three facts: half depth marks a heterozygous site covered on one copy only, double depth marks a repeat counted once per copy, and only the full-depth peak gives a coverage you can divide by.",
     "The sliders are depth, error rate and repeat. Depth from 10 to 45 moves the peak right and raises the error heap in proportion to e*l*k, while the estimate moves by a few percent."
    ]
   }
  },
  {
   "id": "hmm",
   "category": "Probability",
   "aliases": [
    "hmm",
    "viterbi",
    "markov",
    "hidden-markov"
   ],
   "thumbTick": 12,
   "frames": 25,
   "marks": [
    {
     "at": 0,
     "zh": "填表",
     "en": "Fill"
    },
    {
     "at": 13,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "隐马尔可夫",
    "subtitle": "隐马尔可夫 · 看不见的状态",
    "tagline": "看不见的状态，靠一串证据反推",
    "handout": [
     "基因组没有标注，只有字母。判断某一段是否为 CpG 岛或基因，像只看点数、猜荷官何时换了灌铅骰子：先假定一组看不见的状态，再问这串字母最可能由哪条状态路径产生。",
     "最直接的做法是计数：G 多则判为 GC 丰富区，CG 多则判为岛。但单个 G 说明不了什么，而状态转换要付代价；阈值法中没有这项代价，边界只能凭经验调整。",
     "每列保存两个数：读到该位、分别以公平骰子或灌铅骰子结束的最优对数似然。取较大者并记录其来源；由末列回溯，箭头连成的路径即判定结果。数值越接近 0 越好。"
    ]
   },
   "en": {
    "name": "Hidden Markov",
    "subtitle": "HMM · the state you cannot see",
    "tagline": "A hidden state, recovered from a run of evidence",
    "handout": [
     "A genome carries no annotation, only letters. Deciding whether a stretch is a CpG island or a gene is like watching dice rolls and guessing when the dealer switched to a loaded die: assume a set of hidden states and ask which state path most likely produced these letters.",
     "The direct approach counts: many G means a GC-rich region, many CG an island. But a single G proves nothing, and switching state has a cost; a threshold has no such cost, so its boundary is set by hand.",
     "Each column keeps two numbers: the best log-likelihood of the prefix ending in the fair die or in the loaded die. Take the larger, record where it came from, and trace back from the last column; the arrows are the call. Values closer to zero are better."
    ]
   }
  },
  {
   "id": "evalue",
   "category": "Probability",
   "aliases": [
    "evalue",
    "e-value",
    "significance",
    "karlin"
   ],
   "thumbTick": 0,
   "frames": 1,
   "marks": [
    {
     "at": 0,
     "zh": "扫描",
     "en": "Scan"
    }
   ],
   "zh": {
    "name": "比对显著性",
    "subtitle": "E 值 · 库越大越不算数",
    "tagline": "E 值随搜索空间增大：同一个分数在大库中不构成证据",
    "handout": [
     "点阵比对留下一个未答的问题：统计显著性。分数 24 是高是低，不取决于这段比对本身，而取决于搜索的库有多大。同一个分数在细菌基因组中罕见，在 GenBank 中常见。",
     "两种简便的比较都不正确：比原始分，60 永远高于 30；比一致性，20 bp 全对最高。但按 BLASTN 的 +1/−3，20 个匹配只得 20 分，60 bp 错九处仍得 24 分。",
     "E = K*m*n*e^(-lambda*S)。m*n 为搜索空间，lambda 与 K 由打分系统决定。E 表示偶然也能达到该分数的期望次数，小于千分之一方可作为证据。",
     "拖动库大小：一百万碱基时门槛 20 分，一万亿时 30 分。灰柱为偶然可达到的分数段，蓝柱为不可达到的部分；灰色覆盖蓝色之处，该分数不再构成证据。"
    ]
   },
   "en": {
    "name": "Alignment significance",
    "subtitle": "E value · a bigger library says less",
    "tagline": "E grows with the search space: the same score stops being evidence in a large library",
    "handout": [
     "Dot plots left one question open: statistical significance. Whether a score of 24 is high does not depend on the alignment but on the size of the library searched; the same score is rare in one bacterial genome and common in GenBank.",
     "Two convenient comparisons both fail: by raw score, 60 always beats 30; by identity, 20 of 20 is best. But under BLASTN's +1/−3, twenty matches score 20, while 60 bp with nine errors still scores 24.",
     "E = K*m*n*e^(-lambda*S). m*n is the search space, and lambda and K are fixed by the scoring system. E is the expected number of chance hits at that score; below one in a thousand it counts as evidence.",
     "Drag the library size: a million bases put the cut at 20, a trillion at 30. Grey bars are scores chance can reach, blue bars the rest; where grey swallows blue, the score is no longer evidence."
    ]
   }
  },
  {
   "id": "fdr",
   "category": "Probability",
   "aliases": [
    "fdr",
    "bh",
    "benjamini",
    "false-discovery",
    "multiplicity",
    "pvalue",
    "p-values"
   ],
   "thumbTick": 11,
   "frames": 23,
   "marks": [
    {
     "at": 0,
     "zh": "排队",
     "en": "Queue"
    },
    {
     "at": 2,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "多重检验",
    "subtitle": "一张报告单上有几个是假的",
    "tagline": "0.05 管的是每一次检验，不是这张单子",
    "handout": [
     "上一节问的是一个分数可不可信。一项研究要同时检验两万个基因：即使它们全都真的无差异，各按 0.05 判断也会报出一千个「显著」。0.05 管的是每一次检验，管不了整张报告单。",
     "两种现成做法都不理想：按 0.05 直接截取，二十个里混入两个假阳性；按 Bonferroni 除以检验数，只保留 2 个，漏掉 6 个真阳性。前者过松，后者过严。",
     "BH 换一个问法：不看每一次，而看收下的这一批里假的至多占几成。把 p 从小到大排，第 k 名跟 k*0.05/20 比，取最后一个越线的名次截断——按此收下，假的比例平均不超过 5%。"
    ]
   },
   "en": {
    "name": "Multiple testing",
    "subtitle": "how much of a list is wrong",
    "tagline": "five percent is a promise per test, not per list",
    "handout": [
     "The last section asked whether one score is trustworthy. A study tests twenty thousand genes: even if none of them differ, judging each at 0.05 reports a thousand. 0.05 governs each test, not the whole report.",
     "Both ready-made answers fall short: cutting at 0.05 keeps two false positives among twenty, while dividing by the test count keeps 2 and loses 6 true ones. One is too loose, the other too strict.",
     "BH asks a different question: not about each test, but about the share of false ones among those accepted. Sort the p values; compare the k-th with k*0.05/20; cut after the last rank above the line. What is kept then holds false findings at 5% on average."
    ]
   }
  },
  {
   "id": "quant",
   "category": "Probability",
   "aliases": [
    "quant",
    "em",
    "abundance",
    "rnaseq",
    "rsem"
   ],
   "thumbTick": 4,
   "frames": 8,
   "marks": [
    {
     "at": 0,
     "zh": "估计",
     "en": "Estimate"
    }
   ],
   "zh": {
    "name": "转录本定量",
    "subtitle": "read 分给转录本",
    "tagline": "不知道谁多，就一轮轮把份额挪过去",
    "handout": [
     "二代测序只给出短 read，不给出这条 read 来自哪个转录本。落在共享外显子上的 read，对所有包含该外显子的转录本都成立。",
     "两个未知量互相制约：不知丰度则无法分配 read，不知 read 归属则无法估计丰度。做法是交替进行——按当前丰度把每条 read 分配下去，再按分配结果重算丰度（EM 算法）。",
     "第一轮从三条等量出发，得到的是平均分配：看似合理，但它不会把共享的 read 转给独有外显子更多的转录本。此后每轮只移动少量份额，直至不再变化。"
    ]
   },
   "en": {
    "name": "Transcript abundance",
    "subtitle": "Reads split across isoforms",
    "tagline": "Split, count, repeat until the split stops moving",
    "handout": [
     "Short-read sequencing gives reads, not the isoform each read came from. A read inside a shared exon is consistent with every isoform that contains that exon.",
     "Two unknowns constrain each other: without abundances the reads cannot be assigned, and without assignments the abundances cannot be estimated. The method alternates: allocate every read under the current abundances, then re-estimate the abundances from the allocation.",
     "Starting from three equal isoforms gives an even split, which looks reasonable and never moves a shared read towards the isoform with more unique exons. Later rounds move small shares until nothing changes."
    ]
   }
  },
  {
   "id": "dispersion",
   "category": "Probability",
   "aliases": [
    "dispersion",
    "overdispersion",
    "negative-binomial",
    "bcv"
   ],
   "thumbTick": 7,
   "frames": 14,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "计数",
     "en": "Count"
    },
    {
     "at": 7,
     "zh": "收拢",
     "en": "Pool"
    },
    {
     "at": 13,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "过度离散",
    "subtitle": "过度离散 · 差异多少算差异",
    "tagline": "方差不是均值的函数，一个基因也估不出自己的噪声",
    "handout": [
     "前面各节都在估计一个数——一个丰度、一个分数、一个比值。本节讨论这些估计值的波动：同一份样品重复三次，结果会相差多少。",
     "最方便的做法是假定方差等于均值，即泊松分布。但生物学重复并非同一份样品：三次之间的差异远大于计数噪声，按泊松检验，六个基因中有四个显著。",
     "单个基因只有四个自由度，估出的离散度几乎全是噪声；把各基因的 (V-m) 与 m^2 分别累加再相除，即借用全体基因的信息估计一个共同的离散度。同一张表下，四个显著降为零。"
    ]
   },
   "en": {
    "name": "Overdispersion",
    "subtitle": "three runs of the same thing",
    "tagline": "variance is not a function of the mean, and one gene cannot measure its own noise",
    "handout": [
     "Earlier sections each estimated a number, an abundance, a score, a ratio. This one asks how much those estimates wobble when the same sample is measured three times.",
     "The convenient assumption is variance equal to mean, which is Poisson. Biological replicates are not the same sample, though: the spread between them far exceeds counting noise, and a Poisson test calls four of six genes significant.",
     "One gene has four degrees of freedom, so its own dispersion is almost pure noise; summing (V-m) and m^2 over all genes and dividing borrows information from the whole set to estimate one shared dispersion. The same table then yields no significant gene at all."
    ]
   }
  },
  {
   "id": "lambda",
   "category": "Probability",
   "aliases": [
    "lambda",
    "scoring-system",
    "nats"
   ],
   "thumbTick": 14,
   "frames": 29,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "算分",
     "en": "Score"
    },
    {
     "at": 17,
     "zh": "缩窄",
     "en": "Narrow"
    },
    {
     "at": 28,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "λ 从哪来",
    "subtitle": "一张表能不能用",
    "tagline": "整表同乘一个正数，λ 同比缩放；每格加常数则 λ 不存在",
    "handout": [
     "显著性一节把 lambda 当作打分系统的常数直接使用。它其实由打分表解出：十六格按各自的出现概率加权求和，和函数等于 1 的那个正根即 lambda。这个尺度下，随机比对的平均得分恰为零。",
     "两种看似无害的改动结果相反。整张表乘以一个正数只改变单位，lambda 随之除以该数；每格加上一个常数会使期望分数由负变正，和函数不再回到 1，lambda 不存在。",
     "和函数自 (0, 1) 出发，因为十六格概率之和为 1；在 0 处的斜率为期望分数。斜率为负时函数先下降再回升，回升处即 lambda；此处该值为 ln 3。"
    ]
   },
   "en": {
    "name": "Where lambda comes from",
    "subtitle": "whether a table is usable",
    "tagline": "Scaling the table scales lambda; adding a constant leaves no lambda at all",
    "handout": [
     "The significance screen uses lambda as a constant of the scoring system. It is solved from the matrix: weight the sixteen cells by their probabilities, and the positive root where the sum function equals 1 is lambda. At that scale a random alignment averages zero.",
     "Two harmless-looking edits give opposite results. Multiplying the matrix by a positive number changes units only, and lambda divides by it; adding a constant to every cell turns the expected score positive, the sum function never returns to 1, and no lambda exists.",
     "The sum function starts at (0, 1) because the sixteen probabilities sum to 1, and its slope at 0 is the expected score. With a negative slope it dips and rises, and where it returns to 1 is lambda; here that value is ln 3."
    ]
   }
  },
  {
   "id": "permutation",
   "category": "Probability",
   "aliases": [
    "permutation",
    "permutation-test",
    "shuffle",
    "randomization"
   ],
   "thumbTick": 13,
   "frames": 27,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "重发",
     "en": "Draw"
    },
    {
     "at": 25,
     "zh": "清点",
     "en": "Count"
    },
    {
     "at": 26,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "置换检验",
    "subtitle": "置换检验 · p 值的分母",
    "tagline": "分母是 B+1，不是 B：原样不动那一份也在里面",
    "handout": [
     "显著性一节拿到一列 p 值后直接截断，而这一列 p 值的来源从未演示。本节只回答一件事：十二个数分成两组、差为 45，这个 45 如何变为一个 p 值。",
     "最直接的做法是重排标签若干次，统计差值不小于观测的次数。若一次也没有，便写 p = 0.000——错在分母：原样不动的那一次也在其中，分子至少为 1。",
     "十二个数只有 924 种分组，全部枚举得 p = 0.002；而洗牌法最少只能报 0.040，相差十八倍，全部来自洗牌次数不足。"
    ]
   },
   "en": {
    "name": "Permutation test",
    "subtitle": "the denominator of a p value",
    "tagline": "the denominator is B + 1, not B: the split you started with counts too",
    "handout": [
     "The significance section takes a column of p values and cuts it, never showing where the column came from. This section answers one question: twelve numbers split into two groups with a difference of 45, how does 45 become a p value.",
     "The direct method permutes the labels and counts differences at least as large. If none occur it writes p = 0.000, which is wrong in the denominator: the unchanged arrangement is one of the permutations, so the numerator is at least one.",
     "Twelve numbers admit only 924 splits, and enumerating them gives p = 0.002; shuffling can report no lower than 0.040. The eighteenfold gap comes entirely from too few shuffles."
    ]
   }
  },
  {
   "id": "phred",
   "category": "Variation",
   "aliases": [
    "phred",
    "quality",
    "consensus",
    "pileup",
    "baseq"
   ],
   "thumbTick": 4,
   "frames": 8,
   "marks": [
    {
     "at": 0,
     "zh": "权衡",
     "en": "Weigh"
    }
   ],
   "zh": {
    "name": "碱基质量",
    "subtitle": "每个字母后面还有一个分数",
    "tagline": "两条 Q10 的证据不及一条 Q30",
    "handout": [
     "测序仪不只给出碱基字母，还给出每个碱基的质量值：Q30 对应千分之一的错误率，Q10 对应十分之一。前面各节把字母当作事实，本节还要给出它有多确定。",
     "按票数判定会出错：两条 read 为 A、一条为 G 即判为 A。但错误率是相乘的：支持的碱基保留 1 减错误率，不支持的三者平分，几条相乘后票多者未必胜出。",
     "仍是那张堆叠图：read 为行，位点为列。phase 一节只读字母，本节还读字母后的质量值。两条 Q10 对一条 Q30，可先判断该格判为哪个碱基、可信度多少，再与图对照。"
    ]
   },
   "en": {
    "name": "Base quality",
    "subtitle": "Every base carries a score",
    "tagline": "Two Q10s are worth less evidence than one Q30",
    "handout": [
     "A sequencer reports not only bases but a quality for each: Q30 means one error in a thousand, Q10 one in ten. Earlier sections took the letters as fact; this one also states how certain they are.",
     "Counting votes goes wrong: two reads say A, one says G, so call A. But error probabilities multiply: the supported base keeps one minus its error rate, the other three share it, and after multiplying, the majority does not always win.",
     "The same pileup, reads as rows and sites as columns. The phase screen read the letters; this one also reads the quality behind them. Two Q10 reads against one Q30: decide the call and its confidence, then check the figure."
    ]
   }
  },
  {
   "id": "phase",
   "category": "Variation",
   "aliases": [
    "phase",
    "phasing",
    "haplotype",
    "diploid",
    "whatshap"
   ],
   "thumbTick": 4,
   "frames": 9,
   "marks": [
    {
     "at": 0,
     "zh": "连线",
     "en": "Link"
    }
   ],
   "zh": {
    "name": "单倍型定相",
    "subtitle": "read 连起位点",
    "tagline": "定相块能连多长，取决于 read 跨多远",
    "handout": [
     "一串杂合位点：每个位点有两份碱基，一份来自父方、一份来自母方，测序只告诉你有哪两种字母，不告诉你哪份是哪份。定相就是把同一条染色体上的字母串回一条，能定多少由 read 跨多远决定。",
     "每条 read 跨过一段位点，记下沿途的字母。若它在两个位点上都读到字母，就说明这两点属于同一份或分属两份；把判断沿段传下去，说得通的位点连成定相块。块内能定先后与归属，块与块之间不能。",
     "读的顺序：read 一条条来，先把位点连成块，再在块内给两份染色体定方向；矛盾的那条不并入。出现碎块时想想——是 read 太短，还是跨过缺口的那条 read 说反了？"
    ]
   },
   "en": {
    "name": "Haplotype phasing",
    "subtitle": "reads link the sites",
    "tagline": "how far a block reaches depends on how far a read does",
    "handout": [
     "A run of heterozygous sites: each has two bases, one from each parent, and sequencing tells you the two letters, not which copy is which. Phasing puts one chromosome's letters back in a row; with short reads, how much can be settled depends on read length.",
     "Each read crosses a stretch of sites and records the letters it sees. If a read sees letters at two sites, those sites share a copy or differ; passing that judgement along ties agreeing sites into a phase block. Inside a block order and copy can be settled; between blocks they cannot.",
     "So the order of reading is: reads arrive one by one, first tie the sites into blocks, then give each block's two copies a direction. A contradictory read is not joined. When two blocks appear, ask why short reads leave pieces - is the read short, or did the read across the gap contradict the rest?"
    ]
   }
  },
  {
   "id": "hwe",
   "category": "Variation",
   "aliases": [
    "hwe",
    "hardy-weinberg",
    "wahlund",
    "inbreeding"
   ],
   "thumbTick": 4,
   "frames": 8,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "计数",
     "en": "Count"
    },
    {
     "at": 2,
     "zh": "求比",
     "en": "Ratio"
    },
    {
     "at": 5,
     "zh": "判同义",
     "en": "Classify"
    },
    {
     "at": 7,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "哈迪–温伯格",
    "subtitle": "哈迪–温伯格 · 杂合子偏少",
    "tagline": "F_IS 说的是少了多少，不是为什么少",
    "handout": [
     "等位基因频率确定后，三种基因型的比例随之确定：随机交配只是一次乘法。因此一个位点的基因型表只有一个自由度——杂合子偏多还是偏少。",
     "看到杂合子偏少就归因于近交，是最常见的误判。有一类群体并不存在近交：两个等位频率不同的亚群混合，杂合子同样会减少（Wahlund 效应）。",
     "减少的比例恰等于亚群间的 F_ST，即由分层解释的那一部分。因此 F_IS 只说明杂合子少了多少，原因需回到亚群结构去看。"
    ]
   },
   "en": {
    "name": "Hardy-Weinberg",
    "subtitle": "inbreeding and pooling look alike",
    "tagline": "F_IS says how much is missing, not why",
    "handout": [
     "Once allele frequencies are fixed the genotype proportions follow: random mating is one multiplication. A genotype table for one locus therefore has a single degree of freedom, whether heterozygotes are over- or under-represented.",
     "Reading a heterozygote deficit as inbreeding is the commonest mistake. Some populations have no inbreeding at all: mixing two subpopulations with different allele frequencies reduces heterozygotes just the same, the Wahlund effect.",
     "The shortfall equals F_ST between the subpopulations, the part that stratification explains. F_IS therefore reports how many heterozygotes are missing, and the reason has to be sought in population structure."
    ]
   }
  },
  {
   "id": "dnds",
   "category": "Population",
   "aliases": [
    "dnds",
    "dn-ds",
    "kaks",
    "ka-ks",
    "omega",
    "selection",
    "nei"
   ],
   "thumbTick": 9,
   "frames": 19,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "判同义",
     "en": "Classify"
    },
    {
     "at": 16,
     "zh": "算分",
     "en": "Score"
    },
    {
     "at": 17,
     "zh": "校正",
     "en": "Correct"
    },
    {
     "at": 18,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "同义与非同义",
    "subtitle": "两个物种的同一段基因差在哪里",
    "tagline": "数密码子会把净化看成正选择",
    "handout": [
     "上一节的密码表只说明一个三联体编码什么，没有说明两个物种的同一段基因差几个碱基。第三位改变常常不改变氨基酸，第二位改变则几乎总是改变——同一处变化，代价不同。",
     "直觉的做法是数密码子：氨基酸改变的记为非同义，未改变的记为同义，四比二得 2.0，据此报告正选择。错在分母：可同义改变的位置并不等于第三位，须按每个密码子的简并度逐一计数。",
     "一个密码子有两处差异时，先发生哪一处无法确定；两条路径都计入再取平均，并补上同一处发生两次替换的情形。同一份数据，按密码子数是 2.0，按位点校正后是 0.34。"
    ]
   },
   "en": {
    "name": "Synonymous and not",
    "subtitle": "where two species differ",
    "tagline": "counting codons reads purifying selection as positive",
    "handout": [
     "The codon table says what a triplet encodes, not how many bases two species differ by. A change in the third position often keeps the amino acid and one in the second almost never does: the same substitution, a different cost.",
     "The intuitive method counts codons: changes that alter the amino acid are non-synonymous, the rest synonymous, four against two gives 2.0, and positive selection is declared. The denominator is wrong: synonymous sites are not simply third positions, and degeneracy must be counted codon by codon.",
     "When a codon differs at two sites, which changed first is unknown: count both paths and average, and add the case of two substitutions at one site. On the same data, counting codons gives 2.0 and the site-corrected ratio gives 0.34."
    ]
   }
  },
  {
   "id": "fst",
   "category": "Population",
   "aliases": [
    "fst",
    "gst",
    "differentiation",
    "population"
   ],
   "thumbTick": 7,
   "frames": 15,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "数对",
     "en": "Count"
    },
    {
     "at": 13,
     "zh": "求比",
     "en": "Ratio"
    },
    {
     "at": 14,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "群体分化",
    "subtitle": "同一个物种分成两群，差了多少",
    "tagline": "差多少要跟自己的上限比，不是跟 1 比",
    "handout": [
     "前面各节比较序列、统计测序、计算分数；本节问的是另一类问题：同一物种分成两个群体时，群体之间差多少，这个差异算大还是算小。",
     "直觉的做法是比较等位频率：一个位点 8:2 对 4:6，差 0.4。但两群内部仍有变异，同样的 0.4 在多样性高的位点上只折成很小的比例。",
     "把两群合并计 Ht，分开计算平均的 Hs，(Ht-Hs)/Ht 即由分为两群所解释的比例。十二个位点逐个数，分子分母分别累加后相除。",
     "该比值的上限不是 1：两群内部仍有变异时，上限为 (1-Hs)/(1+Hs)。因此 0.14 也可能意味着已经走完了上限的三成四。"
    ]
   },
   "en": {
    "name": "Population structure",
    "subtitle": "one species split in two",
    "tagline": "the ratio has a ceiling, and it is not one",
    "handout": [
     "Earlier sections compared sequences, counted reads and scored alignments; this one asks a different question: when one species is split into two populations, how much do they differ, and is that a lot or a little.",
     "The intuitive measure is the allele frequency difference: 8:2 against 4:6 differs by 0.4. But each population still varies internally, so the same 0.4 folds into a much smaller fraction at a site with high diversity.",
     "Pool the two populations for Ht, average the within-population Hs, and (Ht-Hs)/Ht is the share explained by the split. Count the twelve loci one by one, sum numerator and denominator, then divide.",
     "The ratio is not capped at 1: with variation inside the populations the ceiling is (1-Hs)/(1+Hs). A value of 0.14 can therefore be 34% of what is attainable."
    ]
   }
  },
  {
   "id": "coalescent",
   "category": "Population",
   "aliases": [
    "coalescent",
    "kingman",
    "genealogy",
    "mrca"
   ],
   "thumbTick": 4,
   "frames": 9,
   "marks": [
    {
     "at": 0,
     "zh": "回溯",
     "en": "Traceback"
    }
   ],
   "zh": {
    "name": "溯祖过程",
    "subtitle": "溯祖过程 · 八条序列回追",
    "tagline": "一个群内部的祖先，不是物种起源",
    "handout": [
     "前面各节都在给定数据下建树；本节讨论树的来源：在同一个群体中取若干条序列，沿时间回溯，两两合并，直到只剩一条。N 按基因拷贝数计，时间轴与通常方向相反。",
     "合并速率与谱系数的平方成正比：8 条有 28 对可选，2 条只有 1 对。首次合并平均等 2N/56 ≈ 0.04N 代，末次为 N 代，相差 28 倍；深度因此不与样本数成正比。",
     "这一份回溯 1.19N 代，期望 1.75N；两条序列为 1N：样本增至四倍，期望深度只增至 1.75 倍。增加样本主要增加分离位点。把基因谱系的分叉时间当物种分化时间，是常见误读。"
    ]
   },
   "en": {
    "name": "Coalescent",
    "subtitle": "coalescent · eight sequences, walking back",
    "tagline": "a genealogy is not a species tree",
    "handout": [
     "Earlier sections build a tree from given data; this one asks where the tree comes from. Take several sequences from one population, trace them back in time, and merge pairs until one remains. N counts gene copies, and the time axis runs the other way.",
     "The merger rate goes as the square of the lineage count: 28 pairs at eight lineages, 1 at two. The first merger averages 2N/56, about 0.04N generations, the last N: a factor of 28, so depth is not proportional to sample size.",
     "This run reaches its ancestor at 1.19N, expected 1.75N; two sequences at 1N: four times the sample buys 1.75 times the expected depth. More sequences buy segregating sites, not depth. Reading a gene genealogy's split as a species divergence is the usual mistake."
    ]
   }
  },
  {
   "id": "linkage",
   "category": "Population",
   "aliases": [
    "linkage",
    "recombination",
    "haldane",
    "lod",
    "chiasma"
   ],
   "thumbTick": 5,
   "frames": 11,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "计数",
     "en": "Count"
    },
    {
     "at": 5,
     "zh": "求比",
     "en": "Ratio"
    },
    {
     "at": 8,
     "zh": "换算",
     "en": "Convert"
    },
    {
     "at": 10,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "连锁与重组",
    "subtitle": "两个位点之间隔多远",
    "tagline": "重组率不能相加，距离可以",
    "handout": [
     "同一条染色体上的两个位点在减数分裂中可能被交换拆开，拆开的比例即重组率。前面几节比较群体之间、物种之间的差异，本节比较同一条染色体上两个位点的距离。",
     "直觉的算法是把两段重组率相加：0.30 + 0.30 = 0.60。但重组率是概率，上限为 1/2；两段各发生一次交换时，两端的组合又恢复原状，故 0.60 不可能出现。",
     "双交换要扣两次：一次因为它在两段中都被计入，一次因为它还原了两端的组合。Haldane 映射把重组率换成平均交换次数后再相加，换回重组率仍为 0.42。"
    ]
   },
   "en": {
    "name": "Linkage",
    "subtitle": "how far apart two loci sit",
    "tagline": "recombination fractions do not add up; distances do",
    "handout": [
     "Two loci on one chromosome can be separated by crossing over in meiosis, and the fraction separated is the recombination rate. Earlier sections compared populations and species; this one measures the distance between two loci on one chromosome.",
     "The intuitive sum is 0.30 + 0.30 = 0.60. But a recombination rate is a probability capped at 1/2, and one crossover in each segment restores the outer combination, so 0.60 cannot occur.",
     "Double crossovers are over-counted twice: once because each segment counts them, once because they undo the outer combination. The Haldane map converts rates to mean crossover counts, adds those, and converts back to 0.42."
    ]
   }
  },
  {
   "id": "ld",
   "category": "Population",
   "aliases": [
    "ld",
    "linkage-disequilibrium",
    "disequilibrium"
   ],
   "thumbTick": 3,
   "frames": 7,
   "marks": [
    {
     "at": 0,
     "zh": "验证",
     "en": "Test"
    },
    {
     "at": 1,
     "zh": "计数",
     "en": "Count"
    },
    {
     "at": 2,
     "zh": "求比",
     "en": "Ratio"
    },
    {
     "at": 4,
     "zh": "判同义",
     "en": "Classify"
    },
    {
     "at": 6,
     "zh": "验证",
     "en": "Test"
    }
   ],
   "zh": {
    "name": "连锁不平衡",
    "subtitle": "连锁不平衡 · r² 的上限",
    "tagline": "上限由频率定，不由连锁定",
    "handout": [
     "连锁不平衡这一名称两端都容易误解：检出它既不说明两个位点在一条染色体上，也不说明群体不处于平衡。它只说明四种单倍型的频率不按各自频率之积分布。",
     "偏离量记为 D。D 随等位频率变化，故再除以两个位点频率的方差并开方，得 r，即两列 0/1 数据的相关系数。",
     "r² 到不了 1，除非两个位点频率相等或互补；否则四格会在相关系数到顶前就不够分。第三个样例 AB 格为空，D 已到上限，r² 仍只有 0.643——那是该频率下的满分。"
    ]
   },
   "en": {
    "name": "Linkage disequilibrium",
    "subtitle": "r2 measures association, not linkage",
    "tagline": "the ceiling comes from the frequencies",
    "handout": [
     "Linkage disequilibrium is misread at both ends of its name: it shows neither that two loci share a chromosome nor that the population is out of equilibrium. It shows only that the four haplotype frequencies do not equal the products of allele frequencies.",
     "The deviation is D. D moves with allele frequency, so divide by the variance at the two loci and take the square root: r, the correlation coefficient of two columns of zeros and ones.",
     "r2 cannot reach 1 unless the two loci have equal or complementary frequencies; otherwise the four cells run out of room first. In the third example AB is empty, D is at its ceiling, and r2 is still 0.643 - a full score at those frequencies."
    ]
   }
  }
 ]
};
