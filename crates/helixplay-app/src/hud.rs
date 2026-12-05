//! HUD: the corner panel (caption, statistics, dials), the transport, the key
//! hints, and the two cards.

use crate::figure::{Figures, Style};
use crate::gallery::GalleryState;
use crate::keymap;
use crate::knobs;
use crate::loc::{Key, Lang, Loc, Phrase};
use crate::playback::Playback;
use crate::render::GlassSurface;
use crate::scene::{Demo, Phase, Scene, UiFont, codon};
use crate::theme;
use crate::{Frame, Startup};
use bevy::prelude::*;
use bevy::text::{Justify, LineHeight, TextLayout};
use bevy::ui::{BorderRadius, UiRect};

/// Height of the statistics stack.
///
/// The table and tree scenes fill four rows; the codon scene fills all twelve,
/// because clicking a wedge should show the whole amino acid card and not just
/// the codon. Rows past the end are hidden, so the panel shrinks back on a
/// scene change instead of leaving holes.
pub const STAT_LINES: usize = 12;

/// One text slot of the HUD.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// Scene and example name.
    Subtitle,
    /// One of the four live numbers.
    Stat(usize),
    /// Phase and step counter.
    Phase,
    /// Speed and play state.
    Speed,
    /// Lecturer commentary for the table scenes.
    Narration,
    /// Keyboard hint line.
    Hint,
    /// Help card heading.
    HelpTitle,
    /// Key name of one help row.
    HelpKey(usize),
    /// Description of one help row.
    HelpLine(usize),
    /// Handout card heading.
    HandoutTitle,
    /// One paragraph of the handout, in reading order.
    HandoutPara(usize),
    /// Small print at the foot of the handout.
    HandoutFooter,
}

/// The filled part of the progress bar.
#[derive(Component)]
pub struct BarFill;

/// The groove the progress bar fills. Hidden, with the counter and the speed,
/// on a scene that has nothing to play.
#[derive(Component)]
pub struct Track;

/// One row of the help card, by index into [`keymap::ROWS`].
///
/// The transport rows are hidden on a still scene: a card that lists a play key
/// over a picture that never moves is the lie this whole change is removing.
#[derive(Component)]
pub struct HelpRow(pub usize);

/// The help card, hidden until asked for.
#[derive(Component)]
pub struct HelpPanel;

/// The scene handout, hidden until asked for.
#[derive(Component)]
pub struct HandoutPanel;

/// Longest handout. The pure lookup and the two warm-ups need two paragraphs,
/// the table scenes three, alignment and the tree four; slots past the end are
/// hidden, so a short handout does not leave gaps.
pub const HANDOUT_PARAS: usize = 4;

/// The handout for one scene, in reading order.
///
/// A handout is prose, not a form. The paragraph count follows the scene, so a
/// simple screen stays a few sentences instead of being stretched over the same
/// four headings as the hard ones. For a scene whose copy lives in
/// `assets/scenes/` the paragraphs come from its files, which is why this
/// returns them by value: the count is the text's, not a constant. Kept pure so
/// the completeness test can walk every scene without a window.
pub fn handout_paragraphs(scene: Scene) -> Vec<Phrase> {
    scene.handout()
}

/// Plate that holds the residue drawing; hidden when the scene has no residue.
#[derive(Component)]
pub struct FigurePlate;

/// The drawing itself, sized to the pixel scale the panel can afford.
#[derive(Component)]
pub struct FigureImage;

/// Largest drawing the statistics panel hands out, in logical pixels. The
/// figures are 158 to 167 px tall as extracted, so this is the "do not shrink
/// unless the plate is too wide" bound; a full-screen run still fits.
const FIGURE_MAX_WIDTH: f32 = 240.0;
const FIGURE_MAX_HEIGHT: f32 = 160.0;

/// The transport block, first thing under the corner panel's title.
///
/// It used to be a capsule of its own at the bottom of the window, then the
/// last band of the panel it belongs to. Both put it with the readings, and
/// where a screen has got to is not a reading — it describes the whole screen,
/// like the title does, so it sits with the title and the dials and the numbers
/// follow. Hidden when it would hold nothing: a still scene prints no phase, no
/// groove and no speed, so all that would be left is a rule and an empty row.
#[derive(Component)]
pub struct TransportPlate;

/// Whether the transport block has anything in it.
/// `Display`, not `Visibility`: a hidden node still takes its margin and
/// padding in the layout, which left a strip of empty glass under the last
/// reading on every still scene. The filters keep it disjoint from the other
/// `&mut Node` queries in `update`.
type TransportPlates<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<TransportPlate>,
        Without<Slot>,
        Without<Track>,
        Without<BarFill>,
        Without<HelpPanel>,
        Without<HelpRow>,
    ),
>;

