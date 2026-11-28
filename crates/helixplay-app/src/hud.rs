//! HUD: title block, live statistics, transport bar and the help overlay.

use bevy::prelude::*;
use bevy::ui::{BorderRadius, UiRect};
use helixplay_core::amino::SideChain;
use helixplay_core::codon::{Group, codon_count};

use crate::demo::{Demo, Phase, Scene};
use crate::figure::{FigureStyle, Figures, Style};
use crate::gallery::GalleryState;
use crate::loc::{Key, Lang, Loc};
use crate::narration;
use crate::playback::Playback;
use crate::render::GlassSurface;
use crate::theme;
use crate::view::UiFont;
use crate::{Frame, Startup};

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
    /// Application name.
    Title,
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
}

/// Left half of a help row: a physical key name, or a localized pointer
/// gesture. Key names never translate (`Space`, `F11`); gestures do, which is
/// why the pointer rows carry a [`Key`] instead of a literal.
#[derive(Clone, Copy)]
pub enum Label {
    /// A key cap, printed as-is in both languages.
    Key(&'static str),
    /// A pointer gesture, looked up in the active language.
    Gesture(Key),
}

impl Label {
    /// The left cell of the row in the active language.
    pub fn text(self, loc: &Loc) -> String {
        match self {
            Label::Key(name) => name.to_owned(),
            Label::Gesture(key) => loc.text(key).to_owned(),
        }
    }
}

/// The help card, in display order: pointer first, then transport, then the
/// toggles, and the two function keys plus Esc last. Key and description live
/// in one row so adding a shortcut cannot leave the two halves out of step.
pub const HELP_ROWS: [(Label, Key); 16] = [
    (Label::Gesture(Key::HelpClickName), Key::HelpClick),
    (Label::Key("Space"), Key::HelpPlay),
    (Label::Key("← / →"), Key::HelpStep),
    (Label::Key("Shift + ←/→"), Key::HelpJump),
    (Label::Key("↑ / ↓"), Key::HelpSpeed),
    (Label::Key("R"), Key::HelpRestart),
    (Label::Key("G"), Key::HelpGallery),
    (Label::Key("E"), Key::HelpExample),
    (Label::Key("M"), Key::HelpMode),
    (Label::Key("I"), Key::HelpFigure),
    (Label::Key("L"), Key::HelpLang),
    (Label::Key("H"), Key::HelpSelf),
    (Label::Key("Tab"), Key::HelpHide),
    (Label::Key("F11"), Key::HelpFullscreen),
    (Label::Key("F12"), Key::HelpShot),
    (Label::Key("Esc"), Key::HelpClose),
];

/// The filled part of the progress bar.
#[derive(Component)]
pub struct BarFill;

/// The help card, hidden until asked for.
#[derive(Component)]
pub struct HelpPanel;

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

/// Title block; it slides out and fades while the gallery drawer is open.
#[derive(Component)]
pub struct TitlePanel;

/// Title panel query: slide, fade and hide it under the drawer.
type TitlePanels<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut Visibility,
    ),
    (With<TitlePanel>, Without<HelpPanel>, Without<BarFill>),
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
    (Without<BarFill>, Without<HelpPanel>, Without<TitlePanel>),
>;

/// Whether the help card is open.
#[derive(Resource, Default)]
pub struct HelpOpen(pub bool);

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
            .init_resource::<HudHidden>()
            .init_resource::<ShotToast>()
            .add_systems(Startup, setup.in_set(Startup::Nodes))
            .add_systems(
                Update,
                (update, paint_figure, paint_hud, tick_toast).in_set(Frame::Hud),
            );
    }
}

/// The live numbers for the open scene.
///
/// Kept pure so the formatting is testable without a window. Short scenes
/// return four rows; the codon scene returns [`STAT_LINES`], one per card
/// field. Missing rows are displayed as nothing at all.
pub fn stat_lines(demo: &Demo, tick: usize, loc: &Loc) -> Vec<String> {
    if demo.scene == Scene::Codon {
        return codon_stats(demo, loc);
    }
    let Some(trace) = demo.table() else {
        return tree_stats(demo, tick, loc).to_vec();
    };
    let lines = match demo.scene {
        Scene::Dp => dp_stats(trace, tick, loc),
        Scene::Edit => edit_stats(trace, tick, loc),
        _ => align_stats(demo, trace, tick, loc),
    };
    lines.to_vec()
}

