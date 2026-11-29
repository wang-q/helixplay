//! Language and the interface strings that are not tied to one scene.
//!
//! Scene copy lives with its scene: the handout, the statistics labels and the
//! narration are consts in `scene/<name>.rs`, written in both languages next to
//! the code that uses them. What stays here is the shell — the help card, the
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
/// Scene files declare these as consts, so a missing translation fails the
/// build (`const fn` cannot skip a field) instead of showing an empty label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    /// Chinese text.
    pub zh: &'static str,
    /// English text.
    pub en: &'static str,
}

impl Phrase {
    /// Builds a phrase; both halves must be non-empty.
    pub const fn new(zh: &'static str, en: &'static str) -> Self {
        assert!(!zh.is_empty(), "a phrase needs Chinese text");
        assert!(!en.is_empty(), "a phrase needs English text");
        Self { zh, en }
    }

    /// The text in `lang`.
    pub fn get(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => self.zh,
            Lang::En => self.en,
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
    Title,
    CategoryGeneticCode,
    CategoryBasics,
    CategoryMapping,
    CategoryPairwise,
    CategoryPhylogeny,
    CategoryMultiple,
    CategoryStructure,
    PhaseRead,
    PhaseFill,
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
    Tick,
    Play,
    Pause,
    Hint,
    HintLead,
    GalleryTitle,
    NowPlaying,
    GalleryHint,
    GalleryCount,
    HandoutTitle,
    HandoutFooter,
    HelpTitle,
    HelpClickName,
    HelpClick,
    HelpPlay,
    HelpStep,
    HelpJump,
    HelpGallery,
    HelpExample,
    HelpMode,
    HelpLang,
    HelpFigure,
    HelpGaps,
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
            Key::Title => "HelixPlay",
            Key::CategoryGeneticCode => "遗传密码子",
            Key::CategoryBasics => "基础",
            Key::CategoryMapping => "图谱与重排",
            Key::CategoryPairwise => "双序列比对",
            Key::CategoryPhylogeny => "聚类",
            Key::CategoryMultiple => "多序列比对",
            Key::CategoryStructure => "结构预测",
            Key::PhaseRead => "读码",
            Key::PhaseFill => "填表",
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
            Key::Tick => "步",
            Key::Play => "播放",
            Key::Pause => "暂停",
            Key::Hint => "空格 播放/暂停 · ←/→ 单步 · G 画廊 · H 帮助",
            // The one key a newcomer needs first, printed brighter and ahead of
            // the rest of the line.
            Key::HintLead => "T 讲义",
            Key::GalleryTitle => "画廊",
            Key::NowPlaying => "正在播放",
            Key::GalleryHint => "↑↓ 选择 · Enter 打开 · G / Esc 关闭",
            Key::GalleryCount => "个场景",
            Key::HandoutTitle => "讲义",
            Key::HandoutFooter => "Esc / T 关闭后按键才生效 · G 换场景 · L 中英",
            Key::HelpTitle => "操作说明",
            Key::HelpClickName => "点击",
            Key::HelpClick => "点密码子块改这一位的碱基",
            Key::HelpPlay => "播放 / 暂停",
            Key::HelpStep => "前进 / 后退一步",
            Key::HelpJump => "跳 10 步",
            Key::HelpGallery => "打开画廊",
            Key::HelpExample => "换下一个样例",
            Key::HelpMode => "切换模式与参数",
            Key::HelpLang => "中英切换",
            Key::HelpFigure => "结构式 / 三维模型",
            Key::HelpGaps => "空位模型：线性 / 仿射",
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
            Key::Title => "HelixPlay",
            Key::CategoryGeneticCode => "Genetic code",
            Key::CategoryBasics => "Basics",
            Key::CategoryMapping => "Maps and reversals",
            Key::CategoryPairwise => "Pairwise",
            Key::CategoryPhylogeny => "Clustering",
            Key::CategoryMultiple => "Multiple",
            Key::CategoryStructure => "Structure",
            Key::PhaseRead => "Read",
            Key::PhaseFill => "Fill",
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
            Key::Tick => "step",
            Key::Play => "play",
            Key::Pause => "pause",
            Key::Hint => "Space play/pause · ←/→ step · G gallery · H help",
            Key::HintLead => "T handout",
            Key::GalleryTitle => "Gallery",
            Key::NowPlaying => "now playing",
            Key::GalleryHint => "↑↓ select · Enter open · G / Esc close",
            Key::GalleryCount => "scenes",
            Key::HandoutTitle => "Handout",
            Key::HandoutFooter => {
                "Esc / T closes — keys work again after · G next scene · L language"
            }
            Key::HelpTitle => "Controls",
            Key::HelpClickName => "Click",
            Key::HelpClick => "click a codon sector to set its base",
            Key::HelpPlay => "play / pause",
            Key::HelpStep => "one step back / forward",
            Key::HelpJump => "jump 10 steps",
            Key::HelpGallery => "open the gallery",
            Key::HelpExample => "next example",
            Key::HelpMode => "toggle mode or parameter",
            Key::HelpLang => "switch language",
            Key::HelpFigure => "skeletal / 3D model",
            Key::HelpGaps => "gap model: linear / affine",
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
        Key::Title,
        Key::CategoryGeneticCode,
        Key::CategoryBasics,
        Key::CategoryMapping,
        Key::CategoryPairwise,
        Key::CategoryPhylogeny,
        Key::CategoryMultiple,
        Key::CategoryStructure,
        Key::PhaseRead,
        Key::PhaseFill,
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
        Key::Tick,
        Key::Play,
        Key::Pause,
        Key::Hint,
        Key::HintLead,
        Key::GalleryTitle,
        Key::NowPlaying,
        Key::GalleryHint,
        Key::GalleryCount,
        Key::HandoutTitle,
        Key::HandoutFooter,
        Key::HelpTitle,
        Key::HelpClickName,
        Key::HelpClick,
        Key::HelpPlay,
        Key::HelpStep,
        Key::HelpJump,
        Key::HelpGallery,
        Key::HelpExample,
        Key::HelpMode,
        Key::HelpLang,
        Key::HelpFigure,
        Key::HelpGaps,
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