/// Statistics label query: the text, its colour, and the node used to hide
/// rows that have nothing to say. The three `Without` filters keep it disjoint
/// from the progress bar, the help card and the title block, which all mutate
/// `Node` in the same system.
type StatRows<'w, 's> = Query<
    'w,
    's,
    (
        &'static Slot,
        &'static mut Text,
        &'static mut TextColor,
        &'static mut Node,
    ),
    (Without<BarFill>, Without<HelpPanel>),
>;

/// The progress groove. `Without<Text>` is what keeps it disjoint from
/// [`StatRows`], which mutates `Node` on every label in the same system.
type TrackNodes<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<Track>,
        Without<Text>,
        Without<BarFill>,
        Without<HelpPanel>,
        Without<HelpRow>,
    ),
>;

/// The help card's rows, so the transport ones can go away on a still scene.
type HelpRowNodes<'w, 's> = Query<
    'w,
    's,
    (&'static HelpRow, &'static mut Node),
    (
        Without<Text>,
        Without<BarFill>,
        Without<HelpPanel>,
        Without<Track>,
    ),
>;

/// Whether the help card is open.
#[derive(Resource, Default)]
pub struct HelpOpen(pub bool);

/// Whether the scene handout is open.
#[derive(Resource, Default)]
pub struct HandoutOpen(pub bool);

/// Whether `Tab` has hidden the whole HUD.
#[derive(Resource, Default)]
pub struct HudHidden(pub bool);

/// Root of every HUD panel, so `Tab` can hide them in one write. The scene
/// keeps drawing; only the overlay goes away.
#[derive(Component)]
pub struct HudRoot;

/// Short-lived footer message that replaces the hint line, so `F12` says
/// something happened. Counts down in [`tick_toast`].
#[derive(Resource, Default)]
pub struct ShotToast(pub f32);

/// Long enough to read, short enough not to stick around in a screenshot.
pub const SHOT_TOAST_SECS: f32 = 2.5;

/// Plate query: the node that hides the drawing, and the paper behind it.
type FigurePlates<'w, 's> =
    Query<'w, 's, (&'static mut Node, &'static mut BackgroundColor), With<FigurePlate>>;

/// Drawing query: the texture handle and the size the panel hands out.
type FigureDrawings<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut ImageNode),
    (With<FigureImage>, Without<FigurePlate>),
>;

/// Installs the HUD.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HelpOpen>()
            .init_resource::<HandoutOpen>()
            .init_resource::<HudHidden>()
            .init_resource::<ShotToast>()
            .add_systems(Startup, setup.in_set(Startup::Nodes))
            .add_systems(
                Update,
                (
                    update,
                    paint_figure,
                    paint_hud,
                    paint_handout,
                    tick_toast,
                    knobs::sync,
                )
                    .in_set(Frame::Hud),
            )
            .add_systems(Update, knobs::input.in_set(Frame::Input));
    }
}

/// The live numbers for the open scene.
///
/// The formatting lives with its scene (`scene/<name>.rs`); this is only the
/// HUD's stable entry point, so the panel code and the tests do not have to
/// know which scenes exist.
pub fn stat_lines(demo: &Demo, tick: usize, loc: &Loc) -> Vec<String> {
    demo.stats(tick, loc.lang)
}

/// Scene subtitle with the example name.
fn subtitle(demo: &Demo, loc: &Loc) -> String {
    demo.subtitle(loc.lang)
}

/// Rate as printed next to the play state: `1×`, `0.5×`, `4×`.
///
/// The ladder only has whole and half steps, so two decimals were noise on a
/// number the reader compares with the one they just left.
fn rate_text(speed: f32) -> String {
    if (speed - speed.round()).abs() < 1e-6 {
        format!("{}", speed.round() as i32)
    } else {
        format!("{speed}")
    }
}

/// Speed line: `▶ 2×` while it runs, `2×` while it is held.
///
/// One mark, not two. Running is the state worth marking; standing still is the
/// baseline, so no mark *is* the mark. A pause glyph was tried first — the
/// player's double bar — and the user called it ugly at this size, which is the
/// same verdict the row gets from its own budget: the line is a reading, and a
/// mark that has to be invented (U+275A is not in the face) is already a sign
/// the state does not need one (`LESSONS.md` §130).
///
/// The mark goes first so the rate keeps its right edge when it appears.
fn speed_text(playing: bool, speed: f32) -> String {
    let rate = format!("{}×", rate_text(speed));
    if playing { format!("▶ {rate}") } else { rate }
}