/// Drops the trailing zeros of a two-decimal number: `6.00` reads `6`,
/// `32.50` reads `32.5`, `0.20` reads `0.2`, exactly as the source card does.
fn trimmed(value: f32) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The whole amino acid card for the triplet the wheel is reading: what it is,
/// which family the wheel colours it with, and the six measurements plus the
/// two flags from `docs/AMINO-ACIDS.md`.
fn codon_stats(demo: &Demo, loc: &Loc) -> Vec<String> {
    let codon = demo.codon;
    let acid = codon.amino();
    let name = match loc.lang {
        Lang::Zh => acid.name_zh(),
        Lang::En => acid.name_en(),
    };
    let family = match acid.group() {
        Group::Nonpolar => Key::FamilyNonpolar,
        Group::Polar => Key::FamilyPolar,
        Group::Acidic => Key::FamilyAcidic,
        Group::Basic => Key::FamilyBasic,
        Group::Stop => Key::FamilyStop,
    };
    let mut lines = vec![
        format!("{} {}", loc.text(Key::CodonOf), codon.rna()),
        format!("{} {} · {}", loc.text(Key::AminoAcid), acid.triplet(), name),
        format!("{} {}", loc.text(Key::Family), loc.text(family)),
    ];
    match acid.details() {
        Some(card) => {
            let side = match card.side_chain {
                SideChain::Aliphatic => Key::SideChainAliphatic,
                SideChain::Aromatic => Key::SideChainAromatic,
                SideChain::Imino => Key::SideChainImino,
                SideChain::Acidic => Key::SideChainAcidic,
                SideChain::Basic => Key::SideChainBasic,
                SideChain::Neutral => Key::SideChainNeutral,
            };
            let flag = if card.essential { Key::Yes } else { Key::No };
            lines.extend([
                format!("{} {}", loc.text(Key::SideChain), loc.text(side)),
                format!("{} {}", loc.text(Key::CodonsInFamily), codon_count(acid)),
                format!("{} {}", loc.text(Key::Formula), card.formula),
                format!(
                    "{} {}",
                    loc.text(Key::MolecularWeight),
                    trimmed(card.weight)
                ),
                format!(
                    "{} {}",
                    loc.text(Key::IsoelectricPoint),
                    trimmed(card.isoelectric)
                ),
                format!("{} {}", loc.text(Key::Polarity), trimmed(card.polarity)),
                format!("{} {}", loc.text(Key::Volume), trimmed(card.volume)),
                format!(
                    "{} {}",
                    loc.text(Key::Composition),
                    trimmed(card.composition)
                ),
                format!("{} {}", loc.text(Key::Essential), loc.text(flag)),
            ]);
        }
        // Stop codons have no residue, so every card field reads as a dash.
        None => {
            lines.push(format!("{} —", loc.text(Key::SideChain)));
            lines.push(format!(
                "{} {}",
                loc.text(Key::CodonsInFamily),
                codon_count(acid)
            ));
            for key in [
                Key::Formula,
                Key::MolecularWeight,
                Key::IsoelectricPoint,
                Key::Polarity,
                Key::Volume,
                Key::Composition,
                Key::Essential,
            ] {
                lines.push(format!("{} —", loc.text(key)));
            }
        }
    }
    lines
}

