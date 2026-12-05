//! The haploid k-mer spectrum: one copy, so two stretches and one division.
//!
//! This is the screen before [`spectrum`](super::spectrum). A bacterium has a
//! single chromosome: no second copy to make a heterozygous shoulder, no
//! half-depth bell, no question of which of three positions is the divisible
//! one. What is left is the argument in its shortest form — the error pile on
//! the left, one bell in the middle, and the genome's size in the bell's
//! position. Learning to read that here is what makes the eukaryotic screen's
//! two extra stretches a detail rather than a wall.
//!
//! The drawing, the dials and the state all live in `spectrum.rs`; this file
//! owns only what is particular to the haploid reading: its name in the
//! gallery and its handout.

use crate::loc::Phrase;
use crate::scene::{Category, Meta, Scene};

/// What the gallery and the subtitle call this scene.
pub static META: Meta = Meta {
    scene: Scene::Microbe,
    name: Phrase::new("细菌的频谱", "bacterial spectrum"),
    subtitle: Phrase::new("一份拷贝 · 两段", "one copy · two stretches"),
    tagline: Phrase::new(
        "单倍体只有一个峰：扔掉错误堆，剩下的除以峰位",
        "One copy gives one bell: drop the error pile and divide by where it sits",
    ),
    template: crate::layout::Template::Figure,
    category: Category::Survey,
    aliases: &["microbe", "bacteria", "bacterium", "haploid", "coli"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "要给一条未拼装的细菌染色体估计大小，拼装需要数天，而数 k-mer 只需一遍：统计每个 21-mer 的出现次数，横轴为次数，纵轴为该次数的不同 k-mer 种数。",
    "Estimating the size of an unassembled bacterial chromosome takes days by assembly and one pass by k-mer counting: count each 21-mer, plot counts on the x axis and the number of distinct k-mers with that count on the y.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "用总 k-mer 数除以平均覆盖度会出错。测序错误的 k-mer 大多只出现一次，把均值由 30 拉低到 17，据此得到的基因组偏大约八成。",
    "Dividing the total k-mer count by the mean coverage goes wrong. Error k-mers mostly occur once, dragging the mean from 30 down to 17, which inflates the genome by about 80%.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "图中只有两段：左侧错误堆，右侧钟形峰。谷底在第 9 格，左侧全部丢弃，总种数除以峰位 29，得 4.7 Mb。细菌基因组只有一份拷贝，半深处的肩峰并不存在。",
    "The curve has two parts: an error heap on the left, a bell on the right. The trough sits at 9, everything left of it is discarded, and the total divided by the peak at 29 gives 4.7 Mb. A bacterial genome is single-copy, so no half-depth shoulder appears.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "控制条右端的三个滑块分别为深度、错误率与重复序列比例。深度由 25 增至 45，峰右移，错误堆按 e*l*k 增高，估计值只在几个百分点内变动。",
    "The three sliders are depth, error rate and repeat fraction. Depth from 25 to 45 moves the peak right and raises the error heap with it, while the estimate moves by a few percent.",
);