/// Phase label with the step counter.
fn phase_text(demo: &Demo, tick: usize, len: usize, loc: &Loc) -> String {
    let phase = match demo.phase(tick) {
        Phase::Read => loc.text(Key::PhaseRead),
        Phase::Fill => loc.text(Key::PhaseFill),
        Phase::Build => loc.text(Key::PhaseBuild),
        Phase::Trace => loc.text(Key::PhaseTrace),
        Phase::Merge => loc.text(Key::PhaseMerge),
        Phase::Scan => loc.text(Key::PhaseScan),
        Phase::Search => loc.text(Key::PhaseSearch),
        Phase::Sort => loc.text(Key::PhaseSort),
        Phase::Seed => loc.text(Key::PhaseSeed),
        Phase::Assign => loc.text(Key::PhaseAssign),
        Phase::Recenter => loc.text(Key::PhaseRecenter),
        Phase::Walk => loc.text(Key::PhaseWalk),
        Phase::Count => loc.text(Key::PhaseCount),
        Phase::Test => loc.text(Key::PhaseTest),
        Phase::Insert => loc.text(Key::PhaseInsert),
        Phase::Consensus => loc.text(Key::PhaseConsensus),
        Phase::Climb => loc.text(Key::PhaseClimb),
        Phase::Join => loc.text(Key::PhaseJoin),
        Phase::Rank => loc.text(Key::PhaseRank),
        Phase::Prune => loc.text(Key::PhasePrune),
        Phase::Cut => loc.text(Key::PhaseCut),
        Phase::Sample => loc.text(Key::PhaseSample),
        Phase::Convert => loc.text(Key::PhaseConvert),
        Phase::Table => loc.text(Key::PhaseTable),
        Phase::Greedy => loc.text(Key::PhaseGreedy),
        Phase::Best => loc.text(Key::PhaseBest),
        Phase::Wave => loc.text(Key::PhaseWave),
        Phase::Rise => loc.text(Key::PhaseRise),
        Phase::Fall => loc.text(Key::PhaseFall),
        Phase::Narrow => loc.text(Key::PhaseNarrow),
        Phase::Nest => loc.text(Key::PhaseNest),
        Phase::Estimate => loc.text(Key::PhaseEstimate),
        Phase::Link => loc.text(Key::PhaseLink),
        Phase::Weigh => loc.text(Key::PhaseWeigh),
        Phase::Tally => loc.text(Key::PhaseTally),
        Phase::Score => loc.text(Key::PhaseScore),
        Phase::Spread => loc.text(Key::PhaseSpread),
        Phase::Seen => loc.text(Key::PhaseSeen),
        Phase::Draw => loc.text(Key::PhaseDraw),
        Phase::Order => loc.text(Key::PhaseOrder),
        Phase::Classify => loc.text(Key::PhaseClassify),
        Phase::Correct => loc.text(Key::PhaseCorrect),
        Phase::Ratio => loc.text(Key::PhaseRatio),
        Phase::Pool => loc.text(Key::PhasePool),
    };
    format!("{phase} · {}/{}", tick + 1, len)
}

/// Text bundle with the shared font.
fn label(slot: Slot, font: &Handle<Font>, size: f32, color: Color) -> impl Bundle {
    (
        slot,
        Text::new(""),
        TextFont {
            font: font.clone().into(),
            font_size: size.into(),
            ..default()
        },
        TextColor(color),
    )
}

/// Label flushed right inside its own node.
///
/// The corner panel is a flush-right column, and a one-line label looks right
/// aligned without this — its node is only as wide as the text. A two-line
/// caption is not: Bevy justifies it to the left *within* the node, so both
/// lines started on the same left edge while every reading below them ended on
/// the same right edge. The caption looked like the old top-left title block,
/// carried over with the words but not with the alignment.
fn flush_right(slot: Slot, font: &Handle<Font>, size: f32, color: Color) -> impl Bundle {
    (
        label(slot, font, size, color),
        TextLayout::justify(Justify::Right),
    )
}

/// Prose label: the shared font at a line height you can read a paragraph at.
/// Bevy's default 1.2 is tuned for one-line labels; multi-line paragraphs run
/// together at that spacing.
fn prose(slot: Slot, font: &Handle<Font>, size: f32, color: Color) -> impl Bundle {
    (
        label(slot, font, size, color),
        LineHeight::RelativeToFont(1.45),
    )
}

/// Panel node with the shared glass styling: the fill stays light, the render
/// pass blurs the scene behind it (`render::glass`).
fn panel(radius: f32, mut node: Node) -> impl Bundle {
    node.border = UiRect::all(px(1.0));
    node.border_radius = BorderRadius::all(px(radius));
    (
        node,
        BackgroundColor(theme::GLASS),
        BorderColor::all(theme::GLASS_BORDER),
        GlassSurface,
    )
}

/// Fill of the handout card. The shared glass alpha (0.22) is meant for panels
/// that sit beside the drawing; a card that covers half the screen lets the
/// table show through its own paragraphs, so reading material gets a nearly
/// solid fill of the same hue. The blur pass derives its strength from
/// `alpha / GLASS_ALPHA`, so this still caps at full blur.
const READING_ALPHA: f32 = 0.96;