/// Score-based alignment: mode, score, identity, column tally.
fn align_stats(
    demo: &Demo,
    trace: &helixplay_core::align::AlignTrace,
    tick: usize,
    loc: &Loc,
) -> [String; 4] {
    let fill = trace.fill_steps();
    let revealed = trace.revealed_path(tick).len();
    let done = revealed > 1 || (tick + 1 >= demo.timeline_len());
    let mode = match demo.align_mode {
        helixplay_core::align::AlignMode::Global => loc.text(Key::Global),
        helixplay_core::align::AlignMode::Local => loc.text(Key::Local),
    };
    let (label, score) = if tick < fill {
        (loc.text(Key::RunningBest), trace.running_best(tick))
    } else {
        (loc.text(Key::Score), trace.best_score)
    };
    let identity = if done {
        format!(
            "{} {:.0}%",
            loc.text(Key::Identity),
            trace.stats.identity() * 100.0
        )
    } else {
        format!("{} —", loc.text(Key::Identity))
    };
    let tally = if trace.columns.is_empty() {
        loc.text(Key::NoAlignment).to_owned()
    } else if done {
        format!(
            "{} {} · {} {} · {} {}",
            loc.text(Key::Matches),
            trace.stats.matches,
            loc.text(Key::Mismatches),
            trace.stats.mismatches,
            loc.text(Key::Gaps),
            trace.stats.gaps
        )
    } else {
        format!("{} {}", loc.text(Key::Columns), trace.stats.columns)
    };
    [
        mode.to_string(),
        format!("{label} {score}"),
        identity,
        tally,
    ]
}

/// Unit-cost edit distance: cost of the open cell, then the operation tally.
fn edit_stats(
    trace: &helixplay_core::align::AlignTrace,
    tick: usize,
    loc: &Loc,
) -> [String; 4] {
    let fill = trace.fill_steps();
    let done = tick + 1 >= fill;
    let cost = match trace.steps.get(tick.min(fill.saturating_sub(1))) {
        Some(step) if !done => trace.cost(step.row, step.col),
        _ => trace.best_cost(),
    };
    let (substitutions, deletions, insertions) = trace.edit_ops();
    let tally = if done {
        format!(
            "{} {} · {} {} · {} {}",
            loc.text(Key::Substitutions),
            substitutions,
            loc.text(Key::Deletions),
            deletions,
            loc.text(Key::Insertions),
            insertions
        )
    } else {
        format!("{} {}", loc.text(Key::Columns), trace.stats.columns)
    };
    [
        loc.text(Key::UnitCost).to_owned(),
        format!("{} {cost}", loc.text(Key::Cost)),
        if done {
            format!(
                "{} {:.0}%",
                loc.text(Key::Identity),
                trace.stats.identity() * 100.0
            )
        } else {
            format!("{} —", loc.text(Key::Identity))
        },
        tally,
    ]
}

/// Basics scene: the open cell, the distance and how much of the table is done.
fn dp_stats(
    trace: &helixplay_core::align::AlignTrace,
    tick: usize,
    loc: &Loc,
) -> [String; 4] {
    let fill = trace.fill_steps();
    let (cell, value) = match trace.steps.get(tick) {
        Some(step) => (
            format!("D[{}][{}]", step.row, step.col),
            trace.cost(step.row, step.col),
        ),
        None => (
            format!("D[{}][{}]", trace.rows - 1, trace.cols - 1),
            trace.best_cost(),
        ),
    };
    [
        loc.text(Key::State).to_owned(),
        format!("{cell} = {value}"),
        if tick + 1 >= fill {
            format!("{} {}", loc.text(Key::Distance), trace.best_cost())
        } else {
            format!("{} —", loc.text(Key::Distance))
        },
        format!(
            "{} {}/{}",
            loc.text(Key::Filled),
            (tick + 1).min(fill),
            fill
        ),
    ]
}

/// Clustering: distance model, merge counter, distance and height.
fn tree_stats(demo: &Demo, tick: usize, loc: &Loc) -> [String; 4] {
    let trace = &demo.tree;
    let model = match demo.distance {
        helixplay_core::tree::DistanceModel::P => loc.text(Key::DistanceP),
        helixplay_core::tree::DistanceModel::JukesCantor => loc.text(Key::DistanceJc),
    };
    let step = trace.steps.get(tick.min(trace.merge_count()));
    let (distance, height) = match step {
        Some(step) => (
            format!("{} {:.3}", loc.text(Key::Distance), step.distance),
            format!("{} {:.3}", loc.text(Key::Height), step.height),
        ),
        None => (
            format!("{} —", loc.text(Key::Distance)),
            format!("{} {:.3}", loc.text(Key::Height), trace.max_height()),
        ),
    };
    [
        model.to_string(),
        format!("{} {}/{}", loc.text(Key::Merge), tick, trace.merge_count()),
        distance,
        height,
    ]
}

