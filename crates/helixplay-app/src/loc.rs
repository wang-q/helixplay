//! Language and the interface strings that are not tied to one scene.
//!
//! Scene copy lives with its scene: either as consts in `scene/<name>.rs`,
//! written in both languages next to the code that uses them, or — for a scene
//! whose copy has moved — as `key: text` lines in
//! `assets/scenes/<name>/copy.{zh,en}.txt`, reached through [`Phrase::asset`]
//! and [`crate::copy`]. What stays here is the shell — the help card, the
//! gallery, the transport bar — plus the two primitives every scene writes
//! against: [`Lang`] and [`Phrase`].

use bevy::prelude::Resource;

/// UI language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    /// Simplified Chinese.
    #[default]
    Zh,
    /// English.
    En,
}

/// One string in both languages.
///
/// Most scenes write these as consts beside the code that uses them and build
/// them with [`Phrase::new`]: a missing translation then fails the build rather
/// than showing an empty label. A scene whose copy an author edits without
/// touching Rust builds them with [`Phrase::asset`] instead, which names a key
/// in `assets/scenes/<dir>/copy.{zh,en}.txt`; [`get`](Phrase::get) is then the
/// only way to reach the text, and a key missing from either file is a panic
/// with the path and the line in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    source: Source,
}

/// Where a phrase's two halves come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// Written at the use site.
    Inline {
        /// Chinese text.
        zh: &'static str,
        /// English text.
        en: &'static str,
    },
    /// Read from the scene's copy file at `key`.
    Asset {
        /// Directory under `assets/scenes/`.
        dir: &'static str,
        /// Key in that directory's two files.
        key: &'static str,
    },
}

impl Phrase {
    /// Builds a phrase from two literals; both halves must be non-empty.
    pub const fn new(zh: &'static str, en: &'static str) -> Self {
        assert!(!zh.is_empty(), "a phrase needs Chinese text");
        assert!(!en.is_empty(), "a phrase needs English text");
        Self {
            source: Source::Inline { zh, en },
        }
    }

    /// Builds a phrase that reads `key` from `assets/scenes/<dir>/copy.*.txt`.
    pub const fn asset(dir: &'static str, key: &'static str) -> Self {
        assert!(!dir.is_empty(), "an asset phrase needs a directory");
        assert!(!key.is_empty(), "an asset phrase needs a key");
        Self {
            source: Source::Asset { dir, key },
        }
    }

    /// The text in `lang`.
    ///
    /// Panics when an asset phrase names a key the files do not carry: a
    /// missing paragraph on screen is worse than a stop with the file name.
    pub fn get(&self, lang: Lang) -> &'static str {
        self.resolved(lang).unwrap_or_else(|| match self.source {
            Source::Asset { dir, key } => panic!(
                "assets/scenes/{dir}/copy.{}.txt has no `{key}`",
                match lang {
                    Lang::Zh => "zh",
                    Lang::En => "en",
                }
            ),
            Source::Inline { .. } => unreachable!("an inline phrase always resolves"),
        })
    }

    /// The text in `lang`, or `None` when the file does not carry the key.
    pub fn resolved(&self, lang: Lang) -> Option<&'static str> {
        match self.source {
            Source::Inline { zh, en } => Some(match lang {
                Lang::Zh => zh,
                Lang::En => en,
            }),
            Source::Asset { dir, key } => crate::copy::lookup(dir, key, lang),
        }
    }

    /// The Chinese text, for the call sites that draw one language only.
    pub fn zh(&self) -> &'static str {
        self.get(Lang::Zh)
    }

    /// The English text, for the tests that compare against a literal.
    #[cfg(test)]
    pub fn en(&self) -> &'static str {
        self.get(Lang::En)
    }

    /// True when this phrase reads its text from a file.
    ///
    /// Test-only: the screen never asks where a string came from, but a scene
    /// that has moved to `assets/scenes/` wants to say so out loud, and a scene
    /// still holding literals would silently pass the "every key resolves"
    /// test without testing anything.
    #[cfg(test)]
    pub fn is_asset(&self) -> bool {
        matches!(self.source, Source::Asset { .. })
    }

    /// The directory this phrase reads from, when it is a file's phrase.
    ///
    /// The screen's own name is the phrase every screen has, so its directory
    /// is the directory: that is how `--scene`'s spellings are looked up
    /// (`copy::answers_to`) without a `Meta` field repeating the path.
    pub const fn asset_dir(&self) -> Option<&'static str> {
        match self.source {
            Source::Asset { dir, .. } => Some(dir),
            Source::Inline { .. } => None,
        }
    }
}