/// Panel with the glass border and a fill you can read on.
fn reading_panel(radius: f32, mut node: Node) -> impl Bundle {
    node.border = UiRect::all(px(1.0));
    node.border_radius = BorderRadius::all(px(radius));
    (
        node,
        BackgroundColor(theme::GLASS.with_alpha(READING_ALPHA)),
        BorderColor::all(theme::GLASS_BORDER),
        GlassSurface,
    )
}

fn setup(mut commands: Commands, font: Res<UiFont>) {
    let text = font.text.clone();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100.0),
                height: percent(100.0),
                ..default()
            },
            HudRoot,
        ))
        .with_children(|root| {
            // One panel, top right, in the order the eye asks the questions:
            // what this is (title and example), where it has got to (the
            // transport), what you can change (the dials), what it reads (the
            // numbers, then the drawing a residue gets).
            //
            // The transport used to be a capsule at the bottom of the window,
            // centred: the only thing on the bottom edge, as far as it could be
            // from the drawing it advances, holding a progress bar that no
            // reading on the screen referred to. It then became this panel's
            // last band, which was worse in a smaller way: same size, same
            // colour, one rule above, so it read as the table's last row. Where
            // a screen has got to describes the screen, not a measurement on
            // it, so it belongs with the title.
            //
            // The title block used to sit in the opposite corner, which cost a
            // second piece of glass and left the middle of the screen empty; a
            // caption belongs on the panel, the way a museum label sits on the
            // frame.
            root.spawn(panel(
                18.0,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(26.0),
                    right: px(34.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    min_width: px(230.0),
                    max_width: px(320.0),
                    // Tight on purpose: the panel grew a caption, and every
                    // pixel of its height is a pixel it may cover at the top
                    // right of the drawing.
                    padding: UiRect::new(px(20.0), px(20.0), px(14.0), px(12.0)),
                    row_gap: px(2.0),
                    ..default()
                },
            ))
            .with_children(|block| {
                // The head: the scene, then its example, ruled off from the
                // numbers below so the two kinds of text do not run together.
                // The application's own name used to sit above them; it named
                // the window, not the screen, and every reader already knows
                // which program is open.
                block
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            // Stretch, so the rule under the caption is as
                            // wide as the one under the readings: two rules
                            // of different lengths read as two stray lines.
                            align_self: AlignSelf::Stretch,
                            border: UiRect::bottom(px(1.0)),
                            padding: UiRect::bottom(px(6.0)),
                            margin: UiRect::bottom(px(4.0)),
                            row_gap: px(2.0),
                            ..default()
                        },
                        BorderColor::all(theme::GLASS_BORDER),
                    ))
                    .with_children(|head| {
                        head.spawn(flush_right(
                            Slot::Subtitle,
                            &text,
                            12.0,
                            theme::TEXT_DIM,
                        ));
                    });
                // The replay, straight under the title: which step of how
                // many on the left, speed on the right, the groove under both
                // spanning the pane. A reading with a bar, not a control you
                // can press — the transport is still the space bar — so it
                // takes no handle of its own. It sat at the foot of this panel
                // first, and read as the table's last row: same size, same
                // colour, one rule above. Where the screen is in its replay is
                // part of what it is, so it goes with the title; the dials stay
                // next to the numbers they move, and the numbers come last.
                block
                    .spawn((
                        TransportPlate,
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_self: AlignSelf::Stretch,
                            row_gap: px(6.0),
                            margin: UiRect::bottom(px(6.0)),
                            // More air than the dials take under their last
                            // button: the groove is a thin graphic, and 8 px
                            // below it the rule reads as an underline to the
                            // bar rather than as the end of the band.
                            padding: UiRect::bottom(px(12.0)),
                            border: UiRect::bottom(px(1.0)),
                            ..default()
                        },
                        BorderColor::all(theme::GLASS_BORDER),
                    ))
                    .with_children(|bar| {
                        bar.spawn(Node {
                            width: percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|row| {
                            // A notch under the readings: at 12.5 the English
                            // "Traceback · 25/25" and "▶ 2×" met in the middle
                            // of the pane and read as one run-on line, so these
                            // two take the hint size instead.
                            row.spawn(label(Slot::Phase, &text, 11.5, theme::WARM));
                            row.spawn(label(Slot::Speed, &text, 11.5, theme::TEXT_DIM));
                        });
                        bar.spawn((
                            Track,
                            Node {
                                width: percent(100.0),
                                height: px(4.0),
                                border_radius: BorderRadius::all(px(2.0)),
                                ..default()
                            },
                            BackgroundColor(theme::TRACK),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                Node {
                                    width: percent(0.0),
                                    height: percent(100.0),
                                    border_radius: BorderRadius::all(px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(theme::ACCENT),
                                BarFill,
                            ));
                        });
                    });
                // The open scene's own dials, under the title and above the
                // numbers they move. They used to ride in the transport pill at
                // the foot of the screen, which put the one live control as far
                // as possible from the number it changes and left a lone
                // capsule under the sentence on every still screen; then they
                // sat at the bottom of this panel, where a control reads as the
                // last line of the table. A dial is neither a reading nor a
                // caption: it belongs on its own line, straight after the
                // title, so the eye meets "what can I change" before "what
                // does it read".
                knobs::spawn(block, &text);
                for index in 0..STAT_LINES {
                    let color = if index == 0 {
                        theme::TEXT
                    } else {
                        theme::TEXT_DIM
                    };
                    block.spawn(label(Slot::Stat(index), &text, 13.0, color));
                }
                // The drawing under the numbers: the skeletal formula on a
                // A sheet of paper, or the space-filling model straight on the
                // glass. One plate, swapped by `I`; hidden until a codon scene
                // shows a residue with a card.
                block
                    .spawn((
                        FigurePlate,
                        Node {
                            margin: UiRect::top(px(10.0)),
                            padding: UiRect::all(px(6.0)),
                            border_radius: BorderRadius::all(px(10.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(theme::PAPER),
                    ))
                    .with_children(|plate| {
                        plate.spawn((
                            FigureImage,
                            ImageNode::default(),
                            Node {
                                width: px(1.0),
                                height: px(1.0),
                                ..default()
                            },
                        ));
                    });
            });

            // Lecturer line, between the result rows and the transport bar.
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: px(98.0),
                left: px(0.0),
                width: percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(label(Slot::Narration, &text, 12.5, theme::TEXT));
            });

            // Key hints, bottom right: out of the way of the sentence above
            // them and of the drawing, and next to the panel of readings the
            // hint refers to. Centred along the very bottom they read as a
            // footer to the picture, which they are not — they are a legend
            // for the controls.
            //
            // One string in one colour. `T 讲义` used to lead the line in the
            // accent colour, on the argument that a newcomer wants the card
            // before the key table; but a legend that prints its first item
            // louder is not a legend, it is a heading with a tail — and on a
            // still scene the bright word vanished while the rest stayed.
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: px(14.0),
                right: px(34.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                column_gap: px(12.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn(label(Slot::Hint, &text, 11.5, theme::TEXT_DIM));
            });

            // Help card, centred and hidden by default.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100.0),
                    height: percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
                HelpPanel,
            ))
            .with_children(|overlay| {
                // Dim the scene so the card is the only thing that reads.
                overlay.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.62)),
                ));
                overlay
                    .spawn(reading_panel(
                        14.0,
                        Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(px(20.0)),
                            row_gap: px(3.0),
                            min_width: px(340.0),
                            ..default()
                        },
                    ))
                    .with_children(|card| {
                        card.spawn(label(Slot::HelpTitle, &text, 16.0, theme::ACCENT));
                        for index in 0..keymap::ROWS.len() {
                            card.spawn((
                                HelpRow(index),
                                Node {
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    height: px(18.0),
                                    column_gap: px(14.0),
                                    ..default()
                                },
                            ))
                            .with_children(|row| {
                                row.spawn(Node {
                                    width: px(104.0),
                                    ..default()
                                })
                                .with_children(
                                    |cell| {
                                        cell.spawn(label(
                                            Slot::HelpKey(index),
                                            &text,
                                            13.0,
                                            theme::WARM,
                                        ));
                                    },
                                );
                                cell_spawn(row, &text, index);
                            });
                        }
                    });
            });

            // Handout card: the same glass and dim as the help card, but a
            // column of prose instead of a two-column key table. One system
            // shows and hides it (`paint_handout`), so `update` keeps its four
            // `Node` queries and never trips B0001.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100.0),
                    height: percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
                HandoutPanel,
            ))
            .with_children(|overlay| {
                overlay.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.80)),
                ));
                overlay
                    .spawn(reading_panel(
                        16.0,
                        Node {
                            flex_direction: FlexDirection::Column,
                            width: px(680.0),
                            padding: UiRect::new(px(28.0), px(28.0), px(22.0), px(18.0)),
                            row_gap: px(14.0),
                            ..default()
                        },
                    ))
                    .with_children(|card| {
                        card.spawn(label(
                            Slot::HandoutTitle,
                            &text,
                            16.0,
                            theme::ACCENT,
                        ));
                        for index in 0..HANDOUT_PARAS {
                            // The opening paragraph is the gist and stays at
                            // full strength; the rest are detail.
                            let (size, tone) = if index == 0 {
                                (13.5, theme::TEXT)
                            } else {
                                (13.0, theme::TEXT_SECONDARY)
                            };
                            card.spawn(prose(
                                Slot::HandoutPara(index),
                                &text,
                                size,
                                tone,
                            ));
                        }
                        card.spawn(label(
                            Slot::HandoutFooter,
                            &text,
                            11.5,
                            theme::TEXT_DIM,
                        ));
                    });
            });
        });
}