/// Scene subtitle with the example name.
fn subtitle(demo: &Demo, loc: &Loc) -> String {
    if demo.scene == Scene::Codon {
        let acid = demo.codon.amino();
        let name = match loc.lang {
            Lang::Zh => acid.name_zh(),
            Lang::En => acid.name_en(),
        };
        return format!(
            "{} · {} {}",
            loc.text(Key::SubtitleCodon),
            demo.codon.rna(),
            name
        );
    }
    let name = match demo.scene {
        Scene::Tree => match loc.lang {
            Lang::Zh => demo.tree_example().zh,
            Lang::En => demo.tree_example().en,
        },
        _ => {
            let example = demo.table_example().expect("table scene has an example");
            match loc.lang {
                Lang::Zh => example.zh,
                Lang::En => example.en,
            }
        }
    };
    let scene = match demo.scene {
        Scene::Codon => loc.text(Key::SubtitleCodon),
        Scene::Dp => loc.text(Key::SubtitleDp),
        Scene::Edit => loc.text(Key::SubtitleEdit),
        Scene::Align => loc.text(Key::SubtitleAlign),
        Scene::Tree => loc.text(Key::SubtitleTree),
    };
    format!("{scene} · {name}")
}

/// Phase label with the step counter.
fn phase_text(demo: &Demo, tick: usize, len: usize, loc: &Loc) -> String {
    let phase = match demo.phase(tick) {
        Phase::Read => loc.text(Key::PhaseRead),
        Phase::Fill => loc.text(Key::PhaseFill),
        Phase::Trace => loc.text(Key::PhaseTrace),
        Phase::Merge => loc.text(Key::PhaseMerge),
    };
    format!("{phase} · {} {}/{}", loc.text(Key::Tick), tick + 1, len)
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
            // Title block, top left: a glass panel the gallery drawer replaces.
            root.spawn((
                TitlePanel,
                panel(
                    18.0,
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(26.0),
                        left: px(34.0),
                        flex_direction: FlexDirection::Column,
                        width: px(340.0),
                        padding: UiRect::new(px(22.0), px(22.0), px(18.0), px(16.0)),
                        row_gap: px(5.0),
                        ..default()
                    },
                ),
            ))
            .with_children(|block| {
                block.spawn(label(Slot::Title, &text, 20.0, theme::ACCENT));
                block.spawn(label(Slot::Subtitle, &text, 12.5, theme::TEXT_DIM));
            });

            // Live statistics, top right.
            root.spawn(panel(
                18.0,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(26.0),
                    right: px(34.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    min_width: px(230.0),
                    padding: UiRect::new(px(20.0), px(20.0), px(18.0), px(14.0)),
                    row_gap: px(4.0),
                    ..default()
                },
            ))
            .with_children(|block| {
                for index in 0..STAT_LINES {
                    let color = if index == 0 {
                        theme::TEXT
                    } else {
                        theme::TEXT_DIM
                    };
                    block.spawn(label(Slot::Stat(index), &text, 13.0, color));
                }
                // The drawing under the numbers: the skeletal formula on a
                // sheet of paper, or the space-filling model straight on the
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

            // Transport bar, bottom centre: a single glass pill.
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: px(40.0),
                left: px(0.0),
                width: percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(panel(
                    20.0,
                    Node {
                        height: px(42.0),
                        padding: UiRect::horizontal(px(20.0)),
                        align_items: AlignItems::Center,
                        column_gap: px(14.0),
                        ..default()
                    },
                ))
                .with_children(|bar| {
                    bar.spawn(label(Slot::Phase, &text, 13.0, theme::WARM));
                    bar.spawn((
                        Node {
                            width: px(280.0),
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
                    bar.spawn(label(Slot::Speed, &text, 13.0, theme::TEXT_DIM));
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

            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: px(16.0),
                left: px(0.0),
                width: percent(100.0),
                justify_content: JustifyContent::Center,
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
                    .spawn(panel(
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
                        for index in 0..HELP_ROWS.len() {
                            card.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                height: px(18.0),
                                column_gap: px(14.0),
                                ..default()
                            })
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
        });
}

/// Description cell of a help row.
fn cell_spawn(row: &mut ChildSpawnerCommands, font: &Handle<Font>, index: usize) {
    row.spawn(label(Slot::HelpLine(index), font, 13.0, theme::TEXT));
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
    mut titles: TitlePanels,
    toast: Res<ShotToast>,
) {
    let tick = playback.tick();
    let len = demo.timeline_len();
    let toast_on = toast.0 > 0.0;
    let stats = stat_lines(&demo, tick, &loc);
    let pause = if playback.playing {
        loc.text(Key::Pause)
    } else {
        loc.text(Key::Play)
    };

    // The drawer slides over the title block, so the block fades out with it.
    let title_fade = 1.0 - gallery.anim;
    for (mut node, mut background, mut visibility) in &mut titles {
        node.left = px(34.0 - gallery.anim * 60.0);
        background.0 = theme::GLASS.with_alpha(theme::GLASS_ALPHA * title_fade);
        let want = if title_fade > 0.01 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != want {
            *visibility = want;
        }
    }

    for (slot, mut node_text, mut color, mut node) in &mut slots {
        let wanted = match *slot {
            Slot::Title => loc.text(Key::Title).to_owned(),
            Slot::Subtitle => subtitle(&demo, &loc),
            Slot::Stat(index) => stats.get(index).cloned().unwrap_or_default(),
            Slot::Phase => phase_text(&demo, tick, len, &loc),
            Slot::Speed => format!("{pause} · {:.2}×", playback.speed),
            Slot::Hint => {
                if toast_on {
                    loc.text(Key::ShotSaved).to_owned()
                } else if gallery.open {
                    loc.text(Key::GalleryHint).to_owned()
                } else {
                    loc.text(Key::Hint).to_owned()
                }
            }
            Slot::Narration => narration::line(&demo, tick, &loc),
            Slot::HelpTitle => loc.text(Key::HelpTitle).to_owned(),
            Slot::HelpKey(index) => {
                let (label, _) = HELP_ROWS[index.min(HELP_ROWS.len() - 1)];
                label.text(&loc)
            }
            Slot::HelpLine(index) => {
                let (_, key) = HELP_ROWS[index.min(HELP_ROWS.len() - 1)];
                loc.text(key).to_owned()
            }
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
            Slot::Title => theme::ACCENT,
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
        };
        let alpha = match *slot {
            Slot::Title | Slot::Subtitle => title_fade,
            _ => 1.0,
        };
        let tone = base.with_alpha(alpha);
        if color.0 != tone {
            color.0 = tone;
        }
    }

    let progress = playback.progress(len);
    for mut node in &mut bar {
        let wanted = percent(progress * 100.0);
        if node.width != wanted {
            node.width = wanted;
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

/// Counts the footer message down to nothing.
fn tick_toast(time: Res<Time>, mut toast: ResMut<ShotToast>) {
    if toast.0 > 0.0 {
        toast.0 = (toast.0 - time.delta_secs()).max(0.0);
    }
}

/// Puts the current residue's drawing under the card numbers.
///
/// A system of its own on purpose: [`update`] already mutates `Node` on the
/// stats rows, the bar, the help card and the title block, so a fifth `Node`
/// query there would need one more `Without` on every one of them.
fn paint_figure(
    demo: Res<Demo>,
    figures: Option<Res<Figures>>,
    style: Res<FigureStyle>,
    mut plate: FigurePlates,
    mut drawing: FigureDrawings,
) {
    let picture = match (&figures, demo.scene) {
        (Some(figures), Scene::Codon) => figures.picture(demo.codon.amino(), style.0),
        _ => None,
    };
    let shown = if picture.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    // The model is drawn on black and reads on the glass; the ink formula is
    // black on transparent and needs the paper under it.
    let paper = match (picture.is_some(), style.0) {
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
    fn loc(lang: Lang) -> Loc {
        Loc { lang }
    }

    #[test]
    fn alignment_stats_start_neutral_and_end_complete() {
        let demo = Demo::new(&Options::default());
        let zh = loc(Lang::Zh);
        let first = stat_lines(&demo, 0, &zh);
        assert_eq!(first[0], "全局 NW");
        assert!(first[2].contains('—'));

        let last = stat_lines(&demo, demo.timeline_len() - 1, &zh);
        assert!(last[2].contains('%'));
        assert!(last[3].contains('·'));
    }

    #[test]
    fn tree_stats_count_merges() {
        let options = Options {
            scene: Some("tree".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        let en = loc(Lang::En);
        let lines = stat_lines(&demo, 0, &en);
        assert_eq!(lines[1], format!("merge 0/{}", demo.tree.merge_count()));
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

    #[test]
    fn edit_stats_report_the_cost_and_the_operations() {
        let options = Options {
            scene: Some("edit".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        let zh = loc(Lang::Zh);
        let last = stat_lines(&demo, demo.timeline_len() - 1, &zh);
        assert_eq!(last[0], "单位代价");
        assert!(last[1].starts_with("代价 "), "{}", last[1]);
        assert!(last[3].contains('·'), "{}", last[3]);
    }

    #[test]
    fn dp_stats_count_the_filled_cells() {
        let options = Options {
            scene: Some("dp".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        let en = loc(Lang::En);
        let first = stat_lines(&demo, 0, &en);
        assert_eq!(first[0], "state");
        assert!(first[3].starts_with("filled 1/"), "{}", first[3]);
        let last = stat_lines(&demo, demo.timeline_len() - 1, &en);
        assert!(last[2].starts_with("distance "), "{}", last[2]);
    }

    /// Every row has both halves, and the order is the one the card claims:
    /// the pointer gesture first, then Space, then the system keys, Esc last.
    #[test]
    fn help_card_lists_every_shortcut_in_both_languages() {
        for language in [Lang::Zh, Lang::En] {
            let loc = loc(language);
            for (label, key) in HELP_ROWS {
                assert!(!label.text(&loc).is_empty(), "{key:?} has no left half");
                assert!(!loc.text(key).is_empty(), "{key:?} has no right half");
            }
            assert!(matches!(HELP_ROWS[0].0, Label::Gesture(_)));
            assert_eq!(HELP_ROWS[1].0.text(&loc), "Space");
            assert_eq!(HELP_ROWS[HELP_ROWS.len() - 1].0.text(&loc), "Esc");
        }
    }

    /// No two rows may claim the same key, or the card promises something the
    /// keyboard does not do.
    #[test]
    fn help_keys_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for (label, _) in HELP_ROWS {
            if let Label::Key(name) = label {
                assert!(seen.insert(name), "{name} appears twice");
            }
        }
    }

    #[test]
    fn numbers_drop_trailing_zeros() {
        assert_eq!(trimmed(6.0), "6");
        assert_eq!(trimmed(32.5), "32.5");
        assert_eq!(trimmed(0.2), "0.2");
        assert_eq!(trimmed(174.2), "174.2");
        assert_eq!(trimmed(0.0), "0");
        assert_eq!(trimmed(100.0), "100");
    }

    #[test]
    fn codon_panel_shows_the_whole_card() {
        let options = Options {
            scene: Some("codon".to_owned()),
            example: Some("AUG".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        let zh = loc(Lang::Zh);
        let lines = stat_lines(&demo, 0, &zh);
        assert_eq!(lines.len(), STAT_LINES);
        assert_eq!(lines[0], "密码子 AUG");
        assert_eq!(lines[3], "侧链 中性");
        assert_eq!(lines[4], "密码子数 1");
        assert_eq!(lines[5], "分子式 C5H11NO2S");
        assert_eq!(lines[6], "分子量 149.21");
        assert_eq!(lines[7], "等电点 5.74");
        assert_eq!(lines[8], "极性 5.7");
        assert_eq!(lines[9], "体积 105");
        assert_eq!(lines[10], "组成 0");
        assert_eq!(lines[11], "必需 是");
    }

    #[test]
    fn stop_codons_have_no_card_numbers() {
        let options = Options {
            scene: Some("codon".to_owned()),
            example: Some("UAA".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        let en = loc(Lang::En);
        let lines = stat_lines(&demo, 0, &en);
        assert_eq!(lines.len(), STAT_LINES);
        assert_eq!(lines[4], "codons 3");
        for line in &lines[5..] {
            assert!(line.ends_with('—'), "{line}");
        }
    }

    #[test]
    fn other_scenes_fill_only_the_first_rows() {
        let demo = Demo::new(&Options::default());
        let zh = loc(Lang::Zh);
        let lines = stat_lines(&demo, 0, &zh);
        assert_eq!(lines.len(), 4);
    }
}