/// Current language, shared by every text system.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Loc {
    /// Active language.
    pub lang: Lang,
}

/// A translatable interface label.
///
/// Scene names, taglines and handout paragraphs are not here: they are
/// [`Phrase`]s in the scene files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    CategoryGeneticCode,
    CategoryBasics,
    CategoryMapping,
    CategoryPairwise,
    CategoryPhylogeny,
    CategoryMultiple,
    CategorySurvey,
    CategoryProbability,
    CategoryVariation,
    CategoryPopulation,
    PhaseRead,
    PhaseFill,
    PhaseBuild,
    PhaseTrace,
    PhaseMerge,
    PhaseScan,
    PhaseSearch,
    PhaseSort,
    PhaseSeed,
    PhaseAssign,
    PhaseRecenter,
    PhaseWalk,
    PhaseCount,
    PhaseTest,
    PhaseInsert,
    PhaseConsensus,
    PhaseClimb,
    PhaseJoin,
    PhaseRank,
    PhasePrune,
    PhaseCut,
    PhaseSample,
    PhaseConvert,
    PhaseTable,
    PhaseGreedy,
    PhaseBest,
    PhaseWave,
    PhaseRise,
    PhaseFall,
    PhaseNarrow,
    PhaseNest,
    PhaseEstimate,
    PhaseLink,
    PhaseWeigh,
    PhaseTally,
    PhaseScore,
    PhaseSpread,
    PhaseSeen,
    PhaseOrder,
    PhaseClassify,
    PhaseCorrect,
    PhaseRatio,
    PhasePool,
    PhaseDraw,
    /// `E 样例`, printed only where there is more than one to step through.
    ///
    /// A scene with a single example printed this too, until 2026-12-05: the
    /// key did nothing there, and the line promised a move that could not
    /// happen.
    HintExample,
    /// The keys that change the page rather than the picture.
    HintTail,
    HintLead,
    GalleryTitle,
    NowPlaying,
    /// Marks the screen the app opens on, in the drawer's list.
    GalleryStart,
    GalleryHint,
    GalleryCount,
    HandoutTitle,
    HandoutFooter,
    HelpTitle,
    HelpPlay,
    HelpStep,
    HelpGallery,
    HelpExample,
    HelpKnobName,
    /// Name of the dragging gesture, printed when the scene's dial is a slider.
    HelpDialName,
    HelpKnob,
    HelpLang,
    HelpSpeed,
    HelpRestart,
    HelpSelf,
    HelpHandout,
    HelpHide,
    HelpFullscreen,
    HelpShot,
    HelpClose,
    ShotSaved,
}