/// Description cell of a help row.
fn cell_spawn(row: &mut ChildSpawnerCommands, font: &Handle<Font>, index: usize) {
    row.spawn(label(Slot::HelpLine(index), font, 13.0, theme::TEXT));
}

/// What the open scene's settings ask of the reader.
///
/// The bar's buttons come in two shapes — a step button and a slider — and the
/// hint line and the help card used to name one shape whatever was on screen,
/// and to name a shape at all on scenes that have none. Read from the scene's
/// own [`Knob`]s, so neither line can promise a gesture the bar does not offer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dials {
    /// No scene-owned settings: the panel is all readings.
    None,
    /// Buttons that step through a table of values.
    Press,
    /// A slider the reader drags.
    Drag,
}

impl Dials {
    fn of(demo: &Demo, lang: Lang) -> Self {
        let knobs = demo.knobs(lang);
        if knobs.is_empty() {
            Self::None
        } else if knobs.iter().any(|knob| knob.fill.is_some()) {
            Self::Drag
        } else {
            Self::Press
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update(
    demo: Res<Demo>,
    playback: Res<Playback>,
    loc: Res<Loc>,
    help: Res<HelpOpen>,
    gallery: Res<GalleryState>,
    mut slots: StatRows,
    mut bar: Query<&mut Node, With<BarFill>>,
    mut panel_nodes: Query<&mut Node, (With<HelpPanel>, Without<BarFill>)>,
    mut track: TrackNodes,
    mut help_rows: HelpRowNodes,
    mut plate: TransportPlates,
    toast: Res<ShotToast>,
) {
    let tick = playback.tick();
    let len = demo.timeline_len();
    // A still scene has one state: no step to count, no progress to fill, no
    // speed to set. Everything the replay would print drops out of the bar, and
    // what is left is the scene's own dials.
    let still = !demo.replayable();
    let dials = Dials::of(&demo, loc.lang);
    let toast_on = toast.0 > 0.0;
    let stats = stat_lines(&demo, tick, &loc);

    // The block holds the transport and nothing else — the scene's dials moved
    // into the statistics panel. A still scene has no transport, so the block
    // would be a rule over an empty row, and it goes too.
    let hold_nothing = still;
    let wanted = if hold_nothing {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in &mut plate {
        if node.display != wanted {
            node.display = wanted;
        }
    }

    for (slot, mut node_text, mut color, mut node) in &mut slots {
        let wanted = match *slot {
            Slot::Subtitle => subtitle(&demo, &loc),
            Slot::Stat(index) => stats.get(index).cloned().unwrap_or_default(),
            // A still scene prints neither: one state is not a position, and
            // there is no clock to run at a speed.
            Slot::Phase if still => String::new(),
            Slot::Phase => phase_text(&demo, tick, len, &loc),
            Slot::Speed if still => String::new(),
            Slot::Speed => speed_text(playback.playing, playback.speed),
            Slot::Hint => {
                if toast_on {
                    loc.text(Key::ShotSaved).to_owned()
                } else if gallery.open {
                    loc.text(Key::GalleryHint).to_owned()
                } else {
                    // `E` has nothing to step through on a scene with a single
                    // example. The line is assembled from what is live, so it
                    // never names a key that would do nothing.
                    loc.hint(demo.example_count() > 1)
                }
            }
            Slot::Narration => demo.narration(tick, loc.lang),
            Slot::HelpTitle => loc.text(Key::HelpTitle).to_owned(),
            // Both cells come from the same keymap row, so a rebound key
            // cannot leave the description pointing at the old one. The one
            // gesture row renames itself: its cap is the shape of the dial the
            // open scene actually has.
            Slot::HelpKey(index) => {
                let row = &keymap::ROWS[index.min(keymap::ROWS.len() - 1)];
                if row.help == Key::HelpKnob && dials == Dials::Drag {
                    loc.text(Key::HelpDialName).to_owned()
                } else {
                    row.caps(&loc)
                }
            }
            Slot::HelpLine(index) => {
                let row = &keymap::ROWS[index.min(keymap::ROWS.len() - 1)];
                loc.text(row.help).to_owned()
            }
            // The heading names the scene, the way a museum label names its
            // object before explaining it.
            Slot::HandoutTitle => format!(
                "{} · {}",
                loc.text(Key::HandoutTitle),
                demo.scene().name().get(loc.lang)
            ),
            Slot::HandoutPara(index) => handout_paragraphs(demo.scene())
                .get(index)
                .map_or_else(String::new, |phrase| phrase.get(loc.lang).to_owned()),
            Slot::HandoutFooter => loc.text(Key::HandoutFooter).to_owned(),
        };
        if node_text.0 != wanted {
            node_text.0 = wanted;
        }
        // A row with nothing to say takes no space: the codon card is twelve
        // rows tall, the others are four.
        let shown = if node_text.0.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != shown {
            node.display = shown;
        }
        let base = match *slot {
            Slot::Subtitle | Slot::Stat(1..) => theme::TEXT_DIM,
            Slot::Stat(_) => theme::TEXT,
            Slot::Phase => theme::WARM,
            Slot::Speed => theme::TEXT_DIM,
            Slot::Hint if toast_on => theme::WARM,
            Slot::Hint => theme::TEXT_DIM,
            Slot::Narration => theme::TEXT,
            Slot::HelpTitle => theme::ACCENT,
            Slot::HelpKey(_) => theme::WARM,
            Slot::HelpLine(_) => theme::TEXT,
            Slot::HandoutTitle => theme::ACCENT,
            Slot::HandoutPara(0) => theme::TEXT,
            Slot::HandoutPara(_) => theme::TEXT_SECONDARY,
            Slot::HandoutFooter => theme::TEXT_DIM,
        };
        if color.0 != base {
            color.0 = base;
        }
    }

    let progress = playback.progress(len);
    for mut node in &mut bar {
        let wanted = percent(progress * 100.0);
        if node.width != wanted {
            node.width = wanted;
        }
    }

    // The groove goes with the counter and the speed: an empty bar under a
    // scene that never advances is furniture, not information.
    for mut node in &mut track {
        let wanted = if still { Display::None } else { Display::Flex };
        if node.display != wanted {
            node.display = wanted;
        }
    }
    for (row, mut node) in &mut help_rows {
        let card = &keymap::ROWS[row.0];
        // The replay rows go on a still scene, and the bar's button row goes
        // when the bar has no buttons: a card row that names nothing is a
        // promise the screen breaks.
        let dead = (still && card.plays())
            || (dials == Dials::None && card.help == Key::HelpKnob);
        let wanted = if dead { Display::None } else { Display::Flex };
        if node.display != wanted {
            node.display = wanted;
        }
    }

    // The drawer owns the screen while it is open; the help card steps aside.
    let display = if help.0 && !gallery.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panel_nodes {
        if node.display != display {
            node.display = display;
        }
    }
}

/// `Tab` hides every panel at once; the scene keeps running underneath, so a
/// screenshot taken now is the drawing alone.
fn paint_hud(hidden: Res<HudHidden>, mut root: Query<&mut Node, With<HudRoot>>) {
    let display = if hidden.0 {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in &mut root {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Shows the handout card while it is open. The gallery drawer wins: it is the
/// thing the user just asked for, and the card comes back when it closes.
fn paint_handout(
    handout: Res<HandoutOpen>,
    gallery: Res<GalleryState>,
    mut panels: Query<&mut Node, With<HandoutPanel>>,
) {
    let display = if handout.0 && !gallery.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panels {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Counts the footer message down to nothing.
fn tick_toast(time: Res<Time>, mut toast: ResMut<ShotToast>) {
    if toast.0 > 0.0 {
        toast.0 = (toast.0 - time.delta_secs()).max(0.0);
    }
}

/// Puts the current residue's drawing under the card numbers.
///
/// A system of its own on purpose: [`update`] already mutates `Node` on the
/// stats rows, the bar and the help card, so a fourth `Node`
/// query there would need one more `Without` on every one of them.
fn paint_figure(
    demo: Res<Demo>,
    figures: Option<Res<Figures>>,
    mut plate: FigurePlates,
    mut drawing: FigureDrawings,
) {
    let state = demo.driver::<codon::State>();
    let acid = state.map(|state| state.codon().amino());
    // The drawing is the codon scene's dial, so the scene owns the answer;
    // asking it here keeps `--figure` and the bar button on one path.
    let style = state.map_or(Style::default(), codon::State::style);
    let picture = match (&figures, demo.scene(), acid) {
        (Some(figures), Scene::Codon, Some(acid)) => figures.picture(acid, style),
        _ => None,
    };
    let shown = if picture.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    // The model is drawn on black and reads on the glass; the ink formula is
    // black on transparent and needs the paper under it.
    let paper = match (picture.is_some(), style) {
        (true, Style::Skeletal) => theme::PAPER,
        _ => Color::NONE,
    };
    for (mut node, mut background) in &mut plate {
        if node.display != shown {
            node.display = shown;
        }
        if background.0 != paper {
            background.0 = paper;
        }
    }
    let Some(picture) = picture else {
        return;
    };
    // Shrink to fit the panel, never blow the drawing up past its own pixels.
    let scale = (FIGURE_MAX_WIDTH / picture.size.x)
        .min(FIGURE_MAX_HEIGHT / picture.size.y)
        .min(1.0);
    let size = picture.size * scale;
    for (mut node, mut image) in &mut drawing {
        if image.image != picture.image {
            image.image = picture.image.clone();
        }
        if node.width != px(size.x) {
            node.width = px(size.x);
        }
        if node.height != px(size.y) {
            node.height = px(size.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use crate::loc::Lang;

    fn loc(lang: Lang) -> Loc {
        Loc { lang }
    }

    /// The speed is a rate, not a measurement: `1×`, not `1.00×`.
    #[test]
    fn the_rate_prints_without_trailing_zeroes() {
        assert_eq!(rate_text(0.5), "0.5");
        assert_eq!(rate_text(1.0), "1");
        assert_eq!(rate_text(2.0), "2");
        assert_eq!(rate_text(8.0), "8");
    }

    /// Only the running state carries a mark: `▶ 2×` while it plays, `2×` while
    /// it is held. The absence of the mark is the reading for "stopped", so the
    /// row does not spend a glyph — or a character of width — saying so.
    #[test]
    fn the_speed_line_marks_only_the_running_state() {
        assert_eq!(speed_text(false, 2.0), "2×");
        assert_eq!(speed_text(true, 2.0), "▶ 2×");
        assert_eq!(speed_text(true, 0.5), "▶ 0.5×");
    }

    /// The block holds the transport and nothing else — the dials moved into
    /// the statistics panel — so every still scene hides it, whatever dials it
    /// has. `frames` is no longer the only one: the spectrum and the codon
    /// wheel are still too, and their dials are on the glass.
    #[test]
    fn the_transport_pill_only_appears_on_a_replay() {
        let still: Vec<Scene> = Scene::ALL
            .iter()
            .copied()
            .filter(|scene| {
                let demo = Demo::new(&Options {
                    scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                    ..Default::default()
                });
                !demo.replayable()
            })
            .collect();
        assert!(still.len() > 1, "the pill hid on {still:?}");
        assert!(still.contains(&Scene::Frames), "{still:?}");
        assert!(still.contains(&Scene::Spectrum), "{still:?}");
    }

    #[test]
    fn phase_label_tracks_the_phase() {
        let demo = Demo::new(&Options::default());
        let zh = loc(Lang::Zh);
        assert!(phase_text(&demo, 0, demo.timeline_len(), &zh).starts_with("填表"));
        assert!(
            phase_text(&demo, demo.timeline_len() - 1, demo.timeline_len(), &zh)
                .starts_with("回溯")
        );
    }

    /// Every row has both halves in both languages. The left cell is derived
    /// from the codes, so this also covers "a key was bound but never named".
    #[test]
    fn help_card_lists_every_shortcut_in_both_languages() {
        for language in [Lang::Zh, Lang::En] {
            let loc = loc(language);
            for row in keymap::ROWS {
                assert!(
                    !row.caps(&loc).is_empty(),
                    "{:?} has no left half",
                    row.help
                );
                assert!(
                    !loc.text(row.help).is_empty(),
                    "{:?} has no right half",
                    row.help
                );
            }
        }
    }

    #[test]
    fn the_subtitle_names_the_scene_and_the_example() {
        let demo = Demo::new(&Options {
            scene: Some("change".to_owned()),
            example: Some("change-greedy".to_owned()),
            ..Default::default()
        });
        assert_eq!(
            subtitle(&demo, &loc(Lang::Zh)),
            "找零问题 · 逐金额递推\n1/3/4 凑 6（贪心非最优）（3/3）"
        );
    }

    /// The counter says which specimen, so it counts from one; a scene with a
    /// single example prints nothing, because `1/1` announces a choice there
    /// is not.
    #[test]
    fn the_counter_counts_from_one_and_hides_when_there_is_one() {
        let many = Demo::new(&Options {
            scene: Some("change".to_owned()),
            ..Default::default()
        });
        assert!(subtitle(&many, &loc(Lang::Zh)).ends_with("（1/3）"));
        // Bracketed on both sides of a name that has slashes of its own, so the
        // position cannot be read as one more amount.
        let first = subtitle(&many, &loc(Lang::Zh));
        assert!(first.ends_with("1/3/5 凑 10（1/3）"), "{first}");
        let one = Demo::new(&Options {
            scene: Some("wave".to_owned()),
            ..Default::default()
        });
        assert!(!subtitle(&one, &loc(Lang::Zh)).contains('（'));
    }

    /// The hint line names `E` only where the key moves something.
    ///
    /// Four scenes (`chain`, `magic`, `sketch`, `wave`) have a single example
    /// and an empty `next_example`; the line used to offer the key anyway.
    #[test]
    fn the_hint_line_drops_the_key_a_scene_cannot_use() {
        let loc = loc(Lang::Zh);
        assert!(loc.hint(true).contains("E 样例"));
        assert!(!loc.hint(false).contains("E 样例"));
        // Every screen keeps the rest, and the same one starts the line.
        assert!(loc.hint(true).starts_with("T 讲义"));
        assert!(loc.hint(false).starts_with("T 讲义"));
        assert!(loc.hint(true).ends_with("G 画廊 · H 帮助"));
        // The transport keys are gone: the panel prints them where they apply.
        assert!(!loc.hint(true).contains("空格"));
        assert!(!loc.hint(false).contains("←"));
    }
}
