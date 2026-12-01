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
    sheet: crate::layout::Sheet::Stage,
    category: Category::Survey,
    aliases: &["microbe", "bacteria", "bacterium", "haploid", "coli"],
    handout: &[HANDOUT_1, HANDOUT_2, HANDOUT_3, HANDOUT_4],
};

const HANDOUT_1: Phrase = Phrase::new(
    "想给一条没拼过的细菌染色体量大小，拼装要几天，数 k-mer 只要一遍：把读到的每个 21 字短串记下出现几次，横轴是次数，纵轴是有多少种串。",
    "Sizing an unassembled bacterial chromosome by assembly takes days; counting k-mers takes one pass. Note how often each 21-letter string occurs, then plot the count against how many distinct strings have it.",
);
const HANDOUT_2: Phrase = Phrase::new(
    "最省事的错办法是总数除以平均覆盖度。读错的短串大多只出现一次，把平均值从 30 拽到 17；除出来的基因组八 Mb 多，比真的大了八成。",
    "The obvious wrong move divides the total by the mean coverage. Bad strings are mostly seen once, dragging the mean from 30 down to 17, so the genome comes out above eight megabases — four fifths too large.",
);
const HANDOUT_3: Phrase = Phrase::new(
    "图上只有两段：左边错误堆，右边一座钟形。谷在第九格，左边全扔掉，总数除以峰位 29，得到 4.7 Mb。细菌只有一份拷贝，半深那条肩根本不存在。",
    "The plot holds two stretches: the error pile on the left, one bell on the right. The trough is at nine; drop everything left of it and divide the total by the peak at 29 to get 4.7 Mb. One copy means no half-depth shoulder at all.",
);
const HANDOUT_4: Phrase = Phrase::new(
    "控制条右端的三个滑块属于你：深度、错误率、重复。深度从 25 拖到 45，峰右移，错误堆按 ε·λ·k 一起长高，估计值只在几个百分点内动。",
    "Three dials on the transport bar are yours: depth, error rate, repeats. Drag depth from 25 to 45 and the bell moves right while the error pile grows with it, since that pile is ε·λ·k; the estimate stays within a few percent.",
);