impl Key {
    /// Chinese text.
    pub fn zh(self) -> &'static str {
        match self {
            Key::CategoryGeneticCode => "遗传密码子",
            Key::CategoryBasics => "基础",
            Key::CategoryMapping => "图谱与重排",
            Key::CategoryPairwise => "双序列比对",
            Key::CategoryPhylogeny => "距离、树与聚类",
            Key::CategoryMultiple => "多序列与结构",
            Key::CategorySurvey => "基因组调查",
            Key::CategoryProbability => "概率模型",
            Key::CategoryVariation => "变异与个体",
            Key::CategoryPopulation => "进化与群体",
            Key::PhaseRead => "读码",
            Key::PhaseFill => "填表",
            Key::PhaseBuild => "建树",
            Key::PhaseTrace => "回溯",
            Key::PhaseMerge => "聚类",
            Key::PhaseScan => "扫描",
            Key::PhaseSearch => "搜索",
            Key::PhaseSort => "重排",
            Key::PhaseSeed => "摆中心",
            Key::PhaseAssign => "分配",
            Key::PhaseRecenter => "重算",
            Key::PhaseWalk => "拼接",
            Key::PhaseCount => "计数",
            Key::PhaseTest => "验证",
            Key::PhaseInsert => "插入",
            Key::PhaseConsensus => "共识",
            Key::PhaseClimb => "上行",
            Key::PhaseJoin => "汇合",
            Key::PhaseRank => "看等级",
            Key::PhasePrune => "剪枝",
            Key::PhaseCut => "切 k-mer",
            Key::PhaseSample => "抽样",
            Key::PhaseConvert => "换算",
            Key::PhaseTable => "距离表",
            Key::PhaseGreedy => "贪心",
            Key::PhaseBest => "逐块",
            Key::PhaseWave => "波前",
            Key::PhaseRise => "上行",
            Key::PhaseFall => "下行",
            Key::PhaseNarrow => "缩窄",
            Key::PhaseNest => "嵌套",
            Key::PhaseEstimate => "估计",
            Key::PhaseLink => "连线",
            Key::PhaseWeigh => "权衡",
            Key::PhaseTally => "数对",
            Key::PhaseScore => "算分",
            Key::PhaseSpread => "落位",
            Key::PhaseSeen => "清点",
            Key::PhaseOrder => "排队",
            Key::PhaseClassify => "判同义",
            Key::PhaseCorrect => "校正",
            Key::PhaseRatio => "求比",
            Key::PhasePool => "收拢",
            Key::PhaseDraw => "重发",
            Key::HintExample => "E 样例",
            Key::HintTail => "G 画廊 · H 帮助",
            // The one key a newcomer needs first, printed brighter and ahead of
            // the rest of the line.
            Key::HintLead => "T 讲义",
            Key::GalleryTitle => "画廊",
            Key::NowPlaying => "正在播放",
            Key::GalleryStart => "从这里开始",
            Key::GalleryHint => "↑↓ 选择 · Enter 或点击 打开 · G / Esc 关闭",
            Key::GalleryCount => "个场景",
            Key::HandoutTitle => "讲义",
            Key::HandoutFooter => "Esc / T 关闭后按键才生效 · G 换场景 · L 中英",
            Key::HelpTitle => "操作说明",
            Key::HelpPlay => "播放 / 暂停",
            Key::HelpStep => "前进 / 后退一步（Shift 跳 10 步）",
            Key::HelpGallery => "打开画廊",
            Key::HelpExample => "换下一个样例",
            Key::HelpKnobName => "点按钮",
            Key::HelpDialName => "拖滑块",
            Key::HelpKnob => "控制条右端：换这一屏的设置",
            Key::HelpLang => "中英切换",
            Key::HelpSpeed => "快 / 慢",
            Key::HelpRestart => "从头重播",
            Key::HelpSelf => "帮助",
            Key::HelpHandout => "这一屏的讲义",
            Key::HelpHide => "隐藏界面",
            Key::HelpFullscreen => "全屏 / 窗口",
            Key::HelpShot => "截图",
            Key::HelpClose => "关面板 / 退出",
            Key::ShotSaved => "截图已保存：helixplay-screenshot.png",
        }
    }

    /// English text.
    pub fn en(self) -> &'static str {
        match self {
            Key::CategoryGeneticCode => "Genetic code",
            Key::CategoryBasics => "Basics",
            Key::CategoryMapping => "Maps and reversals",
            Key::CategoryPairwise => "Pairwise",
            Key::CategoryPhylogeny => "Distance, trees and clustering",
            Key::CategoryMultiple => "Multiple and structure",
            Key::CategorySurvey => "Genome survey",
            Key::CategoryProbability => "Probability",
            Key::CategoryVariation => "Variation",
            Key::CategoryPopulation => "Evolution & populations",
            Key::PhaseRead => "Read",
            Key::PhaseFill => "Fill",
            Key::PhaseBuild => "Build",
            Key::PhaseTrace => "Traceback",
            Key::PhaseMerge => "Merge",
            Key::PhaseScan => "Scan",
            Key::PhaseSearch => "Search",
            Key::PhaseSort => "Reorder",
            Key::PhaseSeed => "Seed",
            Key::PhaseAssign => "Assign",
            Key::PhaseRecenter => "Recentre",
            Key::PhaseWalk => "Assemble",
            Key::PhaseCount => "Count",
            Key::PhaseTest => "Test",
            Key::PhaseInsert => "Insert",
            Key::PhaseConsensus => "Consensus",
            Key::PhaseClimb => "Climb",
            Key::PhaseJoin => "Join",
            Key::PhaseRank => "Rank",
            Key::PhasePrune => "Prune",
            Key::PhaseCut => "Cut",
            Key::PhaseSample => "Sample",
            Key::PhaseConvert => "Convert",
            Key::PhaseTable => "Distances",
            Key::PhaseGreedy => "Greedy",
            Key::PhaseBest => "Best",
            Key::PhaseWave => "Waves",
            Key::PhaseRise => "Up",
            Key::PhaseFall => "Down",
            Key::PhaseNarrow => "Narrow",
            Key::PhaseNest => "Nest",
            Key::PhaseEstimate => "Estimate",
            Key::PhaseLink => "Link",
            Key::PhaseWeigh => "Weigh",
            Key::PhaseTally => "Count",
            Key::PhaseScore => "Score",
            Key::PhaseSpread => "Landing",
            Key::PhaseSeen => "Count",
            Key::PhaseOrder => "Queue",
            Key::PhaseClassify => "Classify",
            Key::PhaseCorrect => "Correct",
            Key::PhaseRatio => "Ratio",
            Key::PhasePool => "Pool",
            Key::PhaseDraw => "Draw",
            Key::HintExample => "E example",
            Key::HintTail => "G gallery · H help",
            Key::HintLead => "T handout",
            Key::GalleryTitle => "Gallery",
            Key::NowPlaying => "now playing",
            Key::GalleryStart => "start here",
            Key::GalleryHint => "↑↓ select · Enter or click opens · G / Esc close",
            Key::GalleryCount => "scenes",
            Key::HandoutTitle => "Handout",
            Key::HandoutFooter => {
                "Esc / T closes — keys work again after · G next scene · L language"
            }
            Key::HelpTitle => "Controls",
            Key::HelpPlay => "play / pause",
            Key::HelpStep => "one step back / forward (Shift jumps 10)",
            Key::HelpGallery => "open the gallery",
            Key::HelpExample => "next example",
            Key::HelpKnobName => "Buttons",
            Key::HelpDialName => "Drag",
            Key::HelpKnob => "on the right of the bar: this screen's settings",
            Key::HelpLang => "switch language",
            Key::HelpSpeed => "faster / slower",
            Key::HelpRestart => "restart from the top",
            Key::HelpSelf => "help",
            Key::HelpHandout => "handout for this scene",
            Key::HelpHide => "hide the HUD",
            Key::HelpFullscreen => "fullscreen / window",
            Key::HelpShot => "screenshot",
            Key::HelpClose => "close panel / quit",
            Key::ShotSaved => "screenshot saved: helixplay-screenshot.png",
        }
    }
}

impl Loc {
    /// Builds the resource from the CLI language flag.
    pub fn from_option(value: Option<&str>) -> Self {
        let lang = match value.map(str::to_ascii_lowercase).as_deref() {
            Some("en") => Lang::En,
            _ => Lang::Zh,
        };
        Self { lang }
    }

    /// Text for `key` in the active language.
    pub fn text(&self, key: Key) -> &'static str {
        match self.lang {
            Lang::Zh => key.zh(),
            Lang::En => key.en(),
        }
    }

    /// The hint line, assembled from the keys that are live on this screen.
    ///
    /// One fact is left that can shorten it: a scene with a single example has
    /// nothing to step through, so `E` drops out. `T`, `G` and `H` work on
    /// every screen. The transport keys used to open the line; the panel in the
    /// corner already prints "play · 1×" beside the groove, and a legend for a
    /// control that carries its own label is one more line to read.
    ///
    /// Assembled rather than picked from a table of variants — the old table
    /// had one variant per combination and was already wrong about the second
    /// fact, offering `E 样例` on the four scenes where the key does nothing.
    pub fn hint(&self, example: bool) -> String {
        let mut parts = Vec::with_capacity(3);
        parts.push(self.text(Key::HintLead));
        if example {
            parts.push(self.text(Key::HintExample));
        }
        parts.push(self.text(Key::HintTail));
        parts.join(" · ")
    }

    /// Flips between the two languages.
    pub fn toggle(&mut self) {
        self.lang = match self.lang {
            Lang::Zh => Lang::En,
            Lang::En => Lang::Zh,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every interface label must exist in both languages.
    const ALL: &[Key] = &[
        Key::CategoryGeneticCode,
        Key::CategoryBasics,
        Key::CategoryMapping,
        Key::CategoryPairwise,
        Key::CategoryPhylogeny,
        Key::CategoryMultiple,
        Key::CategorySurvey,
        Key::CategoryProbability,
        Key::CategoryVariation,
        Key::CategoryPopulation,
        Key::PhaseRead,
        Key::PhaseFill,
        Key::PhaseBuild,
        Key::PhaseTrace,
        Key::PhaseMerge,
        Key::PhaseScan,
        Key::PhaseSearch,
        Key::PhaseSort,
        Key::PhaseSeed,
        Key::PhaseAssign,
        Key::PhaseRecenter,
        Key::PhaseWalk,
        Key::PhaseCount,
        Key::PhaseTest,
        Key::PhaseInsert,
        Key::PhaseConsensus,
        Key::PhaseClimb,
        Key::PhaseJoin,
        Key::PhaseRank,
        Key::PhasePrune,
        Key::PhaseCut,
        Key::PhaseSample,
        Key::PhaseConvert,
        Key::PhaseTable,
        Key::PhaseGreedy,
        Key::PhaseBest,
        Key::PhaseWave,
        Key::PhaseRise,
        Key::PhaseFall,
        Key::PhaseNarrow,
        Key::PhaseNest,
        Key::PhaseEstimate,
        Key::PhaseLink,
        Key::PhaseWeigh,
        Key::PhaseTally,
        Key::PhaseScore,
        Key::PhaseSpread,
        Key::PhaseSeen,
        Key::PhaseOrder,
        Key::PhaseClassify,
        Key::PhaseCorrect,
        Key::PhaseRatio,
        Key::PhasePool,
        Key::PhaseDraw,
        Key::HintExample,
        Key::HintTail,
        Key::HintLead,
        Key::GalleryTitle,
        Key::NowPlaying,
        Key::GalleryStart,
        Key::GalleryHint,
        Key::GalleryCount,
        Key::HandoutTitle,
        Key::HandoutFooter,
        Key::HelpTitle,
        Key::HelpPlay,
        Key::HelpStep,
        Key::HelpGallery,
        Key::HelpExample,
        Key::HelpKnobName,
        Key::HelpDialName,
        Key::HelpKnob,
        Key::HelpLang,
        Key::HelpSpeed,
        Key::HelpRestart,
        Key::HelpSelf,
        Key::HelpHandout,
        Key::HelpHide,
        Key::HelpFullscreen,
        Key::HelpShot,
        Key::HelpClose,
        Key::ShotSaved,
    ];

    #[test]
    fn both_languages_are_complete() {
        for key in ALL {
            assert!(!key.zh().is_empty(), "{key:?} has no Chinese text");
            assert!(!key.en().is_empty(), "{key:?} has no English text");
        }
    }

    #[test]
    fn a_phrase_answers_in_the_asked_language() {
        let phrase = Phrase::new("讲义", "Handout");
        assert_eq!(phrase.get(Lang::Zh), "讲义");
        assert_eq!(phrase.get(Lang::En), "Handout");
    }

    #[test]
    fn language_flag_is_lenient() {
        assert_eq!(Loc::from_option(Some("EN")).lang, Lang::En);
        assert_eq!(Loc::from_option(Some("en")).lang, Lang::En);
        assert_eq!(Loc::from_option(Some("fr")).lang, Lang::Zh);
        assert_eq!(Loc::from_option(None).lang, Lang::Zh);
    }
}
